//! The check results a build records in its index, for the next build to compare against: the
//! pairs that share a cube on the set models and their share (CHK-7), the share of the catalog's part
//! numbers that reach a published shape (CHK-8), and the names the set models place that have no shape
//! (CHK-12) (OUT-1b). Their names and meaning are kept in
//! every format version (OUT-1c).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checks::overlap::{self, NoShape, Overlap, percent};
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::names::{self, End, NAMES_FILE};

/// The check results of a build.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Checks {
    /// The solid grids on the set models (CHK-7).
    pub overlap: OverlapResult,
    /// The catalog's part numbers that reach a published shape (CHK-8).
    pub coverage: Coverage,
    /// The names the set models place that have no shape, counted by why (CHK-12); none in an index
    /// written before they were counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_shape: Option<BTreeMap<String, NoShape>>,
}

/// What CHK-7 found, as a later build compares it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OverlapResult {
    /// The share of checked pairs that share a cube, in percent.
    pub percent: f64,
    /// How many pairs were checked.
    pub checked: u64,
    /// The pairs that share a cube.
    pub overlapping: Vec<Overlap>,
}

/// How many of the catalog's part numbers reach a published shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    /// Their share, in percent.
    pub percent: f64,
    /// How many reach one.
    pub reached: u64,
    /// How many part numbers the catalog holds.
    pub parts: u64,
}

/// Reads the check results of the build in `build`: what the overlap check and the tables command
/// wrote there.
///
/// # Errors
///
/// Fails when the overlap report, the catalog table or the names' ends cannot be read.
pub fn read(build: &Path) -> Result<Checks> {
    let report = overlap::read(build)?;
    Ok(Checks {
        overlap: OverlapResult {
            percent: report.percent,
            checked: report.checked,
            overlapping: report.overlapping,
        },
        coverage: coverage(build)?,
        no_shape: Some(report.no_shape),
    })
}

/// The share of the part numbers in the catalog table of the build in `build` that reach a published
/// shape: those whose name draws a part.
///
/// # Errors
///
/// Fails when the table or the names' ends cannot be read, or the table holds no list of parts.
pub fn coverage(build: &Path) -> Result<Coverage> {
    let path = build.join(CATALOG_FILE);
    let ends: BTreeMap<String, End> = names::read(&build.join(NAMES_FILE))?;
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let table: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", path.display()))?;
    let Some(parts) = table["parts"].as_array() else {
        bail!("{} has no list of parts", path.display());
    };
    let draws = |part: &&serde_json::Value| {
        part["file"]
            .as_str()
            .is_some_and(|name| ends.get(name).is_some_and(|end| end.drawn(name).is_some()))
    };
    let reached = u64::try_from(parts.iter().filter(draws).count())?;
    let parts = u64::try_from(parts.len())?;
    Ok(Coverage {
        percent: percent(reached, parts),
        reached,
        parts,
    })
}
