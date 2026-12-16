//! Writing solid grids: for every part, its grid in one file in a folder of their own, and a list of
//! every part with its grid, whether the grid is suspect, or why it has none (OUT-5, OUT-5a, OUT-2a,
//! RUN-2).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::Serialize;

use crate::grids::fill::{CUBE_LIMIT, Fill, fill};
use crate::ldraw::library::{Library, part_name};
use crate::ldraw::resolve::Resolver;
use crate::sources::pins::sha256_bytes;

/// The folder, inside the output folder, that holds the grids.
pub const GRIDS_FOLDER: &str = "grids";
/// The list of parts and their grids, inside the output folder.
pub const LIST_FILE: &str = "grids.json";
/// Why a part whose grid has no solid cube has no grid (OUT-5a).
pub const EMPTY: &str = "its grid has no solid cube";

/// One part, and its grid or why it has none.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartGrid {
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// Its grid file, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<GridFile>,
    /// Why it has none, when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// A part's grid file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GridFile {
    /// Its path inside the output folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
    /// The center of the grid's first cube, in LDU in the part's coordinates.
    pub origin: [i32; 3],
    /// The grid's size in cubes.
    pub size: [u32; 3],
    /// How many of its cubes are solid.
    pub solid: u64,
    /// Whether the solid cubes fill less than 2% of the grid's box (OUT-5a).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub suspect: bool,
}

/// Fills each part under `keys`, in parallel, writing each grid to the grids folder in `out`. A part
/// with no grid is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn convert(library: &Library, keys: &[String], out: &Path) -> Result<Vec<PartGrid>> {
    let folder = out.join(GRIDS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    keys.par_iter().map(|key| convert_part(&resolver, key, out)).collect()
}

/// Writes the list of parts and their grids as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartGrid], out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn convert_part(resolver: &Resolver, key: &str, out: &Path) -> Result<PartGrid> {
    let mut part = PartGrid {
        name: part_name(key).to_owned(),
        grid: None,
        missing: None,
    };
    match resolver.resolve(key).and_then(|resolved| fill(&resolved.triangles)) {
        Ok(Fill::Solid(grid)) => {
            let bytes = grid.to_bytes();
            let file = GridFile {
                file: format!("{GRIDS_FOLDER}/{}.grid", part.name),
                sha256: sha256_bytes(&bytes),
                content_sha256: grid.content_checksum(),
                origin: grid.origin,
                size: grid.size,
                solid: grid.count(),
                suspect: grid.suspect(),
            };
            let path = out.join(&file.file);
            fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
            part.grid = Some(file);
        }
        Ok(Fill::TooBig(cubes)) => {
            part.missing = Some(format!(
                "its grid would have {cubes} cubes, more than the {CUBE_LIMIT} allowed"
            ));
        }
        Ok(Fill::Empty) => part.missing = Some(EMPTY.to_owned()),
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
