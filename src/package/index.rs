//! The index: the format version, what the build came from, and every converted part with whether a
//! parts picker offers it, its description, its credits, each of its files with their checksums,
//! whether its grid is suspect, and why it lacks any output, and the check results a later build
//! compares against (OUT-1, OUT-1a, OUT-1b, OUT-1c, OUT-2, OUT-8, KND-4).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checks::results::Checks;
use crate::connections::convert as connections;
use crate::grids::convert as grids;
use crate::ldraw::resolve::Credits;
use crate::package::version::{self, Version};
use crate::shapes::convert as shapes;
use crate::sources::pins::Pins;

/// The format version. It changes only when a reader written for the old one would read the new
/// files wrongly; a reader refuses an index whose format version it does not know (OUT-1). Format 2
/// adds the lookup, through which a reader opens a design (FMT-1).
pub const FORMAT_VERSION: u32 = 2;
/// The index, inside the output folder.
pub const INDEX_FILE: &str = "index.json";

/// The index of a build.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Index {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version, `MAJOR.MINOR.PATCH` (PKG-3).
    pub version: String,
    /// What built it (OUT-1a).
    pub build: Build,
    /// Each source's version and checksums, as the pins file gives them (OUT-1a).
    pub sources: Pins,
    /// The check results a later build compares against (OUT-1b).
    pub checks: Checks,
    /// Every converted part, by name.
    pub parts: Vec<IndexPart>,
}

/// What built the files: the converter's commit, whether its working tree had uncommitted changes,
/// and the Rust toolchain. Each is `None` when it could not be told when the program was built.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Build {
    /// The converter's commit.
    pub commit: Option<String>,
    /// Whether the working tree had uncommitted changes.
    pub dirty: Option<bool>,
    /// The Rust toolchain, as `rustc --version` gives it.
    pub toolchain: Option<String>,
}

impl Build {
    /// What built this program, as its build script recorded it.
    #[must_use]
    pub fn of_this_program() -> Self {
        let given = |value: &str| (!value.is_empty()).then(|| value.to_owned());
        Self {
            commit: given(env!("BUILD_COMMIT")),
            dirty: match env!("BUILD_DIRTY") {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            },
            toolchain: given(env!("BUILD_TOOLCHAIN")),
        }
    }
}

/// One converted part.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IndexPart {
    /// Its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a `Part`, `assembly` for a `Shortcut` (KND-4).
    pub kind: String,
    /// Whether a parts picker offers it: false for an obsolete part or a helper file a rename leads to
    /// (KND-4).
    pub pick: bool,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The authors of every LDraw file its shape reaches, under each license those files carry
    /// (LIC-2a); none when it has no shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<Credits>,
    /// Its shape, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<OutputFile>,
    /// Its connection points, when it has them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<OutputFile>,
    /// Its solid grid, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<GridOutput>,
    /// Why it lacks an output, by the output's name: `shape`, `connections` or `grid`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub missing: BTreeMap<String, String>,
}

/// One of a part's files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputFile {
    /// Its path inside the archive's folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
}

/// A part's solid grid: its file, and whether the grid is suspect (OUT-8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridOutput {
    /// Its file, with its checksums.
    #[serde(flatten)]
    pub file: OutputFile,
    /// Whether the grid is suspect (OUT-5a). The index writes it always; the grids list, which it is
    /// read from, leaves it out when it is false.
    #[serde(default)]
    pub suspect: bool,
}

/// A part as the `shapes`, `connections` and `grids` commands list it: only what the index takes.
#[derive(Deserialize)]
struct Listed {
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default = "offered")]
    pick: bool,
    #[serde(default)]
    description: String,
    #[serde(default)]
    category: String,
    shape: Option<ListedShape>,
    connections: Option<OutputFile>,
    grid: Option<GridOutput>,
    missing: Option<String>,
}

/// Whether a listed part is offered for picking when its list does not say: yes.
fn offered() -> bool {
    true
}

#[derive(Deserialize)]
struct ListedShape {
    #[serde(flatten)]
    file: OutputFile,
    credits: Credits,
}

#[derive(Deserialize)]
struct List {
    parts: Vec<Listed>,
}

/// Builds the index from the lists the `shapes`, `connections` and `grids` commands wrote in
/// `build`, for release `version` of the sources `pins`, with the build's check results.
///
/// # Errors
///
/// Fails when a list is missing or does not read, or when the three do not list the same parts.
pub fn build(build: &Path, version: Version, pins: &Pins, checks: Checks) -> Result<Index> {
    let shape_list = read_list(build, shapes::LIST_FILE)?;
    let mut connection_list = read_list(build, connections::LIST_FILE)?;
    let mut grid_list = read_list(build, grids::LIST_FILE)?;
    for (file, list) in [
        (connections::LIST_FILE, &connection_list),
        (grids::LIST_FILE, &grid_list),
    ] {
        if let Some(name) = shape_list.keys().find(|name| !list.contains_key(*name)) {
            bail!("{name} is in {} but not in {file}", shapes::LIST_FILE);
        }
        if let Some(name) = list.keys().find(|name| !shape_list.contains_key(*name)) {
            bail!("{name} is in {file} but not in {}", shapes::LIST_FILE);
        }
    }
    let mut parts = Vec::with_capacity(shape_list.len());
    for (name, listed) in shape_list {
        let (Some(connections), Some(grid)) = (connection_list.remove(&name), grid_list.remove(&name)) else {
            unreachable!("the three lists were just checked to hold the same names");
        };
        let mut missing = BTreeMap::new();
        for (output, reason) in [
            ("shape", listed.missing),
            ("connections", connections.missing),
            ("grid", grid.missing),
        ] {
            if let Some(reason) = reason {
                missing.insert(output.to_owned(), reason);
            }
        }
        let (credits, shape) = listed.shape.map(|shape| (shape.credits, shape.file)).unzip();
        parts.push(IndexPart {
            name,
            kind: listed.kind,
            pick: listed.pick,
            description: listed.description,
            category: listed.category,
            credits,
            shape,
            connections: connections.connections,
            grid: grid.grid,
            missing,
        });
    }
    Ok(Index {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        build: Build::of_this_program(),
        sources: pins.clone(),
        checks,
        parts,
    })
}

/// Writes the index as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(index: &Index, out: &Path) -> Result<()> {
    let path = out.join(INDEX_FILE);
    let mut text = serde_json::to_string_pretty(index)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// The fields a later build reads from an earlier index. They keep their names and meaning in
/// every format version, so a build can read the release before it whatever its format (OUT-1c), as
/// do the fields [`drawn`](crate::package::drawn) reads from its catalog table and lookup.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Previous {
    /// Its format version.
    pub format_version: u32,
    /// Its release version.
    pub version: String,
    /// Its sources, as its pins file gave them.
    pub sources: serde_json::Value,
    /// Its check results (OUT-1b).
    pub checks: Checks,
    /// Its parts.
    pub parts: Vec<PreviousPart>,
}

/// A part of an earlier index: its name, and the content checksum of each output it has.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PreviousPart {
    /// Its name.
    pub name: String,
    /// Its shape's content checksum.
    #[serde(default, deserialize_with = "content")]
    pub shape: Option<String>,
    /// Its connection points' content checksum.
    #[serde(default, deserialize_with = "content")]
    pub connections: Option<String>,
    /// Its solid grid's content checksum.
    #[serde(default, deserialize_with = "content")]
    pub grid: Option<String>,
}

fn content<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    struct Content {
        content_sha256: String,
    }
    Ok(Option::<Content>::deserialize(deserializer)?.map(|output| output.content_sha256))
}

impl Previous {
    /// Whether `pins` differ from the sources this index was built from.
    ///
    /// # Errors
    ///
    /// Fails when the pins cannot be turned into JSON, which their strings and lists always can.
    pub fn sources_differ(&self, pins: &Pins) -> Result<bool> {
        Ok(self.sources != serde_json::to_value(pins)?)
    }
}

/// Reads the fields of an earlier index that a later build reads (OUT-1c).
///
/// # Errors
///
/// Fails when the file cannot be read, or lacks one of those fields.
pub fn read_previous(path: &Path) -> Result<Previous> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not an index", path.display()))
}

/// The release version, checked to follow the release before, whose index is `previous` (PKG-3).
///
/// # Errors
///
/// Fails when `version`, or the version of the release before, is not `MAJOR.MINOR.PATCH`, or when
/// `version` is not the one that follows it.
pub fn release_version(version: &str, pins: &Pins, previous: Option<&Previous>) -> Result<Version> {
    let version = Version::parse(version)?;
    let before = match previous {
        Some(previous) => Some(version::Previous {
            version: Version::parse(&previous.version)?,
            sources_changed: previous.sources_differ(pins)?,
        }),
        None => None,
    };
    version::check(version, FORMAT_VERSION, before)?;
    Ok(version)
}

/// A list the `shapes`, `connections` or `grids` command wrote in `build`, by part name.
fn read_list(build: &Path, file: &str) -> Result<BTreeMap<String, Listed>> {
    let path = build.join(file);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List =
        serde_json::from_str(&text).with_context(|| format!("{} is not a list of parts", path.display()))?;
    let mut parts = BTreeMap::new();
    for part in list.parts {
        if parts.contains_key(&part.name) {
            bail!("{file} lists {} twice", part.name);
        }
        parts.insert(part.name.clone(), part);
    }
    Ok(parts)
}
