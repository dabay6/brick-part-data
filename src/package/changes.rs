//! The change list: what changed since the release before this one. Parts added, removed and
//! renamed (with any turn), parts whose shape, connection points or solid grid changed by content
//! checksum, the carried renames dropped because the part they led to is gone, how many of the
//! catalog's part numbers draw another part, and how many joints were added, removed and changed (PKG-4,
//! PTP-4, TBL-5, FIL-1a).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::package::index::{Index, OutputFile, Previous};
use crate::package::joints::Counts;
use crate::tables::renames::Rename;

/// The change list, inside the output folder.
pub const CHANGES_FILE: &str = "changes.json";
/// Where the part numbers that draw another part are listed: the run report, beside the archive.
const LISTED_IN: &str = "run-report.json";

/// What changed since the release before.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Changes {
    /// The version of the release before, none for the first release, which lists nothing.
    pub previous: Option<String>,
    /// Parts this release has and the one before did not, by name.
    pub added: Vec<String>,
    /// Parts the release before had that are gone, and not renamed, by name.
    pub removed: Vec<String>,
    /// Parts the release before had that are now renames: each with the part it leads to, and its
    /// position, rotation and color, as the renames table gives them.
    pub renamed: Vec<Rename>,
    /// Parts in both whose outputs changed, by name.
    pub changed: Vec<Changed>,
    /// Renames of the release before not carried forward, since the part each led to is gone.
    pub dropped_renames: Vec<Rename>,
    /// How the catalog table changed; none for the first release.
    pub catalog: Option<CatalogChange>,
    /// How many joints were added, removed and changed; none when the release before had no joints file.
    pub joints: Option<Counts>,
}

/// How the catalog table changed since the release before: only how many of its part numbers draw
/// another part, as the run report lists them (PTP-4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogChange {
    /// How many part numbers draw another part.
    pub redrawn: usize,
    /// The file, beside the archive, that lists them.
    pub listed_in: String,
}

/// A part whose outputs changed: gained, lost, or a different content checksum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Changed {
    /// Its name.
    pub name: String,
    /// Which outputs changed: `shape`, `connections` or `grid`.
    pub outputs: Vec<String>,
}

/// Compares this release's index with the one before it. A name the release before had that is
/// gone is a rename when the renames table holds it, and a removal otherwise. `dropped` is the
/// list of the release before's renames that the tables command dropped, and `redrawn` how many of the
/// catalog's part numbers draw another part.
#[must_use]
pub fn compare(
    previous: Option<&Previous>,
    index: &Index,
    renames: &[Rename],
    dropped: &[Rename],
    redrawn: usize,
) -> Changes {
    let Some(previous) = previous else {
        return Changes::default();
    };
    let content = |output: Option<&OutputFile>| output.map(|file| file.content_sha256.clone());
    let now: BTreeMap<&str, [Option<String>; 3]> = index
        .parts
        .iter()
        .map(|part| {
            let grid = part.grid.as_ref().map(|grid| &grid.file);
            let outputs = [part.shape.as_ref(), part.connections.as_ref(), grid].map(content);
            (part.name.as_str(), outputs)
        })
        .collect();
    let renames: BTreeMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let before: BTreeSet<&str> = previous.parts.iter().map(|part| part.name.as_str()).collect();
    let mut changes = Changes {
        previous: Some(previous.version.clone()),
        added: now
            .keys()
            .filter(|name| !before.contains(*name))
            .map(|name| (*name).to_owned())
            .collect(),
        dropped_renames: dropped.to_vec(),
        catalog: Some(CatalogChange {
            redrawn,
            listed_in: LISTED_IN.to_owned(),
        }),
        ..Changes::default()
    };
    for part in &previous.parts {
        let Some(outputs) = now.get(part.name.as_str()) else {
            match renames.get(part.name.as_str()) {
                Some(rename) => changes.renamed.push((*rename).clone()),
                None => changes.removed.push(part.name.clone()),
            }
            continue;
        };
        let was = [&part.shape, &part.connections, &part.grid];
        let differ: Vec<String> = ["shape", "connections", "grid"]
            .into_iter()
            .zip(was.into_iter().zip(outputs))
            .filter(|(_, (was, is))| *was != *is)
            .map(|(output, _)| output.to_owned())
            .collect();
        if !differ.is_empty() {
            changes.changed.push(Changed {
                name: part.name.clone(),
                outputs: differ,
            });
        }
    }
    changes.removed.sort();
    changes.renamed.sort_by(|a, b| a.name.cmp(&b.name));
    changes.changed.sort_by(|a, b| a.name.cmp(&b.name));
    changes
}

/// Reads the renames the tables command dropped, from the report it wrote.
///
/// # Errors
///
/// Fails when the file cannot be read or holds no list of dropped renames.
pub fn read_dropped(path: &Path) -> Result<Vec<Rename>> {
    #[derive(Deserialize)]
    struct Report {
        dropped: Vec<Rename>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let report: Report =
        serde_json::from_str(&text).with_context(|| format!("{} lists no dropped renames", path.display()))?;
    Ok(report.dropped)
}

/// Writes the change list as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(changes: &Changes, out: &Path) -> Result<()> {
    let path = out.join(CHANGES_FILE);
    let mut text = serde_json::to_string_pretty(changes)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
