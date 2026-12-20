//! What the run report says of the joints, and the joints the review page draws at their stops (VER-3,
//! VER-4).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::checks::report::Sizes;
use crate::checks::sample::at_random;
use crate::grids::overlap::Placement;
use crate::joints::by_hand::Report;
use crate::joints::convert::{Counts, Hinge, Joints, Stops, count, read_list, rows};
use crate::joints::hinge;
use crate::joints::row::Row;
use crate::package::joints::{JOINTS_FILE, MOVED_FILE, MovedStops};

/// How many joints are picked at random for the review page, at most.
pub const JOINTS: usize = 20;
/// Why a joint is on the review page: its pair's stops are known (VER-1, VER-7).
pub const KNOWN: &str = "its stops are known";
/// Why a joint is on the review page: it was picked at random.
pub const RANDOM: &str = "a joint picked at random";

/// The joints in the run report (VER-3).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JointsReport {
    /// The hinge joints.
    pub hinges: Counts,
    /// What became of the checks and the corrections.
    pub by_hand: Report,
    /// The joints whose stops moved by more than 5 degrees since the release before, or came or went; none
    /// when that release had no joints file to compare them with.
    pub moved: Option<MovedStops>,
    /// The joints file's size.
    pub size: Sizes,
    /// How long working out the stops took, in seconds.
    pub seconds: f64,
}

/// A joint on the review page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Drawn {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// What it is, in words: its points, its gap and its stops.
    pub about: String,
    /// Why it is on the page.
    pub why: String,
    /// The joint at each of its stops.
    pub poses: Vec<Pose>,
}

/// A joint with its second half turned to an angle.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pose {
    /// The way and the angle, in words.
    pub label: String,
    /// Where the second half is, in the first half's coordinates.
    pub position: [f64; 3],
    /// How it is turned, row by row.
    pub rotation: [f64; 9],
}

/// The joints in the run report of the build in `build`, whose joints file has the size `size` measures.
///
/// # Errors
///
/// Fails when a file the joints or package command wrote is missing or does not read.
pub fn report(build: &Path, size: impl Fn(&[u8]) -> Result<Sizes>) -> Result<JointsReport> {
    let joints = read_list(build)?;
    let bytes = |name: &str| {
        let path = build.join(name);
        fs::read(&path).with_context(|| format!("reading {}", path.display()))
    };
    Ok(JointsReport {
        hinges: count(&joints.hinges),
        moved: serde_json::from_slice(&bytes(MOVED_FILE)?).with_context(|| format!("reading {MOVED_FILE}"))?,
        size: size(&bytes(JOINTS_FILE)?)?,
        by_hand: joints.by_hand,
        seconds: joints.seconds,
    })
}

/// The joints the review page of release `version` draws, of the build in `build`: those of the pairs
/// whose stops are known, then up to `JOINTS` of the others with a stop, at random.
///
/// # Errors
///
/// Fails when a file the joints or connections command wrote is missing or does not read.
pub fn sample(build: &Path, version: &str) -> Result<Vec<Drawn>> {
    let rows = rows(build)?;
    Ok(pick(&read_list(build)?, version)
        .into_iter()
        .map(|(hinge, why)| draw(hinge, why, &rows))
        .collect())
}

/// The joints of `joints` the review page of release `version` draws, each with why.
#[must_use]
pub fn pick<'a>(joints: &'a Joints, version: &str) -> Vec<(&'a Hinge, &'static str)> {
    let known = |hinge: &Hinge| joints.by_hand.checks.iter().any(|check| check.parts == hinge.parts);
    let has_stops = |hinge: &Hinge| hinge.ways().any(|(_, stops)| stops.kind() == "stops");
    let others: BTreeMap<String, &Hinge> = joints
        .hinges
        .iter()
        .filter(|hinge| !known(hinge) && has_stops(hinge))
        .map(|hinge| (format!("{:?} {:?} {:?}", hinge.parts, hinge.points, hinge.gap), hinge))
        .collect();
    let names: Vec<String> = others.keys().cloned().collect();
    let mut picked: Vec<&Hinge> = at_random(version, RANDOM, &names, JOINTS)
        .into_iter()
        .map(|name| others[name])
        .collect();
    picked.sort_by(|a, b| (&a.parts, a.points, a.gap).cmp(&(&b.parts, b.points, b.gap)));
    let known = joints.hinges.iter().filter(|hinge| known(hinge));
    known
        .map(|hinge| (hinge, KNOWN))
        .chain(picked.into_iter().map(|hinge| (hinge, RANDOM)))
        .collect()
}

/// `hinge` at each of its stops, or at 0 when it has none. `rows` gives its parts' rows of fingers; a hinge
/// whose points or gap they lack has no poses.
#[must_use]
pub fn draw(hinge: &Hinge, why: &str, rows: &BTreeMap<String, Vec<Row>>) -> Drawn {
    let row = |half: usize| {
        let rows = rows.get(&hinge.parts[half]).into_iter().flatten();
        rows.into_iter().find(|row| row.point == hinge.points[half])
    };
    let mut poses = Vec::new();
    let offset = |second: &Row| match hinge.gap {
        Some(gap) => second.gaps().get(gap).map(|(offset, _)| *offset),
        None => Some(0.0),
    };
    if let (Some(first), Some(second)) = (row(0), row(1))
        && let Some(offset) = offset(second)
    {
        for (way, stops) in hinge.ways() {
            let angles: Vec<i32> = match stops {
                Stops::Free(ranges) if stops.kind() == "stops" => ranges.iter().flatten().copied().collect(),
                _ => vec![0],
            };
            poses.extend(angles.into_iter().map(|angle| {
                let Placement { position, rotation } =
                    hinge::place((first, first.middle), (second, second.place(offset)), way, angle);
                Pose {
                    label: format!("{}, {angle}°", way.name()),
                    position,
                    rotation,
                }
            }));
        }
    }
    let gap = hinge.gap.map_or_else(String::new, |gap| format!(", gap {gap}"));
    let stops: Vec<String> = hinge
        .ways()
        .map(|(way, stops)| format!("{}: {}", way.name(), stops.in_words()))
        .collect();
    Drawn {
        parts: hinge.parts.clone(),
        about: format!(
            "Points {} and {}{gap}. Free: {}.",
            hinge.points[0],
            hinge.points[1],
            stops.join("; ")
        ),
        why: why.to_owned(),
        poses,
    }
}
