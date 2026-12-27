//! The release archive: one zip file holding the release's folder, and the `SHA256SUMS` file that
//! lists its checksum (PKG-1, PKG-2).

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::grids::convert::GRIDS_FOLDER;
use crate::package::changes::CHANGES_FILE;
use crate::package::colors::COLORS_FILE;
use crate::package::credits::{CREDITS_FILE, LICENSES_FOLDER, README_FILE};
use crate::package::index::{INDEX_FILE, Index, IndexPart, OutputFile};
use crate::package::joints::JOINTS_FOLDER;
use crate::package::lookup::LOOKUP_FILE;
use crate::package::search::SEARCH_FILE;
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::sources::pins::sha256_file;
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::renames::RENAMES_FILE;

/// The file that lists the archive's SHA-256, as `sha256sum --check` reads it.
pub const SUMS_FILE: &str = "SHA256SUMS";
/// What the archive holds, from the output folder, in this order: each file, each folder whole, and
/// of the shapes, connections and grids folders only the files the index names.
pub const CONTENTS: [&str; 14] = [
    README_FILE,
    CREDITS_FILE,
    INDEX_FILE,
    LOOKUP_FILE,
    SEARCH_FILE,
    COLORS_FILE,
    CATALOG_FILE,
    RENAMES_FILE,
    CHANGES_FILE,
    LICENSES_FOLDER,
    SHAPES_FOLDER,
    CONNECTIONS_FOLDER,
    GRIDS_FOLDER,
    JOINTS_FOLDER,
];

/// The archive's file name for a release, such as `part-data-1.0.0.zip`.
#[must_use]
pub fn file_name(version: Version) -> String {
    format!("{}.zip", folder(version))
}

/// The folder the archive unpacks into, such as `part-data-1.0.0`.
#[must_use]
pub fn folder(version: Version) -> String {
    format!("part-data-{version}")
}

/// A written archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    /// Where it was written.
    pub path: PathBuf,
    /// Its SHA-256.
    pub sha256: String,
    /// How many files it holds.
    pub files: usize,
}

/// Writes the archive of release `version` into `out`, holding [`CONTENTS`] from `build` under the
/// release's folder, with only the part files `index` names, compressed with deflate, every file
/// dated 1980-01-01 so no time of writing is kept; then writes `SHA256SUMS` beside it.
///
/// # Errors
///
/// Fails when an entry of [`CONTENTS`] or a file the index names is missing from `build`, or a file
/// cannot be read or written.
pub fn write(build: &Path, version: Version, index: &Index, out: &Path) -> Result<Archive> {
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    let path = out.join(file_name(version));
    let file = File::create(&path).with_context(|| format!("creating {}", path.display()))?;
    let mut writer = ZipWriter::new(BufWriter::new(file));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    let mut files = Vec::new();
    for entry in CONTENTS {
        let from = build.join(entry);
        if let Some(names) = part_files(index, entry) {
            files.extend(names.into_iter().map(|name| (build.join(&name), name)));
        } else if from.is_dir() {
            walk(&from, entry, &mut files)?;
        } else if from.is_file() {
            files.push((from, entry.to_owned()));
        } else {
            bail!("{} has no {entry}", build.display());
        }
    }
    let top = folder(version);
    for (from, name) in &files {
        writer
            .start_file(format!("{top}/{name}"), options)
            .with_context(|| format!("adding {name} to {}", path.display()))?;
        let mut reader = File::open(from).with_context(|| format!("reading {}", from.display()))?;
        io::copy(&mut reader, &mut writer).with_context(|| format!("adding {name} to {}", path.display()))?;
    }
    writer
        .finish()
        .and_then(|buffered| buffered.into_inner().map_err(|error| error.into_error().into()))
        .with_context(|| format!("writing {}", path.display()))?;
    let sha256 = sha256_file(&path)?;
    let sums = out.join(SUMS_FILE);
    fs::write(&sums, format!("{sha256}  {}\n", file_name(version)))
        .with_context(|| format!("writing {}", sums.display()))?;
    Ok(Archive {
        path,
        sha256,
        files: files.len(),
    })
}

/// The files of the parts in `index` inside `folder`, sorted, when it is the shapes, connections or
/// grids folder: those the index names, and no other file a run left there.
fn part_files(index: &Index, folder: &str) -> Option<Vec<String>> {
    let output: fn(&IndexPart) -> Option<&OutputFile> = match folder {
        SHAPES_FOLDER => |part| part.shape.as_ref(),
        CONNECTIONS_FOLDER => |part| part.connections.as_ref(),
        GRIDS_FOLDER => |part| part.grid.as_ref().map(|grid| &grid.file),
        _ => return None,
    };
    let mut names: Vec<String> = index
        .parts
        .iter()
        .filter_map(output)
        .map(|file| file.file.clone())
        .collect();
    names.sort();
    Some(names)
}

/// Every file under `dir`, sorted, each with its name inside the archive's folder, `prefix/...`.
fn walk(dir: &Path, prefix: &str, files: &mut Vec<(PathBuf, String)>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<io::Result<_>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &name, files)?;
        } else {
            files.push((entry.path(), name));
        }
    }
    Ok(())
}
