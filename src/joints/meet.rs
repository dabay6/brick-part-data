//! Whether the two halves of a joint, put together one way, go deeper into each other than the allowance
//! (STP-2).

use crate::grids::overlap::Placement;
use crate::joints::half::{Half, PER_LDU, cube, to_f64};
use crate::joints::row::along;
use crate::ldraw::file::Point;

/// Where the second half is, in the first half's coordinates, when three directions square to each other and
/// a place of the one are at those of the other: `first` gives them in the first half's coordinates, and
/// `second` in the second's.
pub(crate) fn placed(first: (&[Point; 3], &Point), second: (&[Point; 3], &Point)) -> Placement {
    let mut rotation = [0.0; 9];
    for row in 0..3 {
        for column in 0..3 {
            rotation[3 * row + column] = (0..3).map(|axis| first.0[axis][row] * second.0[axis][column]).sum();
        }
    }
    let moved = apply(&rotation, &[0.0; 3], second.1);
    Placement {
        position: along(first.1, &moved, -1.0),
        rotation,
    }
}

/// `place` turned by `rotation`, row by row, then moved by `position`.
fn apply(rotation: &[f64; 9], position: &Point, place: &Point) -> Point {
    [0, 1, 2].map(|row| {
        rotation[3 * row] * place[0]
            + rotation[3 * row + 1] * place[1]
            + rotation[3 * row + 2] * place[2]
            + position[row]
    })
}

/// The placement that undoes `placement`.
fn undo(placement: &Placement) -> Placement {
    let r = &placement.rotation;
    let rotation = [r[0], r[3], r[6], r[1], r[4], r[7], r[2], r[5], r[8]];
    Placement {
        position: apply(&rotation, &[0.0; 3], &placement.position).map(|value| -value),
        rotation,
    }
}

/// Finds whether an outer cube of one half is at a deep cube of another. It looks first at the cube it
/// last found, since the halves mostly still meet there a degree on.
struct Finder<'a> {
    half: &'a Half,
    last: Option<[i64; 3]>,
}

impl Finder<'_> {
    fn meets(&mut self, other: &Half, placement: &Placement) -> bool {
        let moved = placement.position.map(|value| value * f64::from(PER_LDU));
        let to = |place: &Point| apply(&placement.rotation, &moved, place).map(cube);
        if !self.last.is_some_and(|at| other.is_deep(to(&at.map(to_f64)))) {
            self.last = self.half.find_outer(other, to);
        }
        self.last.is_some()
    }
}

/// The two halves of a joint, as it is turned.
pub(crate) struct Halves<'a> {
    of_first: Finder<'a>,
    of_second: Finder<'a>,
}

impl<'a> Halves<'a> {
    pub(crate) fn new(first: &'a Half, second: &'a Half) -> Self {
        Self {
            of_first: Finder {
                half: first,
                last: None,
            },
            of_second: Finder {
                half: second,
                last: None,
            },
        }
    }

    /// Whether the halves meet when the second is at `placement` in the first's coordinates.
    pub(crate) fn meet(&mut self, placement: &Placement) -> bool {
        self.of_second.meets(self.of_first.half, placement)
            || self.of_first.meets(self.of_second.half, &undo(placement))
    }
}
