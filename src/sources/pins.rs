//! The pins file: which kept copy of each source a build reads, and its checksums (SRC-1 to SRC-5).

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::sources::archive::{self, Limits};

/// The file name the LDraw library is kept under in a sources release.
pub const LDRAW_FILE: &str = "complete.zip";
/// The file name the Shadow Library is kept under in a sources release.
pub const SHADOW_FILE: &str = "shadow-library.zip";
/// Rebrickable's Downloads files the build reads (SRC-5).
pub const REBRICKABLE_FILES: [&str; 5] = [
    "parts.csv.gz",
    "colors.csv.gz",
    "part_mappings.csv.gz",
    "color_mappings.csv.gz",
    "part_relationships.csv.gz",
];

/// What a build reads, and from where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pins {
    /// The tag of the sources release that keeps every file below.
    pub release: String,
    /// The LDraw parts library; its version is the newest LDraw update it holds, as `YYYY-RR`.
    pub ldraw: Source,
    /// The LDCad Shadow Library.
    pub shadow: ShadowSource,
    /// Rebrickable's Downloads files; their version is the day they were downloaded.
    pub rebrickable: Source,
    /// The official set models CHK-7 reads; their version is the day they were downloaded.
    pub models: Source,
}

/// One source: its version and its files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// The source's version: an LDraw update, or the day it was downloaded.
    pub version: String,
    /// The source's kept files.
    pub files: Vec<PinnedFile>,
}

/// The Shadow Library: the commit it is, that commit's date, and the last LDraw update it covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadowSource {
    /// The full commit, 40 lower-case hexadecimal digits.
    pub commit: String,
    /// The commit's date, `YYYY-MM-DD`.
    pub date: String,
    /// The last LDraw update it covers, `YYYY-RR`.
    pub covers: String,
    /// The kept archive of that commit.
    pub files: Vec<PinnedFile>,
}

/// One kept file and its SHA-256, in lower-case hexadecimal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedFile {
    /// The file's name in the sources release.
    pub name: String,
    /// The file's SHA-256.
    pub sha256: String,
}

/// What the sources workflow knows when it pins a download.
#[derive(Clone, Debug)]
pub struct PinInputs {
    /// The sources release's tag, `sources-YYYY-MM-DD-N`.
    pub release: String,
    /// The day of the download, `YYYY-MM-DD`.
    pub date: String,
    /// The Shadow Library's full commit.
    pub shadow_commit: String,
    /// That commit's date, `YYYY-MM-DD`.
    pub shadow_date: String,
    /// The last LDraw update the Shadow Library covers, `YYYY-RR`.
    pub shadow_covers: String,
    /// The set models' file names, as `sources/models.txt` lists them.
    pub models: Vec<String>,
}

/// What pinning a download gives: the pins, and the set models left out for their license.
#[derive(Clone, Debug)]
pub struct Pinned {
    /// The pins of every kept file.
    pub pins: Pins,
    /// The set models left out because their header names no CC BY license.
    pub dropped_models: Vec<String>,
}

impl Pins {
    /// Every kept file, in the order the pins list them.
    pub fn files(&self) -> impl Iterator<Item = &PinnedFile> {
        self.ldraw
            .files
            .iter()
            .chain(&self.shadow.files)
            .chain(&self.rebrickable.files)
            .chain(&self.models.files)
    }

    /// Checks that `dir` holds every kept file with its pinned checksum, and names every one that
    /// is missing or differs.
    ///
    /// # Errors
    ///
    /// Fails when any kept file is missing, cannot be read, or has another checksum.
    pub fn verify(&self, dir: &Path) -> Result<()> {
        let mut problems = Vec::new();
        for file in self.files() {
            let path = dir.join(&file.name);
            if !path.is_file() {
                problems.push(format!("{}: missing", file.name));
                continue;
            }
            let actual = sha256_file(&path)?;
            if actual != file.sha256 {
                problems.push(format!("{}: checksum {actual}, pinned {}", file.name, file.sha256));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            bail!("the sources do not match their pins:\n{}", problems.join("\n"))
        }
    }

    /// The readme of the sources release: each source with its link, version and license, and the
    /// statement Rebrickable's terms ask for.
    #[must_use]
    pub fn release_readme(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "# Sources {}\n", self.release);
        text.push_str(
            "Exact copies of the sources the part-data converter reads, kept so that every build \
             can be repeated. Nothing here is changed from what each source published.\n\n",
        );
        let _ = writeln!(
            text,
            "- `{LDRAW_FILE}`: the LDraw parts library, https://library.ldraw.org, up to update {}. \
             CC BY 4.0, some files CC BY 2.0; see `CAreadme.txt` inside.",
            self.ldraw.version
        );
        let _ = writeln!(
            text,
            "- `{SHADOW_FILE}`: the LDCad Shadow Library, \
             https://github.com/RolandMelkert/LDCadShadowLibrary, commit {} of {}, covering LDraw \
             up to update {}. CC BY-SA 4.0.",
            self.shadow.commit, self.shadow.date, self.shadow.covers
        );
        let _ = writeln!(
            text,
            "- `{}`: downloaded on {} from https://rebrickable.com/downloads/. Data sourced from \
             Rebrickable.",
            REBRICKABLE_FILES.join("`, `"),
            self.rebrickable.version
        );
        let models: Vec<&str> = self.models.files.iter().map(|f| f.name.as_str()).collect();
        let _ = writeln!(
            text,
            "- `{}`: official set models from LDraw's Official Model Repository, \
             https://library.ldraw.org/omr, downloaded on {}. Each under the CC BY license its \
             header names; used only to check the converter, never published with its data.",
            models.join("`, `"),
            self.models.version
        );
        text
    }
}

/// Pins a fresh download in `dir`: checks the archives (SRC-6), reads the LDraw library's version,
/// keeps only the set models whose header names a CC BY license (SRC-3), and checksums each file.
///
/// # Errors
///
/// Fails when an input is not in its shape, when an archive is refused, when the LDraw library names
/// no update, or when a file is missing or cannot be read.
pub fn pin(dir: &Path, inputs: &PinInputs) -> Result<Pinned> {
    check_release_tag(&inputs.release)?;
    check_date(&inputs.date)?;
    check_commit(&inputs.shadow_commit)?;
    check_date(&inputs.shadow_date)?;
    check_update_name(&inputs.shadow_covers)?;

    let ldraw_path = dir.join(LDRAW_FILE);
    archive::check_zip(&ldraw_path, Limits::SOURCES)?;
    archive::check_zip(&dir.join(SHADOW_FILE), Limits::SOURCES)?;
    let version = ldraw_version(&ldraw_path)?;

    let mut model_files = Vec::new();
    let mut dropped_models = Vec::new();
    for name in &inputs.models {
        let path = dir.join(name);
        let text = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        if model_license_ok(&String::from_utf8_lossy(&text)) {
            model_files.push(pinned(dir, name)?);
        } else {
            dropped_models.push(name.clone());
        }
    }

    let pins = Pins {
        release: inputs.release.clone(),
        ldraw: Source {
            version,
            files: vec![pinned(dir, LDRAW_FILE)?],
        },
        shadow: ShadowSource {
            commit: inputs.shadow_commit.clone(),
            date: inputs.shadow_date.clone(),
            covers: inputs.shadow_covers.clone(),
            files: vec![pinned(dir, SHADOW_FILE)?],
        },
        rebrickable: Source {
            version: inputs.date.clone(),
            files: REBRICKABLE_FILES
                .iter()
                .map(|name| pinned(dir, name))
                .collect::<Result<_>>()?,
        },
        models: Source {
            version: inputs.date.clone(),
            files: model_files,
        },
    };
    Ok(Pinned { pins, dropped_models })
}

/// Writes what pinning gives: the pins file at `out_pins`, and the sources release's `README.md` and
/// `SHA256SUMS` in `dir`.
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn write_pinned(pins: &Pins, dir: &Path, out_pins: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(pins)? + "\n";
    write(out_pins, &json)?;
    write(&dir.join("README.md"), &pins.release_readme())?;
    write(&dir.join("SHA256SUMS"), &sha256sums(pins))
}

/// Reads a pins file.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold pins.
pub fn read_pins(path: &Path) -> Result<Pins> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {} as a pins file", path.display()))
}

/// The lines of a `SHA256SUMS` file for every kept file, as `sha256sum --check` reads them.
#[must_use]
pub fn sha256sums(pins: &Pins) -> String {
    pins.files().fold(String::new(), |mut text, file| {
        let _ = writeln!(text, "{}  {}", file.sha256, file.name);
        text
    })
}

/// The SHA-256 of a file, in lower-case hexadecimal.
///
/// # Errors
///
/// Fails when the file cannot be opened or read.
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

/// The SHA-256 of `bytes`, in lower-case hexadecimal.
#[must_use]
pub fn sha256_bytes(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The newest LDraw update any part or primitive file in the library names on its `!LDRAW_ORG`
/// line, as `YYYY-RR`.
///
/// # Errors
///
/// Fails when the archive cannot be read as a zip file, or when no `.dat` file in it names an update.
pub fn ldraw_version(archive: &Path) -> Result<String> {
    let file = fs::File::open(archive).with_context(|| format!("opening {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut newest: Option<(u16, u16)> = None;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        if !entry.name()?.to_ascii_lowercase().ends_with(".dat") {
            continue;
        }
        let mut head = Vec::new();
        (&mut entry).take(4096).read_to_end(&mut head)?;
        io::copy(&mut entry, &mut io::sink())?;
        if let Some(update) = update_of(&String::from_utf8_lossy(&head)) {
            newest = newest.max(Some(update));
        }
    }
    match newest {
        Some((year, release)) => Ok(format!("{year:04}-{release:02}")),
        None => bail!("{} names no LDraw update", archive.display()),
    }
}

/// The update an LDraw file's `!LDRAW_ORG` line names, such as `UPDATE 2026-03`, as (year, number).
#[must_use]
fn update_of(text: &str) -> Option<(u16, u16)> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("0 !LDRAW_ORG"))?;
    let mut words = line.split_whitespace();
    words.find(|word| *word == "UPDATE")?;
    parse_update_name(words.next()?)
}

/// Parses an update name, `YYYY-RR`, as (year, number).
#[must_use]
pub fn parse_update_name(name: &str) -> Option<(u16, u16)> {
    let (year, release) = name.split_once('-')?;
    if year.len() != 4 || release.len() != 2 {
        return None;
    }
    if !year.bytes().chain(release.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((year.parse().ok()?, release.parse().ok()?))
}

/// Whether a set model's header names a CC BY or CC BY-SA license. A non-commercial (`-NC`) or
/// no-derivatives (`-ND`) variant is refused. LDraw writes CC BY 2.0 as "CCAL version 2.0".
#[must_use]
fn model_license_ok(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("0 !LICENSE"))
        .any(|line| {
            (line.contains("CC BY") && !line.contains("-NC") && !line.contains("-ND"))
                || line.contains("CCAL version 2.0")
        })
}

/// The next free sources release tag for `date`: `sources-<date>-<n>`, one past the highest number
/// any existing tag of that date has, so a number is never used twice.
///
/// # Errors
///
/// Fails when `date` is not written `YYYY-MM-DD`, or when an existing tag holds the highest number there is.
pub fn next_sources_tag(date: &str, existing: &[String]) -> Result<String> {
    check_date(date)?;
    let prefix = format!("sources-{date}-");
    let highest = existing
        .iter()
        .filter_map(|tag| tag.trim().strip_prefix(&prefix)?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    let Some(next) = highest.checked_add(1) else {
        bail!("{prefix}{highest} is the highest number a sources release can have")
    };
    Ok(format!("{prefix}{next}"))
}

/// The set models' file names in the text of `sources/models.txt`: one a line, skipping blank lines and lines
/// that start with `#`.
#[must_use]
pub fn read_models(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Refuses anything but a date written `YYYY-MM-DD`.
///
/// # Errors
///
/// Fails on any other text.
fn check_date(date: &str) -> Result<()> {
    let bytes = date.as_bytes();
    let shape = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    if shape {
        Ok(())
    } else {
        bail!("`{date}` is not a date written YYYY-MM-DD")
    }
}

/// Refuses anything but a full git commit, 40 lower-case hexadecimal digits.
///
/// # Errors
///
/// Fails on any other text.
fn check_commit(commit: &str) -> Result<()> {
    let shape = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if shape {
        Ok(())
    } else {
        bail!("`{commit}` is not a full git commit")
    }
}

/// Refuses anything but an LDraw update name, `YYYY-RR`.
///
/// # Errors
///
/// Fails on any other text.
fn check_update_name(name: &str) -> Result<()> {
    match parse_update_name(name) {
        Some(_) => Ok(()),
        None => bail!("`{name}` is not an LDraw update written YYYY-RR"),
    }
}

/// Refuses anything but a sources release tag, `sources-YYYY-MM-DD-N`.
///
/// # Errors
///
/// Fails on any other text.
fn check_release_tag(tag: &str) -> Result<()> {
    let valid = tag
        .strip_prefix("sources-")
        .and_then(|rest| rest.split_at_checked(10))
        .is_some_and(|(date, number)| {
            check_date(date).is_ok()
                && number
                    .strip_prefix('-')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    if valid {
        Ok(())
    } else {
        bail!("`{tag}` is not a sources release tag")
    }
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

fn pinned(dir: &Path, name: &str) -> Result<PinnedFile> {
    Ok(PinnedFile {
        name: name.to_owned(),
        sha256: sha256_file(&dir.join(name))?,
    })
}

/// The bytes in lower-case hexadecimal, two digits a byte.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

#[cfg(test)]
mod tests;
