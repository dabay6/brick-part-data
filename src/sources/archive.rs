//! Reading and unpacking source archives safely (SRC-6).

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// How much an archive may hold before it is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most entries, files and folders together.
    pub max_entries: usize,
    /// The most bytes all files hold once unpacked.
    pub max_bytes: u64,
}

impl Limits {
    /// Limits well above the real sources: LDraw's complete library is about 137 MB zipped and holds
    /// about 60,000 entries.
    pub const SOURCES: Self = Self {
        max_entries: 200_000,
        max_bytes: 4 * 1024 * 1024 * 1024,
    };
}

/// Reads every entry of a zip archive without writing anything, and returns each file's path inside
/// it.
///
/// # Errors
///
/// Fails when the archive cannot be read as a zip file, when an entry's path is absolute or has a `..`
/// part, when an entry is a link, or when the archive is over a limit.
pub fn check_zip(archive: &Path, limits: Limits) -> Result<Vec<PathBuf>> {
    walk(archive, limits, None)
}

/// Unpacks a zip archive into `dest`, which must be missing or empty, after checking the whole
/// archive first, so a refused archive writes nothing.
///
/// # Errors
///
/// Fails when `check_zip` refuses the archive, when `dest` holds anything, or when a file cannot be
/// written.
pub fn unpack_zip(archive: &Path, dest: &Path, limits: Limits) -> Result<Vec<PathBuf>> {
    check_zip(archive, limits)?;
    if dest.exists() {
        let mut entries = fs::read_dir(dest).with_context(|| format!("reading {}", dest.display()))?;
        if entries.next().is_some() {
            bail!("{} is not empty", dest.display());
        }
    }
    fs::create_dir_all(dest).with_context(|| format!("creating {}", dest.display()))?;
    walk(archive, limits, Some(dest))
}

/// The one folder an archive unpacked into `dir`, as GitHub's archive of a commit holds its files.
///
/// # Errors
///
/// Fails when `dir` cannot be read, or holds anything but exactly one folder.
pub fn only_folder(dir: &Path) -> Result<PathBuf> {
    let entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<io::Result<_>>()?;
    match entries.as_slice() {
        [entry] if entry.file_type()?.is_dir() => Ok(entry.path()),
        _ => bail!("{} does not hold exactly one folder", dir.display()),
    }
}

/// The path an archive entry unpacks to, relative to the destination. Refuses an absolute path, a
/// drive letter and any `..` part; `\` counts as a separator, as in LDraw's own archives.
///
/// # Errors
///
/// Fails on an absolute path, a drive letter, a `..` part, or a name with no part left.
fn safe_path(name: &str) -> Result<PathBuf> {
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/') || normalized.as_bytes().get(1) == Some(&b':') {
        bail!("{name}: an absolute path is refused");
    }
    let mut path = PathBuf::new();
    for part in normalized.split('/') {
        match part {
            "" | "." => {}
            ".." => bail!("{name}: a `..` part is refused"),
            _ => path.push(part),
        }
    }
    if path.as_os_str().is_empty() {
        bail!("an entry with an empty name is refused");
    }
    Ok(path)
}

fn walk(archive: &Path, limits: Limits, dest: Option<&Path>) -> Result<Vec<PathBuf>> {
    let file = fs::File::open(archive).with_context(|| format!("opening {}", archive.display()))?;
    let mut zip =
        zip::ZipArchive::new(file).with_context(|| format!("reading {} as a zip archive", archive.display()))?;
    if zip.len() > limits.max_entries {
        bail!(
            "{} holds {} entries, over the limit of {}",
            archive.display(),
            zip.len(),
            limits.max_entries
        );
    }
    let mut total: u64 = 0;
    let mut paths = Vec::with_capacity(zip.len());
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let name = entry.name()?.into_owned();
        let relative = safe_path(&name)?;
        if entry.is_symlink() {
            bail!("{name}: a link entry is refused");
        }
        if entry.is_dir() {
            if let Some(dest) = dest {
                fs::create_dir_all(dest.join(&relative))?;
            }
            continue;
        }
        // Read one byte past what is left, so an entry whose header understates its size is still
        // caught.
        let mut capped = (&mut entry).take((limits.max_bytes - total).saturating_add(1));
        let written = match dest {
            Some(dest) => {
                let target = dest.join(&relative);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out = fs::File::create(&target).with_context(|| format!("creating {}", target.display()))?;
                io::copy(&mut capped, &mut out)?
            }
            None => io::copy(&mut capped, &mut io::sink())?,
        };
        total += written;
        if total > limits.max_bytes {
            bail!("{} unpacks to more than {} bytes", archive.display(), limits.max_bytes);
        }
        paths.push(relative);
    }
    Ok(paths)
}

#[cfg(test)]
mod tests;
