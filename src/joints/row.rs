//! Rows of hinge fingers, read from a part's finger points: the line each turns about, its widths, and
//! what it must share with another to pair with it (JNT-1, JNT-4, JNT-5).

use crate::connections::convert::Written;
use crate::joints::half::NEAR;
use crate::ldraw::file::Point;

/// How near, in LDU, two places count as the same one (JNT-4, JNT-5, FIL-1a).
pub const SAME_PLACE: f64 = 1.0;
/// How far the cosine between two directions may be from 1 and still count as along one line: less
/// than a degree.
const SAME_LINE: f64 = 1e-4;
/// How far two lengths may differ, in LDU, and still be the same.
pub(crate) const SAME_LENGTH: f64 = 1e-6;
/// The group of the finger points of locking hinges, whose fingers carry teeth (STP-7).
const LOCKING: &str = "lckhng";
/// How deep the halves of a hinge may go into each other and not count as meeting, in LDU. The owner's
/// decision (STP-2).
const ALLOWANCE: f64 = 0.15;
/// The same for a locking hinge, whose drawn teeth overlap between clicks. The owner's decision (STP-7).
const LOCKING_ALLOWANCE: f64 = 0.3;
/// How far a finger's width may be from that of the gap it fits, in LDU (JNT-1).
const FITS_WITHIN: f64 = 0.5;

/// A row of fingers and gaps, as one finger point of a part gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The point's place in the part's connection file, from 0.
    pub point: usize,
    /// Where the point is, in the part's coordinates.
    pub position: Point,
    /// The middle of the row.
    pub middle: Point,
    /// The point's directions x, y and z, each of length 1 and square to the others. The hinge turns
    /// about y, and the row's widths run toward -y.
    pub axes: [Point; 3],
    group: Option<String>,
    radius: Option<f64>,
    widths: Vec<f64>,
    finger_first: bool,
}

impl Row {
    /// The row the point at `point` in a part's connection file gives. `None` when it is not a finger
    /// point, or does not give its widths or which comes first, a finger or a gap.
    #[must_use]
    pub fn read(point: usize, written: &Written) -> Option<Self> {
        if written.kind != "fgr" {
            return None;
        }
        let value = |name: &str| written.values.get(name).map(|value| value.to_ascii_lowercase());
        let widths: Vec<f64> = value("seq")?
            .split_whitespace()
            .map(|width| width.parse().ok().filter(|width| *width > 0.0))
            .collect::<Option<_>>()
            .filter(|widths: &Vec<f64>| !widths.is_empty())?;
        let finger_first = match value("genderofs")?.as_str() {
            "m" => true,
            "f" => false,
            _ => return None,
        };
        let turn = &written.orientation;
        let y = unit([turn[1], turn[4], turn[7]])?;
        let x = [turn[0], turn[3], turn[6]];
        let x = unit(along(&x, &y, -dot(&x, &y)))?;
        let length: f64 = widths.iter().sum();
        let centered = value("center").as_deref() != Some("false");
        Some(Self {
            point,
            position: written.position,
            middle: if centered {
                written.position
            } else {
                along(&written.position, &y, -length / 2.0)
            },
            axes: [x, y, cross(&x, &y)],
            group: value("group"),
            radius: value("radius").and_then(|radius| radius.parse().ok()),
            widths,
            finger_first,
        })
    }

    /// How long the row is.
    #[must_use]
    pub fn length(&self) -> f64 {
        self.widths.iter().sum()
    }

    /// How deep another half may go into the row's and not count as meeting it, in LDU.
    #[must_use]
    pub fn allowance(&self) -> f64 {
        if self.locking() { LOCKING_ALLOWANCE } else { ALLOWANCE }
    }

    /// Whether the row is of a locking hinge, whose fingers carry teeth (STP-7).
    #[must_use]
    pub fn locking(&self) -> bool {
        self.group.as_deref() == Some(LOCKING)
    }

    /// Whether the row starts with a finger.
    #[must_use]
    pub fn finger_first(&self) -> bool {
        self.finger_first
    }

    /// Whether the row is one finger.
    #[must_use]
    pub fn single_finger(&self) -> bool {
        self.finger_first && self.widths.len() == 1
    }

    /// Whether the row reads the same from either end, in widths and in fingers and gaps (STP-3a).
    #[must_use]
    pub fn reads_both_ways(&self) -> bool {
        self.widths.len() % 2 == 1 && same_widths(self.widths.iter(), self.widths.iter().rev())
    }

    /// Each gap of the row, in the order of its widths: how far its middle is from the row's along y, and
    /// its width.
    #[must_use]
    pub fn gaps(&self) -> Vec<(f64, f64)> {
        let mut top = self.length() / 2.0;
        let mut gaps = Vec::new();
        for (at, width) in self.widths.iter().enumerate() {
            if (at % 2 == 0) != self.finger_first {
                gaps.push((top - width / 2.0, *width));
            }
            top -= width;
        }
        gaps
    }

    /// The gaps of the row `finger`, a single finger, fits: each one's place among the gaps.
    #[must_use]
    pub fn gaps_for(&self, finger: &Self) -> Vec<usize> {
        self.gaps()
            .iter()
            .enumerate()
            .filter(|(_, (_, width))| (width - finger.length()).abs() <= FITS_WITHIN)
            .map(|(gap, _)| gap)
            .collect()
    }

    /// The place `offset` from the row's middle along y.
    #[must_use]
    pub fn place(&self, offset: f64) -> Point {
        along(&self.middle, &self.axes[1], offset)
    }

    /// Whether `place` is within `NEAR` of the row's line, along the row (STP-6).
    pub(crate) fn is_near(&self, place: &Point) -> bool {
        let apart = along(place, &self.middle, -1.0);
        let far = dot(&apart, &self.axes[1]);
        let out = (dot(&apart, &apart) - far * far).max(0.0);
        let past = (far.abs() - self.length() / 2.0).max(0.0);
        past * past + out <= NEAR * NEAR
    }

    /// Whether the two rows have the same group and radius, or both lack one.
    #[must_use]
    pub fn mates(&self, other: &Self) -> bool {
        let radii = match (self.radius, other.radius) {
            (None, None) => true,
            (Some(a), Some(b)) => (a - b).abs() <= SAME_LENGTH,
            _ => false,
        };
        self.group == other.group && radii
    }

    /// Whether the two rows have the same widths in the same order.
    #[must_use]
    pub fn as_wide(&self, other: &Self) -> bool {
        same_widths(self.widths.iter(), other.widths.iter())
    }

    /// Whether the two rows, of one part, count as one (JNT-5).
    #[must_use]
    pub fn repeats(&self, other: &Self) -> bool {
        self.mates(other)
            && self.as_wide(other)
            && self.finger_first == other.finger_first
            && self.in_line(other)
            && distance(&self.middle, &other.middle) <= SAME_PLACE
    }

    /// Whether the two rows' y directions lie along one line, the same way or opposite ways.
    #[must_use]
    pub fn in_line(&self, other: &Self) -> bool {
        dot(&self.axes[1], &other.axes[1]).abs() >= 1.0 - SAME_LINE
    }
}

fn same_widths<'a>(a: impl ExactSizeIterator<Item = &'a f64>, mut b: impl ExactSizeIterator<Item = &'a f64>) -> bool {
    a.len() == b.len()
        && a.into_iter()
            .all(|a| b.next().is_some_and(|b| (a - b).abs() <= SAME_LENGTH))
}

/// The distance between two places.
#[must_use]
pub fn distance(a: &Point, b: &Point) -> f64 {
    let apart = along(a, b, -1.0);
    dot(&apart, &apart).sqrt()
}

pub(crate) fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `start` moved by `by` times `direction`.
pub(crate) fn along(start: &Point, direction: &Point, by: f64) -> Point {
    [0, 1, 2].map(|axis| start[axis] + direction[axis] * by)
}

pub(crate) fn cross(a: &Point, b: &Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The vector at length 1, unless it has none.
pub(crate) fn unit(vector: Point) -> Option<Point> {
    let length = dot(&vector, &vector).sqrt();
    (length > SAME_LENGTH).then(|| vector.map(|value| value / length))
}
