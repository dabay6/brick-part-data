//! The committed reference files: a shape's triangles (CHK-2), a part's connection points (CHK-5),
//! and the hand-written placements of the reference parts (CHK-6). Each shape and points reference
//! keeps the SHA-256 of every source file it was made from, so a later library can tell which have
//! changed (CHK-2a).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::meta::{self, Meta};
use crate::grids::overlap::Placement;
use crate::ldraw::file::{Color, Line, Point};
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Credits;
use crate::sources::pins::sha256_bytes;

/// The folder, inside the references folder, of the shape references (CHK-2).
pub const SHAPES_FOLDER: &str = "shapes";
/// The folder, inside the references folder, of the connection-point references (CHK-5).
pub const POINTS_FOLDER: &str = "points";
/// The file, inside the references folder, of the reference placements (CHK-6).
pub const PLACEMENTS_FILE: &str = "placements.json";
/// What `made_by` says of a reference the spikes' Python converter made (CHK-2a).
pub const PYTHON: &str = "the spikes' Python converter";

/// A part's reference shape: every triangle its LDraw files resolve to, made apart from the
/// converter's own encoding (CHK-2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShapeReference {
    /// The part's name, as the index gives it.
    pub part: String,
    /// What made it: `PYTHON`, or the converter at a commit.
    pub made_by: String,
    /// The SHA-256 of every LDraw file it was made from, by key.
    pub ldraw: BTreeMap<String, String>,
    /// The authors of those files, under each license they carry (LIC-2a).
    pub credits: Credits,
    /// Each triangle: its LDraw color and its corners, x, y and z of each in turn, in LDU, in the
    /// part's coordinates.
    pub triangles: Vec<(Color, [f64; 9])>,
}

/// A part's reference connection points (CHK-5).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointsReference {
    /// The part's name, as the index gives it.
    pub part: String,
    /// What made it: `PYTHON`, or the converter at a commit.
    pub made_by: String,
    /// The kinds of point it covers, such as `cyl`; every kind when absent. A converted point of
    /// another kind is not compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
    /// The SHA-256 of every LDraw file it was made from, by key.
    pub ldraw: BTreeMap<String, String>,
    /// The SHA-256 of every Shadow Library file looked for, by key; `None` for one that was absent.
    pub shadow: BTreeMap<String, Option<String>>,
    /// The points, as the connection-point files hold them.
    pub points: Vec<Written>,
}

/// The reference placements: pairs of reference parts placed by hand, and whether their grids
/// share a cube when placed so (CHK-6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placements {
    /// The pairs.
    pub pairs: Vec<Pair>,
}

/// Two placed parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    /// What the pair shows, such as `a 2x2 brick square on another`.
    pub name: String,
    /// The first part.
    pub a: Placed,
    /// The second part.
    pub b: Placed,
    /// Whether their grids share a cube.
    pub overlap: bool,
}

/// A part and where it is placed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    /// The part's name.
    pub part: String,
    /// Its origin, in LDU.
    pub position: Point,
    /// Its rotation, row by row.
    pub rotation: [f64; 9],
}

impl Placed {
    /// Where the part is placed.
    #[must_use]
    pub fn placement(&self) -> Placement {
        Placement {
            position: self.position,
            rotation: self.rotation,
        }
    }
}

impl ShapeReference {
    /// The LDraw files it was made from that differ in `library`: changed, or gone.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read.
    pub fn stale(&self, library: &Library) -> Result<Vec<String>> {
        changed(self.ldraw.iter().map(|(key, sha)| (key, Some(sha))), library, "")
    }
}

impl PointsReference {
    /// The files it was made from that differ now: an LDraw file changed or gone, or a Shadow Library
    /// file changed, gone, or present where it was absent.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read.
    pub fn stale(&self, library: &Library, shadow: &Library) -> Result<Vec<String>> {
        let mut found = changed(self.ldraw.iter().map(|(key, sha)| (key, Some(sha))), library, "")?;
        found.extend(changed(
            self.shadow.iter().map(|(key, sha)| (key, sha.as_ref())),
            shadow,
            "the Shadow Library's ",
        )?);
        Ok(found)
    }
}

/// Each key whose file in `library` is not as `made_from` gives it, named with `prefix`.
pub(crate) fn changed<'a>(
    made_from: impl Iterator<Item = (&'a String, Option<&'a String>)>,
    library: &Library,
    prefix: &str,
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for (key, sha) in made_from {
        let now = if library.contains(key) {
            Some(sha256_bytes(&library.bytes(key)?))
        } else {
            None
        };
        if now.as_ref() != sha {
            found.push(format!("{prefix}{key}"));
        }
    }
    Ok(found)
}

/// The SHA-256 of each file under `keys` in `library`, `None` for one it lacks.
///
/// # Errors
///
/// Fails when a file cannot be read.
pub fn checksums(library: &Library, keys: &BTreeSet<String>) -> Result<BTreeMap<String, Option<String>>> {
    keys.iter()
        .map(|key| {
            let sha = if library.contains(key) {
                Some(sha256_bytes(&library.bytes(key)?))
            } else {
                None
            };
            Ok((key.clone(), sha))
        })
        .collect()
}

/// The keys of every LDraw file the file under `key` reaches through its references, itself
/// included.
///
/// # Errors
///
/// Fails when a file it reaches is missing or does not parse.
pub fn reached(library: &Library, key: &str) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let mut next = vec![key.to_owned()];
    while let Some(key) = next.pop() {
        if !found.insert(key.clone()) {
            continue;
        }
        for line in library.read(&key)?.lines {
            if let Line::Reference { file, .. } = line {
                next.push(Library::key(&file));
            }
        }
    }
    Ok(found)
}

/// The keys of every Shadow Library file looked for when gathering the points of a part that
/// reaches `ldraw`: each of those keys, and the files that the ones present include.
///
/// # Errors
///
/// Fails when a Shadow Library file cannot be read or does not parse.
pub fn looked_for(shadow: &Library, ldraw: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut found = ldraw.clone();
    for key in ldraw.iter().filter(|key| shadow.contains(key)) {
        let lines = meta::parse(&shadow.text(key)?).with_context(|| format!("reading the Shadow Library's {key}"))?;
        for line in lines {
            if let Meta::Include { key, .. } = line {
                found.insert(key);
            }
        }
    }
    Ok(found)
}

/// Reads every shape reference in `references`, sorted by part.
///
/// # Errors
///
/// Fails when a file cannot be read or does not hold a reference to the part its name says.
pub fn read_shapes(references: &Path) -> Result<Vec<ShapeReference>> {
    read_folder(&references.join(SHAPES_FOLDER), |reference: &ShapeReference| {
        &reference.part
    })
}

/// Reads every connection-point reference in `references`, sorted by part.
///
/// # Errors
///
/// Fails when a file cannot be read or does not hold a reference to the part its name says.
pub fn read_points(references: &Path) -> Result<Vec<PointsReference>> {
    read_folder(&references.join(POINTS_FOLDER), |reference: &PointsReference| {
        &reference.part
    })
}

/// Reads the reference placements in `references`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold placements.
pub fn read_placements(references: &Path) -> Result<Placements> {
    read_json(&references.join(PLACEMENTS_FILE))
}

/// Writes a shape reference into `references`, as `<part>.json` in its folder.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_shape(references: &Path, reference: &ShapeReference) -> Result<()> {
    write_json(&references.join(SHAPES_FOLDER), &reference.part, reference)
}

/// Writes a connection-point reference into `references`, as `<part>.json` in its folder.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_points(references: &Path, reference: &PointsReference) -> Result<()> {
    write_json(&references.join(POINTS_FOLDER), &reference.part, reference)
}

fn read_folder<T: DeserializeOwned>(folder: &Path, part: impl Fn(&T) -> &String) -> Result<Vec<T>> {
    let mut paths: Vec<_> = fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        let reference: T = read_json(&path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if path.extension().is_none_or(|extension| extension != "json") || *part(&reference) != name {
            bail!("{} is not the reference of the part its name says", path.display());
        }
        found.push(reference);
    }
    Ok(found)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}

fn write_json(folder: &Path, part: &str, value: &impl Serialize) -> Result<()> {
    fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let path = folder.join(format!("{part}.json"));
    let mut text = serde_json::to_string(value)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
