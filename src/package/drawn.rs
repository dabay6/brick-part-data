//! Which part each of the catalog's part numbers draws in a release, and which numbers draw another
//! part than in the release before, so a change of route from a part number to its part is visible
//! (PTP-4). It reads of a release only what keeps its name and meaning in every format version: the
//! catalog table's part numbers and `file` names, and the lookup's names and entries (OUT-1c).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::package::lookup::LOOKUP_FILE;
use crate::tables::catalog::CATALOG_FILE;

/// The part numbers that draw another part than in the release before, inside the output folder: a
/// working file the run report reads, not in the archive.
pub const REDRAWN_FILE: &str = "redrawn.json";
/// The format version that has no lookup: its catalog table's `file` is already the part drawn.
const BEFORE_THE_LOOKUP: u32 = 1;

/// A part number that draws another part than in the release before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Redrawn {
    /// The catalog's part number.
    pub number: String,
    /// The part it drew in the release before; none when it drew nothing.
    pub previous: Option<String>,
    /// The part it draws now; none when it draws nothing.
    pub now: Option<String>,
}

/// The part each of the catalog's part numbers draws, none when it draws nothing, in the release of
/// format `format_version` whose files are in `release`: the part its name ends at in the lookup.
///
/// # Errors
///
/// Fails when the catalog table, or the lookup of a format that has one, cannot be read.
pub fn read(release: &Path, format_version: u32) -> Result<BTreeMap<String, Option<String>>> {
    #[derive(Deserialize)]
    struct Catalog {
        parts: Vec<Part>,
    }
    #[derive(Deserialize)]
    struct Part {
        number: String,
        file: Option<String>,
    }
    #[derive(Deserialize)]
    struct Lookup {
        names: BTreeMap<String, Value>,
    }
    let catalog: Catalog = read_json(&release.join(CATALOG_FILE))?;
    let names = if format_version == BEFORE_THE_LOOKUP {
        None
    } else {
        Some(read_json::<Lookup>(&release.join(LOOKUP_FILE))?.names)
    };
    Ok(catalog
        .parts
        .into_iter()
        .map(|part| {
            let drawn = match &names {
                Some(names) => part.file.and_then(|name| end(names, &name)),
                None => part.file,
            };
            (part.number, drawn)
        })
        .collect())
}

/// The part `name` draws by its entry in the lookup's `names`: itself, or the part a rename or a
/// stand-in leads to; none when it has no shape or the lookup does not hold it (LKP-2).
fn end(names: &BTreeMap<String, Value>, name: &str) -> Option<String> {
    match names.get(name)? {
        Value::String(_) => Some(name.to_owned()),
        entry if entry[0] == "r" || entry[0] == "p" => entry[1].as_str().map(str::to_owned),
        _ => None,
    }
}

/// The part numbers both releases hold that draw another part in `now` than in `previous`, or began or
/// stopped drawing one, by number.
#[must_use]
pub fn compare(previous: &BTreeMap<String, Option<String>>, now: &BTreeMap<String, Option<String>>) -> Vec<Redrawn> {
    now.iter()
        .filter_map(|(number, now)| {
            let previous = previous.get(number)?;
            (previous != now).then(|| Redrawn {
                number: number.clone(),
                previous: previous.clone(),
                now: now.clone(),
            })
        })
        .collect()
}

/// Writes the part numbers that draw another part into `out`, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(redrawn: &[Redrawn], out: &Path) -> Result<()> {
    let path = out.join(REDRAWN_FILE);
    let mut text = serde_json::to_string_pretty(redrawn)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
