//! Ball points, read from a part's connection points: what one must share with another to pair with it
//! (JNT-2, JNT-4, JNT-5), and the directions its joint's tilts are measured from (JNT-3).

use crate::connections::convert::Written;
use crate::grids::overlap::Placement;
use crate::joints::half::{Half, NEAR};
use crate::joints::meet::{Halves, placed};
use crate::joints::row::{SAME_LENGTH, SAME_PLACE, along, cross, distance, dot};
use crate::ldraw::file::Point;

/// The type of a ball or a socket's connection point.
pub(crate) const BALL: &str = "gen";
/// How many directions round its socket a ball's tilt is worked out in (STP-5).
pub const DIRECTIONS: usize = 16;
/// The most a tilt can be, in degrees: the ball never meets its socket that way.
pub const FREE: i32 = 180;
/// How far a ball can tilt in each direction, in whole degrees.
pub type Tilts = [i32; DIRECTIONS];

/// A ball or a socket that turns freely, as one connection point of a part gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct BallPoint {
    /// The point's place in the part's connection file, from 0.
    pub point: usize,
    /// The ball's center, in the part's coordinates.
    pub position: Point,
    /// The ball's radius, in LDU.
    pub radius: f64,
    /// Whether it is a ball, not a socket.
    pub is_ball: bool,
    /// Its `out`, its `up`, and the direction square to both, `out` turned onto `up` by the right-hand rule;
    /// none when its shape gives no `out`.
    pub axes: Option<[Point; 3]>,
    /// Whether its `out` was set by hand.
    pub out_by_hand: bool,
    group: Option<String>,
}

impl BallPoint {
    /// The ball or socket the point at `point` in a part's connection file gives. `None` when it is
    /// neither, or is not marked to turn freely.
    #[must_use]
    pub fn read(point: usize, written: &Written) -> Option<Self> {
        let value = |name: &str| written.values.get(name).map(|value| value.to_ascii_lowercase());
        if written.kind != BALL || value("placement")? != "free" {
            return None;
        }
        let bounding = value("bounding")?;
        let radius = match bounding.split_whitespace().collect::<Vec<_>>()[..] {
            ["sph", radius] => radius.parse().ok().filter(|radius| *radius > 0.0)?,
            _ => return None,
        };
        let is_ball = match value("gender").as_deref() {
            // LDCad's documentation gives `M` as the default.
            None | Some("m") => true,
            Some("f") => false,
            Some(_) => return None,
        };
        Some(Self {
            point,
            position: written.position,
            radius,
            is_ball,
            axes: written.out.zip(written.up).map(|(out, up)| [out, up, cross(&out, &up)]),
            out_by_hand: written.out_by_hand,
            group: value("group"),
        })
    }

    /// Whether the two points have the same size, and the same group or both none.
    #[must_use]
    pub fn mates(&self, other: &Self) -> bool {
        self.group == other.group && (self.radius - other.radius).abs() <= SAME_LENGTH
    }

    /// Whether `place` is within `NEAR` of the center (STP-6).
    pub(crate) fn is_near(&self, place: &Point) -> bool {
        distance(&self.position, place) <= NEAR
    }

    /// Whether the two points, of one part, are at one place (JNT-4, JNT-5).
    #[must_use]
    pub fn meets(&self, other: &Self) -> bool {
        distance(&self.position, &other.position) <= SAME_PLACE
    }
}

/// Where the socket is, in the ball's part's coordinates, with the ball tilted by `angle` degrees in
/// `direction` from the start, where the two points' `out` and `up` are the same way; with `quarter`, the
/// ball is first turned a quarter about its `out` (STP-5, STP-5a). `None` when either point has no `out`.
#[must_use]
pub fn place(ball: &BallPoint, socket: &BallPoint, quarter: bool, direction: usize, angle: i32) -> Option<Placement> {
    let [out, up, side] = &socket.axes?;
    let part = u32::try_from(direction).map_or(0.0, f64::from) / 16.0;
    let (sin, cos) = (std::f64::consts::TAU * part).sin_cos();
    let toward = along(&up.map(|value| value * cos), side, sin);
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    // Turns what is along `out` toward `toward`, and leaves what is square to both.
    let tilt = |way: &Point| {
        let (ahead, aside) = (dot(way, out), dot(way, &toward));
        let turned = along(way, out, ahead * (cos - 1.0) - aside * sin);
        along(&turned, &toward, aside * (cos - 1.0) + ahead * sin)
    };
    let axes = if quarter {
        [*out, *side, up.map(|value| -value)]
    } else {
        [*out, *up, *side]
    };
    Some(placed(
        (&ball.axes?, &ball.position),
        (&axes.map(|way| tilt(&way)), &socket.position),
    ))
}

/// How far the ball can tilt in each direction before the two halves meet, trying every degree (STP-2). `place`
/// says where the socket is in the ball's part's coordinates for a direction and an angle.
#[must_use]
pub fn tilts(ball: &Half, socket: &Half, place: impl Fn(usize, i32) -> Placement) -> Tilts {
    let mut halves = Halves::new(ball, socket);
    std::array::from_fn(|direction| {
        let free = (0..=FREE).take_while(|angle| !halves.meet(&place(direction, *angle)));
        free.last().unwrap_or(0)
    })
}
