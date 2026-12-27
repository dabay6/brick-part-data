//! The release package: the index, the color table, the change list, the credits and licenses, and
//! the archive that holds them with every part's files (OUT-1, OUT-2, OUT-6, PKG-1 to PKG-4, LIC-2 to
//! LIC-4).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

pub mod archive;
pub mod changes;
pub mod colors;
pub mod credits;
pub mod drawn;
pub mod index;
pub mod joints;
pub mod lookup;
pub mod search;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
///
/// # Errors
///
/// Fails when `dir` cannot be read or holds no such file.
pub fn find(dir: &Path, name: &str) -> Result<PathBuf> {
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
            return Ok(entry.path());
        }
    }
    bail!("{} has no {name}", dir.display())
}
