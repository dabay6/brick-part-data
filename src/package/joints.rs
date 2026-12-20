//! The joints of a release: every hinge joint and ball joint two parts can make with where it stops, in one
//! file in a folder of its own, and how they differ from those of the release before (FIL-1, FIL-1a, VER-3).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::joints::convert::{Hinge, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance};
use crate::joints::tilts::{Ball, Limit};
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
    /// The ball joints, by the ball's part, then the socket's. Releases from before ball joints have none.
    #[serde(default)]
    pub balls: BTreeMap<String, BTreeMap<String, Vec<BallEntry>>>,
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

/// A ball joint of two parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallEntry {
    /// Each half's point, by its place in its part's connection file, from 0, the ball's first.
    pub points: [usize; 2],
    /// How far the ball tilts in each direction, or why that is not known.
    pub tilts: Limit,
    /// Whether its tilts were set by hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
}

/// How the joints differ from those of the release before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Difference {
    /// How many joints were added, removed and changed.
    pub counts: Counts,
    /// The joints whose stops moved.
    pub moved: MovedStops,
}

/// The joints whose stops moved since the release before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MovedStops {
    /// The hinge joints.
    pub hinges: Vec<Moved>,
    /// The ball joints.
    pub balls: Vec<MovedBall>,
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

/// A ball joint with a tilt that moved by more than `MOVED` degrees, or whose tilts came or went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MovedBall {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Where its two points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// What the release before gave.
    pub previous: Limit,
    /// What this one gives.
    pub now: Limit,
}

/// A joint, as two releases' joints are compared by.
trait Joint {
    /// The two parts' names, and the gap when it has one.
    fn key(&self) -> (&[String; 2], Option<usize>);
    /// Where its two points are, each in its part's coordinates.
    fn positions(&self) -> &[Point; 2];
}

impl Joint for Hinge {
    fn key(&self) -> (&[String; 2], Option<usize>) {
        (&self.parts, self.gap)
    }

    fn positions(&self) -> &[Point; 2] {
        &self.positions
    }
}

impl Joint for Ball {
    fn key(&self) -> (&[String; 2], Option<usize>) {
        (&self.parts, None)
    }

    fn positions(&self) -> &[Point; 2] {
        &self.positions
    }
}

/// The joints file of release `version`, of `hinges` and `balls`.
#[must_use]
pub fn build(hinges: &[Hinge], balls: &[Ball], version: Version) -> Joints {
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
    let mut balls_by_part: BTreeMap<String, BTreeMap<String, Vec<BallEntry>>> = BTreeMap::new();
    for ball in balls {
        let [first, second] = ball.parts.clone();
        let of_first = balls_by_part.entry(first).or_default();
        of_first.entry(second).or_default().push(BallEntry {
            points: ball.points,
            tilts: ball.tilts.clone(),
            by_hand: ball.by_hand,
        });
    }
    Joints {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        hinges: by_part,
        balls: balls_by_part,
    }
}

/// The hinge joints and the ball joints of the release whose files are in `release`, each point where its
/// connection file puts it; none when the release is from before it had a joints file.
///
/// # Errors
///
/// Fails when the joints file or a connection file it needs cannot be read, or lacks a point it names.
pub fn read(release: &Path) -> Result<Option<(Vec<Hinge>, Vec<Ball>)>> {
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
    let mut balls = Vec::new();
    for (first, seconds) in joints.balls {
        for (second, entries) in seconds {
            for entry in entries {
                balls.push(Ball {
                    positions: [position(&first, entry.points[0])?, position(&second, entry.points[1])?],
                    parts: [first.clone(), second.clone()],
                    points: entry.points,
                    tilts: entry.tilts,
                    uneven: 0,
                    by_hand: entry.by_hand,
                });
            }
        }
    }
    Ok(Some((hinges, balls)))
}

/// Compares the joints of this release, `hinges` and `balls`, with those of the one before, `previous`. A joint
/// is the same one in both when its parts' names and its gap are the same, and each of its points is where it
/// was, give or take 1 LDU (FIL-1a).
#[must_use]
pub fn compare(previous: &(Vec<Hinge>, Vec<Ball>), hinges: &[Hinge], balls: &[Ball]) -> Difference {
    let mut difference = Difference::default();
    for (was, is) in in_both(&previous.0, hinges, &mut difference.counts) {
        let both = [Way::Same, Way::Opposite].map(|way| (way, was.stops(way), is.stops(way)));
        difference.counts.changed += usize::from(both.iter().any(|(_, was, is)| was != is));
        for (way, previous, now) in both {
            if moved(previous, now) {
                difference.moved.hinges.push(Moved {
                    parts: is.parts.clone(),
                    positions: is.positions,
                    gap: is.gap,
                    way,
                    previous: previous.cloned(),
                    now: now.cloned(),
                });
            }
        }
    }
    for (was, is) in in_both(&previous.1, balls, &mut difference.counts) {
        difference.counts.changed += usize::from(was.tilts != is.tilts);
        if ball_moved(&was.tilts, &is.tilts) {
            difference.moved.balls.push(MovedBall {
                parts: is.parts.clone(),
                positions: is.positions,
                previous: was.tilts.clone(),
                now: is.tilts.clone(),
            });
        }
    }
    difference
}

/// Each joint of `now` that `previous` has too, with what it was there, in the order of `now`. Counts those
/// added and removed in `counts`.
fn in_both<'a, J: Joint>(previous: &'a [J], now: &'a [J], counts: &mut Counts) -> Vec<(&'a J, &'a J)> {
    let mut before: HashMap<(&[String; 2], Option<usize>), Vec<&J>> = HashMap::new();
    for joint in previous {
        before.entry(joint.key()).or_default().push(joint);
    }
    let mut both = Vec::new();
    for joint in now {
        let same_place = |was: &&J| {
            let mut places = was.positions().iter().zip(joint.positions());
            places.all(|(was, is)| distance(was, is) <= SAME_PLACE)
        };
        let candidates = before.get_mut(&joint.key());
        match candidates.and_then(|was| was.iter().position(same_place).map(|at| was.remove(at))) {
            Some(was) => both.push((was, joint)),
            None => counts.added += 1,
        }
    }
    counts.removed += previous.len() - both.len();
    both
}

/// Whether a tilt moved by more than `MOVED` degrees, or the tilts came or went.
fn ball_moved(was: &Limit, is: &Limit) -> bool {
    match (was, is) {
        (Limit::Tilts(was), Limit::Tilts(is)) => was.iter().zip(is).any(|(was, is)| (was - is).abs() > MOVED),
        (Limit::Unknown(_), Limit::Unknown(_)) => false,
        _ => true,
    }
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
pub fn write_moved(moved: Option<&MovedStops>, out: &Path) -> Result<()> {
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
