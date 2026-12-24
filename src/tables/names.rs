//! Which files are converted, and where every name a design can use ends: every file directly in the
//! library's `parts/` folder and every old name in the renames table ends at a part drawn as itself,
//! at a part drawn in its place, as a rename or as the plain part of a print, placed and colored as
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2, TRN-1, TRN-2).
//! A print takes no color from its plain name, only from a rename that leads to the print (CLR-1, CLR-2).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::{Matrix, multiply, turn};
use crate::ldraw::classify::{Kind, is_obsolete, plain_name};
use crate::ldraw::file::{Color, Header, Point};
use crate::ldraw::library::{Library, part_name};
use crate::tables::renames::Rename;

/// Where every name ends, inside the output folder.
pub const NAMES_FILE: &str = "names.json";

/// No turn.
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The prints LDraw draws turned from their plain part, each with the rotation that takes a point of the
/// plain part to the print's coordinates, row by row (TRN-1). The prints check says when one is no longer
/// turned (TRN-4).
const TURNED: [(&str, Matrix); 4] = [
    ("30230p02", [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]),
    ("30231p02", [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]),
    ("309p02", [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0]),
    ("98127pd7f", [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]),
];

/// Every print in the list of those turned from their plain part, by name (TRN-1).
pub fn turned_prints() -> impl Iterator<Item = &'static str> {
    TURNED.iter().map(|(print, _)| *print)
}

/// How the list turns `print`'s plain part, when `print` is in it (TRN-1).
#[must_use]
pub fn listed_turn(print: &str) -> Option<Matrix> {
    TURNED
        .iter()
        .find(|(listed, _)| *listed == print)
        .map(|(_, rotation)| *rotation)
}

/// Why a file that is not a plain part or plain assembly is converted (KND-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// A `~` file marked "(Obsolete)" (KND-1 item 1).
    Obsolete,
    /// A `~` file a chain of renames leads to (KND-1 item 2).
    RenameTarget,
    /// A printed file with no plain part, whose description does not start with `~` (KND-1 item 3).
    PrintedOnly,
}

/// A file selected for conversion (NAM-2a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    /// Its key, such as `3660a.dat`.
    pub key: String,
    /// Why it is converted, when it is not a plain part or plain assembly: the first of KND-1's items
    /// that applies.
    pub by: Option<Item>,
}

impl Selected {
    /// Its name: its key without `.dat`.
    #[must_use]
    pub fn name(&self) -> &str {
        part_name(&self.key)
    }

    /// Whether a parts picker offers it: false for a part converted by KND-1 items 1 or 2, true
    /// otherwise (KND-4).
    #[must_use]
    pub fn pick(&self) -> bool {
        !matches!(self.by, Some(Item::Obsolete | Item::RenameTarget))
    }
}

/// Why a name draws no shape (NAM-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// A sticker.
    Sticker,
    /// A piece of a bendable part.
    FlexibleSection,
    /// A helper fragment, or any other file left out on purpose.
    NotConverted,
    /// The part it ends at is converted, but has no shape because its build failed (RUN-2).
    Failed,
}

impl Reason {
    /// The reason as the lookup writes it (NAM-2).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sticker => "sticker",
            Self::FlexibleSection => "flexible-section",
            Self::NotConverted => "not-converted",
            Self::Failed => "failed",
        }
    }
}

/// The part a name draws in its place, and how the chain to it places it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    /// The part's name; its own end is exact.
    pub part: String,
    /// Where the part sits in the name's coordinates, in LDU.
    pub position: Point,
    /// How the part is turned in the name's coordinates, row by row.
    pub rotation: Matrix,
    /// The color the chain fixes the part in, when it fixes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl Placed {
    /// `part` where the name itself sits: at the origin, unturned, in no fixed color.
    fn at_origin(part: String) -> Self {
        Self {
            part,
            position: [0.0; 3],
            rotation: IDENTITY,
            color: None,
        }
    }

    /// The part a rename leads to, placed as the renames table places it.
    fn of(rename: &Rename) -> Self {
        Self {
            part: rename.to.clone(),
            position: rename.position,
            rotation: rename.rotation,
            color: rename.color,
        }
    }

    /// This placement as `print` has it: turned as the list says, when `print` is in it. Any other print
    /// adds no position or rotation of its own (PTP-2, TRN-2).
    fn for_print(self, print: &str) -> Self {
        match listed_turn(print) {
            Some(rotation) => Self {
                rotation,
                ..Self::at_origin(print.to_owned())
            }
            .then(&self),
            None => self,
        }
    }

    /// `next`, as this placement places it: `next`'s part, moved and turned by both, in the color one of
    /// them fixes, if any (NAM-2). Never do both: `next` is a print's plain part, with no color (CLR-1).
    fn then(&self, next: &Self) -> Self {
        let turned = turn(&self.rotation, &next.position);
        Self {
            part: next.part.clone(),
            position: [0, 1, 2].map(|axis| self.position[axis] + turned[axis]),
            rotation: multiply(&self.rotation, &next.rotation),
            color: next.color.or(self.color),
        }
    }
}

/// Where a name ends (NAM-2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "end", rename_all = "snake_case")]
pub enum End {
    /// A converted part with a shape, drawn as itself.
    Exact,
    /// A rename: drawn as another part, placed and colored as its chain says.
    Renamed(Placed),
    /// A stand-in of the kind "plain part of a print": drawn as the plain part, placed as its chain
    /// says, in the color of the rename that leads to the print, when one fixes it (CLR-1, CLR-2).
    StandIn(Placed),
    /// No shape.
    NoShape {
        /// Why.
        reason: Reason,
    },
}

impl End {
    /// The part drawn for `name`, whose end this is: itself, the part a rename leads to or the plain
    /// part of a print; none when it has no shape.
    #[must_use]
    pub fn drawn<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        match self {
            Self::Exact => Some(name),
            Self::Renamed(placed) | Self::StandIn(placed) => Some(&placed.part),
            Self::NoShape { .. } => None,
        }
    }
}

/// The files selected for conversion, and where each name ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names {
    /// The files selected for conversion, sorted by key.
    pub selected: Vec<Selected>,
    /// Every name of NAM-1, and where it ends, if every selected file gets a shape.
    pub ends: BTreeMap<String, End>,
}

impl Names {
    /// The names of the parts selected for conversion that a parts picker offers (KND-4).
    #[must_use]
    pub fn offered(&self) -> BTreeSet<String> {
        self.selected
            .iter()
            .filter(|part| part.pick())
            .map(|part| part.name().to_owned())
            .collect()
    }

    /// Every name's end once the shapes are built: a name whose end is a part with no shape ends at
    /// `failed`, whatever led to it (NAM-2). `published` holds the names of the parts with a shape.
    #[must_use]
    pub fn after_shapes(&self, published: &BTreeSet<String>) -> BTreeMap<String, End> {
        self.ends
            .iter()
            .map(|(name, end)| {
                let end = if end.drawn(name).is_some_and(|part| !published.contains(part)) {
                    End::NoShape { reason: Reason::Failed }
                } else {
                    end.clone()
                };
                (name.clone(), end)
            })
            .collect()
    }
}

/// How many names end each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// At a part drawn as itself.
    pub exact: usize,
    /// At a part drawn in its place as a rename.
    pub renamed: usize,
    /// At the plain part of a print.
    pub stand_in: usize,
    /// At no shape.
    pub no_shape: usize,
}

/// How many of `ends` end each way.
#[must_use]
pub fn count(ends: &BTreeMap<String, End>) -> Counts {
    let mut counts = Counts::default();
    for end in ends.values() {
        let count = match end {
            End::Exact => &mut counts.exact,
            End::Renamed(_) => &mut counts.renamed,
            End::StandIn(_) => &mut counts.stand_in,
            End::NoShape { .. } => &mut counts.no_shape,
        };
        *count += 1;
    }
    counts
}

/// What selection reads of a file in `parts/`.
struct Found {
    /// Its kind (KND-2).
    kind: Kind,
    /// Whether its description starts with `~`.
    helper: bool,
    /// Whether its description says "(Obsolete)".
    obsolete: bool,
}

/// Selects the files to convert and works out where every name ends, from the files directly in the
/// library's `parts/` folder and the renames table `renames`, each led to the end of its chain, with
/// the previous release's renames carried forward (NAM-1, NAM-2a).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn work_out(library: &Library, renames: &[Rename]) -> Result<Names> {
    let files: HashMap<String, Found> = library
        .parts()
        .par_iter()
        .map(|key| {
            let header = Header::read(&library.text(key)?);
            let found = Found {
                kind: Kind::of(&header),
                helper: header.description.starts_with('~'),
                obsolete: is_obsolete(&header.description),
            };
            Ok((part_name(key).to_owned(), found))
        })
        .collect::<Result<_>>()?;
    Ok(select(&files, renames))
}

/// The files selected for conversion and where each name ends, from what each file in `parts/` is, by
/// name, and the renames table, in NAM-2a's three steps.
fn select(files: &HashMap<String, Found>, renames: &[Rename]) -> Names {
    let by_name: HashMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let targets: HashSet<&str> = renames.iter().map(|rename| rename.to.as_str()).collect();
    let mut selected: HashMap<&str, Option<Item>> = HashMap::new();
    for (name, file) in files {
        match file.kind {
            kind if kind.is_converted() => {
                selected.insert(name.as_str(), None);
            }
            Kind::Helper if file.obsolete => {
                selected.insert(name.as_str(), Some(Item::Obsolete));
            }
            _ => {}
        }
    }
    for target in &targets {
        if files.get(*target).is_some_and(|file| file.kind == Kind::Helper) {
            selected.entry(*target).or_insert(Some(Item::RenameTarget));
        }
    }
    let mut prints: HashMap<&str, Placed> = HashMap::new();
    let mut alone: Vec<(&str, Item)> = Vec::new();
    for (name, file) in files.iter().filter(|(_, file)| file.kind == Kind::Printed) {
        let plain = plain_name(name).map(|plain| match by_name.get(plain.as_str()) {
            // The color is the plain name's own, such as the yellow of 73200, and not the print's (CLR-1).
            Some(rename) => Placed {
                color: None,
                ..Placed::of(rename)
            },
            None => Placed::at_origin(plain),
        });
        match plain.filter(|plain| selected.contains_key(plain.part.as_str())) {
            Some(plain) => {
                prints.insert(name.as_str(), plain.for_print(name));
            }
            None if !file.helper => alone.push((name.as_str(), Item::PrintedOnly)),
            None if file.obsolete => alone.push((name.as_str(), Item::Obsolete)),
            None if targets.contains(name.as_str()) => alone.push((name.as_str(), Item::RenameTarget)),
            None => {}
        }
    }
    for (name, by) in alone {
        selected.insert(name, Some(by));
    }
    let own = |name: &str| -> End {
        if selected.contains_key(name) {
            return End::Exact;
        }
        if let Some(plain) = prints.get(name) {
            return End::StandIn(plain.clone());
        }
        let reason = match files.get(name).map(|file| file.kind) {
            Some(Kind::Sticker) => Reason::Sticker,
            Some(Kind::FlexibleSection) => Reason::FlexibleSection,
            _ => Reason::NotConverted,
        };
        End::NoShape { reason }
    };
    let mut ends: BTreeMap<String, End> = files
        .keys()
        .filter(|name| !by_name.contains_key(name.as_str()))
        .map(|name| (name.clone(), own(name)))
        .collect();
    for rename in renames {
        let placed = Placed::of(rename);
        let end = match own(&rename.to) {
            End::Exact => End::Renamed(placed),
            End::StandIn(plain) => End::StandIn(placed.then(&plain)),
            end => end,
        };
        ends.insert(rename.name.clone(), end);
    }
    let mut selected: Vec<Selected> = selected
        .into_iter()
        .map(|(name, by)| Selected {
            key: format!("{name}.dat"),
            by,
        })
        .collect();
    selected.sort_by(|a, b| a.key.cmp(&b.key));
    Names { selected, ends }
}

/// Writes where every name ends as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(ends: &BTreeMap<String, End>, out: &Path) -> Result<()> {
    let path = out.join(NAMES_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "names": ends }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads where every name ends, as a build wrote it.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold the names' ends.
pub fn read(path: &Path) -> Result<BTreeMap<String, End>> {
    #[derive(Deserialize)]
    struct Table {
        names: BTreeMap<String, End>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} does not hold the names' ends", path.display()))?;
    Ok(table.names)
}
