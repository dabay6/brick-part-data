//! One LDraw file: its header and the lines that draw it. Everything read is untrusted data.

use anyhow::{Context, Result, bail};

/// A point in LDraw units (LDU), in a file's own coordinates.
pub type Point = [f64; 3];

/// An LDraw color number: a code from the color table, or a direct color `0x2RRGGBB` read as its
/// number.
pub type Color = u32;

/// LDraw's main color: the color the part is placed in.
pub const MAIN_COLOR: Color = 16;

/// A file's header: the description and the meta lines before the first line that draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Header {
    /// The first line's text, without its `0`.
    pub description: String,
    /// The `!LDRAW_ORG` type: its words before any update tag, such as `Part` or `Shortcut Alias`.
    pub file_type: String,
    /// The LDraw update the file was last changed in, from `UPDATE YYYY-RR`, as year and number.
    pub update: Option<(u16, u16)>,
    /// The `Author:` line's text.
    pub author: String,
    /// The `!LICENSE` line's text.
    pub license: String,
    /// The `!CATEGORY` line's text, when the file has one.
    pub category: Option<String>,
}

impl Header {
    /// Reads the header of a file's text. A header never fails to read: a missing field is empty.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let mut header = Self::default();
        for (number, line) in lines(text).enumerate() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("0") => {}
                Some(_) => break,
                None => continue,
            }
            let rest = line[1..].trim();
            if number == 0 {
                rest.clone_into(&mut header.description);
            } else if let Some(author) = rest.strip_prefix("Author:") {
                author.trim().clone_into(&mut header.author);
            } else if let Some(license) = rest.strip_prefix("!LICENSE") {
                license.trim().clone_into(&mut header.license);
            } else if let Some(category) = rest.strip_prefix("!CATEGORY") {
                header.category = Some(category.trim().to_owned());
            } else if let Some(org) = rest.strip_prefix("!LDRAW_ORG") {
                let mut words = org.split_whitespace();
                let mut file_type = Vec::new();
                while let Some(word) = words.next() {
                    if word == "UPDATE" {
                        header.update = words.next().and_then(update);
                        break;
                    }
                    if word == "ORIGINAL" {
                        break;
                    }
                    file_type.push(word);
                }
                header.file_type = file_type.join(" ");
            }
        }
        header
    }

    /// The part's category: the `!CATEGORY` line, or the description's first word when there is none,
    /// without a leading `~` (KND-5).
    #[must_use]
    pub fn category(&self) -> &str {
        if let Some(category) = &self.category {
            category
        } else {
            let word = self.description.split_whitespace().next().unwrap_or_default();
            word.strip_prefix('~').unwrap_or(word)
        }
    }
}

/// A `YYYY-RR` update name as year and number.
fn update(text: &str) -> Option<(u16, u16)> {
    let (year, number) = text.split_once('-')?;
    Some((year.parse().ok()?, number.parse().ok()?))
}

/// One line of a file that matters for its shape. Comments, other meta lines and conditional lines
/// (type 5) are left out.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// A `0 BFC` line: the winding it sets, if any, and whether it inverts the next reference.
    Bfc {
        /// `Some(true)` for `CW`, `Some(false)` for `CCW`, `None` when the line names neither.
        clockwise: Option<bool>,
        /// Whether the line says `INVERTNEXT`.
        invert_next: bool,
    },
    /// A type 1 line: another file, placed by a position and a rotation.
    Reference {
        /// The color the file is drawn in; `MAIN_COLOR` passes the parent's on.
        color: Color,
        /// The file's origin in this file's coordinates.
        position: Point,
        /// The rotation, row by row: `a b c d e f g h i`.
        rotation: [f64; 9],
        /// The file's name as written.
        file: String,
    },
    /// A type 2 line: an edge line.
    Edge {
        /// The line's color.
        color: Color,
        /// Its two ends.
        ends: [Point; 2],
    },
    /// A type 3 or type 4 line: a triangle or a four-sided face, its corners in the file's order.
    Face {
        /// The face's color.
        color: Color,
        /// Three or four corners.
        corners: Vec<Point>,
    },
}

/// A parsed file: its header and the lines that matter for its shape.
#[derive(Clone, Debug, PartialEq)]
pub struct LdrawFile {
    /// The file's header.
    pub header: Header,
    /// Its lines, in order.
    pub lines: Vec<Line>,
}

impl LdrawFile {
    /// Parses a file's text.
    ///
    /// # Errors
    ///
    /// Fails on a line of type 1 to 5 with too few numbers, a number that does not read or is not
    /// finite, or a line of any other type, naming the line's number.
    pub fn parse(text: &str) -> Result<Self> {
        let mut parsed = Vec::new();
        for (index, line) in lines(text).enumerate() {
            if let Some(line) = parse_line(line).with_context(|| format!("line {}", index + 1))? {
                parsed.push(line);
            }
        }
        Ok(Self {
            header: Header::read(text),
            lines: parsed,
        })
    }
}

/// A file's lines, each trimmed. A `\r` before a line end is dropped with the rest of the spaces.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').map(str::trim)
}

fn parse_line(line: &str) -> Result<Option<Line>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some(&kind) = words.first() else {
        return Ok(None);
    };
    let need = |count: usize| {
        if words.len() < count {
            bail!("a type {kind} line needs {count} fields, this one has {}", words.len());
        }
        Ok(())
    };
    Ok(match kind {
        "0" => bfc(&words[1..]),
        "1" => {
            need(15)?;
            let numbers = numbers::<12>(&words[2..14])?;
            let mut rotation = [0.0; 9];
            rotation.copy_from_slice(&numbers[3..]);
            Some(Line::Reference {
                color: color(words[1])?,
                position: [numbers[0], numbers[1], numbers[2]],
                rotation,
                file: words[14..].join(" "),
            })
        }
        "2" => {
            need(8)?;
            let n = numbers::<6>(&words[2..8])?;
            Some(Line::Edge {
                color: color(words[1])?,
                ends: [[n[0], n[1], n[2]], [n[3], n[4], n[5]]],
            })
        }
        "3" | "4" => {
            let count = if kind == "3" { 3 } else { 4 };
            need(2 + 3 * count)?;
            let mut corners = Vec::with_capacity(count);
            for corner in 0..count {
                corners.push(numbers::<3>(&words[2 + 3 * corner..5 + 3 * corner])?);
            }
            Some(Line::Face {
                color: color(words[1])?,
                corners,
            })
        }
        "5" => {
            need(14)?;
            numbers::<12>(&words[2..14])?;
            color(words[1])?;
            None
        }
        _ => bail!("`{kind}` is not an LDraw line type"),
    })
}

/// A `0 BFC` line's winding and `INVERTNEXT`, or `None` for any other meta line.
fn bfc(words: &[&str]) -> Option<Line> {
    if words.first() != Some(&"BFC") {
        return None;
    }
    let mut clockwise = None;
    let mut invert_next = false;
    for word in &words[1..] {
        match word.to_ascii_uppercase().as_str() {
            "CW" => clockwise = Some(true),
            "CCW" => clockwise = Some(false),
            "INVERTNEXT" => invert_next = true,
            _ => {}
        }
    }
    Some(Line::Bfc { clockwise, invert_next })
}

fn color(word: &str) -> Result<Color> {
    let parsed = match word.strip_prefix("0x").or_else(|| word.strip_prefix("0X")) {
        Some(hex) => Color::from_str_radix(hex, 16),
        None => word.parse(),
    };
    parsed.with_context(|| format!("`{word}` is not a color number"))
}

fn numbers<const N: usize>(words: &[&str]) -> Result<[f64; N]> {
    let mut out = [0.0; N];
    for (slot, word) in out.iter_mut().zip(words) {
        let value: f64 = word.parse().with_context(|| format!("`{word}` is not a number"))?;
        if !value.is_finite() {
            bail!("`{word}` is not a finite number");
        }
        *slot = value;
    }
    Ok(out)
}
