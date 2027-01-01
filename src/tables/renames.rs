//! The renames table: every redirect, alias and physical-color file in the library, led to the part
//! it stands for, with its position, rotation and color, and the renames of the previous release
//! carried forward when LDraw has deleted their files (TBL-4, TBL-5). Two redirects LDraw turns wrongly
//! are corrected (RDR-1).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::{IDENTITY, Matrix, multiply, turn};
use crate::ldraw::classify::Kind;
use crate::ldraw::file::{Color, Header, LdrawFile, Line, MAIN_COLOR, Point};
use crate::ldraw::library::{Library, part_name};

/// The renames table, inside the output folder.
pub const RENAMES_FILE: &str = "renames.json";
/// What was left out of the renames table and dropped from it, inside the output folder.
pub const REPORT_FILE: &str = "tables.json";

/// The quarter turn LDraw's redirects 32531 and 32532 have wrong, row by row.
const WRONG_TURN: Matrix = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];
/// The redirects LDraw places wrongly: each old name, the part it leads to, and the position and rotation
/// its file gives that part, where the brick the old name stood for was at the origin and unturned (RDR-1).
const WRONG: [(&str, &str, Point, Matrix); 2] = [
    ("32531", "32531a", [0.0; 3], WRONG_TURN),
    ("32532", "32532a", [0.0; 3], WRONG_TURN),
];

/// What kind of file an old name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenameKind {
    /// A redirect: its description starts `~Moved to`.
    Redirect,
    /// `Part Alias` or `Shortcut Alias`: the same part under a second number.
    Alias,
    /// `Part Physical_Colour` or `Shortcut Physical_Colour`: a part fixed in one color.
    PhysicalColor,
}

/// One entry of the renames table: an old name and the part it leads to, placed as the old name's
/// file placed it, or as it should have when LDraw has it wrong (RDR-1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rename {
    /// The old name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// What kind of file the old name is, or was.
    pub kind: RenameKind,
    /// The current name it leads to, at the end of its chain.
    pub to: String,
    /// Where the current part sits in the old part's coordinates, in LDU.
    pub position: Point,
    /// How the current part is turned in the old part's coordinates, row by row.
    pub rotation: Matrix,
    /// The color the current part is fixed in, when the chain fixes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// A file that would be a rename, left out of the table, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LeftOut {
    /// Its name, without `.dat`.
    pub name: String,
    /// Why it is left out.
    pub reason: String,
}

/// The renames table, and what was left out of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Renames {
    /// Every entry, by name.
    pub renames: Vec<Rename>,
    /// The files left out: a chain that comes back on itself, a file that is not one reference, a
    /// file that leads to no file in the library, or a file that does not read; by name.
    pub left_out: Vec<LeftOut>,
    /// The previous release's entries not carried forward, since the part each leads to is gone; by
    /// name.
    pub dropped: Vec<Rename>,
    /// The corrections of LDraw's wrong redirects that corrected nothing, by old name, with why and what to
    /// do about it (RDR-4).
    pub unused_corrections: BTreeMap<String, String>,
}

/// One step of a chain: the one file a rename file places, and how.
#[derive(Clone, Debug, PartialEq)]
struct Step {
    kind: RenameKind,
    to: String,
    position: Point,
    rotation: Matrix,
    color: Color,
}

impl Step {
    /// This step followed by `next`, in this step's coordinates: the main color takes this step's.
    fn then(&self, next: &Step) -> Step {
        let turned = turn(&self.rotation, &next.position);
        Step {
            kind: self.kind,
            to: next.to.clone(),
            position: [0, 1, 2].map(|axis| self.position[axis] + turned[axis]),
            rotation: multiply(&self.rotation, &next.rotation),
            color: if next.color == MAIN_COLOR {
                self.color
            } else {
                next.color
            },
        }
    }

    fn of(rename: &Rename) -> Step {
        Step {
            kind: rename.kind,
            to: format!("{}.dat", rename.to),
            position: rename.position,
            rotation: rename.rotation,
            color: rename.color.unwrap_or(MAIN_COLOR),
        }
    }

    fn into_rename(self, name: String) -> Rename {
        Rename {
            name,
            kind: self.kind,
            to: part_name(&self.to).to_owned(),
            position: self.position,
            rotation: self.rotation,
            color: (self.color != MAIN_COLOR).then_some(self.color),
        }
    }
}

/// The kind of rename a file is, from its header: a redirect whatever its type, else an alias or a
/// physical-color file by its type (CNV-2), else none.
fn rename_kind(header: &Header) -> Option<RenameKind> {
    if header.description.starts_with("~Moved to") {
        return Some(RenameKind::Redirect);
    }
    match Kind::of(header) {
        Kind::Alias => Some(RenameKind::Alias),
        Kind::PhysicalColor => Some(RenameKind::PhysicalColor),
        _ => None,
    }
}

/// A rename file's one step, or why it has none.
fn step(kind: RenameKind, file: &LdrawFile) -> Result<Step, String> {
    let mut references = Vec::new();
    let mut others = 0;
    for line in &file.lines {
        match line {
            Line::Reference {
                color,
                position,
                rotation,
                file,
            } => references.push(Step {
                kind,
                to: Library::key(file),
                position: *position,
                rotation: *rotation,
                color: *color,
            }),
            Line::Edge { .. } | Line::Face { .. } => others += 1,
            Line::Bfc { .. } => {}
        }
    }
    match (references.len(), others) {
        (1, 0) => Ok(references.remove(0)),
        (count, 0) => Err(format!("it places {count} files, not one")),
        (_, others) => Err(format!("it draws {others} lines of its own")),
    }
}

/// Puts the part `step` places at the origin, unturned, when `step` is `name`'s and is exactly what LDraw is
/// known to have wrong (RDR-1). Returns whether it was.
fn correct(name: &str, step: &mut Step) -> bool {
    let wrong = WRONG.iter().any(|(old, to, position, rotation)| {
        *old == name
            && *step
                == Step {
                    kind: RenameKind::Redirect,
                    to: format!("{to}.dat"),
                    position: *position,
                    rotation: *rotation,
                    color: MAIN_COLOR,
                }
    });
    if wrong {
        step.position = [0.0; 3];
        step.rotation = IDENTITY;
    }
    wrong
}

/// The corrections not in `used`, by old name, with why: what `library` and its renames' `steps` now hold
/// for the name, and what to do about the entry (RDR-4).
fn unused_corrections(
    library: &Library,
    steps: &BTreeMap<String, Step>,
    used: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    WRONG
        .iter()
        .filter(|(old, ..)| !used.contains(*old))
        .map(|(old, to, ..)| {
            let key = format!("{old}.dat");
            let found = match steps.get(&key).filter(|step| step.kind == RenameKind::Redirect) {
                Some(step) if part_name(&step.to) == *to => {
                    format!("its file places {to} another way now; check that it is right, then")
                }
                Some(step) => format!(
                    "its file leads to {} now; check that it is right, then",
                    part_name(&step.to)
                ),
                None if library.contains(&key) => "its file is not a redirect that can be followed;".to_owned(),
                None => "its file is gone;".to_owned(),
            };
            (
                (*old).to_owned(),
                format!("{found} remove its entry from src/tables/renames.rs"),
            )
        })
        .collect()
}

/// Builds the renames table from every redirect, alias and physical-color file directly in the
/// library's `parts/` folder, each led to the end of its chain, then carries forward each entry of
/// `previous` whose old name is no longer in the library, led on through this table (TBL-4, TBL-5). A
/// redirect LDraw is known to have wrong is corrected before it is followed, from the library or carried
/// forward (RDR-1, RDR-2).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn build(library: &Library, previous: &[Rename]) -> Result<Renames> {
    let found: Vec<(String, Result<Step, String>)> = library
        .parts()
        .par_iter()
        .map(|key| {
            let text = library.text(key)?;
            let Some(kind) = rename_kind(&Header::read(&text)) else {
                return Ok(None);
            };
            let step = LdrawFile::parse(&text)
                .map_err(|error| format!("{error:#}"))
                .and_then(|file| step(kind, &file));
            Ok(Some((key.clone(), step)))
        })
        .filter_map(Result::transpose)
        .collect::<Result<_>>()?;
    let renamed: HashSet<String> = found.iter().map(|(key, _)| key.clone()).collect();
    let mut table = Renames::default();
    let mut steps = BTreeMap::new();
    let mut corrected = BTreeSet::new();
    for (key, step) in found {
        match step {
            Ok(mut step) => {
                if correct(part_name(&key), &mut step) {
                    corrected.insert(part_name(&key).to_owned());
                }
                steps.insert(key, step);
            }
            Err(reason) => table.left_out.push(LeftOut {
                name: part_name(&key).to_owned(),
                reason,
            }),
        }
    }
    let mut ends: HashMap<String, Step> = HashMap::new();
    for (key, first) in &steps {
        match follow(&steps, key, first) {
            Ok(end) if library.contains(&end.to) => {
                ends.insert(key.clone(), end);
            }
            Ok(end) => table.left_out.push(LeftOut {
                name: part_name(key).to_owned(),
                reason: format!("it leads to {}, which is not in the library", part_name(&end.to)),
            }),
            Err(reason) => table.left_out.push(LeftOut {
                name: part_name(key).to_owned(),
                reason,
            }),
        }
    }
    for old in previous {
        if library.contains(&format!("{}.dat", old.name)) {
            continue;
        }
        let mut carried = Step::of(old);
        if correct(&old.name, &mut carried) {
            corrected.insert(old.name.clone());
        }
        match ends.get(&carried.to) {
            Some(end) => {
                ends.insert(format!("{}.dat", old.name), carried.then(end));
            }
            None if library.contains(&carried.to) && !renamed.contains(&carried.to) => {
                ends.insert(format!("{}.dat", old.name), carried);
            }
            None => table.dropped.push(old.clone()),
        }
    }
    table.unused_corrections = unused_corrections(library, &steps, &corrected);
    table.renames = ends
        .into_iter()
        .map(|(key, end)| end.into_rename(part_name(&key).to_owned()))
        .collect();
    table.renames.sort_by(|a, b| a.name.cmp(&b.name));
    table.left_out.sort_by(|a, b| a.name.cmp(&b.name));
    table.dropped.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(table)
}

/// Follows a chain of renames from `key` to its end, or says that it comes back on itself.
fn follow(steps: &BTreeMap<String, Step>, key: &str, first: &Step) -> Result<Step, String> {
    let mut chain = vec![key.to_owned()];
    let mut end = first.clone();
    while let Some(next) = steps.get(&end.to) {
        if chain.contains(&end.to) {
            chain.push(end.to.clone());
            let names: Vec<&str> = chain.iter().map(|key| part_name(key)).collect();
            return Err(format!("its renames come back on themselves: {}", names.join(" -> ")));
        }
        chain.push(end.to.clone());
        end = end.then(next);
    }
    Ok(end)
}

/// Writes the renames table as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(renames: &[Rename], out: &Path) -> Result<()> {
    let path = out.join(RENAMES_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "renames": renames }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Writes what was left out of the renames table, which carried renames were dropped and which corrections
/// were not used, as JSON, for the run report and the change list.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_report(renames: &Renames, out: &Path) -> Result<()> {
    let path = out.join(REPORT_FILE);
    let report = serde_json::json!({
        "left_out": renames.left_out,
        "dropped": renames.dropped,
        "unused_corrections": renames.unused_corrections,
    });
    let mut text = serde_json::to_string_pretty(&report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads a renames table a build wrote, such as the previous release's.
///
/// # Errors
///
/// Fails when the file cannot be read, or is not a renames table.
pub fn read(path: &Path) -> Result<Vec<Rename>> {
    #[derive(Deserialize)]
    struct Table {
        renames: Vec<Rename>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} is not a renames table", path.display()))?;
    Ok(table.renames)
}
