//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, and the tube
//! points of tubes a part draws without a tube file, committed to this repository, each part's with the
//! SHA-256 of every LDraw file it is made from (PNT-2, HND-1). The Shadow Library's own points come first:
//! a finger or ball point gives way to them, by kind (PNT-4).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::tubes;
use crate::joints;
use crate::ldraw::library::Library;
use crate::references::files::{changed, checksums, reached};

/// The file, inside the folder of what is set by hand, that holds the points.
pub const POINTS_FILE: &str = "points.json";
/// The file beside it that keeps the SHA-256 of each part's LDraw files, as `by-hand record` writes it.
pub const SOURCES_FILE: &str = "sources.json";

/// A kind of joint a connection point is one half of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointKind {
    /// A hinge's fingers.
    Finger,
    /// A ball or its socket.
    Ball,
}

impl JointKind {
    /// The joint a point of type `kind` with `values` is half of, when it is half of one: a finger for
    /// `fgr`, and a ball for a `gen` point bounded by a sphere.
    #[must_use]
    pub fn of(kind: &str, values: &BTreeMap<String, String>) -> Option<Self> {
        let sphere = || {
            values
                .get("bounding")
                .is_some_and(|bounding| bounding.to_ascii_lowercase().starts_with("sph"))
        };
        match kind {
            "fgr" => Some(Self::Finger),
            "gen" if sphere() => Some(Self::Ball),
            _ => None,
        }
    }
}

/// The points placed by hand, and the parts looked at and given none.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Points {
    /// The parts given points.
    pub parts: Vec<Entry>,
    /// The parts that proved to have no such joint (PNT-2a).
    pub without: Vec<Without>,
}

/// One part's points.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The part's name, as the index gives it.
    pub part: String,
    /// How the points were placed.
    pub note: String,
    /// The points, as a connection file holds them.
    pub points: Vec<Written>,
}

/// A part that proved to have no joint of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Without {
    /// The part's name.
    pub part: String,
    /// The kind of joint it does not have.
    pub kind: JointKind,
    /// Why it has none.
    pub why: String,
}

/// The SHA-256 of every LDraw file each part is made from, by part, then by key.
pub type Sources = BTreeMap<String, BTreeMap<String, String>>;

/// What became of the points placed by hand in a build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// The parts given points by hand.
    pub given: Vec<String>,
    /// Of those, the ones whose files have changed since the points were placed, with those files.
    pub stale: BTreeMap<String, Vec<String>>,
    /// The parts no longer converted, whose points are left out, with their files that changed.
    pub lost: BTreeMap<String, Vec<String>>,
    /// The parts the Shadow Library now gives points of its own, with the kinds no longer needed.
    pub unneeded: BTreeMap<String, BTreeSet<JointKind>>,
}

/// The points a build adds, by the key of the part's file, and what became of the rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settled {
    /// The points to add to each file's own.
    pub points: BTreeMap<String, Vec<Connection>>,
    /// What became of each entry.
    pub report: Report,
}

/// Reads the points placed by hand in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read, names a part twice, or holds a point that is neither a finger,
/// a ball nor a tube, or a tube point a reader could not use (HND-1).
pub fn read_points(folder: &Path) -> Result<Points> {
    let path = folder.join(POINTS_FILE);
    let points: Points = read_json(&path)?;
    let mut seen = BTreeSet::new();
    for entry in &points.parts {
        if !seen.insert(&entry.part) {
            bail!("{} names {} twice", path.display(), entry.part);
        }
        for (at, point) in entry.points.iter().enumerate() {
            if point.kind == tubes::KIND {
                if let Some(wrong) = tubes::refused(point) {
                    bail!(
                        "{}: point {at} of {} is a tube point a reader could not use: {wrong}",
                        path.display(),
                        entry.part
                    );
                }
            } else if JointKind::of(&point.kind, &point.values).is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger, a ball nor a tube",
                    path.display(),
                    entry.part
                );
            }
        }
    }
    Ok(points)
}

/// Reads the SHA-256s kept in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold them.
pub fn read_sources(folder: &Path) -> Result<Sources> {
    read_json(&folder.join(SOURCES_FILE))
}

/// Says which of `points` a build that converts the files under the keys `converted` adds, and what
/// became of the others (PNT-4). `sources` gives the files each part was made from when its points were
/// placed.
///
/// # Errors
///
/// Fails when a part has no files in `sources`, when one is not converted though its files are
/// unchanged, or when a file cannot be read.
pub fn settle(
    points: &Points,
    sources: &Sources,
    library: &Library,
    shadow: &Library,
    converted: &BTreeSet<String>,
) -> Result<Settled> {
    let shadow_only = Inheritance::new(library, shadow);
    let mut settled = Settled::default();
    for entry in &points.parts {
        let part = &entry.part;
        let key = format!("{part}.dat");
        let Some(files) = sources.get(part) else {
            bail!("{part} has points by hand, but {SOURCES_FILE} lacks its files: run `by-hand record --part {part}`");
        };
        let changes = changed(files.iter().map(|(key, sha)| (key, Some(sha))), library, "")?;
        if !converted.contains(&key) {
            if changes.is_empty() {
                bail!(
                    "{part} has points by hand, but is not converted, and none of its files changed: the entry is wrong"
                );
            }
            settled.report.lost.insert(part.clone(), changes);
            continue;
        }
        // A part whose own points do not gather fails later, with the reason, whatever is added to it.
        let own: BTreeSet<JointKind> = shadow_only
            .points(&key)
            .iter()
            .flat_map(|points| points.iter())
            .filter_map(|point| JointKind::of(&point.kind, &point.values))
            .collect();
        let mut unneeded = BTreeSet::new();
        let mut added = Vec::new();
        for point in &entry.points {
            match JointKind::of(&point.kind, &point.values) {
                Some(kind) if own.contains(&kind) => {
                    unneeded.insert(kind);
                }
                _ => added.push(Connection::by_hand(point)),
            }
        }
        if !unneeded.is_empty() {
            settled.report.unneeded.insert(part.clone(), unneeded);
        }
        if added.is_empty() {
            continue;
        }
        settled.points.insert(key, added);
        settled.report.given.push(part.clone());
        if !changes.is_empty() {
            settled.report.stale.insert(part.clone(), changes);
        }
    }
    Ok(settled)
}

/// Every part `folder` sets something by hand for: its points, or where a joint of it stops.
///
/// # Errors
///
/// Fails when either file cannot be read.
pub fn parts(folder: &Path) -> Result<BTreeSet<String>> {
    let mut parts = joints::by_hand::read(folder)?.parts();
    parts.extend(read_points(folder)?.parts.into_iter().map(|entry| entry.part));
    Ok(parts)
}

/// Keeps, in `folder`, the SHA-256 of every LDraw file each of `parts` is made from now, once what is set
/// by hand for them has been looked at. The other parts' stay as they are, but those of a part nothing is
/// set by hand for are dropped.
///
/// # Errors
///
/// Fails when `folder` sets nothing by hand for a part, a file it is made from is missing or does not parse, or
/// a file cannot be read or written.
pub fn record(library: &Library, folder: &Path, parts: &[String]) -> Result<()> {
    let named = self::parts(folder)?;
    let path = folder.join(SOURCES_FILE);
    let mut sources = if path.exists() {
        read_sources(folder)?
    } else {
        Sources::new()
    };
    sources.retain(|part, _| named.contains(part));
    for part in parts {
        if !named.contains(part) {
            bail!("{} sets nothing by hand for {part}", folder.display());
        }
        let files = checksums(library, &reached(library, &format!("{part}.dat"))?)?;
        let files = files.into_iter().filter_map(|(key, sha)| Some((key, sha?))).collect();
        sources.insert(part.clone(), files);
    }
    // One part a line, so a change to one shows as one line.
    let lines: Vec<String> = sources
        .iter()
        .map(|(part, files)| {
            Ok(format!(
                "  {}: {}",
                serde_json::to_string(part)?,
                serde_json::to_string(files)?
            ))
        })
        .collect::<Result<_>>()?;
    fs::write(&path, format!("{{\n{}\n}}\n", lines.join(",\n"))).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
