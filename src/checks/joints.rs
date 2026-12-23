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
use crate::joints::ball::{BallPoint, FREE, place};
use crate::joints::by_hand::Report;
use crate::joints::convert::{Counts, Hinge, Joints, Stops, count, read_list, rows};
use crate::joints::hinge;
use crate::joints::row::Row;
use crate::joints::tilts::{self, Ball, Limit, SMALL, balls};
use crate::package::joints::{JOINTS_FILE, MOVED_FILE, MovedStops};

/// How many joints are picked at random for the review page, at most.
pub const JOINTS: usize = 20;
/// Why a joint is on the review page: its pair's stops are known (VER-1, VER-7).
pub const KNOWN: &str = "its stops are known";
/// Why a joint is on the review page: it was picked at random.
pub const RANDOM: &str = "a joint picked at random";

/// How far the two tilts of STP-5a may differ in a direction, in degrees, and the joint not be listed (VER-3).
const UNEVEN: i32 = 10;

/// The joints in the run report (VER-3).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JointsReport {
    /// The hinge joints.
    pub hinges: Counts,
    /// The ball joints.
    pub balls: Counts,
    /// The ball joints a tilt of which differs by more than 10 degrees when the ball is first turned a quarter
    /// about its stem, with the most one differs by, but for those set by hand.
    pub uneven: Vec<Listed>,
    /// The ball joints with a tilt under 20 degrees that do not count as catching, with the least tilt, but for
    /// those set by hand.
    pub small: Vec<Listed>,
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

/// A ball joint listed for what one of its tilts is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// What it is listed for, in degrees.
    pub degrees: i32,
}

/// A joint on the review page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Drawn {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// What it is, in words: its points, its gap and its stops or tilts.
    pub about: String,
    /// Why it is on the page.
    pub why: String,
    /// The joint at each of its stops.
    pub poses: Vec<Pose>,
    /// Whether the second half is drawn see-through, as a tire on its wheel is (PAG-1); left out when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub see_through: bool,
}

/// A joint with its second half turned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pose {
    /// How it is turned, in words.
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
    let listed = |degrees: &dyn Fn(&Ball) -> Option<i32>| -> Vec<Listed> {
        let worked_out = joints.balls.iter().filter(|ball| !ball.by_hand);
        let listed = worked_out.filter_map(|ball| {
            Some(Listed {
                parts: ball.parts.clone(),
                points: ball.points,
                degrees: degrees(ball)?,
            })
        });
        listed.collect()
    };
    let least = |ball: &Ball| match &ball.tilts {
        Limit::Tilts(tilts) => tilts.iter().min().copied(),
        Limit::Unknown(_) => None,
    };
    Ok(JointsReport {
        hinges: count(&joints.hinges),
        balls: tilts::count(&joints.balls),
        uneven: listed(&|ball| Some(ball.uneven).filter(|uneven| *uneven > UNEVEN)),
        small: listed(&|ball| least(ball).filter(|least| *least < SMALL)),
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
    let (rows, balls) = (rows(build)?, balls(build)?);
    Ok(pick(&read_list(build)?, version)
        .into_iter()
        .map(|(joint, why)| match joint {
            Joint::Hinge(hinge) => draw(hinge, why, &rows),
            Joint::Ball(ball) => draw_ball(ball, why, &balls),
        })
        .collect())
}

/// A joint of either kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Joint<'a> {
    /// A hinge joint.
    Hinge(&'a Hinge),
    /// A ball joint.
    Ball(&'a Ball),
}

impl<'a> Joint<'a> {
    /// The two parts' names, the first half's first.
    #[must_use]
    pub fn parts(self) -> &'a [String; 2] {
        match self {
            Self::Hinge(hinge) => &hinge.parts,
            Self::Ball(ball) => &ball.parts,
        }
    }

    /// What tells it from every other joint, and sorts it: its parts, its points and its gap.
    fn place(self) -> (&'a [String; 2], [usize; 2], Option<usize>) {
        match self {
            Self::Hinge(hinge) => (&hinge.parts, hinge.points, hinge.gap),
            Self::Ball(ball) => (&ball.parts, ball.points, None),
        }
    }

    fn has_stops(self) -> bool {
        match self {
            Self::Hinge(hinge) => hinge.ways().any(|(_, stops)| stops.kind() == "stops"),
            Self::Ball(ball) => ball.tilts.kind() == "stops",
        }
    }
}

/// The joints of `joints` the review page of release `version` draws, each with why.
#[must_use]
pub fn pick<'a>(joints: &'a Joints, version: &str) -> Vec<(Joint<'a>, &'static str)> {
    let all = || {
        let hinges = joints.hinges.iter().map(Joint::Hinge);
        hinges.chain(joints.balls.iter().map(Joint::Ball))
    };
    let known = |joint: &Joint| joints.by_hand.checks.iter().any(|check| check.parts == *joint.parts());
    let others: BTreeMap<String, Joint> = all()
        .filter(|joint| !known(joint) && joint.has_stops())
        .map(|joint| {
            let (parts, points, gap) = joint.place();
            (format!("{parts:?} {points:?} {gap:?}"), joint)
        })
        .collect();
    let names: Vec<String> = others.keys().cloned().collect();
    let mut picked: Vec<Joint> = at_random(version, RANDOM, &names, JOINTS)
        .into_iter()
        .map(|name| others[name])
        .collect();
    picked.sort_by_key(|joint| joint.place());
    all()
        .filter(known)
        .map(|joint| (joint, KNOWN))
        .chain(picked.into_iter().map(|joint| (joint, RANDOM)))
        .collect()
}

/// The label of a pose of a joint with no stop `at` some place, with what is known of it.
fn unstopped(kind: &str, at: &str) -> String {
    let known = if kind == "free" { "turns freely" } else { kind };
    format!("{known} (drawn at {at})")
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
            let angles: Vec<(i32, String)> = match stops {
                Stops::Free(ranges) if stops.kind() == "stops" => {
                    let ends = ranges.iter().flatten();
                    ends.map(|angle| (*angle, format!("{angle}°"))).collect()
                }
                _ => vec![(0, unstopped(stops.kind(), "0°"))],
            };
            poses.extend(angles.into_iter().map(|(angle, label)| {
                let Placement { position, rotation } =
                    hinge::place((first, first.middle), (second, second.place(offset)), way, angle);
                Pose {
                    label: format!("{}, {label}", way.name()),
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
        see_through: false,
    }
}

/// `joint` at each of its 16 tilts that is a stop, or at the start when it has none. `balls` gives its parts'
/// ball points; a joint whose points they lack, or a point of which has no `out`, has no poses.
#[must_use]
pub fn draw_ball(joint: &Ball, why: &str, balls: &BTreeMap<String, Vec<BallPoint>>) -> Drawn {
    let point = |half: usize| {
        let points = balls.get(&joint.parts[half]).into_iter().flatten();
        points.into_iter().find(|ball| ball.point == joint.points[half])
    };
    let tilts: Vec<(usize, i32, String)> = match &joint.tilts {
        Limit::Tilts(tilts) if joint.tilts.kind() == "stops" => {
            let stops = tilts.iter().enumerate().filter(|(_, tilt)| **tilt < FREE);
            stops
                .map(|(direction, tilt)| (direction, *tilt, format!("direction {direction}, {tilt}°")))
                .collect()
        }
        _ => vec![(0, 0, unstopped(joint.tilts.kind(), "the start"))],
    };
    let pose = |(direction, tilt, label)| {
        let Placement { position, rotation } = place(point(0)?, point(1)?, false, direction, tilt)?;
        Some(Pose {
            label,
            position,
            rotation,
        })
    };
    Drawn {
        parts: joint.parts.clone(),
        about: format!(
            "Points {} and {}, a ball in its socket. Tilts from direction 0 on: {}.",
            joint.points[0],
            joint.points[1],
            joint.tilts.in_words()
        ),
        why: why.to_owned(),
        poses: tilts.into_iter().filter_map(pose).collect(),
        see_through: false,
    }
}
