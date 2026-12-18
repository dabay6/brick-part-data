//! Whether two placed parts' solid grids share a cube. Only placements that line up the two grids
//! cube for cube are compared: one part turned from the other by quarter turns, and moved by whole LDU
//! in its axes, so "share a cube" needs no further rule (CHK-6, CHK-7).

use serde::{Deserialize, Serialize};

use crate::grids::fill::Grid;
use crate::ldraw::file::Point;

/// How far an entry of the relative rotation may be from 0, 1 or -1 for the grids to line up.
pub const TURN_TOLERANCE: f64 = 0.001;
/// How far the relative position may be from whole LDU for the grids to line up.
pub const SHIFT_TOLERANCE: f64 = 0.01;

/// Where a part is placed: its position in LDU, and its rotation, row by row, as an LDraw reference
/// gives them. A point `p` of the part is at `rotation * p + position`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    /// The part's origin.
    pub position: Point,
    /// The part's rotation, row by row.
    pub rotation: [f64; 9],
}

/// How the cubes of a part B fall on the cubes of a part A: the cube at `p` in B's coordinates is
/// the cube at `turn * p + shift` in A's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aligned {
    /// The rotation from B's axes to A's, row by row, each entry 0, 1 or -1.
    pub turn: [i32; 9],
    /// B's origin in A's coordinates.
    pub shift: [i32; 3],
}

/// How B's cubes fall on A's, when A is placed at `a` and B at `b`, or `None` when the two grids do
/// not line up: an entry of A's rotation undone and B's applied is more than `TURN_TOLERANCE` from
/// 0, 1 or -1, the entries so rounded are not a combination of quarter turns (one 1 or -1 in each
/// row and column) or A's rotation undone and its own applied is not the identity (A is sheared or
/// scaled), or B's position less A's, turned into A's axes, is more than `SHIFT_TOLERANCE` from
/// whole LDU.
#[must_use]
pub fn align(a: &Placement, b: &Placement) -> Option<Aligned> {
    let undo = |row: usize, column: [f64; 3]| (0..3).map(|k| a.rotation[3 * k + row] * column[k]).sum::<f64>();
    let column = |matrix: &[f64; 9], c: usize| [matrix[c], matrix[3 + c], matrix[6 + c]];
    let turned = |matrix: &[f64; 9]| -> Option<[i32; 9]> {
        let mut turn = [0; 9];
        for row in 0..3 {
            for c in 0..3 {
                turn[3 * row + c] = whole(undo(row, column(matrix, c)), TURN_TOLERANCE)?;
            }
        }
        Some(turn)
    };
    let turn = turned(&b.rotation)?;
    let quarter_turns = (0..3).all(|i| {
        (0..3).map(|k| turn[3 * i + k].abs()).sum::<i32>() == 1
            && (0..3).map(|k| turn[3 * k + i].abs()).sum::<i32>() == 1
    });
    if !quarter_turns || turned(&a.rotation)? != [1, 0, 0, 0, 1, 0, 0, 0, 1] {
        return None;
    }
    let apart = [0, 1, 2].map(|axis| b.position[axis] - a.position[axis]);
    let mut shift = [0; 3];
    for (row, value) in shift.iter_mut().enumerate() {
        *value = whole(undo(row, apart), SHIFT_TOLERANCE)?;
    }
    Some(Aligned { turn, shift })
}

/// How many cubes are solid in both grids, B's placed on A's as `aligned` says.
#[must_use]
pub fn shared(a: &Grid, b: &Grid, aligned: &Aligned) -> u64 {
    let Aligned { turn, shift } = aligned;
    let moved = |p: [i32; 3]| [0, 1, 2].map(|row| (0..3).map(|k| turn[3 * row + k] * p[k]).sum::<i32>() + shift[row]);
    b.cubes().into_iter().map(|cube| u64::from(a.solid(moved(cube)))).sum()
}

/// The whole number `value` is within `tolerance` of, if any: none for a value that is not finite.
fn whole(value: f64, tolerance: f64) -> Option<i32> {
    let rounded = value.round();
    if !value.is_finite() || (value - rounded).abs() > tolerance || rounded.abs() > f64::from(i32::MAX) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the value is whole and within i32's range"
    )]
    Some(rounded as i32)
}
