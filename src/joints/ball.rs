//! Ball points, read from a part's connection points: what one must share with another to pair with it
//! (JNT-2, JNT-4, JNT-5), and the directions its joint's tilts are measured from (JNT-3).

use crate::connections::convert::Written;
use crate::joints::row::{SAME_LENGTH, SAME_PLACE, cross, distance};
use crate::ldraw::file::Point;

/// The type of a ball or a socket's connection point.
pub(crate) const BALL: &str = "gen";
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
            group: value("group"),
        })
    }

    /// Whether the two points have the same size, and the same group or both none.
    #[must_use]
    pub fn mates(&self, other: &Self) -> bool {
        self.group == other.group && (self.radius - other.radius).abs() <= SAME_LENGTH
    }

    /// Whether the two points, of one part, are at one place (JNT-4, JNT-5).
    #[must_use]
    pub fn meets(&self, other: &Self) -> bool {
        distance(&self.position, &other.position) <= SAME_PLACE
    }
}
