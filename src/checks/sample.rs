//! The review sample: the parts the owner looks at before publishing a release (CHK-9). Every part on
//! the reference lists; 60 parts at random; up to 40 whose shape changed since the release before, at
//! random; every part with a stale reference (CHK-2a), given points by hand that are new or changed since
//! the release before (VER-4), or whose points by hand are stale (PNT-4); up to 20 each, at random, of the parts with a
//! suspect grid (OUT-5a), a connection point off the part (CHK-4) and connection points out of step
//! with their shape (CHK-4a), and of the prints that do not sit on their plain part (CHK-13); and up
//! to 10 each, at random, of the obsolete parts, the helper files a rename leads to and the printed
//! parts with no plain part (CHK-15); and, at random, up to 20 of the parts with a tube point whose
//! connection points are new or changed since the release before, and up to 10 of those whose file holds
//! only tube points (PGE-2). The release version seeds every random pick, so a build picks the same parts
//! again.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::report::RunReport;
use crate::connections::convert::LIST_FILE as CONNECTIONS_FILE;
use crate::package::changes::CHANGES_FILE;
use crate::package::index::INDEX_FILE;
use crate::shapes::convert::LIST_FILE;
use crate::sources::pins::sha256_bytes;
use crate::tables::names::Item;

/// How many parts are picked at random from every part with a shape.
pub const RANDOM: usize = 60;
/// How many of the parts whose shape changed are picked, at most.
pub const CHANGED: usize = 40;
/// How many parts each of the run report's lists adds, at most.
pub const LISTED: usize = 20;
/// How many of the parts each of KND-1's items converts are picked, at most.
pub const CONVERTED: usize = 10;
/// How many of the parts with a tube point whose connection points are new or changed are picked, at most
/// (PGE-2).
pub const TUBES: usize = 20;
/// How many of the parts with only tube points, new or changed, are picked, at most (PGE-2).
pub const ONLY_TUBES: usize = 10;

pub mod why {
    //! Why a part is in the sample: one of these, or several.

    /// The part is on a reference list (CHK-2, CHK-5).
    pub const REFERENCE: &str = "on a reference list";
    /// The part was picked at random.
    pub const RANDOM: &str = "picked at random";
    /// The part's shape changed since the release before.
    pub const CHANGED: &str = "its shape changed since the release before";
    /// A reference of the part is stale (CHK-2a).
    pub const STALE: &str = "a reference of it is stale";
    /// The part was given points by hand, and its points changed since the release before (VER-4).
    pub const BY_HAND: &str = "new points placed by hand";
    /// A file of the part changed since its points were placed by hand (PNT-4).
    pub const BY_HAND_STALE: &str = "its points placed by hand are stale";
    /// The part's grid is suspect (OUT-5a).
    pub const SUSPECT: &str = "its grid is suspect";
    /// A connection point of the part is off it (CHK-4).
    pub const OFF_PART: &str = "a connection point is off the part";
    /// The part was updated after the update the Shadow Library covers (CHK-4a).
    pub const UPDATED: &str = "LDraw changed it after the Shadow Library";
    /// The part is a print that does not sit on the plain part it stands in as (CHK-13).
    pub const PRINT: &str = "a print that does not sit on its plain part";
    /// The part is an obsolete file (KND-1 item 1).
    pub const OBSOLETE: &str = "an obsolete part";
    /// The part is a helper file a rename leads to (KND-1 item 2).
    pub const RENAME_TARGET: &str = "a helper file a rename leads to";
    /// The part is printed, with no plain part (KND-1 item 3).
    pub const PRINTED_ONLY: &str = "a printed part with no plain part";
    /// The part has a tube point, and its connection points are new or changed since the release before
    /// (PGE-2).
    pub const TUBES: &str = "it has tube points, and its connection points are new or changed";
    /// The part's file holds only tube points, and is new or changed since the release before (PGE-2).
    pub const ONLY_TUBES: &str = "its only connection points are tube points, new or changed";
}

/// The parts the sample is picked from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Candidates {
    /// Every part with a shape.
    pub shapes: Vec<String>,
    /// The parts on the reference lists.
    pub references: Vec<String>,
    /// The parts whose shape changed since the release before.
    pub changed: Vec<String>,
    /// The parts with a stale reference.
    pub stale: Vec<String>,
    /// The parts given points by hand whose points changed since the release before, but for those given only
    /// fit points, which the page draws in pairs (PAG-3).
    pub by_hand: Vec<String>,
    /// The parts whose points placed by hand are stale.
    pub by_hand_stale: Vec<String>,
    /// The parts with a suspect grid.
    pub suspect: Vec<String>,
    /// The parts with a connection point off the part.
    pub off_part: Vec<String>,
    /// The parts with connection points whose own file LDraw updated after the Shadow Library.
    pub updated: Vec<String>,
    /// The prints that do not sit on their plain part, which have a shape only for the review page.
    pub prints: Vec<String>,
    /// The parts with a shape that each of KND-1's items converts.
    pub converted: BTreeMap<Item, Vec<String>>,
    /// The parts with a tube point whose connection points are new or changed since the release before.
    pub tubes: Vec<String>,
    /// Those of them whose file holds only tube points.
    pub only_tubes: Vec<String>,
}

/// A part in the sample, with every reason it is there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sampled {
    /// The part's name.
    pub name: String,
    /// Why it is in the sample, in the order the reasons are listed above.
    pub why: Vec<String>,
}

#[derive(Deserialize)]
struct IndexView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    shape: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ShapesView {
    parts: Vec<ShapeView>,
}

#[derive(Deserialize)]
struct ShapeView {
    name: String,
    converted_by: Option<Item>,
    shape: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ChangesView {
    previous: Option<String>,
    added: Vec<String>,
    changed: Vec<ChangedView>,
}

#[derive(Deserialize)]
struct ChangedView {
    name: String,
    outputs: Vec<String>,
}

/// The connections list as the sample reads it: each part, and how many tube points its file holds.
#[derive(Deserialize)]
struct ConnectionsView {
    parts: Vec<TubesView>,
}

#[derive(Deserialize)]
struct TubesView {
    name: String,
    tubes: Option<TubePointsView>,
}

#[derive(Deserialize)]
struct TubePointsView {
    points: usize,
}

impl Candidates {
    /// The candidates of the build in `build`, whose run report is `report`: the parts with a shape
    /// from its index, the changed shapes from its change list, the parts KND-1 converts from its
    /// shapes list, the parts with a tube point from its connections list, and the rest from the run
    /// report.
    ///
    /// # Errors
    ///
    /// Fails when the index, the change list, the shapes list or the connections list is missing or does
    /// not read.
    pub fn gather(build: &Path, report: &RunReport) -> Result<Self> {
        let index: IndexView = read(&build.join(INDEX_FILE))?;
        let changes: ChangesView = read(&build.join(CHANGES_FILE))?;
        let shapes: ShapesView = read(&build.join(LIST_FILE))?;
        let connections: ConnectionsView = read(&build.join(CONNECTIONS_FILE))?;
        let mut converted: BTreeMap<Item, Vec<String>> = BTreeMap::new();
        for part in shapes.parts.into_iter().filter(|part| part.shape.is_some()) {
            if let Some(item) = part.converted_by {
                converted.entry(item).or_default().push(part.name);
            }
        }
        let references = &report.references.report;
        let on_lists: BTreeSet<String> = references
            .shapes
            .iter()
            .chain(&references.points)
            .map(|outcome| outcome.part.clone())
            .collect();
        let off_part: BTreeSet<String> = report.points_off_part.iter().map(|off| off.part.clone()).collect();
        let new_points: BTreeSet<&str> = changes
            .changed
            .iter()
            .filter(|changed| changed.outputs.iter().any(|output| output == "connections"))
            .map(|changed| changed.name.as_str())
            .chain(changes.added.iter().map(String::as_str))
            .collect();
        let is_new = |part: &str| changes.previous.is_none() || new_points.contains(part);
        let by_hand = report
            .by_hand
            .given
            .iter()
            .filter(|part| is_new(part) && !report.by_hand.only_fits.contains(part))
            .cloned()
            .collect();
        let tubes = connections
            .parts
            .into_iter()
            .filter(|part| part.tubes.as_ref().is_some_and(|tubes| tubes.points > 0) && is_new(&part.name))
            .map(|part| part.name)
            .collect();
        let only_tubes = report
            .tubes
            .only_tubes
            .iter()
            .filter(|part| is_new(part))
            .cloned()
            .collect();
        Ok(Self {
            shapes: index
                .parts
                .into_iter()
                .filter(|part| part.shape.is_some())
                .map(|part| part.name)
                .collect(),
            references: on_lists.into_iter().collect(),
            changed: changes
                .changed
                .into_iter()
                .filter(|changed| changed.outputs.iter().any(|output| output == "shape"))
                .map(|changed| changed.name)
                .collect(),
            stale: references.stale_parts().into_iter().map(str::to_owned).collect(),
            by_hand,
            by_hand_stale: report.by_hand.stale.keys().cloned().collect(),
            suspect: report.suspect_grids.clone(),
            off_part: off_part.into_iter().collect(),
            updated: report.updated_after_shadow.keys().cloned().collect(),
            prints: report
                .prints
                .outliers
                .iter()
                .map(|outlier| outlier.print.clone())
                .collect(),
            converted,
            tubes,
            only_tubes,
        })
    }
}

/// The sample of `candidates` for the release `version`, sorted by name, each part once with every
/// reason it is there.
#[must_use]
pub fn pick(version: &str, candidates: &Candidates) -> Vec<Sampled> {
    let converted = |item| candidates.converted.get(&item).map_or(&[][..], Vec::as_slice);
    let groups: [(&str, &[String], Option<usize>); 15] = [
        (why::REFERENCE, &candidates.references, None),
        (why::RANDOM, &candidates.shapes, Some(RANDOM)),
        (why::CHANGED, &candidates.changed, Some(CHANGED)),
        (why::STALE, &candidates.stale, None),
        (why::BY_HAND, &candidates.by_hand, None),
        (why::BY_HAND_STALE, &candidates.by_hand_stale, None),
        (why::SUSPECT, &candidates.suspect, Some(LISTED)),
        (why::OFF_PART, &candidates.off_part, Some(LISTED)),
        (why::UPDATED, &candidates.updated, Some(LISTED)),
        (why::PRINT, &candidates.prints, Some(LISTED)),
        (why::OBSOLETE, converted(Item::Obsolete), Some(CONVERTED)),
        (why::RENAME_TARGET, converted(Item::RenameTarget), Some(CONVERTED)),
        (why::PRINTED_ONLY, converted(Item::PrintedOnly), Some(CONVERTED)),
        (why::TUBES, &candidates.tubes, Some(TUBES)),
        (why::ONLY_TUBES, &candidates.only_tubes, Some(ONLY_TUBES)),
    ];
    let mut sample: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (reason, names, most) in groups {
        let names = match most {
            Some(most) => at_random(version, reason, names, most),
            None => names.iter().map(String::as_str).collect(),
        };
        for name in names {
            let why = sample.entry(name).or_default();
            if !why.iter().any(|given| given == reason) {
                why.push(reason.to_owned());
            }
        }
    }
    sample
        .into_iter()
        .map(|(name, why)| Sampled {
            name: name.to_owned(),
            why,
        })
        .collect()
}

/// `most` of `names` at random, seeded by the version and the reason: those whose SHA-256 of the
/// version, the reason and the name, one a line, comes first.
pub(crate) fn at_random<'a>(version: &str, reason: &str, names: &'a [String], most: usize) -> Vec<&'a str> {
    let mut ranked: Vec<(String, &str)> = names
        .iter()
        .map(|name| {
            (
                sha256_bytes(format!("{version}\n{reason}\n{name}").as_bytes()),
                name.as_str(),
            )
        })
        .collect();
    ranked.sort_unstable();
    ranked.into_iter().take(most).map(|(_, name)| name).collect()
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
