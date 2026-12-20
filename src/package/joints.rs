//! The joints of a release: every hinge joint two parts can make with where it stops, in one file in a
//! folder of its own, and how they differ from those of the release before (FIL-1, FIL-1a, VER-3).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::joints::convert::{Hinge, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance};
use crate::ldraw::file::Point;
use crate::package::index::FORMAT_VERSION;
use crate::package::version::Version;

/// The folder, inside the output folder, that holds the joints. It holds nothing else, so the Shadow
/// Library's share-alike license covers it whole (FIL-5).
pub const JOINTS_FOLDER: &str = "joints";
/// The joints, inside the output folder.
pub const JOINTS_FILE: &str = "joints/joints.json";
/// The joints whose stops moved since the release before, inside the output folder: a working file the
/// run report reads, not in the archive.
pub const MOVED_FILE: &str = "moved-stops.json";
/// How far a stop may be from the release before's, in degrees, and not be listed (VER-3).
const MOVED: i32 = 5;

/// The joints file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Joints {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// The hinge joints, by the first half's part, then the second's.
    pub hinges: BTreeMap<String, BTreeMap<String, Vec<Entry>>>,
}

/// A hinge joint of two parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// The gap of the second half's row the first half's finger goes in, from 0, when it is a single
    /// finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// Its stops with the two y directions the same way.
    pub same: Stops,
    /// Its stops with them opposite ways, when the halves go together so too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opposite: Option<Stops>,
    /// The ways whose stops were set by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_hand: Vec<Way>,
}

/// How the joints differ from those of the release before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Difference {
    /// How many joints were added, removed and changed.
    pub counts: Counts,
    /// The joints whose stops moved.
    pub moved: Vec<Moved>,
}

/// How many joints were added, removed and changed since the release before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// Joints the release before did not have.
    pub added: usize,
    /// Joints it had that are gone.
    pub removed: usize,
    /// Joints in both with another stop, or another reason for having none.
    pub changed: usize,
}

/// A joint whose stops moved by more than `MOVED` degrees one way, or came or went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moved {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// Where its two points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// The gap, when the first half is a single finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// How the halves go together.
    pub way: Way,
    /// What the release before gave; none when it did not give this way.
    pub previous: Option<Stops>,
    /// What this one gives; none when it does not give this way.
    pub now: Option<Stops>,
}

/// The joints file of release `version`, of `hinges`.
#[must_use]
pub fn build(hinges: &[Hinge], version: Version) -> Joints {
    let mut by_part: BTreeMap<String, BTreeMap<String, Vec<Entry>>> = BTreeMap::new();
    for hinge in hinges {
        let [first, second] = hinge.parts.clone();
        by_part
            .entry(first)
            .or_default()
            .entry(second)
            .or_default()
            .push(Entry {
                points: hinge.points,
                gap: hinge.gap,
                same: hinge.same.clone(),
                opposite: hinge.opposite.clone(),
                by_hand: hinge.by_hand.clone(),
            });
    }
    Joints {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        hinges: by_part,
    }
}

/// The hinge joints of the release whose files are in `release`, each point where its connection file
/// puts it; none when the release is from before it had a joints file.
///
/// # Errors
///
/// Fails when the joints file or a connection file it needs cannot be read, or lacks a point it names.
pub fn read(release: &Path) -> Result<Option<Vec<Hinge>>> {
    #[derive(Deserialize)]
    struct Points {
        points: Vec<At>,
    }
    #[derive(Deserialize)]
    struct At {
        position: Point,
    }
    let path = release.join(JOINTS_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let joints: Joints = read_json(&path)?;
    let mut files: HashMap<String, Points> = HashMap::new();
    let mut position = |part: &String, point: usize| -> Result<Point> {
        if !files.contains_key(part) {
            let points = read_json(&release.join(CONNECTIONS_FOLDER).join(format!("{part}.json")))?;
            files.insert(part.clone(), points);
        }
        let point = files[part].points.get(point).map(|at| at.position);
        point.with_context(|| format!("{JOINTS_FILE} names a point {part} does not have"))
    };
    let mut hinges = Vec::new();
    for (first, seconds) in joints.hinges {
        for (second, entries) in seconds {
            for entry in entries {
                hinges.push(Hinge {
                    positions: [position(&first, entry.points[0])?, position(&second, entry.points[1])?],
                    parts: [first.clone(), second.clone()],
                    points: entry.points,
                    gap: entry.gap,
                    same: entry.same,
                    opposite: entry.opposite,
                    by_hand: entry.by_hand,
                });
            }
        }
    }
    Ok(Some(hinges))
}

/// Compares the joints of this release, `now`, with those of the one before. A joint is the same one in
/// both when its parts' names and its gap are the same, and each of its points is where it was, give or
/// take 1 LDU (FIL-1a).
#[must_use]
pub fn compare(previous: &[Hinge], now: &[Hinge]) -> Difference {
    let mut before: HashMap<(&[String; 2], Option<usize>), Vec<&Hinge>> = HashMap::new();
    for hinge in previous {
        before.entry((&hinge.parts, hinge.gap)).or_default().push(hinge);
    }
    let mut difference = Difference::default();
    let mut kept = 0;
    for hinge in now {
        let same_place = |was: &&Hinge| {
            let mut places = was.positions.iter().zip(&hinge.positions);
            places.all(|(was, is)| distance(was, is) <= SAME_PLACE)
        };
        let candidates = before.get_mut(&(&hinge.parts, hinge.gap));
        let Some(was) = candidates.and_then(|was| was.iter().position(same_place).map(|at| was.remove(at))) else {
            difference.counts.added += 1;
            continue;
        };
        kept += 1;
        let both = [Way::Same, Way::Opposite].map(|way| (way, was.stops(way), hinge.stops(way)));
        difference.counts.changed += usize::from(both.iter().any(|(_, was, is)| was != is));
        for (way, was, is) in both {
            if moved(was, is) {
                difference.moved.push(Moved {
                    parts: hinge.parts.clone(),
                    positions: hinge.positions,
                    gap: hinge.gap,
                    way,
                    previous: was.cloned(),
                    now: is.cloned(),
                });
            }
        }
    }
    difference.counts.removed = previous.len() - kept;
    difference
}

/// Whether stops moved by more than `MOVED` degrees, or came or went.
fn moved(was: Option<&Stops>, is: Option<&Stops>) -> bool {
    let (was, is) = match (was, is) {
        (Some(Stops::Free(was)), Some(Stops::Free(is))) => (was, is),
        (Some(Stops::Free(_)), _) | (_, Some(Stops::Free(_))) => return true,
        _ => return false,
    };
    // 0 to 360 means the hinge never stops: its ends are not stops to compare.
    if (*was == [[0, 360]]) != (*is == [[0, 360]]) {
        return true;
    }
    // A range near 180 can be written a whole turn away from where it was.
    let near = |a: i32, b: i32| {
        let apart = (a - b).rem_euclid(360);
        apart.min(360 - apart) <= MOVED
    };
    let alike = |a: &[i32; 2], b: &[i32; 2]| {
        let widths = [a, b].map(|[start, end]| end - start);
        near(a[0], b[0]) && near(a[1], b[1]) && (widths[0] - widths[1]).abs() <= 2 * MOVED
    };
    was.len() != is.len() || !was.iter().all(|was| is.iter().any(|is| alike(was, is)))
}

/// Writes the joints file into its folder in `out`, as JSON on one line.
///
/// # Errors
///
/// Fails when the folder or the file cannot be written.
pub fn write(joints: &Joints, out: &Path) -> Result<()> {
    let folder = out.join(JOINTS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    write_json(&out.join(JOINTS_FILE), joints)
}

/// Writes the joints whose stops moved into `out`, as JSON; none when the release before had no joints
/// file to compare them with.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_moved(moved: Option<&[Moved]>, out: &Path) -> Result<()> {
    write_json(&out.join(MOVED_FILE), &moved)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut text = serde_json::to_string(value)?;
    text.push('\n');
    fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
