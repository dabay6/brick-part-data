//! Turning a hinge: how its two halves go together, the angles at which they do not meet, and the free
//! ranges those make (STP-2 to STP-4).

use serde::{Deserialize, Serialize};

use crate::grids::overlap::Placement;
use crate::joints::half::Half;
use crate::joints::meet::{Halves, placed};
use crate::joints::row::{Row, cross};
use crate::ldraw::file::Point;

/// The whole degrees of a turn.
const TURN: i32 = 360;
/// A value for each whole degree of a turn, from -180 on.
pub type Degrees = [bool; 360];
/// The widest stretch, in degrees, free or not, that is tidied away (STP-4).
const NARROW: i32 = 6;
/// How near a right angle an end is set to it, in degrees. The owner's decision (STP-4).
const SQUARE_WITHIN: i32 = 3;

/// How the two halves go together (STP-3a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Their y directions the same way.
    Same,
    /// Their y directions opposite ways.
    Opposite,
}

impl Way {
    /// Its name, as a release gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Opposite => "opposite",
        }
    }
}

/// Where the second half is, in the first half's coordinates, when its joint's place `second_at` is at
/// the first's, `first_at`, and it is turned to `angle`, in degrees (STP-3).
#[must_use]
pub fn place(first: (&Row, Point), second: (&Row, Point), way: Way, angle: i32) -> Placement {
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    let [x, y, z] = &first.0.axes;
    let turned_x = [0, 1, 2].map(|axis| cos * x[axis] - sin * z[axis]);
    let turned_y = match way {
        Way::Same => *y,
        Way::Opposite => y.map(|value| -value),
    };
    let turned = [turned_x, turned_y, cross(&turned_x, &turned_y)];
    placed((&turned, &first.1), (&second.0.axes, &second.1))
}

/// At which whole degrees, from -180 to 179, the halves do not meet. `place` says where the second half
/// is in the first's coordinates at each.
#[must_use]
pub fn free(first: &Half, second: &Half, place: impl Fn(i32) -> Placement) -> Degrees {
    let mut halves = Halves::new(first, second);
    let mut free = [false; 360];
    for (angle, free) in (-TURN / 2..).zip(&mut free) {
        *free = !halves.meet(&place(angle));
    }
    free
}

/// The free ranges of a hinge that is free at the whole degrees `free` gives, from -180 on, tidied: each
/// from its first degree to its last, sorted, or 0 to 360 alone when the hinge never stops (STP-3,
/// STP-4).
#[must_use]
pub fn ranges(free: &Degrees) -> Vec<[i32; 2]> {
    // Two ends 6 degrees apart have 5 degrees between them that are not free.
    let joined = without_runs(free, false, NARROW - 1);
    let kept = without_runs(&joined, true, NARROW + 1);
    if !kept.contains(&false) {
        return vec![[0, TURN]];
    }
    let mut ranges: Vec<[i32; 2]> = runs(&kept, true)
        .into_iter()
        .map(|(start, length)| {
            let [start, end] = [start, start + length - 1].map(square);
            if start >= TURN / 2 {
                [start - TURN, end - TURN]
            } else {
                [start, end]
            }
        })
        .collect();
    ranges.sort_unstable();
    ranges
}

/// `angle`, or the right angle it is near (STP-4).
fn square(angle: i32) -> i32 {
    let near = (angle + TURN / 8).div_euclid(TURN / 4) * (TURN / 4);
    if (angle - near).abs() <= SQUARE_WITHIN {
        near
    } else {
        angle
    }
}

/// `free` with every run of `value` that is at most `most` degrees long turned into the other.
fn without_runs(free: &Degrees, value: bool, most: i32) -> Degrees {
    let mut changed = *free;
    for (start, length) in runs(free, value) {
        if length <= most {
            for angle in start..start + length {
                changed[place_of(angle)] = !value;
            }
        }
    }
    changed
}

/// Each run of `value` round the circle: its first degree, from -180 to 179, and how many it has. None
/// when the whole circle is one.
fn runs(free: &Degrees, value: bool) -> Vec<(i32, i32)> {
    let at = |angle: i32| free[place_of(angle)] == value;
    (-TURN / 2..TURN / 2)
        .filter(|angle| at(*angle) && !at(angle - 1))
        .map(|start| {
            let end = (start..start + TURN).find(|angle| !at(*angle)).unwrap_or(start + TURN);
            (start, end - start)
        })
        .collect()
}

/// The place of `angle` in a list of the whole degrees from -180 on.
fn place_of(angle: i32) -> usize {
    usize::try_from((angle + TURN / 2).rem_euclid(TURN)).expect("a remainder is never negative")
}
