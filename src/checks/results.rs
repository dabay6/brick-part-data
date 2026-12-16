//! The check results a build records in its index, for the next build to compare against: the
//! pairs that share a cube on the set models and their share (CHK-7), and the share of the catalog's
//! part numbers that reach a published shape (CHK-8) (OUT-1b). Their names and meaning are kept in
//! every format version (OUT-1c).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checks::overlap::{self, Overlap, percent};
use crate::tables::catalog::CATALOG_FILE;

/// The check results of a build.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Checks {
    /// The solid grids on the set models (CHK-7).
    pub overlap: OverlapResult,
    /// The catalog's part numbers that reach a published shape (CHK-8).
    pub coverage: Coverage,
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
/// Fails when the overlap report or the catalog table cannot be read.
pub fn read(build: &Path) -> Result<Checks> {
    let report = overlap::read(build)?;
    Ok(Checks {
        overlap: OverlapResult {
            percent: report.percent,
            checked: report.checked,
            overlapping: report.overlapping,
        },
        coverage: coverage(&build.join(CATALOG_FILE))?,
    })
}

/// The share of the part numbers in the catalog table at `path` that reach a published shape: those
/// the table gives a file.
///
/// # Errors
///
/// Fails when the file cannot be read or holds no list of parts.
pub fn coverage(path: &Path) -> Result<Coverage> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", path.display()))?;
    let Some(parts) = table["parts"].as_array() else {
        bail!("{} has no list of parts", path.display());
    };
    let reached = u64::try_from(parts.iter().filter(|part| part.get("file").is_some()).count())?;
    let parts = u64::try_from(parts.len())?;
    Ok(Coverage {
        percent: percent(reached, parts),
        reached,
        parts,
    })
}
