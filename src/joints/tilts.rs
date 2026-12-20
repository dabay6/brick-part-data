//! Working out every ball joint of a build: which parts make one, and how far its ball can tilt in its
//! socket (STP-1, STP-5, STP-5a, STP-5b, STP-6).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::joints::ball::{BallPoint, DIRECTIONS, FREE, Tilts, place, tilts};
use crate::joints::convert::{Counts, Reason, fill_in, points};
use crate::joints::half::{Half, hollow};
use crate::joints::pairs::{BallPair, ball_pairs};
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;

/// How deep the halves of a ball joint may go into each other and not count as meeting, in LDU. The owner's
/// decision (STP-2).
const ALLOWANCE: f64 = 0.3;
/// The allowance a small tilt is worked out again at, to tell a tight stop from a ball that catches (STP-5b).
const LOOSER: f64 = 0.4;
/// The tilt, in degrees, under which a tilt is small (STP-5b).
pub const SMALL: i32 = 20;
/// The most degrees a small tilt may gain at the looser allowance and still be a stop (STP-5b).
const CATCHES: i32 = 10;
/// The tilt, in degrees, that one of the 16 must reach for the ball not to be blocked (STP-6).
const BLOCKED: i32 = 5;

/// What is known of how far a ball tilts in its socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Limit {
    /// How far it tilts in each direction, in degrees.
    Tilts(Tilts),
    /// Why that is not worked out.
    Unknown(Reason),
}

impl Limit {
    /// What is known, in words: the tilts, or the reason there are none.
    #[must_use]
    pub fn in_words(&self) -> String {
        match self {
            Self::Tilts(tilts) => {
                let tilts: Vec<String> = tilts.iter().map(ToString::to_string).collect();
                tilts.join(", ")
            }
            Self::Unknown(reason) => format!("no known tilt (`{}`)", reason.name()),
        }
    }

    /// What a count of joints files it under: `stops`, `free` when the ball never meets its socket, or the
    /// reason it is not worked out.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Tilts(tilts) if *tilts == [FREE; DIRECTIONS] => "free",
            Self::Tilts(_) => "stops",
            Self::Unknown(reason) => reason.name(),
        }
    }
}

/// A ball joint and how far its ball tilts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ball {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// Where those points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// How far the ball tilts.
    pub tilts: Limit,
    /// The most degrees a tilt differs by when the ball is first turned a quarter about its stem (STP-5a); 0
    /// when the tilts are not worked out.
    pub uneven: i32,
    /// Whether its tilts were set by hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
}

/// A part with ball points, as the other half meets it, at the allowance and at the looser one.
struct Solid {
    at: Half,
    looser: Half,
    /// Whether each of the part's ball points has no solid to trust round it.
    hollow: Vec<bool>,
}

/// The ball points of each part of the build in `build` that has a shape.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub fn balls(build: &Path) -> Result<BTreeMap<String, Vec<BallPoint>>> {
    points(build, BallPoint::read)
}

/// Works out every ball joint two of `balls`, the ball points of the build in `build`, make, sorted by its
/// parts and its points. The parts are in `library`.
///
/// # Errors
///
/// Fails when a file the other commands wrote cannot be read, or a part no longer resolves.
pub fn work_out(library: &Library, build: &Path, balls: &BTreeMap<String, Vec<BallPoint>>) -> Result<Vec<Ball>> {
    let pairs = ball_pairs(balls);
    let used = pairs
        .iter()
        .filter(|pair| {
            [&pair.ball, &pair.socket]
                .iter()
                .all(|(part, at)| balls[part][*at].axes.is_some())
        })
        .flat_map(|pair| [pair.ball.0.as_str(), pair.socket.0.as_str()])
        .collect();
    let solids = fill_in(library, build, &used, |part, filled, grid| Solid {
        at: Half::new(filled, ALLOWANCE),
        looser: Half::new(filled, LOOSER),
        hollow: balls[part]
            .iter()
            .map(|ball| hollow(filled, grid, |place| ball.is_near(place)))
            .collect(),
    })?;
    Ok(pairs.par_iter().map(|pair| joint(pair, balls, &solids)).collect())
}

fn joint(
    pair: &BallPair,
    balls: &BTreeMap<String, Vec<BallPoint>>,
    solids: &BTreeMap<&str, Result<Solid, Reason>>,
) -> Ball {
    let [ball, socket] = [&pair.ball, &pair.socket].map(|(part, at)| &balls[part][*at]);
    let solid = |(part, at): &(String, usize)| match &solids[part.as_str()] {
        Ok(solid) if solid.hollow[*at] => Err(Reason::NoSolid),
        Ok(solid) => Ok(solid),
        Err(reason) => Err(*reason),
    };
    let work_out = || -> Result<(Tilts, i32), Reason> {
        if ball.axes.is_none() || socket.axes.is_none() {
            return Err(Reason::NoDirection);
        }
        let (first, second) = (solid(&pair.ball)?, solid(&pair.socket)?);
        let turned = |halves: [&Half; 2]| {
            [false, true].map(|quarter| {
                tilts(halves[0], halves[1], |direction, angle| {
                    place(ball, socket, quarter, direction, angle).expect("both points have an `out`")
                })
            })
        };
        let larger = |[start, quarter]: [Tilts; 2]| std::array::from_fn(|at| start[at].max(quarter[at]));
        let both = turned([&first.at, &second.at]);
        let uneven = both[0].iter().zip(&both[1]).map(|(a, b)| (a - b).abs()).max();
        let tilts: Tilts = larger(both);
        if tilts.iter().all(|tilt| *tilt < BLOCKED) {
            return Err(Reason::Blocked);
        }
        if tilts.iter().any(|tilt| *tilt < SMALL) {
            let looser: Tilts = larger(turned([&first.looser, &second.looser]));
            let mut gains = tilts.iter().zip(&looser);
            if gains.any(|(tilt, looser)| *tilt < SMALL && looser - tilt > CATCHES) {
                return Err(Reason::Catches);
            }
        }
        Ok((tilts, uneven.unwrap_or(0)))
    };
    let (tilts, uneven) = match work_out() {
        Ok((tilts, uneven)) => (Limit::Tilts(tilts), uneven),
        Err(reason) => (Limit::Unknown(reason), 0),
    };
    Ball {
        parts: [pair.ball.0.clone(), pair.socket.0.clone()],
        points: [ball.point, socket.point],
        positions: [ball.position, socket.position],
        tilts,
        uneven,
        by_hand: false,
    }
}

/// Counts `balls`, by what is known of their tilts. A ball joint goes together one way.
#[must_use]
pub fn count(balls: &[Ball]) -> Counts {
    let mut counts = Counts {
        joints: balls.len(),
        ..Counts::default()
    };
    for ball in balls {
        *counts.ways.entry(ball.tilts.kind().to_owned()).or_default() += 1;
    }
    counts
}
