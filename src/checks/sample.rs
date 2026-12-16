//! The review sample: the parts the owner looks at before publishing a release (CHK-9). Every part on
//! the reference lists; 60 parts at random; up to 40 whose shape changed since the release before, at
//! random; every part with a stale reference (CHK-2a); and up to 20 each, at random, of the parts with
//! a suspect grid (OUT-5a), a connection point off the part (CHK-4) and connection points out of step
//! with their shape (CHK-4a). The release version seeds every random pick, so a build picks the same
//! parts again.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::report::RunReport;
use crate::package::changes::CHANGES_FILE;
use crate::package::index::INDEX_FILE;
use crate::sources::pins::sha256_bytes;

/// How many parts are picked at random from every part with a shape.
pub const RANDOM: usize = 60;
/// How many of the parts whose shape changed are picked, at most.
pub const CHANGED: usize = 40;
/// How many parts each of the run report's lists adds, at most.
pub const LISTED: usize = 20;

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
    /// The part's grid is suspect (OUT-5a).
    pub const SUSPECT: &str = "its grid is suspect";
    /// A connection point of the part is off it (CHK-4).
    pub const OFF_PART: &str = "a connection point is off the part";
    /// The part was updated after the update the Shadow Library covers (CHK-4a).
    pub const UPDATED: &str = "LDraw changed it after the Shadow Library";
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
    /// The parts with a suspect grid.
    pub suspect: Vec<String>,
    /// The parts with a connection point off the part.
    pub off_part: Vec<String>,
    /// The parts with connection points whose own file LDraw updated after the Shadow Library.
    pub updated: Vec<String>,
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
struct ChangesView {
    changed: Vec<ChangedView>,
}

#[derive(Deserialize)]
struct ChangedView {
    name: String,
    outputs: Vec<String>,
}

impl Candidates {
    /// The candidates of the build in `build`, whose run report is `report`: the parts with a shape
    /// from its index, the changed shapes from its change list, and the rest from the run report.
    ///
    /// # Errors
    ///
    /// Fails when the index or the change list is missing or does not read.
    pub fn gather(build: &Path, report: &RunReport) -> Result<Self> {
        let index: IndexView = read(&build.join(INDEX_FILE))?;
        let changes: ChangesView = read(&build.join(CHANGES_FILE))?;
        let references = &report.references.report;
        let on_lists: BTreeSet<String> = references
            .shapes
            .iter()
            .chain(&references.points)
            .map(|outcome| outcome.part.clone())
            .collect();
        let off_part: BTreeSet<String> = report.points_off_part.iter().map(|off| off.part.clone()).collect();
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
            suspect: report.suspect_grids.clone(),
            off_part: off_part.into_iter().collect(),
            updated: report.updated_after_shadow.keys().cloned().collect(),
        })
    }
}

/// The sample of `candidates` for the release `version`, sorted by name, each part once with every
/// reason it is there.
#[must_use]
pub fn pick(version: &str, candidates: &Candidates) -> Vec<Sampled> {
    let groups: [(&str, &[String], Option<usize>); 7] = [
        (why::REFERENCE, &candidates.references, None),
        (why::RANDOM, &candidates.shapes, Some(RANDOM)),
        (why::CHANGED, &candidates.changed, Some(CHANGED)),
        (why::STALE, &candidates.stale, None),
        (why::SUSPECT, &candidates.suspect, Some(LISTED)),
        (why::OFF_PART, &candidates.off_part, Some(LISTED)),
        (why::UPDATED, &candidates.updated, Some(LISTED)),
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
fn at_random<'a>(version: &str, reason: &str, names: &'a [String], most: usize) -> Vec<&'a str> {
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
