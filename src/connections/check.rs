//! CHK-4: connection points lie on their parts. A point that fails is reported, never withheld.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::ldraw::file::Point;
use crate::ldraw::resolve::Triangle;

/// How far past the part's bounding box a point may be, in LDU (CHK-4).
pub const BOX_MARGIN: f64 = 1.0;

/// How far from the part's surface a point may be, in LDU (CHK-4).
pub const SURFACE_DISTANCE: f64 = 8.0;

/// A point that is not on its part: its place in the part's list, from 0, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OffPart {
    /// The point's place in the part's list.
    pub point: usize,
    /// Why it is off the part.
    pub reason: String,
}

/// The points, by their positions, that are not on the part the triangles draw: each must be inside
/// the triangles' bounding box grown by `BOX_MARGIN`, and within `SURFACE_DISTANCE` of a triangle.
#[must_use]
pub fn off_part(triangles: &[Triangle], positions: &[Point]) -> Vec<OffPart> {
    off_part_but(triangles, positions, |_| false)
}

/// As [`off_part`], but a point whose place in the list `in_the_open` holds is tested only against the box:
/// it stands in the empty middle of its part (CHE-3).
#[must_use]
pub fn off_part_but(triangles: &[Triangle], positions: &[Point], in_the_open: impl Fn(usize) -> bool) -> Vec<OffPart> {
    let off = |point: usize, reason: &str| OffPart {
        point,
        reason: reason.to_owned(),
    };
    let Some((low, high)) = bounds(triangles) else {
        return (0..positions.len())
            .map(|point| off(point, "the part has no triangles"))
            .collect();
    };
    let cells = Cells::new(triangles, positions);
    let mut found = Vec::new();
    for (index, p) in positions.iter().enumerate() {
        if (0..3).any(|axis| p[axis] < low[axis] - BOX_MARGIN || p[axis] > high[axis] + BOX_MARGIN) {
            found.push(off(index, "outside the part's bounding box grown by 1 LDU"));
        } else if !in_the_open(index) && !cells.near(triangles, p) {
            found.push(off(index, "more than 8 LDU from the part's surface"));
        }
    }
    found
}

fn bounds(triangles: &[Triangle]) -> Option<(Point, Point)> {
    let mut corners = triangles.iter().flat_map(|triangle| triangle.corners);
    let first = corners.next()?;
    Some(corners.fold((first, first), |(low, high), corner| {
        (
            [0, 1, 2].map(|axis| low[axis].min(corner[axis])),
            [0, 1, 2].map(|axis| high[axis].max(corner[axis])),
        )
    }))
}

/// The triangles by the cubes of side `SURFACE_DISTANCE` they come within `SURFACE_DISTANCE` of, so a
/// point is tested only against the triangles of its own cube. A triangle whose cubes outnumber the
/// points' cubes is entered only in those, so one large triangle costs no more than the points do.
struct Cells(HashMap<[i64; 3], Vec<usize>>);

impl Cells {
    fn new(triangles: &[Triangle], positions: &[Point]) -> Self {
        let wanted: HashSet<[i64; 3]> = positions.iter().map(|point| point.map(cell)).collect();
        let limit = i128::try_from(wanted.len()).unwrap_or(i128::MAX);
        let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (index, triangle) in triangles.iter().enumerate() {
            let (low, high) = bounds(std::slice::from_ref(triangle)).expect("a triangle has corners");
            let from = low.map(|value| cell(value - SURFACE_DISTANCE));
            let to = high.map(|value| cell(value + SURFACE_DISTANCE));
            let size = (0..3)
                .map(|axis| i128::from(to[axis]) - i128::from(from[axis]) + 1)
                .fold(1, i128::saturating_mul);
            if size > limit {
                let within = |key: &&[i64; 3]| (0..3).all(|axis| from[axis] <= key[axis] && key[axis] <= to[axis]);
                for key in wanted.iter().filter(within) {
                    cells.entry(*key).or_default().push(index);
                }
                continue;
            }
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        cells.entry([x, y, z]).or_default().push(index);
                    }
                }
            }
        }
        Self(cells)
    }

    fn near(&self, triangles: &[Triangle], point: &Point) -> bool {
        self.0.get(&point.map(cell)).is_some_and(|indices| {
            indices
                .iter()
                .any(|&index| distance_squared(point, &triangles[index].corners) <= SURFACE_DISTANCE * SURFACE_DISTANCE)
        })
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a part's coordinates are far inside i64's range"
)]
fn cell(value: f64) -> i64 {
    (value / SURFACE_DISTANCE).floor() as i64
}

/// The squared distance from a point to the nearest point of a triangle.
fn distance_squared(point: &Point, [a, b, c]: &[Point; 3]) -> f64 {
    let sub = |u: &Point, v: &Point| [u[0] - v[0], u[1] - v[1], u[2] - v[2]];
    let dot = |u: &Point, v: &Point| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let at = |s: f64, u: &Point, t: f64, v: &Point| {
        [
            a[0] + s * u[0] + t * v[0],
            a[1] + s * u[1] + t * v[1],
            a[2] + s * u[2] + t * v[2],
        ]
    };
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(point, a));
    let (d1, d2) = (dot(&ab, &ap), dot(&ac, &ap));
    let nearest = if d1 <= 0.0 && d2 <= 0.0 {
        *a
    } else {
        let bp = sub(point, b);
        let (d3, d4) = (dot(&ab, &bp), dot(&ac, &bp));
        let cp = sub(point, c);
        let (d5, d6) = (dot(&ab, &cp), dot(&ac, &cp));
        let vc = d1 * d4 - d3 * d2;
        let vb = d5 * d2 - d1 * d6;
        let va = d3 * d6 - d5 * d4;
        if d3 >= 0.0 && d4 <= d3 {
            *b
        } else if d6 >= 0.0 && d5 <= d6 {
            *c
        } else if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            at(d1 / (d1 - d3), &ab, 0.0, &ac)
        } else if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            at(0.0, &ab, d2 / (d2 - d6), &ac)
        } else if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            let share = (d4 - d3) / ((d4 - d3) + (d5 - d6));
            let bc = sub(c, b);
            [b[0] + share * bc[0], b[1] + share * bc[1], b[2] + share * bc[2]]
        } else {
            let sum = va + vb + vc;
            if sum == 0.0 {
                *a
            } else {
                at(vb / sum, &ab, vc / sum, &ac)
            }
        }
    };
    let gap = sub(point, &nearest);
    dot(&gap, &gap)
}
