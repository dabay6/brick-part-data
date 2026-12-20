//! One half of a joint as a solid: the part filled in with cubes of 0.125 LDU, near enough its joint
//! for the other half to reach, and the cubes deeper in it than the allowance (STP-2).

use rayon::prelude::*;

use crate::grids::fill::{Filled, Grid};
use crate::joints::row::{Row, along, dot};
use crate::ldraw::file::Point;

/// How many cubes of STP-2's solid there are to the LDU.
pub const PER_LDU: u32 = 8;
/// How far from the joint, in LDU, the solid grid is compared with the solid (STP-6).
const NEAR: f64 = 10.0;

/// How far `place` is along the line through `middle`, and out from it.
fn from_line(place: &Point, middle: &Point, line: &Point) -> (f64, f64) {
    let apart = along(place, middle, -1.0);
    let far = dot(&apart, line);
    (far, (dot(&apart, &apart) - far * far).max(0.0).sqrt())
}

/// How many cubes there are along each side of a block of them.
const BLOCK: usize = 8;

/// Which cubes of a block are in a set: a word for each z, in it a bit for each x, then y.
type Block = [u64; BLOCK];

/// A part's cubes deeper than the allowance. A cube is at `at` when its center is at `at / PER_LDU` in
/// the part's coordinates. They are kept in blocks, the empty and the full ones once each, since a big
/// part's cubes would not all fit in memory.
#[derive(Clone, Debug)]
pub struct Half {
    low: [i64; 3],
    /// How many blocks there are along each axis.
    size: [usize; 3],
    /// Which of `blocks` is at each place, x fastest, then y, then z.
    places: Vec<u32>,
    blocks: Vec<Block>,
    /// Whether each place, or one beside it, has a deep cube.
    near: Vec<bool>,
    /// The lowest cube of each block with outer cubes, and which of its cubes those are.
    outer: Vec<([i64; 3], Block)>,
}

impl Half {
    /// The cubes of `filled` deeper than `allowance`, in LDU.
    pub(crate) fn new(filled: &Filled, allowance: f64) -> Self {
        let deep = Cubes::of(filled).within(&shallow(allowance));
        let inner = deep.within(&beside([0; 3]));
        let size = [deep.words * 64 / BLOCK, deep.rows[0] / BLOCK, deep.rows[1] / BLOCK];
        let mut half = Self {
            low: deep.low,
            size,
            places: Vec::with_capacity(size.iter().product()),
            blocks: vec![[0; BLOCK], [u64::MAX; BLOCK]],
            near: vec![false; size.iter().product()],
            outer: Vec::new(),
        };
        each([0; 3], size.map(|size| to_i64(size) - 1), |place| {
            let [x, y, z] = place.map(|value| usize::try_from(value).expect("a place is never negative"));
            let block = deep.block([x, y, z]);
            let known = half.blocks[..2].iter().position(|known| *known == block);
            let known = known.unwrap_or_else(|| {
                half.blocks.push(block);
                half.blocks.len() - 1
            });
            half.places
                .push(u32::try_from(known).expect("a part has fewer blocks than cubes"));
            if known == 0 {
                return;
            }
            // The margin round the cubes is a block wide, so a block with any has one on every side.
            for z in z - 1..=z + 1 {
                for y in y - 1..=y + 1 {
                    let start = (z * size[1] + y) * size[0] + x;
                    half.near[start - 1..=start + 1].fill(true);
                }
            }
            let mut outer = block;
            for (outer, inner) in outer.iter_mut().zip(inner.block([x, y, z])) {
                *outer &= !inner;
            }
            if outer != [0; BLOCK] {
                let start = [0, 1, 2].map(|axis| deep.low[axis] + place[axis] * to_i64(BLOCK));
                half.outer.push((start, outer));
            }
        });
        half.blocks.shrink_to_fit();
        half.outer.shrink_to_fit();
        half
    }

    /// Whether the cube at `at` is deeper than the allowance.
    #[must_use]
    pub fn is_deep(&self, at: [i64; 3]) -> bool {
        self.place(at)
            .is_some_and(|(place, [x, y, z])| self.blocks[to_usize(self.places[place])][z] >> (y * BLOCK + x) & 1 == 1)
    }

    /// Whether there may be a deep cube within a block's length of `at`.
    #[must_use]
    pub fn is_near(&self, at: [i64; 3]) -> bool {
        self.place(at).is_some_and(|(place, _)| self.near[place])
    }

    /// Which block the cube at `at` is in, and where in it.
    fn place(&self, at: [i64; 3]) -> Option<(usize, [usize; 3])> {
        let mut place = 0;
        let mut within = [0; 3];
        for axis in (0..3).rev() {
            let offset = usize::try_from(at[axis] - self.low[axis]).ok()?;
            if offset / BLOCK >= self.size[axis] {
                return None;
            }
            place = place * self.size[axis] + offset / BLOCK;
            within[axis] = offset % BLOCK;
        }
        Some((place, within))
    }

    /// The first of its outer cubes `meets` holds for, looking only in the blocks whose middle, in cubes,
    /// `near` holds for: its deep cubes that share a face with one that is
    /// not, which are the first to meet another half.
    pub fn find_outer(&self, near: impl Fn([f64; 3]) -> bool, meets: impl Fn([i64; 3]) -> bool) -> Option<[i64; 3]> {
        self.outer.iter().find_map(|(start, block)| {
            if !near(start.map(|value| to_f64(value) + 3.5)) {
                return None;
            }
            block.iter().zip(0..).find_map(|(word, z)| {
                let mut left = *word;
                while left != 0 {
                    let bit = i64::from(left.trailing_zeros());
                    let at = [
                        start[0] + bit % to_i64(BLOCK),
                        start[1] + bit / to_i64(BLOCK),
                        start[2] + z,
                    ];
                    if meets(at) {
                        return Some(at);
                    }
                    left &= left - 1;
                }
                None
            })
        })
    }
}

/// A box of cubes, a bit each, with a margin of a block or more with none in it all round.
struct Cubes {
    low: [i64; 3],
    /// How many words a row along x takes.
    words: usize,
    /// How many rows there are along y and z, each a whole number of blocks.
    rows: [usize; 2],
    bits: Vec<u64>,
}

impl Cubes {
    /// The solid cubes of `filled`.
    fn of(filled: &Filled) -> Self {
        let (low, high) = filled.bounds();
        let size = [0, 1, 2].map(|axis| {
            usize::try_from(high[axis] - low[axis] + 1).expect("a box's highest cube is not below its lowest")
                + 2 * BLOCK
        });
        let mut cubes = Self {
            low: low.map(|value| value - to_i64(BLOCK)),
            words: size[0].div_ceil(64),
            rows: [size[1], size[2]].map(|size| size.next_multiple_of(BLOCK)),
            bits: Vec::new(),
        };
        cubes.bits = vec![0; cubes.words * cubes.rows[0] * cubes.rows[1]];
        for (z, at_z) in (low[2]..=high[2]).zip(BLOCK..) {
            for (y, at_y) in (low[1]..=high[1]).zip(BLOCK..) {
                let start = cubes.start(at_y, at_z);
                for (solid, x) in filled.row(y, z).zip(BLOCK..) {
                    cubes.bits[start + x / 64] |= u64::from(solid) << (x % 64);
                }
            }
        }
        cubes
    }

    /// Where the row at `y` and `z` starts in the bits.
    fn start(&self, y: usize, z: usize) -> usize {
        (z * self.rows[0] + y) * self.words
    }

    /// Those of the cubes for which the cube at every one of `offsets` from them is in the box too.
    fn within(&self, offsets: &[[i64; 3]]) -> Self {
        let moved = |at: usize, by: i64| at.checked_add_signed(isize::try_from(by).expect("an offset is small"));
        let mut bits = self.bits.clone();
        bits.par_chunks_mut(self.words).enumerate().for_each(|(row, kept)| {
            if kept.iter().all(|word| *word == 0) {
                return;
            }
            let (y, z) = (row % self.rows[0], row / self.rows[0]);
            for [x, by_y, by_z] in offsets {
                let (Some(y), Some(z)) = (moved(y, *by_y), moved(z, *by_z)) else {
                    continue;
                };
                let start = self.start(y, z);
                let other = &self.bits[start..start + self.words];
                let by = x.unsigned_abs();
                for (at, word) in kept.iter_mut().enumerate() {
                    let beside = if *x < 0 { at.checked_sub(1) } else { Some(at + 1) };
                    let beside = beside.and_then(|beside| other.get(beside)).copied().unwrap_or(0);
                    *word &= match x.signum() {
                        0 => other[at],
                        1 => other[at] >> by | beside << (64 - by),
                        _ => other[at] << by | beside >> (64 - by),
                    };
                }
            }
        });
        Self { bits, ..*self }
    }

    /// The block at `place`, counted in blocks.
    fn block(&self, [x, y, z]: [usize; 3]) -> Block {
        let mut block = [0; BLOCK];
        for (at_z, word) in block.iter_mut().enumerate() {
            for at_y in 0..BLOCK {
                let bits = self.bits[self.start(y * BLOCK + at_y, z * BLOCK + at_z) + x * BLOCK / 64];
                *word |= (bits >> (x * BLOCK % 64) & 0xFF) << (at_y * BLOCK);
            }
        }
        block
    }
}

/// Whether more than a tenth of the cubes of `grid`, the part's solid grid, within `NEAR` of the line
/// of `row` along the row are not solid in `filled`: the drawn shape has a gap there, and filled in
/// hollow (STP-6).
pub(crate) fn hollow(filled: &Filled, grid: &Grid, row: &Row) -> bool {
    let (mut near, mut missing) = (0_u64, 0_u64);
    for cube in grid.cubes() {
        let (along, out) = from_line(&cube.map(f64::from), &row.middle, &row.axes[1]);
        let past = (along.abs() - row.length() / 2.0).max(0.0);
        if past * past + out * out <= NEAR * NEAR {
            near += 1;
            missing += u64::from(!filled.solid(cube.map(|value| i64::from(value) * i64::from(PER_LDU))));
        }
    }
    missing * 10 > near
}

/// The offsets, in cubes, from an empty cube to every cube it keeps from being deeper than `allowance`:
/// those whose center is within the allowance and one cube of its own.
fn shallow(allowance: f64) -> Vec<[i64; 3]> {
    let farthest = allowance * f64::from(PER_LDU) + 1.0;
    let most = cube(farthest.floor());
    let mut offsets = Vec::new();
    each([-most; 3], [most; 3], |offset| {
        let place = offset.map(to_f64);
        if dot(&place, &place).sqrt() <= farthest {
            offsets.push(offset);
        }
    });
    offsets
}

/// Calls `f` with every cube from `low` to `high`, x fastest, then y, then z.
pub(crate) fn each(low: [i64; 3], high: [i64; 3], mut f: impl FnMut([i64; 3])) {
    for z in low[2]..=high[2] {
        for y in low[1]..=high[1] {
            for x in low[0]..=high[0] {
                f([x, y, z]);
            }
        }
    }
}

/// The six cubes that share a face with the one at `at`.
fn beside(at: [i64; 3]) -> [[i64; 3]; 6] {
    let [x, y, z] = at;
    [
        [x - 1, y, z],
        [x + 1, y, z],
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
    ]
}

/// The cube whose center is nearest `value`, in cubes.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a part that could be filled in is far smaller than i64's range"
)]
pub(crate) fn cube(value: f64) -> i64 {
    value.round() as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a part that could be filled in has its cubes far inside f64's exact range"
)]
pub(crate) fn to_f64(value: i64) -> f64 {
    value as f64
}

fn to_i64(value: usize) -> i64 {
    i64::try_from(value).expect("a part that could be filled in is far smaller than i64's range")
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("a u32 fits in usize")
}
