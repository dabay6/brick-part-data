# Part-data converter, plan 4 of 7: solid grids: implementation plan

**Goal:** Fill every plain part's and plain assembly's shape into a solid grid of 1 LDU cubes, write each grid in one file in a folder of their own, and list every part with its grid's checksums, whether it is suspect, or why it has none.

**Architecture:** A new area of the library crate, `grids`, a module with two children beside `ldraw`, `shapes` and `connections`. `fill` turns a part's resolved triangles into a `Grid`: it marks every cube a triangle meets, floods the empty cubes from outside, keeps what the flood cannot reach, takes one layer off every side, and gives the grid's file and its content checksum. `convert` does this for every part on every core, through the `ldraw::resolve::Resolver` plan 2 made, writes `<out>/grids/<name>.grid`, and lists every part in `<out>/grids.json`. A new `grids` command runs it (RUN-1). The index, run report and review page come in plan 6; they read the list this plan writes.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** OUT-5, OUT-5a, OUT-2a

Plan 4 of 7 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 publishing. OUT-2a is implemented here for grids, as plans 2 and 3 did for shapes and connection points. CHK-6, the reference parts' grids placed as in the demo, moves to plan 6 with CHK-5 (owner's call): its placements are written by hand in the reference files plan 6 commits, and this plan's tests check the one-layer shrink on made-up parts instead. OUT-5a's suspect grids are flagged in the list this plan writes; plan 6's run report lists them and its review page samples up to 20 (CHK-9). REP-2 stays in plan 6. The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- The solid grid of a part is its shape filled in as a grid of 1 LDU cubes: the cubes a triangle passes through are marked, the empty space is flooded from outside, what the flood cannot reach is solid, and one layer is then taken off every side, so parts that only touch, or press together as real parts do, share no cube. A gap in the surface lets the flood in (Terms).
- A part's solid grid is one file: the grid's position in the part's coordinates, its size in cubes, and one bit per cube. The cube is 1 LDU and the grid's axes are the part's axes, so two parts placed by quarter turns and whole LDU line up cube for cube. A part whose grid would exceed 120 million cubes gets no grid, with the reason (OUT-5).
- A grid with no solid cube is withheld, with the reason. A grid whose solid cubes fill less than 2% of its bounding box is published but flagged as suspect (OUT-5a).
- A content checksum is the SHA-256 of a canonical form that does not change with the encoding, the order of work or the thread count: for a grid, the positions, in the part's coordinates, of its solid cubes, sorted, so the grid's corner and size do not matter (OUT-2a).
- A part that fails its grid is still listed, with the reason (RUN-2). A reference loop stops that branch and names the loop's files (CNV-4). File names are matched without regard to case, with `\` and `/` the same (CNV-3).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- Each cube is centered on whole LDU, as the spikes' grids were, so a face on a whole coordinate runs through the middle of one layer of cubes, the shrink takes that layer off, and the grid is the solid shrunk by half an LDU all round. Owner's call. OUT-5 says the grid's corner sits at whole LDU; this plan reads that as its cubes sitting at whole LDU, which is what lets two placed grids line up cube for cube. Both layouts were tried during planning on the pinned 3003, 3701 and 2780. Both kept stacked 2x2 bricks apart, and both seated the pin in each of the brick's three holes from either side with no shared cube. Both gave shared cubes for half a stud off (216 centered) and a plate down (3,248 centered). With corners on whole LDU the grid is the true solid, and two bricks pressed 1 LDU into each other share 608 cubes. Centered, they share none: that half-cube slack is what the spec's Alternatives count on for parts that press together, and what the spikes' 0.85% overlap was measured with.
- CHK-6 moves to plan 6, with CHK-5's reference files. Owner's call.
- A surface cube is one a triangle meets, its sides included, with `TOUCH` = 0.001 LDU of slack for the rounding in resolved corners. The test is the exact separating-axis test of a triangle against a cube (its three axes, the triangle's normal, and the nine products of a cube axis and an edge), not sampling points on the triangle as the spikes did, so no cube a triangle crosses is missed. Each triangle is tested only on the cubes near its plane, column by column along the axis it faces most. Session's call.
- The flood goes through cube faces, and the shrink keeps a cube only when none of its 26 neighbors, by face, edge or corner, was reached, as the spikes' fill did (a 6-connected flood, a 3 x 3 x 3 erosion). Session's call.
- Triangles of zero area are passed over, as the shapes drop them. A corner that is not a finite number, or a part with no triangle of area, fails the part's grid with the reason. Session's call.
- The 120 million limit is on the part's bounding box in cubes, from the cube nearest each corner, checked before anything is allocated. On the pinned library only the spec's two assemblies are over it: 34993c01 (145,133,297 cubes) and 35011c01 (165,463,253).
- The grid's box is the smallest box holding its solid cubes, and "its bounding box" in OUT-5a is that box. Session's call: the file then holds no empty outer layer.
- The file is `<out>/grids/<name>.grid`: 24 bytes of header, the center of the first cube as three little-endian `i32` and the size as three little-endian `u32`, then one bit a cube, the cube at (x, y, z) from the first at bit `x + size_x * (y + size_y * z)`, from the lowest bit of the first byte, the last byte padded with zeros. The file is not compressed; the release archive's compression is plan 6's. Session's call.
- The canonical form of OUT-2a is every solid cube's center as three little-endian `i32`, in the order the file holds them (z, then y, then x), so the checksum covers exactly the cubes and nothing of the header. Session's call.
- `<out>/grids.json` lists every part by name with either its grid (path, SHA-256, content checksum, origin, size, solid cubes, and `suspect: true` when OUT-5a flags it) or why it has none. Every part without a grid is printed on standard error with its reason. Session's call.
- `hex`, the lower-case hexadecimal of a checksum in `sources::pins`, becomes `pub(crate)`, so the content checksum hashes its cubes as it goes instead of first building them into one buffer.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates. On the pinned sources, all 7,821 parts took 45 to 54 s on 16 threads, with other work loading the machine, and peaked at 2.2 GB, against the spikes' 40 s for their fill. The run gave 7,711 grids, 85 of them suspect (hoses, springs, flower stems, a whip), and 110 parts without a grid: the two over the limit and 108 with no solid cube left, nearly all thin parts (34 sails, 33 cloth parts for figures, 21 sheets). The grid files total 1.02 GB raw and 47 MB through gzip.

## Review focus

- **Grids of real parts.** The tests pin the fill on made-up boxes; on real parts only the planning run's facts on 3003, 3701 and 2780 show it, and plan 6's CHK-6 turns those facts into checks. Task 3 repeats the run's counts.
- **Thin parts left empty, sparse parts flagged suspect.** 108 and 85 on the pinned library. That is what OUT-5a expects of sails, cloth and sheets, but a part that should be solid and is not shows only in plan 6's review sample.
- **Size on disk.** PKG-1 estimates 16 MB of grids as stored; raw they are 1.02 GB and 47 MB through gzip. The archive's compression in plan 6 decides the release's size.
- **Time and memory on the runner.** 45 to 54 s and 2.2 GB on 16 local threads; plan 7 measures the hosted runner (RUN-7).
- **A face exactly between two cube centers.** A face on a half LDU meets both cubes and marks both, so the grid there is half an LDU thicker than elsewhere. LDraw's parts put few faces there; no test covers it.

### Task 1: Fill a shape into a solid grid

**Implements:** OUT-5, OUT-5a, OUT-2a

**Test:** `cargo test --locked --test fill`

**Files:** `tests/fill.rs`, `src/lib.rs`, `src/grids.rs`, `src/grids/fill.rs`, `src/sources/pins.rs`

**Interfaces:**
- Consumes: `ldraw::resolve::Triangle` and `ldraw::file::Point` from plan 2; `sources::pins::hex` and `sha256_bytes` from plan 1.
- Produces: the module `grids`, and in it `fill::{CUBE_LIMIT, TOUCH, HEADER_BYTES, Grid, Fill, fill}`: `fill(&[Triangle]) -> Result<Fill>` gives `Fill::Solid(Grid)`, `Fill::TooBig(cubes)` or `Fill::Empty`; `Grid` has `origin`, `size`, `solid`, `cubes`, `count`, `suspect`, `to_bytes`, `from_bytes` and `content_checksum`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/fill.rs
//! OUT-5, OUT-5a and OUT-2a: filling a shape into a grid of 1 LDU cubes centered on whole LDU, the
//! grid's file, and its content checksum.

use std::collections::BTreeSet;

use brick_part_data::grids::fill::{CUBE_LIMIT, Fill, Grid, HEADER_BYTES, fill};
use brick_part_data::ldraw::file::Point;
use brick_part_data::ldraw::resolve::Triangle;
use brick_part_data::sources::pins::sha256_bytes;

/// The twelve triangles of a closed box from `low` to `high`, leaving out the faces `open` names:
/// 0 to 5 for the low x, high x, low y, high y, low z and high z sides.
fn cuboid(low: Point, high: Point, open: &[usize]) -> Vec<Triangle> {
    let corner = |x: bool, y: bool, z: bool| {
        [
            if x { high[0] } else { low[0] },
            if y { high[1] } else { low[1] },
            if z { high[2] } else { low[2] },
        ]
    };
    let mut triangles = Vec::new();
    for axis in 0..3 {
        for (side, at) in [false, true].into_iter().enumerate() {
            if open.contains(&(axis * 2 + side)) {
                continue;
            }
            let quad = [(false, false), (true, false), (true, true), (false, true)].map(|(a, b)| {
                let mut flags = [at; 3];
                flags[(axis + 1) % 3] = a;
                flags[(axis + 2) % 3] = b;
                corner(flags[0], flags[1], flags[2])
            });
            for corners in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                triangles.push(Triangle { color: 16, corners });
            }
        }
    }
    triangles
}

fn grid(triangles: &[Triangle]) -> Grid {
    match fill(triangles).unwrap() {
        Fill::Solid(grid) => grid,
        other => panic!("expected a grid, got {other:?}"),
    }
}

fn shifted(triangles: &[Triangle], by: Point) -> Vec<Triangle> {
    triangles
        .iter()
        .map(|triangle| Triangle {
            color: triangle.color,
            corners: triangle
                .corners
                .map(|corner| [0, 1, 2].map(|axis| corner[axis] + by[axis])),
        })
        .collect()
}

fn shared(a: &Grid, b: &Grid) -> usize {
    let a: BTreeSet<[i32; 3]> = a.cubes().into_iter().collect();
    b.cubes().iter().filter(|cube| a.contains(*cube)).count()
}

/// A brick's body, 40 by 24 by 40 LDU, from y = 0 down to y = 24 as LDraw draws it.
fn body() -> Vec<Triangle> {
    cuboid([-20.0, 0.0, -20.0], [20.0, 24.0, 20.0], &[])
}

#[test]
fn fills_a_closed_box_and_takes_one_layer_off_every_side() {
    let grid = grid(&body());
    // The faces sit on whole LDU, in the middle of the cubes centered there, which the shrink takes
    // off: the solid is the box shrunk by half an LDU all round.
    assert_eq!(grid.origin, [-19, 1, -19]);
    assert_eq!(grid.size, [39, 23, 39]);
    assert_eq!(grid.count(), 39 * 23 * 39);
    assert!(grid.solid([0, 12, 0]) && grid.solid([-19, 1, 19]));
    assert!(!grid.solid([-20, 12, 0]) && !grid.solid([0, 24, 0]) && !grid.solid([0, 0, 0]));
    assert!(!grid.suspect());
}

#[test]
fn parts_that_touch_or_press_a_little_share_no_cube_and_parts_pushed_together_do() {
    let lower = grid(&body());
    let on_top = grid(&shifted(&body(), [0.0, -24.0, 0.0]));
    let side_by_side = grid(&shifted(&body(), [40.0, 0.0, 0.0]));
    let pressed = grid(&shifted(&body(), [0.0, -23.0, 0.0]));
    let a_plate_down = grid(&shifted(&body(), [0.0, -16.0, 0.0]));
    assert_eq!(shared(&lower, &on_top), 0);
    assert_eq!(shared(&lower, &side_by_side), 0);
    assert_eq!(
        shared(&lower, &pressed),
        0,
        "1 LDU of press is within the half-cube slack"
    );
    assert_eq!(shared(&lower, &a_plate_down), 39 * 7 * 39);
}

#[test]
fn a_gap_in_the_surface_lets_the_flood_in_and_leaves_no_solid_cube() {
    let open_top = cuboid([-20.0, 0.0, -20.0], [20.0, 24.0, 20.0], &[2]);
    assert_eq!(fill(&open_top).unwrap(), Fill::Empty);
}

#[test]
fn a_grid_filling_less_than_2_percent_of_its_box_is_suspect() {
    let mut two = cuboid([0.0; 3], [4.0; 3], &[]);
    two.extend(cuboid([500.0, 0.0, 0.0], [504.0, 4.0, 4.0], &[]));
    let grid = grid(&two);
    assert_eq!(grid.size, [503, 3, 3]);
    assert_eq!(grid.count(), 54);
    assert!(grid.suspect());
}

#[test]
fn a_part_too_big_gets_no_grid_and_says_how_big() {
    let huge = [Triangle {
        color: 16,
        corners: [[0.0, 0.0, 0.0], [1000.0, 0.0, 0.0], [0.0, 1000.0, 1000.0]],
    }];
    let Fill::TooBig(cubes) = fill(&huge).unwrap() else {
        panic!("a box of 1001 cubes a side is over the limit");
    };
    assert_eq!(cubes, 1001 * 1001 * 1001);
    assert!(cubes > CUBE_LIMIT);
}

#[test]
fn passes_over_triangles_of_zero_area_and_refuses_corners_that_are_not_numbers() {
    let mut with_a_line = body();
    with_a_line.push(Triangle {
        color: 16,
        corners: [[0.0, -50.0, 0.0], [10.0, -50.0, 0.0], [20.0, -50.0, 0.0]],
    });
    assert_eq!(grid(&with_a_line), grid(&body()));

    let mut bad = body();
    bad[0].corners[0][1] = f64::NAN;
    assert_eq!(
        fill(&bad).unwrap_err().to_string(),
        "a triangle has a corner that is not a finite number"
    );
    let line = &with_a_line[with_a_line.len() - 1..];
    assert_eq!(fill(line).unwrap_err().to_string(), "no triangle of the part has area");
}

#[test]
fn writes_the_origin_and_size_then_one_bit_a_cube_and_reads_it_back() {
    let grid = grid(&body());
    let bytes = grid.to_bytes();
    let words: Vec<[u8; 4]> = bytes[..HEADER_BYTES]
        .chunks(4)
        .map(|word| word.try_into().unwrap())
        .collect();
    assert_eq!(
        words[..3]
            .iter()
            .map(|word| i32::from_le_bytes(*word))
            .collect::<Vec<_>>(),
        [-19, 1, -19]
    );
    assert_eq!(
        words[3..]
            .iter()
            .map(|word| u32::from_le_bytes(*word))
            .collect::<Vec<_>>(),
        [39, 23, 39]
    );
    assert_eq!(bytes.len(), HEADER_BYTES + (39 * 23 * 39_usize).div_ceil(8));
    assert_eq!(
        bytes[HEADER_BYTES], 0xff,
        "every cube of a full box is solid, from the lowest bit"
    );
    assert_eq!(Grid::from_bytes(&bytes).unwrap(), grid);
    assert_eq!(
        Grid::from_bytes(&bytes[..bytes.len() - 1]).unwrap_err().to_string(),
        "a grid of [39, 23, 39] cubes needs 4373 bytes of cubes, this one has 4372"
    );
    assert_eq!(
        Grid::from_bytes(&bytes[..10]).unwrap_err().to_string(),
        "a grid file needs 24 bytes of header, this one has 10"
    );
}

#[test]
fn lists_the_cubes_by_z_then_y_then_x_and_checksums_their_centers() {
    let grid = grid(&cuboid([0.0; 3], [3.0, 4.0, 3.0], &[]));
    assert_eq!(
        grid.cubes(),
        [
            [1, 1, 1],
            [2, 1, 1],
            [1, 2, 1],
            [2, 2, 1],
            [1, 3, 1],
            [2, 3, 1],
            [1, 1, 2],
            [2, 1, 2],
            [1, 2, 2],
            [2, 2, 2],
            [1, 3, 2],
            [2, 3, 2]
        ]
    );
    let bytes: Vec<u8> = grid
        .cubes()
        .iter()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    assert_eq!(grid.content_checksum(), sha256_bytes(&bytes));
}

#[test]
fn the_checksum_does_not_change_with_the_order_of_the_triangles() {
    let mut reversed = body();
    reversed.reverse();
    assert_eq!(grid(&reversed).content_checksum(), grid(&body()).content_checksum());
    assert_ne!(
        grid(&shifted(&body(), [1.0, 0.0, 0.0])).content_checksum(),
        grid(&body()).content_checksum(),
        "the cubes' positions are in the part's coordinates"
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test fill
```

Expected: does not build: the crate has no `grids` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod connections;
=======
pub mod connections;
pub mod grids;
>>>>>>> replace
```

```rust path=src/grids.rs
//! Solid grids: each part's shape filled in as a grid of 1 LDU cubes, for the overlap check (OUT-5,
//! OUT-5a, OUT-2a).

pub mod fill;
```

```rust path=src/grids/fill.rs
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

/// How far a triangle may miss a cube and still pass through it, in LDU, for the rounding in its
/// corners.
pub const TOUCH: f64 = 0.001;

/// The bytes before a grid's cubes: its origin, three little-endian `i32`, and its size, three
/// little-endian `u32`.
pub const HEADER_BYTES: usize = 24;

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
        let mut index = 0;
        for z in 0..self.size[2] {
            for y in 0..self.size[1] {
                for x in 0..self.size[0] {
                    if self.bits[index / 8] & (1 << (index % 8)) != 0 {
                        let at = [x, y, z].map(to_i32);
                        cubes.push([0, 1, 2].map(|axis| self.origin[axis] + at[axis]));
                    }
                    index += 1;
                }
            }
        }
        cubes
    }

    /// How many cubes are solid.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.bits.iter().map(|byte| u64::from(byte.count_ones())).sum()
    }

    /// Whether the solid cubes fill less than 2% of the grid's box, so the grid is suspect (OUT-5a).
    #[must_use]
    pub fn suspect(&self) -> bool {
        let cubes: u64 = self.size.iter().map(|&size| u64::from(size)).product();
        self.count() * 50 < cubes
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
    /// Fails when the bytes are not as many as the header's size needs.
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
        let needed = size.iter().map(|&size| u128::from(size)).product::<u128>().div_ceil(8);
        if u128::try_from(bits.len()).ok() != Some(needed) {
            bail!(
                "a grid of {size:?} cubes needs {needed} bytes of cubes, this one has {}",
                bits.len()
            );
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
        for cubes in self.cubes().chunks(4096) {
            let bytes: Vec<u8> = cubes.iter().flatten().flat_map(|value| value.to_le_bytes()).collect();
            hasher.update(bytes);
        }
        hex(&hasher.finalize())
    }
}

/// Fills the part the triangles draw. Triangles of zero area are passed over, as the shapes drop
/// them.
///
/// # Errors
///
/// Fails when a corner is not a finite number, or no triangle has area.
pub fn fill(triangles: &[Triangle]) -> Result<Fill> {
    if triangles
        .iter()
        .flat_map(|triangle| triangle.corners.iter().flatten())
        .any(|value| !value.is_finite())
    {
        bail!("a triangle has a corner that is not a finite number");
    }
    let triangles: Vec<&[Point; 3]> = triangles
        .iter()
        .map(|triangle| &triangle.corners)
        .filter(|corners| !is_zero(cross(sub(corners[1], corners[0]), sub(corners[2], corners[0]))))
        .collect();
    let Some((low, high)) = cube_bounds(triangles.iter().copied()) else {
        bail!("no triangle of the part has area");
    };
    let cubes = (0..3)
        .map(|axis| u64::try_from(high[axis] - low[axis] + 1).unwrap_or(u64::MAX))
        .fold(1, u64::saturating_mul);
    if cubes > CUBE_LIMIT {
        return Ok(Fill::TooBig(cubes));
    }
    // A triangle may mark the cube past the one nearest its corner. Round those, one empty layer
    // joins everything outside the part, and the layer round that keeps the flood on the box.
    let space = Space::new(low.map(|value| value - 3), high.map(|value| value + 3));
    let mut state = vec![EMPTY; space.len()];
    for corners in &triangles {
        mark(&space, &mut state, corners);
    }
    flood(&space, &mut state);
    Ok(space.shrink(&mut state).map_or(Fill::Empty, Fill::Solid))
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
/// flood starts from one cube of that layer and never steps off the box.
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
    let start = space.strides.iter().sum::<usize>();
    state[start] = OUTSIDE;
    let mut stack = vec![to_u32(start)];
    while let Some(index) = stack.pop() {
        let index = to_usize(index);
        for stride in space.strides {
            for next in [index - stride, index + stride] {
                if state[next] == EMPTY {
                    state[next] = OUTSIDE;
                    stack.push(to_u32(next));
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
    reason = "a finite coordinate saturates into i64, and a part that large is over the cube limit"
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

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("a grid under the cube limit fits usize")
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).expect("a grid under the cube limit has sizes in i32's range")
}

fn to_u32(index: usize) -> u32 {
    u32::try_from(index).expect("a box under the cube limit, with its empty layers, has under 2^32 cubes")
}
```

```rust edit path=src/sources/pins.rs
<<<<<<< find
fn hex(bytes: &[u8]) -> String {
=======
/// The bytes in lower-case hexadecimal, two digits a byte.
pub(crate) fn hex(bytes: &[u8]) -> String {
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test fill
```

Expected: 9 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/fill.rs src/lib.rs src/grids.rs src/grids/fill.rs src/sources/pins.rs
git commit -m "feat(grids): fill each part's shape into a solid grid"
```

Expected: one commit.

### Task 2: Write every part's grid from the command line

**Implements:** OUT-5, OUT-5a, OUT-2a

**Test:** `cargo test --locked --test grids`

**Files:** `tests/grids.rs`, `src/grids.rs`, `src/grids/convert.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: `grids::fill` from Task 1; `ldraw::library::{Library, part_name}`, `ldraw::resolve::Resolver` and `shapes::convert::keys_for` from plan 2; `sources::pins::sha256_bytes` from plan 1.
- Produces: `grids::convert::{GRIDS_FOLDER, LIST_FILE, EMPTY, PartGrid, GridFile, convert, write_list}`, and the command `brick-part-data grids --ldraw <folder> --out <folder> [--part <name>]...`, which writes `<out>/grids/<name>.grid` and `<out>/grids.json`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/grids.rs
//! OUT-5, OUT-5a, OUT-2a and RUN-2: the grids command writes every part's solid grid in a folder of
//! their own, and lists every part with its grid, whether it is suspect, or why it has none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::grids::fill::Grid;
use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// The six faces of a closed box from `low` to `high`, as LDraw quads, leaving out the top (low y)
/// when `open`.
fn cuboid(low: [i32; 3], high: [i32; 3], open: bool) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    let mut faces = vec![
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y1} {z0} {x0} {y1} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x1} {y0} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
    ];
    if !open {
        faces.push(format!(
            "4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"
        ));
    }
    faces.join("\n") + "\n"
}

/// An LDraw library in `dir`: a brick, two far-apart cubes (a suspect grid), an open box (no solid
/// cube), a part too big for a grid, and a part that references a file the library lacks.
fn library(dir: &Path) {
    let part = |description: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    let apart = cuboid([0, 0, 0], [4, 4, 4], false) + &cuboid([500, 0, 0], [504, 4, 4], false);
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &part("Brick  2 x  2", &format!("1 16 0 0 0 {IDENTITY} box.dat\n")),
            ),
            ("ldraw/parts/3004.dat", &part("Brick  1 x  2", &apart)),
            (
                "ldraw/parts/3005.dat",
                &part("Brick  1 x  1", &cuboid([-10, 0, -10], [10, 24, 10], true)),
            ),
            (
                "ldraw/parts/3006.dat",
                &part("Brick  1 x  1 Huge", "3 16 0 0 0 1000 0 0 0 1000 1000\n"),
            ),
            (
                "ldraw/parts/3007.dat",
                &part("Brick  2 x  8", &format!("1 16 0 0 0 {IDENTITY} gone.dat\n")),
            ),
            (
                "ldraw/p/box.dat",
                &part("Box", &cuboid([-20, 0, -20], [20, 24, 20], false)),
            ),
        ],
    );
}

fn run(dir: &Path, out: &str, threads: &str, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["grids", "--ldraw", &path("ldraw"), "--out", &path(out)])
        .args(extra)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("grids.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

#[test]
fn writes_each_parts_grid_in_its_own_folder_and_lists_every_part() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let output = run(dir.path(), "out", "4", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 grids written, 1 of them suspect; 3 parts without a grid\n"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "3005: no grid: its grid has no solid cube",
            "3006: no grid: its grid would have 1003003001 cubes, more than the 120000000 allowed",
            "3007: no grid: gone.dat is not in the library, reached through 3007.dat",
        ]
    );

    let out = dir.path().join("out");
    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|part| part["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3003", "3004", "3005", "3006", "3007"]);

    let brick = &part(&parts, "3003")["grid"];
    assert_eq!(brick["file"], "grids/3003.grid");
    assert_eq!(brick["origin"], serde_json::json!([-19, 1, -19]));
    assert_eq!(brick["size"], serde_json::json!([39, 23, 39]));
    assert_eq!(brick["solid"], 39 * 23 * 39);
    assert!(brick.get("suspect").is_none());
    let bytes = fs::read(out.join("grids/3003.grid")).unwrap();
    assert_eq!(brick["sha256"], brick_part_data::sources::pins::sha256_bytes(&bytes));
    assert_eq!(
        brick["content_sha256"],
        Grid::from_bytes(&bytes).unwrap().content_checksum()
    );

    assert_eq!(part(&parts, "3004")["grid"]["suspect"], true);
    assert_eq!(part(&parts, "3005")["missing"], "its grid has no solid cube");
    assert!(part(&parts, "3005").get("grid").is_none());

    let mut files: Vec<String> = fs::read_dir(out.join("grids"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(files, ["3003.grid", "3004.grid"], "the folder holds only grid files");
}

#[test]
fn fills_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let output = run(dir.path(), "out", "1", &["--part", "3004"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&dir.path().join("out"));
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["name"], "3004");
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        assert!(run(dir.path(), out, threads, &[]).status.success());
    }
    let checksums = |out: &str| {
        list(&dir.path().join(out))
            .iter()
            .map(|part| part["grid"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
    assert!(checksums("first")[0].is_string());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test grids
```

Expected: 3 failed: the program has no `grids` command.

- [ ] **Step 3: Write the code**

```rust edit path=src/grids.rs
<<<<<<< find
pub mod fill;
=======
pub mod convert;
pub mod fill;
>>>>>>> replace
```

```rust path=src/grids/convert.rs
//! Writing solid grids: for every part, its grid in one file in a folder of their own, and a list of
//! every part with its grid, whether the grid is suspect, or why it has none (OUT-5, OUT-5a, OUT-2a,
//! RUN-2).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::Serialize;

use crate::grids::fill::{CUBE_LIMIT, Fill, fill};
use crate::ldraw::library::{Library, part_name};
use crate::ldraw::resolve::Resolver;
use crate::sources::pins::sha256_bytes;

/// The folder, inside the output folder, that holds the grids.
pub const GRIDS_FOLDER: &str = "grids";
/// The list of parts and their grids, inside the output folder.
pub const LIST_FILE: &str = "grids.json";
/// Why a part whose grid has no solid cube has no grid (OUT-5a).
pub const EMPTY: &str = "its grid has no solid cube";

/// One part, and its grid or why it has none.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartGrid {
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// Its grid file, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<GridFile>,
    /// Why it has none, when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// A part's grid file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GridFile {
    /// Its path inside the output folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
    /// The center of the grid's first cube, in LDU in the part's coordinates.
    pub origin: [i32; 3],
    /// The grid's size in cubes.
    pub size: [u32; 3],
    /// How many of its cubes are solid.
    pub solid: u64,
    /// Whether the solid cubes fill less than 2% of the grid's box (OUT-5a).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub suspect: bool,
}

/// Fills each part under `keys`, in parallel, writing each grid to the grids folder in `out`. A part
/// with no grid is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn convert(library: &Library, keys: &[String], out: &Path) -> Result<Vec<PartGrid>> {
    let folder = out.join(GRIDS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    keys.par_iter().map(|key| convert_part(&resolver, key, out)).collect()
}

/// Writes the list of parts and their grids as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartGrid], out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn convert_part(resolver: &Resolver, key: &str, out: &Path) -> Result<PartGrid> {
    let mut part = PartGrid {
        name: part_name(key).to_owned(),
        grid: None,
        missing: None,
    };
    match resolver.resolve(key).and_then(|resolved| fill(&resolved.triangles)) {
        Ok(Fill::Solid(grid)) => {
            let bytes = grid.to_bytes();
            let file = GridFile {
                file: format!("{GRIDS_FOLDER}/{}.grid", part.name),
                sha256: sha256_bytes(&bytes),
                content_sha256: grid.content_checksum(),
                origin: grid.origin,
                size: grid.size,
                solid: grid.count(),
                suspect: grid.suspect(),
            };
            let path = out.join(&file.file);
            fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
            part.grid = Some(file);
        }
        Ok(Fill::TooBig(cubes)) => {
            part.missing = Some(format!(
                "its grid would have {cubes} cubes, more than the {CUBE_LIMIT} allowed"
            ));
        }
        Ok(Fill::Empty) => part.missing = Some(EMPTY.to_owned()),
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
=======
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
use brick_part_data::grids::convert as grids_convert;
>>>>>>> replace
<<<<<<< find
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
=======
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Fill each plain part's and assembly's shape into a solid grid of 1 LDU cubes, and list them.
    Grids {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the grids and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every plain part and assembly when none is
        /// given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
>>>>>>> replace
<<<<<<< find
        } => connections(&ldraw, &shadow, &pins, &out, &parts),
    }
}
=======
        } => connections(&ldraw, &shadow, &pins, &out, &parts),
        Command::Grids { ldraw, out, parts } => grids(&ldraw, &out, &parts),
    }
}

fn grids(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
    let parts = grids_convert::convert(&library, &keys, out)?;
    grids_convert::write_list(&parts, out)?;
    let (mut written, mut suspect, mut missing) = (0, 0, 0);
    for part in &parts {
        match (&part.grid, &part.missing) {
            (Some(grid), _) => {
                written += 1;
                suspect += usize::from(grid.suspect);
            }
            (None, reason) => {
                missing += 1;
                eprintln!("{}: no grid: {}", part.name, reason.as_deref().unwrap_or_default());
            }
        }
    }
    println!("{written} grids written, {suspect} of them suspect; {missing} parts without a grid");
    Ok(())
}
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
came from, and gathers their connection points from the LDCad Shadow Library. From an unpacked
LDraw library, all parts, or one:
=======
came from, gathers their connection points from the LDCad Shadow Library, and fills each shape into
a solid grid for telling when parts overlap. From an unpacked LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
the Shadow Library was made, or why it has no points.

=======
the Shadow Library was made, or why it has no points.

From an unpacked LDraw library, all parts, or one:

```sh
cargo run --release -- grids --ldraw <library>/ldraw --out <folder>
```

Each part's solid grid goes in `<folder>/grids/<part>.grid`: 24 bytes giving the position of its
first cube, in LDU, and its size in cubes, then one bit a cube. Each cube is 1 LDU on a side and
centered on whole LDU, and the grid is the part's solid shrunk by half an LDU all round, so parts
that touch or press together share no cube. `<folder>/grids.json` lists every part with its grid's
checksums, its size and whether it is suspect, or why it has none.

>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test grids
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/grids.rs src/grids.rs src/grids/convert.rs src/main.rs README.md
git commit -m "feat(grids): write every part's grid from the command line"
```

Expected: one commit.

### Task 3: Fill the pinned library's grids

**Implements:** OUT-5, OUT-5a

**Check:** On the LDraw library of the pinned sources release, the `grids` command fills every plain part's and assembly's grid. It exits 0 and prints `7711 grids written, 85 of them suspect; 110 parts without a grid`, and standard error names 34993c01 and 35011c01 as over the 120,000,000 cube limit and 108 parts whose grid has no solid cube, mostly sails, cloth parts for figures and sheets, and nothing else but the timing. In `grids.json`, 3003, the 2x2 brick, has the origin `[-19, -3, -19]`, the size `[39, 27, 39]` and 15,267 solid cubes: its studs, 4 LDU tall, start at y = -3, and its body ends at y = 23, half an LDU inside its faces at -4 and 24. The run's wall time and peak memory are noted for plan 7. The commands, from the repository root, with `$D` an empty folder outside the repository:

```sh
cargo build --release --locked
gh release download sources-2026-12-15-1 --pattern complete.zip --dir "$D"
./target/release/brick-part-data sources unpack --archive "$D/complete.zip" --dest "$D/library"
/usr/bin/time -v ./target/release/brick-part-data grids --ldraw "$D/library/ldraw" --out "$D/out"
```

Expected: `unpacked 37815 files`, then `7711 grids written, 85 of them suspect; 110 parts without a grid`, and `$D/out/grids/` holding 7,711 `.grid` files.
