//! Filling a part's shape into a grid of 1 LDU cubes, each centered on whole LDU: the cubes its
//! triangles pass through are marked, the empty space is flooded from outside, what the flood cannot
//! reach is solid, and one layer is then taken off every side (OUT-5, OUT-5a, OUT-2a).

use anyhow::{Result, bail};
use sha2::{Digest, Sha256};

use crate::ldraw::file::Point;
use crate::ldraw::resolve::Triangle;
use crate::sources::pins::hex;

/// The most cubes a part's bounding box may hold for the part to get a grid (OUT-5).
pub const CUBE_LIMIT: u64 = 120_000_000;

/// The share of its own box, in percent, that a grid's solid cubes fill at the least when the grid is
/// not suspect (OUT-5a). It is part of what `suspect` means in the index, so the release's readme
/// states it, and only an amendment to the spec changes it (OUT-8, OUT-10).
pub const SUSPECT_PERCENT: u64 = 2;

/// How far a triangle may miss a cube and still pass through it, in LDU, for the rounding in its
/// corners.
pub const TOUCH: f64 = 0.001;

/// The bytes before a grid's cubes: its origin, three little-endian `i32`, and its size, three
/// little-endian `u32`.
pub const HEADER_BYTES: usize = 24;

/// The farthest a corner may be from the origin along any axis, in LDU, so every cube of the part,
/// and the box the fill works in, is centered well inside `i32`'s range.
const FARTHEST: f64 = 1e9;

/// How many bytes of cube centers the content checksum gathers before it hashes them: 4096 cubes of 12.
const HASH_BYTES: usize = 4096 * 12;

/// A solid grid: the cubes, 1 LDU on a side and each centered on whole LDU in the part's
/// coordinates, that the part fills, in the box of `size` cubes whose first cube is centered on
/// `origin`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    /// The center of the grid's first cube, in LDU in the part's coordinates.
    pub origin: [i32; 3],
    /// The grid's size in cubes along x, y and z.
    pub size: [u32; 3],
    bits: Vec<u8>,
}

/// What filling a part gives: its grid, or why it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fill {
    /// The part's grid.
    Solid(Grid),
    /// The part's bounding box holds this many cubes, more than `CUBE_LIMIT`.
    TooBig(u64),
    /// No cube is left solid once the outer layer is taken off.
    Empty,
}

impl Grid {
    /// Whether the cube centered on `at`, in LDU in the part's coordinates, is solid.
    #[must_use]
    pub fn solid(&self, at: [i32; 3]) -> bool {
        let mut index = 0;
        for axis in (0..3).rev() {
            let offset = i64::from(at[axis]) - i64::from(self.origin[axis]);
            match u32::try_from(offset) {
                Ok(offset) if offset < self.size[axis] => {
                    index = index * to_usize(self.size[axis]) + to_usize(offset);
                }
                _ => return false,
            }
        }
        self.bits[index / 8] & (1 << (index % 8)) != 0
    }

    /// The center of every solid cube, in the part's coordinates, sorted by z, then y, then x: the
    /// order the file holds them in.
    #[must_use]
    pub fn cubes(&self) -> Vec<[i32; 3]> {
        let mut cubes = Vec::new();
        self.each_cube(|cube| cubes.push(cube));
        cubes
    }

    /// Calls `visit` with the center of every solid cube, in the order `cubes` lists them.
    fn each_cube(&self, mut visit: impl FnMut([i32; 3])) {
        let mut index = 0;
        for z in 0..self.size[2] {
            for y in 0..self.size[1] {
                for x in 0..self.size[0] {
                    if self.bits[index / 8] & (1 << (index % 8)) != 0 {
                        let at = [x, y, z].map(to_i32);
                        visit([0, 1, 2].map(|axis| self.origin[axis] + at[axis]));
                    }
                    index += 1;
                }
            }
        }
    }

    /// How many cubes are solid.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.bits.iter().map(|byte| u64::from(byte.count_ones())).sum()
    }

    /// Whether the solid cubes fill less than `SUSPECT_PERCENT` percent of the grid's box, so the grid
    /// is suspect (OUT-5a).
    #[must_use]
    pub fn suspect(&self) -> bool {
        let cubes: u64 = self.size.iter().map(|&size| u64::from(size)).product();
        self.count() * 100 < cubes * SUSPECT_PERCENT
    }

    /// The grid as its file holds it: `HEADER_BYTES` of origin and size, then one bit a cube, the
    /// cube at (x, y, z) from the first at bit `x + size_x * (y + size_y * z)`, counted from the
    /// lowest bit of the first byte.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_BYTES + self.bits.len());
        for value in self.origin {
            bytes.extend(value.to_le_bytes());
        }
        for value in self.size {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(&self.bits);
        bytes
    }

    /// Reads a grid's file.
    ///
    /// # Errors
    ///
    /// Fails when the bytes are not as many as the header's size needs, or a bit past the last cube
    /// is set.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let Some((header, bits)) = bytes.split_first_chunk::<HEADER_BYTES>() else {
            bail!(
                "a grid file needs {HEADER_BYTES} bytes of header, this one has {}",
                bytes.len()
            );
        };
        let word = |at: usize| [header[at], header[at + 1], header[at + 2], header[at + 3]];
        let origin = [0, 4, 8].map(|at| i32::from_le_bytes(word(at)));
        let size = [12, 16, 20].map(|at| u32::from_le_bytes(word(at)));
        let cubes = size.iter().map(|&size| u128::from(size)).product::<u128>();
        let needed = cubes.div_ceil(8);
        if u128::try_from(bits.len()).ok() != Some(needed) {
            bail!(
                "a grid of {size:?} cubes needs {needed} bytes of cubes, this one has {}",
                bits.len()
            );
        }
        if let Some(last) = bits.last()
            && cubes % 8 != 0
            && last >> (cubes % 8) != 0
        {
            bail!("a grid of {size:?} cubes has bits set past its last cube");
        }
        Ok(Self {
            origin,
            size,
            bits: bits.to_vec(),
        })
    }

    /// The content checksum (OUT-2a): the SHA-256 of every solid cube's center, in the part's
    /// coordinates, as x, y and z, each a little-endian `i32`, sorted by z, then y, then x, so the
    /// grid's origin and size do not change it.
    #[must_use]
    pub fn content_checksum(&self) -> String {
        let mut hasher = Sha256::new();
        let mut bytes = Vec::with_capacity(HASH_BYTES);
        self.each_cube(|cube| {
            for value in cube {
                bytes.extend(value.to_le_bytes());
            }
            if bytes.len() == HASH_BYTES {
                hasher.update(&bytes);
                bytes.clear();
            }
        });
        hasher.update(&bytes);
        hex(&hasher.finalize())
    }
}

/// Fills the part the triangles draw. Triangles of zero area are passed over, as the shapes drop
/// them.
///
/// # Errors
///
/// Fails when a corner is not a finite number or is more than 1e9 LDU from the origin, when no
/// triangle has area, or when the box the fill works in, with its empty layers, holds 2^32 cubes or
/// more.
pub fn fill(triangles: &[Triangle]) -> Result<Fill> {
    Ok(match flooded(triangles, 1, CUBE_LIMIT)? {
        Flooded::TooBig(cubes) => Fill::TooBig(cubes),
        Flooded::Filled(Filled { space, mut state }) => space.shrink(&mut state).map_or(Fill::Empty, Fill::Solid),
    })
}

/// A part filled in with no layer taken off: which cubes, of a size of the caller's choosing, its
/// surface passes through or encloses.
pub(crate) struct Filled {
    space: Space,
    state: Vec<u8>,
}

/// What filling a part with no layer taken off gives.
pub(crate) enum Flooded {
    /// The part, filled in.
    Filled(Filled),
    /// Its bounding box holds this many cubes, more than the limit given.
    TooBig(u64),
}

impl Filled {
    /// The box that holds every solid cube: its lowest and highest cube.
    pub(crate) fn bounds(&self) -> ([i64; 3], [i64; 3]) {
        let high = [0, 1, 2].map(|axis| self.space.low[axis] + to_i64(self.space.size[axis]) - 1);
        (self.space.low, high)
    }

    /// Whether each cube of the row along x at `y` and `z` is solid, from the box's lowest to its highest.
    pub(crate) fn row(&self, y: i64, z: i64) -> impl Iterator<Item = bool> {
        let start = self.space.index([self.space.low[0], y, z]);
        self.state[start..start + self.space.size[0]]
            .iter()
            .map(|state| *state != OUTSIDE)
    }

    /// Whether the cube at `at`, counted in cubes from the part's origin, is solid.
    pub(crate) fn solid(&self, at: [i64; 3]) -> bool {
        let (low, high) = self.bounds();
        (0..3).all(|axis| (low[axis]..=high[axis]).contains(&at[axis])) && self.state[self.space.index(at)] != OUTSIDE
    }
}

/// Fills the part the triangles draw with cubes `per_ldu` to the LDU, each centered on a whole multiple
/// of its size in the part's coordinates, as long as its bounding box holds at most `limit` of them.
///
/// # Errors
///
/// As [`fill`].
pub(crate) fn flooded(triangles: &[Triangle], per_ldu: u32, limit: u64) -> Result<Flooded> {
    if triangles
        .iter()
        .flat_map(|triangle| triangle.corners.iter().flatten())
        .any(|value| !value.is_finite())
    {
        bail!("a triangle has a corner that is not a finite number");
    }
    if triangles
        .iter()
        .flat_map(|triangle| triangle.corners.iter().flatten())
        .any(|value| value.abs() > FARTHEST)
    {
        bail!("a triangle has a corner more than {FARTHEST} LDU from the origin");
    }
    let triangles: Vec<[Point; 3]> = triangles
        .iter()
        .map(|triangle| {
            triangle
                .corners
                .map(|corner| corner.map(|value| value * f64::from(per_ldu)))
        })
        .filter(|corners| !is_zero(cross(sub(corners[1], corners[0]), sub(corners[2], corners[0]))))
        .collect();
    let Some((low, high)) = cube_bounds(triangles.iter()) else {
        bail!("no triangle of the part has area");
    };
    let cubes = (0..3)
        .map(|axis| u64::try_from(high[axis] - low[axis] + 1).unwrap_or(u64::MAX))
        .fold(1, u64::saturating_mul);
    if cubes > limit {
        return Ok(Flooded::TooBig(cubes));
    }
    // A triangle may mark the cube past the one nearest its corner. Round those, one empty layer
    // joins everything outside the part, and the layer round that keeps the flood on the box.
    let space = Space::new(low.map(|value| value - 3), high.map(|value| value + 3));
    if u32::try_from(space.len()).is_err() {
        bail!(
            "its box, with the empty layers round it, has {} cubes, more than the {} a fill can hold",
            space.len(),
            u32::MAX
        );
    }
    let mut state = vec![EMPTY; space.len()];
    for corners in &triangles {
        mark(&space, &mut state, corners);
    }
    flood(&space, &mut state);
    Ok(Flooded::Filled(Filled { space, state }))
}

const EMPTY: u8 = 0;
const SURFACE: u8 = 1;
const OUTSIDE: u8 = 2;

/// The box of cubes a fill works in: the cube `low + (x, y, z)` is at index `x + nx * (y + ny * z)`.
struct Space {
    low: [i64; 3],
    size: [usize; 3],
    strides: [usize; 3],
}

impl Space {
    fn new(low: [i64; 3], high: [i64; 3]) -> Self {
        let size =
            [0, 1, 2].map(|axis| usize::try_from(high[axis] - low[axis] + 1).expect("the box is under the limit"));
        Self {
            low,
            size,
            strides: [1, size[0], size[0] * size[1]],
        }
    }

    fn len(&self) -> usize {
        self.size.iter().product()
    }

    fn index(&self, at: [i64; 3]) -> usize {
        (0..3)
            .map(|axis| {
                usize::try_from(at[axis] - self.low[axis]).expect("the cube is inside the box") * self.strides[axis]
            })
            .sum()
    }

    /// Takes one layer off every side of the cubes the flood did not reach, keeping a cube only when
    /// none of its 26 neighbors, by face, edge or corner, was reached. `None` when no cube is left.
    fn shrink(&self, state: &mut [u8]) -> Option<Grid> {
        for cube in state.iter_mut() {
            *cube = u8::from(*cube != OUTSIDE);
        }
        // Taking a layer off through all 26 neighbors is taking it off along x, then y, then z: along
        // an axis, each row of cubes keeps what it, the row before and the row after all hold.
        for axis in 0..3 {
            let (stride, length) = (self.strides[axis], self.size[axis]);
            let mut before = vec![0; stride];
            let mut here = vec![0; stride];
            for block in state.chunks_mut(stride * length) {
                before.fill(0);
                for row in 0..length {
                    let (current, rest) = block[row * stride..].split_at_mut(stride);
                    here.copy_from_slice(current);
                    match rest.get(..stride) {
                        Some(after) => {
                            for (cube, (was, next)) in current.iter_mut().zip(before.iter().zip(after)) {
                                *cube &= was & next;
                            }
                        }
                        None => current.fill(0),
                    }
                    std::mem::swap(&mut before, &mut here);
                }
            }
        }
        let [nx, ny, nz] = self.size;
        let mut low = self.size;
        let mut high = [0; 3];
        let mut index = 0;
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    if state[index] == 1 {
                        low = [low[0].min(x), low[1].min(y), low[2].min(z)];
                        high = [high[0].max(x), high[1].max(y), high[2].max(z)];
                    }
                    index += 1;
                }
            }
        }
        if low[0] > high[0] {
            return None;
        }
        let size = [0, 1, 2].map(|axis| high[axis] - low[axis] + 1);
        let mut bits = vec![0; size.iter().product::<usize>().div_ceil(8)];
        let mut bit = 0;
        for z in low[2]..=high[2] {
            for y in low[1]..=high[1] {
                let row = self.strides[2] * z + self.strides[1] * y;
                for &cube in &state[row + low[0]..=row + high[0]] {
                    bits[bit / 8] |= cube << (bit % 8);
                    bit += 1;
                }
            }
        }
        Some(Grid {
            origin: [0, 1, 2].map(|axis| {
                i32::try_from(self.low[axis] + i64::try_from(low[axis]).expect("the box is under the limit"))
                    .expect("a part under the limit has its cubes in i32's range")
            }),
            size: size.map(|value| u32::try_from(value).expect("the box is under the limit")),
            bits,
        })
    }
}

/// The separating-axis test of a triangle against cubes: for each axis that can separate them (the
/// three of the cube, the triangle's normal, and the nine products of a cube axis and a triangle
/// edge), the span a cube's center must fall in along it to meet the triangle.
struct Axes(Vec<(Point, f64, f64)>);

impl Axes {
    fn new(corners: &[Point; 3], half: f64) -> Self {
        let edges = [0, 1, 2].map(|edge| sub(corners[(edge + 1) % 3], corners[edge]));
        let units = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut axes = units.to_vec();
        axes.push(cross(edges[0], edges[1]));
        axes.extend(
            units
                .iter()
                .flat_map(|unit| edges.iter().map(|edge| cross(*unit, *edge))),
        );
        Self(
            axes.into_iter()
                .filter(|axis| !is_zero(*axis))
                .map(|axis| {
                    let projected = corners.map(|corner| dot(axis, corner));
                    let reach = half * (axis[0].abs() + axis[1].abs() + axis[2].abs());
                    let low = projected.iter().copied().fold(f64::INFINITY, f64::min);
                    let high = projected.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    (axis, low - reach, high + reach)
                })
                .collect(),
        )
    }

    /// Whether the cube centered on `center` meets the triangle, its sides included.
    fn meet(&self, center: Point) -> bool {
        self.0.iter().all(|(axis, low, high)| {
            let at = dot(*axis, center);
            *low <= at && at <= *high
        })
    }
}

/// Marks every cube a triangle passes through. Along the axis the triangle faces most, each column
/// of cubes it covers meets its plane in a span of a few cubes, and only those are tested.
fn mark(space: &Space, state: &mut [u8], corners: &[Point; 3]) {
    let (low, high) = cube_bounds(std::iter::once(corners)).expect("one triangle has corners");
    let (low, high) = (low.map(|value| value - 1), high.map(|value| value + 1));
    let reach = 0.5 + TOUCH;
    let axes = Axes::new(corners, reach);
    let normal = cross(sub(corners[1], corners[0]), sub(corners[2], corners[0]));
    let depth = (0..3).fold(0, |best, axis| {
        if normal[axis].abs() > normal[best].abs() {
            axis
        } else {
            best
        }
    });
    let (u, v) = ((depth + 1) % 3, (depth + 2) % 3);
    let plane = dot(normal, corners[0]);
    for cube_u in low[u]..=high[u] {
        for cube_v in low[v]..=high[v] {
            let (mid_u, mid_v) = (to_f64(cube_u), to_f64(cube_v));
            let mut near = f64::INFINITY;
            let mut far = f64::NEG_INFINITY;
            for (du, dv) in [(-reach, -reach), (-reach, reach), (reach, -reach), (reach, reach)] {
                let w = (plane - normal[u] * (mid_u + du) - normal[v] * (mid_v + dv)) / normal[depth];
                near = near.min(w);
                far = far.max(w);
            }
            for cube_w in low[depth].max(cube(near) - 1)..=high[depth].min(cube(far) + 1) {
                let mut at = [0; 3];
                (at[u], at[v], at[depth]) = (cube_u, cube_v, cube_w);
                if axes.meet(at.map(to_f64)) {
                    state[space.index(at)] = SURFACE;
                }
            }
        }
    }
}

/// Floods the empty cubes reachable from outside the part, through the faces of cubes. The box's
/// outer layer is outside, and the empty layer within it joins every cube outside the part, so the
/// flood starts from one cube of that layer and never steps off the box. It goes by whole runs of cubes
/// along x, so what it has yet to visit stays small however big the box is.
fn flood(space: &Space, state: &mut [u8]) {
    let [nx, ny, nz] = space.size;
    for z in 0..nz {
        for y in 0..ny {
            let row = space.strides[2] * z + space.strides[1] * y;
            if z == 0 || y == 0 || z == nz - 1 || y == ny - 1 {
                state[row..row + nx].fill(OUTSIDE);
            } else {
                state[row] = OUTSIDE;
                state[row + nx - 1] = OUTSIDE;
            }
        }
    }
    let mut stack = vec![to_u32(space.strides.iter().sum::<usize>())];
    while let Some(index) = stack.pop() {
        let index = to_usize(index);
        if state[index] != EMPTY {
            continue;
        }
        let mut first = index;
        while state[first - 1] == EMPTY {
            first -= 1;
        }
        let mut last = index;
        while state[last + 1] == EMPTY {
            last += 1;
        }
        state[first..=last].fill(OUTSIDE);
        for stride in [space.strides[1], space.strides[2]] {
            for row in [first - stride, first + stride] {
                let beside = &state[row..=row + last - first];
                for (at, cube) in beside.iter().enumerate() {
                    if *cube == EMPTY && (at == 0 || beside[at - 1] != EMPTY) {
                        stack.push(to_u32(row + at));
                    }
                }
            }
        }
    }
}

/// The lowest and highest cube, by its center in whole LDU, nearest a corner of the triangles.
fn cube_bounds<'a>(triangles: impl Iterator<Item = &'a [Point; 3]>) -> Option<([i64; 3], [i64; 3])> {
    let mut bounds: Option<([i64; 3], [i64; 3])> = None;
    for corner in triangles.flatten() {
        let (low, high) = (corner.map(cube), corner.map(cube));
        bounds = Some(match bounds {
            None => (low, high),
            Some((was_low, was_high)) => (
                [0, 1, 2].map(|axis| was_low[axis].min(low[axis])),
                [0, 1, 2].map(|axis| was_high[axis].max(high[axis])),
            ),
        });
    }
    bounds
}

fn is_zero(vector: Point) -> bool {
    vector.iter().all(|value| *value == 0.0)
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The cube whose center is nearest `value`, in LDU.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a corner is at most 1e9 LDU from the origin, far inside i64's range"
)]
fn cube(value: f64) -> i64 {
    value.round() as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a part under the cube limit has its cubes far inside f64's exact range"
)]
fn to_f64(value: i64) -> f64 {
    value as f64
}

fn to_i64(value: usize) -> i64 {
    i64::try_from(value).expect("the box is under the limit")
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("a grid under the cube limit fits usize")
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).expect("a grid under the cube limit has sizes in i32's range")
}

fn to_u32(index: usize) -> u32 {
    u32::try_from(index).expect("a box of 2^32 cubes or more, with its empty layers, is refused before the flood")
}
