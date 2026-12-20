//! One half of a joint as a solid: the part filled in with cubes of 0.125 LDU, near enough its joint
//! for the other half to reach, and the cubes deeper in it than the allowance (STP-2).

use std::collections::BTreeMap;

use rayon::prelude::*;

use crate::grids::fill::{Filled, Grid};
use crate::joints::row::dot;
use crate::ldraw::file::Point;

/// How many cubes of STP-2's solid there are to the LDU.
pub const PER_LDU: u32 = 8;
/// How far from the joint, in LDU, the solid grid is compared with the solid (STP-6).
pub(crate) const NEAR: f64 = 10.0;

/// How many cubes there are along each side of a block of them.
const BLOCK: usize = 8;
/// How many cubes there are along each side of a group of blocks.
const GROUP: usize = 64;
/// How many cubes there are along each side of a cell of a block.
const CELL: usize = 2;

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
    /// Where its cubes are, by group, by block and by cell: most of another half's cubes are found not to meet
    /// this half a group, a block or a cell at a time.
    near: [Near; 3],
    /// Its outer cubes: the lowest cube of each group with any, then of each such block in it.
    outer: Vec<([i64; 3], Vec<OuterBlock>)>,
}

/// The outer cubes of a block: the deep ones that share a face with one that is not, which are the first to
/// meet another half.
#[derive(Clone, Debug)]
struct OuterBlock {
    /// The block's lowest cube.
    start: [i64; 3],
    /// Which of its cells have any: a bit for each x, then y, then z.
    cells: u64,
    cubes: Block,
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
            near: [GROUP, BLOCK, CELL].map(|width| Near::new(deep.low, size.map(|size| size * BLOCK), width)),
            outer: Vec::new(),
        };
        let mut outer: BTreeMap<[i64; 3], Vec<OuterBlock>> = BTreeMap::new();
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
            let within = [x, y, z].map(|value| value * BLOCK);
            let start = [0, 1, 2].map(|axis| deep.low[axis] + to_i64(within[axis]));
            let [groups, blocks, cells] = &mut half.near;
            groups.mark(within);
            blocks.mark(within);
            for cell in ones(cells_of(&block)) {
                cells.mark([0, 1, 2].map(|axis| within[axis] + cell_start(cell)[axis]));
            }
            let mut cubes = block;
            for (outer, inner) in cubes.iter_mut().zip(inner.block([x, y, z])) {
                *outer &= !inner;
            }
            if cubes != [0; BLOCK] {
                let group = [0, 1, 2].map(|axis| deep.low[axis] + to_i64(within[axis] / GROUP * GROUP));
                let cells = cells_of(&cubes);
                outer.entry(group).or_default().push(OuterBlock { start, cells, cubes });
            }
        });
        half.blocks.shrink_to_fit();
        half.outer = outer.into_iter().collect();
        half
    }

    /// Whether the cube at `at` is deeper than the allowance.
    #[must_use]
    pub fn is_deep(&self, at: [i64; 3]) -> bool {
        self.place(at)
            .is_some_and(|(place, [x, y, z])| self.blocks[to_usize(self.places[place])][z] >> (y * BLOCK + x) & 1 == 1)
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

    /// One of its outer cubes that is at a deep cube of `other`. `to` gives the cube of `other` that a place is
    /// in, the place given in this half's cubes.
    pub(crate) fn find_outer(&self, other: &Self, to: impl Fn(&Point) -> [i64; 3]) -> Option<[i64; 3]> {
        let [groups, blocks, cells] = &other.near;
        let may_meet = |near: &Near, start: &[i64; 3]| {
            let to_middle = to_f64(to_i64(near.width) - 1) / 2.0;
            near.holds(to(&start.map(|value| to_f64(value) + to_middle)))
        };
        let near = self.outer.iter().filter(|(start, _)| may_meet(groups, start));
        let mut near = near
            .flat_map(|(_, outer)| outer)
            .filter(|outer| may_meet(blocks, &outer.start));
        near.find_map(|outer| {
            ones(outer.cells).find_map(|cell| {
                let within = cell_start(cell);
                let start = [0, 1, 2].map(|axis| outer.start[axis] + to_i64(within[axis]));
                if !may_meet(cells, &start) {
                    return None;
                }
                (0..CELL * CELL * CELL).find_map(|at| {
                    let [x, y, z] = [at % CELL, at / CELL % CELL, at / CELL / CELL];
                    let bit = (within[1] + y) * BLOCK + within[0] + x;
                    let cube = [start[0] + to_i64(x), start[1] + to_i64(y), start[2] + to_i64(z)];
                    let is_outer = outer.cubes[within[2] + z] >> bit & 1 == 1;
                    (is_outer && other.is_deep(to(&cube.map(to_f64)))).then_some(cube)
                })
            })
        })
    }
}

/// Which boxes of `width` cubes a side hold a deep cube or are beside one that does.
#[derive(Clone, Debug)]
struct Near {
    /// The lowest cube of the first box.
    low: [i64; 3],
    width: usize,
    /// The power of two `width` is. To shift by it is far faster than to divide by `width`.
    shift: u32,
    /// How many boxes there are along each axis: those the cubes take, and one more at each end.
    size: [usize; 3],
    /// A bit for each box, x fastest, then y, then z.
    bits: Vec<u64>,
}

impl Near {
    /// With none yet, for `size` cubes along each axis from `low`.
    fn new(low: [i64; 3], size: [usize; 3], width: usize) -> Self {
        let size = size.map(|size| size.div_ceil(width) + 2);
        Self {
            low: low.map(|value| value - to_i64(width)),
            width,
            shift: width.trailing_zeros(),
            size,
            bits: vec![0; size.iter().product::<usize>().div_ceil(64)],
        }
    }

    /// Adds a deep cube in the box of the cube `within` from the lowest cube the half has room for.
    fn mark(&mut self, within: [usize; 3]) {
        let [x, y, z] = within.map(|value| value / self.width + 1);
        for z in z - 1..=z + 1 {
            for y in y - 1..=y + 1 {
                for x in x - 1..=x + 1 {
                    let place = (z * self.size[1] + y) * self.size[0] + x;
                    self.bits[place / 64] |= 1 << (place % 64);
                }
            }
        }
    }

    /// Whether the box of the cube at `at`, or one beside it, holds a deep cube. No cube of a box as big, with
    /// its middle in that cube, is at a deep one when not.
    fn holds(&self, at: [i64; 3]) -> bool {
        let mut place = 0;
        for axis in (0..3).rev() {
            match usize::try_from(at[axis] - self.low[axis]) {
                Ok(offset) if offset >> self.shift < self.size[axis] => {
                    place = place * self.size[axis] + (offset >> self.shift);
                }
                _ => return false,
            }
        }
        self.bits[place / 64] >> (place % 64) & 1 == 1
    }
}

/// Which cells of `block` have a cube: a bit for each x, then y, then z.
fn cells_of(block: &Block) -> u64 {
    (0..64).fold(0, |cells, cell| {
        let [x, y, z] = cell_start(cell);
        // The 4 bits of a cell in a word: 2 along x in each of 2 rows.
        let cubes = (block[z] | block[z + 1]) >> (y * BLOCK + x) & 0x303;
        cells | u64::from(cubes != 0) << cell
    })
}

/// The lowest cube of the cell `cell` of a block, counted from the block's.
fn cell_start(cell: usize) -> [usize; 3] {
    let along = BLOCK / CELL;
    [cell % along, cell / along % along, cell / along / along].map(|value| value * CELL)
}

/// The places of the ones in `bits`, from the lowest.
fn ones(bits: u64) -> impl Iterator<Item = usize> {
    let mut left = bits;
    std::iter::from_fn(move || {
        let place = left.trailing_zeros() as usize;
        left &= left.checked_sub(1)?;
        Some(place)
    })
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

/// Whether more than a tenth of the cubes of `grid`, the part's solid grid, that `is_near` says are near the
/// joint are not solid in `filled`: the drawn shape has a gap there, and filled in hollow (STP-6).
pub(crate) fn hollow(filled: &Filled, grid: &Grid, is_near: impl Fn(&Point) -> bool) -> bool {
    let (mut near, mut missing) = (0_u64, 0_u64);
    for cube in grid.cubes() {
        if is_near(&cube.map(f64::from)) {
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
    // `round` is a slow call where the processor is only known to be an x86-64, and this is the innermost step.
    (value + 0.5_f64.copysign(value)) as i64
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
