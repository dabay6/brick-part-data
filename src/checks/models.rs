//! Reading a set model: every part it places, through its submodels, and where, in the model's own
//! coordinates (CHK-7). Everything read is untrusted data.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};

use crate::connections::meta::{multiply, turn};
use crate::grids::overlap::Placement;
use crate::ldraw::file::{LdrawFile, Line};
use crate::ldraw::library::{Library, part_name};

/// The most parts and submodels a model may place, through its submodels, for it to be read:
/// submodels that each place the next several times place a number of parts and submodels that
/// grows without limit, even when they end in no part.
pub const PLACED_LIMIT: usize = 1_000_000;

/// Where the model's own file places its lines: at the origin, unturned.
const ORIGIN: Placement = Placement {
    position: [0.0; 3],
    rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
};

/// One part a model places.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The part's name: the file the model names, trimmed, in lower case, with `\` written as `/`,
    /// and without `.dat`, as the index names parts.
    pub name: String,
    /// Where the part is placed, in the model's coordinates.
    pub placement: Placement,
    /// Whether the model carries the part's file itself, so a reader draws it from the model and never
    /// looks its name up (LKP-6).
    pub carried: bool,
}

/// Every part the model in `text` places, in the order its lines place them. The model is one LDraw
/// file, or a multi-part file whose `0 FILE` lines each start a file and whose `0 NOFILE` lines end
/// one. Its first file is the model; a reference to another of its files places that file's parts
/// in turn, moved by the reference, unless the file's name ends `.dat`: that is a part the model
/// carries itself, such as an unofficial one, and is placed as a part. Any other reference is a part.
///
/// # Errors
///
/// Fails when a file of the model does not parse, or one places itself, directly or through others,
/// or the model places more than `PLACED_LIMIT` parts and submodels.
pub fn read(text: &str) -> Result<Vec<Placed>> {
    let files = split(text);
    let mut parsed = HashMap::new();
    for (name, body) in &files {
        let file = LdrawFile::parse(body).with_context(|| format!("reading {name}"))?;
        parsed.entry(name.clone()).or_insert(file);
    }
    let main = &files[0].0;
    let mut placed = Vec::new();
    let mut walked = 0;
    place(
        &parsed,
        main,
        &ORIGIN,
        &mut vec![main.clone()],
        &mut placed,
        &mut walked,
    )?;
    Ok(placed)
}

/// What a line of a multi-part file says about its files.
enum Marker {
    /// `0 FILE <name>`: a file starts, under this key.
    File(String),
    /// `0 NOFILE`: the file ends.
    NoFile,
}

/// What `line` says about the model's files, when it is a `0 FILE` or `0 NOFILE` line.
fn marker(line: &str) -> Option<Marker> {
    let mut words = line.split_whitespace();
    if words.next() != Some("0") {
        return None;
    }
    match words.next()?.to_ascii_uppercase().as_str() {
        "FILE" => Some(Marker::File(Library::key(&words.collect::<Vec<_>>().join(" ")))),
        "NOFILE" => Some(Marker::NoFile),
        _ => None,
    }
}

/// The files of a model's text, by key, each with its lines, in order. Text with no `0 FILE` line is
/// one file, whose key is empty; in text with one, the lines outside every file are left out.
fn split(text: &str) -> Vec<(String, String)> {
    if !text
        .split('\n')
        .any(|line| matches!(marker(line), Some(Marker::File(_))))
    {
        return vec![(String::new(), text.to_owned())];
    }
    let mut files: Vec<(String, String)> = Vec::new();
    let mut open = false;
    for line in text.split('\n') {
        match marker(line) {
            Some(Marker::File(key)) => {
                files.push((key, String::new()));
                open = true;
            }
            Some(Marker::NoFile) => open = false,
            None => {
                if open && let Some((_, body)) = files.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    files
}

/// Places the parts of the model's file `key`, itself placed at `at`. `open` holds the files being
/// placed, from the model down to `key`; `walked` counts the parts and submodels placed so far.
fn place(
    files: &HashMap<String, LdrawFile>,
    key: &str,
    at: &Placement,
    open: &mut Vec<String>,
    placed: &mut Vec<Placed>,
    walked: &mut usize,
) -> Result<()> {
    let Some(file) = files.get(key) else {
        unreachable!("only the model's own files are placed");
    };
    for line in &file.lines {
        let Line::Reference {
            position,
            rotation,
            file: name,
            ..
        } = line
        else {
            continue;
        };
        let moved = turn(&at.rotation, position);
        let placement = Placement {
            position: [0, 1, 2].map(|axis| at.position[axis] + moved[axis]),
            rotation: multiply(&at.rotation, rotation),
        };
        if *walked == PLACED_LIMIT {
            bail!("the model places more than the {PLACED_LIMIT} parts and submodels allowed");
        }
        *walked += 1;
        let child = Library::key(name);
        let part = part_name(&child);
        let carried = files.contains_key(&child);
        if part.len() < child.len() || !carried {
            placed.push(Placed {
                name: part.to_owned(),
                placement,
                carried,
            });
        } else if open.contains(&child) {
            bail!("{child} places itself, through {}", open.join(", "));
        } else {
            open.push(child.clone());
            place(files, &child, &placement, open, placed, walked)?;
            open.pop();
        }
    }
    Ok(())
}
