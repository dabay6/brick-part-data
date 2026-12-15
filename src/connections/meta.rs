//! The Shadow Library's `!LDCAD` lines that give connection points: a snap, an include of another
//! Shadow Library file, and a clear. Everything read is untrusted data.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};

use crate::ldraw::file::Point;
use crate::ldraw::library::Library;

/// A 3x3 matrix, row by row, in the order LDraw writes a rotation.
pub type Matrix = [f64; 9];

/// The matrix that turns nothing.
pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The most positions one grid may give. The largest grid in the Shadow Library is a 48 x 48
/// baseplate's, 2,304 positions.
pub const GRID_LIMIT: usize = 10_000;

/// Where a line puts what it gives: its `pos` and `ori`, moved to one position of its grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The orientation, the line's `ori`.
    pub orientation: Matrix,
    /// The position: the line's `pos`, plus the grid position along the orientation's x and z.
    pub position: Point,
}

/// One connection line of a Shadow Library file.
#[derive(Clone, Debug, PartialEq)]
pub enum Meta {
    /// A `SNAP_CYL`, `SNAP_CLP`, `SNAP_FGR`, `SNAP_GEN` or any other `SNAP_` line that gives points.
    Snap {
        /// The kind: the meta's name after `SNAP_`, in lower case, such as `cyl`.
        kind: String,
        /// Every value but `pos`, `ori` and `grid`, by its name in lower case, its text as written.
        values: BTreeMap<String, String>,
        /// One placement for each point the line gives.
        placements: Vec<Placement>,
    },
    /// A `SNAP_INCL` line: the connection lines of another Shadow Library file, at each placement.
    Include {
        /// The file's key in the Shadow Library.
        key: String,
        /// The `scale` vector, `1 1 1` when the line has none.
        scale: Point,
        /// One placement for each copy of the file's lines.
        placements: Vec<Placement>,
    },
    /// A `SNAP_CLEAR` line: drops the points gathered so far, all of them or those with this `id`.
    Clear {
        /// The `id` to drop, or `None` to drop every point.
        id: Option<String>,
    },
}

/// The connection lines of a Shadow Library file, in order. Other `!LDCAD` lines, such as
/// `MIRROR_INFO`, and every other line are left out.
///
/// # Errors
///
/// Fails on a connection line whose values do not read, naming the line's number: a value not in
/// `[name=value]` form, a `pos`, `ori`, `scale` or `grid` that is not the numbers it needs, a grid of
/// more than `GRID_LIMIT` positions, or a `SNAP_INCL` with no `ref`.
pub fn parse(text: &str) -> Result<Vec<Meta>> {
    let mut found = Vec::new();
    for (index, line) in text.split('\n').map(str::trim).enumerate() {
        if let Some(meta) = parse_line(line).with_context(|| format!("line {}", index + 1))? {
            found.push(meta);
        }
    }
    Ok(found)
}

fn parse_line(line: &str) -> Result<Option<Meta>> {
    let Some(rest) = line.strip_prefix('0') else {
        return Ok(None);
    };
    let Some(rest) = rest.trim_start().strip_prefix("!LDCAD") else {
        return Ok(None);
    };
    let rest = rest.trim_start();
    let (name, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let Some(kind) = name
        .to_ascii_uppercase()
        .strip_prefix("SNAP_")
        .map(str::to_ascii_lowercase)
    else {
        return Ok(None);
    };
    let mut values = read_values(rest)?;
    Ok(Some(match kind.as_str() {
        "clear" => Meta::Clear {
            id: values.remove("id").filter(|id| !id.is_empty()),
        },
        "incl" => {
            let Some(reference) = values.get("ref") else {
                bail!("a SNAP_INCL line needs a ref");
            };
            Meta::Include {
                key: Library::key(reference),
                scale: match values.get("scale") {
                    Some(text) => numbers::<3>(text, "scale")?,
                    None => [1.0; 3],
                },
                placements: placements(&values)?,
            }
        }
        _ => {
            let placements = placements(&values)?;
            for name in ["pos", "ori", "grid"] {
                values.remove(name);
            }
            Meta::Snap {
                kind,
                values,
                placements,
            }
        }
    }))
}

/// A line's `[name=value]` pairs, names in lower case. A later pair of the same name wins.
fn read_values(text: &str) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some(open) = rest.strip_prefix('[') else {
            bail!("`{rest}` is not a [name=value] pair");
        };
        let Some((pair, after)) = open.split_once(']') else {
            bail!("a [ is not closed");
        };
        let Some((name, value)) = pair.split_once('=') else {
            bail!("`[{pair}]` has no =");
        };
        values.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
        rest = after.trim_start();
    }
    Ok(values)
}

fn placements(values: &BTreeMap<String, String>) -> Result<Vec<Placement>> {
    let position = match values.get("pos") {
        Some(text) => numbers::<3>(text, "pos")?,
        None => [0.0; 3],
    };
    let orientation = match values.get("ori") {
        Some(text) => numbers::<9>(text, "ori")?,
        None => IDENTITY,
    };
    let Some(grid) = values.get("grid") else {
        return Ok(vec![Placement { orientation, position }]);
    };
    Ok(grid_offsets(grid)?
        .iter()
        .map(|offset| {
            let step = turn(&orientation, offset);
            Placement {
                orientation,
                position: [position[0] + step[0], position[1] + step[1], position[2] + step[2]],
            }
        })
        .collect())
}

/// A grid's offsets, x slowest and z fastest. A grid is two counts and two steps, x then z, as in
/// `C 2 C 2 20 20`, or three of each, x, y then z, as in `1 3 1 0 62 0`. An axis marked `C` is
/// centered on the position; any other starts at it.
fn grid_offsets(text: &str) -> Result<Vec<Point>> {
    let mut words = Vec::new();
    let mut marked = false;
    for word in text.split_whitespace() {
        if word.eq_ignore_ascii_case("c") {
            marked = true;
        } else {
            words.push((marked, word));
            marked = false;
        }
    }
    let axes: &[usize] = match words.len() {
        4 => &[0, 2],
        6 => &[0, 1, 2],
        _ => bail!("grid `{text}` needs two counts and two steps, or three of each"),
    };
    let (counts, steps) = words.split_at(axes.len());
    let mut offsets = vec![[0.0; 3]];
    for (&axis, (&(centered, count), &(_, step))) in axes.iter().zip(counts.iter().zip(steps)) {
        let count: u32 = count
            .parse()
            .ok()
            .filter(|count| *count >= 1 && offsets.len().saturating_mul(*count as usize) <= GRID_LIMIT)
            .with_context(|| {
                format!("grid `{text}` needs whole counts of at least 1, giving at most {GRID_LIMIT} positions")
            })?;
        let step = numbers::<1>(step, "grid")?[0];
        let start = if centered {
            -f64::from(count - 1) * step / 2.0
        } else {
            0.0
        };
        offsets = offsets
            .iter()
            .flat_map(|offset| {
                (0..count).map(move |index| {
                    let mut next = *offset;
                    next[axis] = start + f64::from(index) * step;
                    next
                })
            })
            .collect();
    }
    Ok(offsets)
}

/// Exactly `N` finite numbers, for the value named `name`.
fn numbers<const N: usize>(text: &str, name: &str) -> Result<[f64; N]> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() != N {
        bail!("`{name}` needs {N} numbers, `{text}` has {}", words.len());
    }
    let mut out = [0.0; N];
    for (slot, word) in out.iter_mut().zip(words) {
        let value: f64 = word
            .parse()
            .with_context(|| format!("`{word}` in `{name}` is not a number"))?;
        if !value.is_finite() {
            bail!("`{word}` in `{name}` is not a finite number");
        }
        *slot = value;
    }
    Ok(out)
}

/// The matrix applied to a vector.
#[must_use]
pub fn turn(matrix: &Matrix, vector: &Point) -> Point {
    let row = |r: usize| matrix[3 * r] * vector[0] + matrix[3 * r + 1] * vector[1] + matrix[3 * r + 2] * vector[2];
    [row(0), row(1), row(2)]
}

/// The product `a b`: `b` applied first.
#[must_use]
pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[3 * r + c] = (0..3).map(|k| a[3 * r + k] * b[3 * k + c]).sum();
        }
    }
    out
}
