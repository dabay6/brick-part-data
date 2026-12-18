# Part-data converter, plan 7 of 10: the reference checks: implementation plan

**Goal:** Check a build against references committed in the repository: each reference part's shape against triangles the spikes' Python converter made apart from this converter, the demo parts' connection points against reviewed reference points, and the demo's placements against the parts' solid grids; a reference made from a source file that has since changed is reported as stale instead of failing the build, and is remade from the converter's own output once the owner has looked at the part.

**Architecture:** A new area of the library crate, `references`, with three children beside `ldraw`, `shapes`, `connections`, `grids`, `tables` and `package`. `files` reads and writes the committed reference files, keeps the checksum of every source file each was made from, and says which have changed. `compare` compares a decoded shape with its reference triangles by the rule CHK-1 already uses, and a part's connection points with its reference points. `check` runs both over a build, places the reference pairs with a new `grids::overlap`, which plan 8's CHK-7 reuses, writes what it found into the build's folder, and remakes references. A new `references` command runs `check` and `remake` (RUN-1). The references themselves are a new folder, `references/`, at the repository's root.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** CHK-2, CHK-2a, CHK-5, CHK-6

Plan 7 of 10 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 reference checks, 8 the overlap check on set models, the coverage, the index's check results and the run report, 9 the review page, 10 publishing. The owner split the old plan 7 in three while this plan was written (see Decisions). Plan 8 carries CHK-7, CHK-8, OUT-1b, RUN-2 and RUN-3: its run report lists what this plan's check writes, and RUN-2's rule that a part failing against a reference that is not stale fails the build is enforced here by the command's exit code and made the build's by plan 8. Plan 9 carries CHK-9, whose sample takes the parts this plan finds stale. Plan 10 carries RUN-4, RUN-5, RUN-6 for the data release, and RUN-7. The converter is written fresh: the spikes are a reference only (CNV-1a); the spikes' Python converter is used once, outside the repository, to make the first references, as CHK-2 says.

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- For a fixed list of at least 50 parts, covering bricks, plates, slopes, curved and Technic parts, and assemblies, the decoded triangles are compared with stored reference meshes, each corner within the same tolerance as CHK-1: half the GLB's position step plus 0.001 LDU. The reference meshes are made once, from the first sources release, by the spikes' Python converter, which may be changed only to write the reference format this repository stores, and is not brought into the repository or kept up. They are committed with the SHA-256 of every LDraw file each was made from (CHK-2).
- When a sources update changes a file a reference (CHK-2 or CHK-5) was made from, the reference is reported as stale instead of failing the build; it is still compared and the differences reported, and the part joins the review sample. After the owner has looked at it, it is remade from the converter's own output and committed with its new checksums, in a commit that names the parts. The run report gives the share of CHK-2's references still made by the Python converter (CHK-2a).
- For a fixed list of parts, starting with 3003 (brick 2x2), 3701 (Technic brick 1x4 with holes) and 2780 (Technic pin with friction), the converted points are compared with reviewed reference files, made like CHK-2's, written as OUT-4 writes points (grids expanded), checked against the facts the demo depends on, and committed with the SHA-256 of every Shadow Library and LDraw file they came from. The facts: the 2x2 brick has four stud points on top and four socket points underneath, 20 LDU apart and lined up with each other; the Technic brick's three holes are 20 LDU apart with parallel axes; the pin has a connection at each end, along one axis. The converter carries no copy of the application's matching (CHK-5).
- Placed as in the demo, the reference parts' grids share no cube. The placements are written by hand, as a position and rotation in LDU, in committed reference files: a 2x2 brick square on another is the same brick 24 LDU higher (LDraw's -y is up); a pin seated in a Technic brick's hole is placed so its connection point and axis meet the hole's, as the demo placed it. The converter only applies the placements. Placed half a stud off sideways, or one plate down into each other, two 2x2 bricks share cubes (CHK-6).
- Two grids are compared only when they line up cube for cube: each entry of the relative rotation within 0.001 of 0, 1 or -1, and the relative position within 0.01 LDU of whole LDU (CHK-7's rule, which CHK-6's placements meet).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- The old plan 7 is split in three: this plan, the reference checks; plan 8, CHK-7 on the set models, CHK-8's coverage, OUT-1b's check results in the index and the run report (RUN-2, RUN-3); plan 9, the review page (CHK-9). Publishing moves from plan 8 to plan 10, and the stack grows from 8 pull requests to 10. Owner's call, taken while this plan was written: the old plan 7 would have been two to three times the size of any plan so far.
- The first references are made by the spikes' Python converter on the pinned sources release `sources-2026-12-15-1`, run by the session for this one use. Owner's call, taken while this plan was written, as CHK-2 allows. The converter is not changed: a script kept outside the repository (Task 5) imports its shape resolver, `formats.Resolver`, which matched the Rust spike on every part, and its connection-point reader, `convert.Library`, and only writes what they give in the format below, with the checksum of every file they read and the authors and licenses of the LDraw files.
- The references are a folder at the repository's root, `references/`, since the build reads them, not only the tests: `shapes/<part>.json`, `points/<part>.json`, `placements.json` and a readme. A shape reference is `{"part", "made_by", "ldraw", "credits", "triangles"}`: `ldraw` the SHA-256 of each LDraw file by key, `credits` license to authors as the index gives them (LIC-2a), and each triangle `[color, [nine corner numbers]]` at the precision the resolver gave, which reads back exactly. A points reference is `{"part", "made_by", "types", "ldraw", "shadow", "points"}`, its points as the connection-point files hold them; `shadow` gives `null` for a Shadow Library file that was looked for and absent. Each is one line of JSON; the 61 shape references come to 3.8 MB. Session's call.
- The shape list is 61 parts: 14 bricks (3001, 3003, 3004, 3005, 3008, 3009, 3010, 2357, 3622, 3062b, 3245c, 3941, 85080, 6091), 10 plates (3020, 3021, 3022, 3024, 3710, 3795, 3034, 3832, 3460, 2420), 3 tiles (3070b, 3069b, 87079), 6 slopes (3039, 3040b, 3298, 4286, 3044c, 54200), 6 curved parts (15068, 11477, 93273, 61678, 50950, 4740), 16 Technic parts (3701, 2780, 3700, 3894, 32523, 32316, 32278, 32009, 6558, 3673, 43093, 32054, 3713, 4519, 32062, 3648b) and 6 assemblies (3937c01, 73983, 3680c01, 3081cc01, 245c02, 3829c01). The points list is CHK-5's three parts. Session's call.
- A shape is compared with its reference by the rule CHK-1 already applies (`shapes::check::check`, given the reference triangles in place of the resolved ones): every reference triangle with an area at the shape's step is in the shape, in its color and winding, each corner within half a step plus 0.001 LDU; the shape holds no other; triangles of zero area and exact duplicates are counted. Session's call: one rule for CHK-1 and CHK-2, so they cannot drift apart.
- Points are compared one for one: the same kind, the position within 1/128 + 0.001 LDU (the files round positions to 1/64), the orientation within 0.000001 (the files round to six decimals), and each value the reference gives the same, numbers as numbers and words without regard to case, with LDCad's defaults (`caps` one, `center` false, `gender` M, `slide` false) standing for a value the converted point leaves out. The Python converter reads only `SNAP_CYL` lines and only these values, so its references say `types: ["cyl"]`, and a converted point of another kind, or a value they do not give, is not compared; a remade reference covers every kind and every value. Session's call.
- A reference is stale when a file it was made from differs now: for a shape, any LDraw file the part reaches, changed or gone; for points, those, and any Shadow Library file looked for (each key the part reaches, and the files those include), changed, gone, or present where it was absent. A file newly referenced is found through the file that now references it, whose checksum changed. Placements are never stale: they are written by hand, so a wrong one fails the build. A reference part whose output is missing from the build fails like any other difference. Session's call.
- `references check` writes `references.json` into the build's folder, `{"shapes", "points", "placements"}`, each reference with its part, `made_by`, the files that make it stale and its problem, and each placement with the cubes shared. It prints each stale reference and each problem, then one summary line, and exits non-zero when a part differs from a reference that is not stale or a placement is wrong. Plan 8's run report and plan 9's review sample read the file. Session's call.
- A reference is remade from what the converter makes of the part now: its resolved triangles, before any encoding, and its connection points as the `connections` command writes them, from the sources given, not from a build's files, so it needs no build. `made_by` names the converter's commit, and says when the tree had uncommitted changes. The command remakes only the references a part already has; a part joins a list by writing `{}` as its file, then remaking it. Session's call.
- CHK-6's placements, measured during planning on the pinned grids: a 2x2 brick square on another shares no cube, half a stud off sideways 216, one plate down 3,248. The pin is seated with its center on the hole's axis at the brick's face, 10 LDU along the axis from the hole's point: half the pin in the hole and its collar at the face, as the demo seats it, sharing no cube; a second Technic brick on its free end and the two bricks side by side share none either. With the pin's center on the hole's point, which "its connection point meets the hole's" could also mean, the collar sits inside the hole's 12 LDU bore and shares 78 cubes, so that placement is kept as a pair that must share cubes. Session's call.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates. On the pinned sources the 61 reference parts' shapes match the Python converter's references, the three parts' points match theirs, and the seven placements come out as written; the check takes 0.1 s. Remaking a reference gives the Python converter's triangles, in another order, with the same checksums and credits. With a comment added to `stud.dat`, 29 shape references and 3003's points go stale and the check still passes.

## Review focus

- **A corner near a rounding edge.** The shape comparison matches triangles on the step's grid, as CHK-1 does, which is stricter than "within the tolerance" for a reference corner that lands on the other side of a half step from the shape's. It cannot happen while the reference and the converter compute the same numbers, as they do on all 61 parts; a remade reference cannot meet it. Task 3's tests pin a corner moved within the tolerance.
- **What the Python converter's points leave out.** Its references cover `cyl` points and six values only, so a wrong `scale` or `mirror`, or a wrong clip, on 3003, 3701 or 2780 would pass until the reference is remade. The three parts have only `cyl` points, with no other value, on the pinned sources.
- **CHK-6 has no stale escape.** A library update that changes 3003, 3701 or 2780 enough to move their grids fails the build, as CHK-2a covers only CHK-2 and CHK-5. The placements are then corrected by hand.
- **Remaking from the working tree.** A remade reference names the commit the program was built from; a remake from an uncommitted change says so in `made_by`, which no test covers, since tests build from whatever tree they run in.
- **The size of the references.** 3.8 MB in one-line JSON files, so a remake's diff is one line a file; the commit names the parts, as CHK-2a asks.

### Task 1: Tell whether two placed grids share a cube

**Implements:** CHK-6

**Test:** `cargo test --locked --test overlap`

**Files:** `tests/overlap.rs`, `src/grids.rs`, `src/grids/overlap.rs`

**Interfaces:**
- Consumes: `grids::fill::Grid` from plan 4 (`solid`, `cubes`, `from_bytes`); `ldraw::file::Point` from plan 2.
- Produces: `grids::overlap::{TURN_TOLERANCE, SHIFT_TOLERANCE, Placement, Aligned, align, shared}`: `align(&a, &b) -> Option<Aligned>` gives how B's cubes fall on A's when A and B are placed so, or `None` when the grids do not line up; `shared(&grid_a, &grid_b, &aligned) -> u64` counts the cubes solid in both. Task 4 places the reference pairs with them; plan 8's CHK-7 places the set models' pairs with them.

- [ ] **Step 1: Write the failing test**

```rust path=tests/overlap.rs
//! CHK-6 and CHK-7: two placed parts' grids are compared only when they line up cube for cube, and
//! then share a cube or not.

use brick_part_data::grids::fill::Grid;
use brick_part_data::grids::overlap::{Aligned, Placement, align, shared};

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y: x goes to z.
const QUARTER: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];

fn at(position: [f64; 3], rotation: [f64; 9]) -> Placement {
    Placement { position, rotation }
}

/// A grid whose first cube is centered on `origin`, `size` cubes, with the cubes at `solid` filled.
fn grid(origin: [i32; 3], size: [u32; 3], solid: &[[i32; 3]]) -> Grid {
    let count = usize::try_from(size.iter().product::<u32>()).unwrap();
    let mut bytes: Vec<u8> = origin.iter().flat_map(|value| value.to_le_bytes()).collect();
    bytes.extend(size.iter().flat_map(|value| value.to_le_bytes()));
    let mut bits = vec![0u8; count.div_ceil(8)];
    for cube in solid {
        let [x, y, z] = [0, 1, 2].map(|axis| usize::try_from(cube[axis] - origin[axis]).unwrap());
        let [sx, sy, _] = size.map(|value| usize::try_from(value).unwrap());
        let index = x + sx * (y + sy * z);
        bits[index / 8] |= 1 << (index % 8);
    }
    bytes.extend(bits);
    Grid::from_bytes(&bytes).unwrap()
}

/// A solid block of cubes from `low` to `high`, both included.
fn block(low: [i32; 3], high: [i32; 3]) -> Grid {
    let mut cubes = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                cubes.push([x, y, z]);
            }
        }
    }
    let size = [0, 1, 2].map(|axis| u32::try_from(high[axis] - low[axis] + 1).unwrap());
    grid(low, size, &cubes)
}

#[test]
fn whole_ldu_apart_in_the_same_axes_lines_up() {
    let aligned = align(&at([5.0, 0.0, 0.0], IDENTITY), &at([7.0, -24.0, 3.0], IDENTITY));
    assert_eq!(
        aligned,
        Some(Aligned {
            turn: [1, 0, 0, 0, 1, 0, 0, 0, 1],
            shift: [2, -24, 3]
        })
    );
}

#[test]
fn a_quarter_turn_is_undone_into_the_first_parts_axes() {
    let aligned = align(&at([0.0, 0.0, 0.0], QUARTER), &at([0.0, 0.0, 10.0], IDENTITY)).unwrap();
    assert_eq!(aligned.turn, [0, 0, 1, 0, 1, 0, -1, 0, 0]);
    assert_eq!(aligned.shift, [10, 0, 0]);
}

#[test]
fn rounding_within_the_tolerances_still_lines_up() {
    let nearly = [1.0005, 0.0, 0.0, 0.0, 0.9995, 0.0, 0.0, 0.0, 1.0];
    let aligned = align(&at([0.0; 3], IDENTITY), &at([2.005, 0.0, -0.009], nearly)).unwrap();
    assert_eq!(aligned.shift, [2, 0, 0]);
}

#[test]
fn an_odd_angle_or_a_part_ldu_does_not_line_up() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let eighth = [s, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, s];
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0; 3], eighth)), None);
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.5, 0.0, 0.0], IDENTITY)), None);
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0, 0.02, 0.0], IDENTITY)), None);
}

#[test]
fn grids_that_only_touch_share_nothing_and_pushed_together_they_share_cubes() {
    let brick = block([-9, 1, -9], [9, 23, 9]);
    let on_top = align(&at([0.0; 3], IDENTITY), &at([0.0, -24.0, 0.0], IDENTITY)).unwrap();
    let plate_down = align(&at([0.0; 3], IDENTITY), &at([0.0, -16.0, 0.0], IDENTITY)).unwrap();
    assert_eq!(shared(&brick, &brick, &on_top), 0);
    assert_eq!(shared(&brick, &brick, &plate_down), 19 * 7 * 19);
}

#[test]
fn a_turned_part_is_compared_in_its_turned_place() {
    let rod = block([0, 0, 0], [9, 0, 0]);
    let cube = grid([0, 0, 5], [1, 1, 1], &[[0, 0, 5]]);
    let turned = align(&at([0.0; 3], IDENTITY), &at([0.0; 3], QUARTER)).unwrap();
    assert_eq!(shared(&cube, &rod, &turned), 1);
    assert_eq!(shared(&rod, &cube, &turned), 0);
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test overlap
```

Expected: it does not compile: `grids` has no `overlap` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/grids.rs
<<<<<<< find
//! Solid grids: each part's shape filled in as a grid of 1 LDU cubes, for the overlap check (OUT-5,
//! OUT-5a, OUT-2a).

pub mod convert;
pub mod fill;
=======
//! Solid grids: each part's shape filled in as a grid of 1 LDU cubes, for the overlap check (OUT-5,
//! OUT-5a, OUT-2a), and whether two placed grids share a cube (CHK-6, CHK-7).

pub mod convert;
pub mod fill;
pub mod overlap;
>>>>>>> replace
```

```rust path=src/grids/overlap.rs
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
/// 0, 1 or -1, or B's position less A's, turned into A's axes, is more than `SHIFT_TOLERANCE` from
/// whole LDU.
#[must_use]
pub fn align(a: &Placement, b: &Placement) -> Option<Aligned> {
    let undo = |row: usize, column: [f64; 3]| (0..3).map(|k| a.rotation[3 * k + row] * column[k]).sum::<f64>();
    let column = |matrix: &[f64; 9], c: usize| [matrix[c], matrix[3 + c], matrix[6 + c]];
    let mut turn = [0; 9];
    for row in 0..3 {
        for c in 0..3 {
            turn[3 * row + c] = whole(undo(row, column(&b.rotation, c)), TURN_TOLERANCE)?;
        }
    }
    if turn.iter().any(|entry| entry.abs() > 1) {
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

/// The whole number `value` is within `tolerance` of, if any.
fn whole(value: f64, tolerance: f64) -> Option<i32> {
    let rounded = value.round();
    if (value - rounded).abs() > tolerance || rounded.abs() > f64::from(i32::MAX) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the value is whole and within i32's range"
    )]
    Some(rounded as i32)
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test overlap
```

Expected: 6 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/overlap.rs src/grids.rs src/grids/overlap.rs
git commit -m "feat(grids): tell whether two placed grids share a cube"
```

Expected: one commit.

### Task 2: Read and write the reference files, and tell when one is stale

**Implements:** CHK-2a

**Test:** `cargo test --locked --test reference_files`

**Files:** `tests/reference_files.rs`, `src/ldraw/library.rs`, `src/connections/convert.rs`, `src/lib.rs`, `src/references.rs`, `src/references/files.rs`

**Interfaces:**
- Consumes: `ldraw::library::Library` and `ldraw::file::{Color, Line, Point}` from plan 2, `ldraw::resolve::Credits` from plan 2; `connections::convert::Written` and `connections::meta::{parse, Meta}` from plan 3; `grids::overlap::Placement` from Task 1; `sources::pins::sha256_bytes` from plan 1.
- Produces: `Library::bytes(key) -> Result<Vec<u8>>`, which `text` now reads through; `Written` now also reads back from JSON. The module `references`, with `references::files::{SHAPES_FOLDER, POINTS_FOLDER, PLACEMENTS_FILE, PYTHON, ShapeReference, PointsReference, Placements, Pair, Placed, checksums, reached, looked_for, read_shapes, read_points, read_placements, write_shape, write_points}`. `ShapeReference::stale(&library)` and `PointsReference::stale(&library, &shadow)` name the files that changed since the reference was made; `reached(&library, key)` gives every LDraw file a part reaches; `looked_for(&shadow, &reached)` every Shadow Library file looked for when gathering its points.

- [ ] **Step 1: Write the failing test**

```rust path=tests/reference_files.rs
//! CHK-2a: a reference keeps the checksum of every source file it was made from, so a later library
//! can tell which have changed: the LDraw files a part reaches, and the Shadow Library files looked
//! for, present or not.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::references::files::{
    PointsReference, ShapeReference, checksums, looked_for, reached, read_shapes, write_shape,
};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// An LDraw library and a Shadow Library in `dir`: part 3003 reaches its subpart and a primitive,
/// and its Shadow Library file includes another.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &format!("0 Brick  2 x  2\n1 16 0 0 0 {IDENTITY} s/3003s01.dat\n1 16 0 0 0 {IDENTITY} box.dat\n"),
            ),
            (
                "ldraw/parts/s/3003s01.dat",
                &format!("0 ~Brick  2 x  2 Sides\n1 16 0 0 0 {IDENTITY} BOX.DAT\n"),
            ),
            ("ldraw/p/box.dat", "0 Box\n3 16 0 0 0 1 0 0 0 1 0\n"),
            ("ldraw/parts/3004.dat", "0 Brick  1 x  2\n"),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_INCL [ref=s\\studs.dat]\n"),
            ("shadow/parts/s/studs.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
        ],
    );
}

fn keys(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn shape(library: &Library) -> ShapeReference {
    let ldraw = checksums(library, &reached(library, "3003.dat").unwrap())
        .unwrap()
        .into_iter()
        .map(|(key, sha)| (key, sha.unwrap()))
        .collect();
    ShapeReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        ldraw,
        credits: BTreeMap::new(),
        triangles: vec![(16, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0])],
    }
}

#[test]
fn a_part_reaches_every_file_through_its_references_each_once() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert_eq!(
        reached(&library, "3003.dat").unwrap(),
        keys(&["3003.dat", "box.dat", "s/3003s01.dat"])
    );
    assert_eq!(reached(&library, "3004.dat").unwrap(), keys(&["3004.dat"]));
}

#[test]
fn a_missing_file_stops_the_walk() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("ldraw/p/box.dat")).unwrap();
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert!(reached(&library, "3003.dat").is_err());
}

#[test]
fn the_shadow_library_is_looked_for_under_every_key_reached_and_each_include() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    let looked = looked_for(&shadow, &reached(&library, "3003.dat").unwrap()).unwrap();
    assert_eq!(looked, keys(&["3003.dat", "box.dat", "s/3003s01.dat", "s/studs.dat"]));
    let sums = checksums(&shadow, &looked).unwrap();
    assert!(sums["3003.dat"].is_some() && sums["s/studs.dat"].is_some());
    assert_eq!(sums["box.dat"], None);
}

#[test]
fn a_reference_is_stale_when_a_file_it_was_made_from_changes_or_goes() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let reference = shape(&library);
    assert_eq!(reference.stale(&library).unwrap(), Vec::<String>::new());

    fs::write(dir.path().join("ldraw/p/box.dat"), "0 Box\n3 16 0 0 0 2 0 0 0 2 0\n").unwrap();
    fs::remove_file(dir.path().join("ldraw/parts/s/3003s01.dat")).unwrap();
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert_eq!(reference.stale(&library).unwrap(), ["box.dat", "s/3003s01.dat"]);
}

#[test]
fn points_are_stale_when_a_shadow_library_file_appears_where_none_was() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    let ldraw = reached(&library, "3003.dat").unwrap();
    let reference = PointsReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        types: None,
        ldraw: shape(&library).ldraw,
        shadow: checksums(&shadow, &looked_for(&shadow, &ldraw).unwrap()).unwrap(),
        points: Vec::new(),
    };
    assert_eq!(reference.stale(&library, &shadow).unwrap(), Vec::<String>::new());

    write_files(dir.path(), &[("shadow/p/box.dat", "0 !LDCAD SNAP_CLEAR\n")]);
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    assert_eq!(
        reference.stale(&library, &shadow).unwrap(),
        ["the Shadow Library's box.dat"]
    );
}

#[test]
fn references_are_read_back_as_written_and_named_by_their_part() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let references = dir.path().join("references");
    write_shape(&references, &shape(&library)).unwrap();
    assert_eq!(read_shapes(&references).unwrap(), [shape(&library)]);

    fs::rename(references.join("shapes/3003.json"), references.join("shapes/3004.json")).unwrap();
    let error = read_shapes(&references).unwrap_err().to_string();
    assert!(
        error.contains("3004.json is not the reference of the part its name says"),
        "{error}"
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test reference_files
```

Expected: it does not compile: the crate has no `references` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/ldraw/library.rs
<<<<<<< find
    /// The text of the file under this key. Bytes that are not UTF-8 are replaced.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn text(&self, key: &str) -> Result<String> {
        let Some(found) = self.files.get(key) else {
            bail!("{key} is not in the library");
        };
        let bytes = fs::read(&found.path).with_context(|| format!("reading {}", found.path.display()))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
=======
    /// The bytes of the file under this key.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn bytes(&self, key: &str) -> Result<Vec<u8>> {
        let Some(found) = self.files.get(key) else {
            bail!("{key} is not in the library");
        };
        fs::read(&found.path).with_context(|| format!("reading {}", found.path.display()))
    }

    /// The text of the file under this key. Bytes that are not UTF-8 are replaced.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn text(&self, key: &str) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(key)?).into_owned())
    }
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
use rayon::prelude::*;
use serde::Serialize;
=======
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
>>>>>>> replace
<<<<<<< find
/// One point as its file holds it: positions to the nearest 1/64 LDU, orientations to six decimals.
#[derive(Clone, Debug, PartialEq, Serialize)]
=======
/// One point as its file holds it: positions to the nearest 1/64 LDU, orientations to six decimals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
>>>>>>> replace
```

```rust edit path=src/lib.rs
<<<<<<< find
pub mod package;
pub mod shapes;
=======
pub mod package;
pub mod references;
pub mod shapes;
>>>>>>> replace
```

```rust path=src/references.rs
//! The reference checks: a build's shapes, connection points and grids compared with references
//! committed in the repository (CHK-2, CHK-2a, CHK-5, CHK-6).

pub mod files;
```

```rust path=src/references/files.rs
//! The committed reference files: a shape's triangles (CHK-2), a part's connection points (CHK-5),
//! and the hand-written placements of the reference parts (CHK-6). Each shape and points reference
//! keeps the SHA-256 of every source file it was made from, so a later library can tell which have
//! changed (CHK-2a).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::meta::{self, Meta};
use crate::grids::overlap::Placement;
use crate::ldraw::file::{Color, Line, Point};
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Credits;
use crate::sources::pins::sha256_bytes;

/// The folder, inside the references folder, of the shape references (CHK-2).
pub const SHAPES_FOLDER: &str = "shapes";
/// The folder, inside the references folder, of the connection-point references (CHK-5).
pub const POINTS_FOLDER: &str = "points";
/// The file, inside the references folder, of the reference placements (CHK-6).
pub const PLACEMENTS_FILE: &str = "placements.json";
/// What `made_by` says of a reference the spikes' Python converter made (CHK-2a).
pub const PYTHON: &str = "the spikes' Python converter";

/// A part's reference shape: every triangle its LDraw files resolve to, made apart from the
/// converter's own encoding (CHK-2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShapeReference {
    /// The part's name, as the index gives it.
    pub part: String,
    /// What made it: `PYTHON`, or the converter at a commit.
    pub made_by: String,
    /// The SHA-256 of every LDraw file it was made from, by key.
    pub ldraw: BTreeMap<String, String>,
    /// The authors of those files, under each license they carry (LIC-2a).
    pub credits: Credits,
    /// Each triangle: its LDraw color and its corners, x, y and z of each in turn, in LDU, in the
    /// part's coordinates.
    pub triangles: Vec<(Color, [f64; 9])>,
}

/// A part's reference connection points (CHK-5).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointsReference {
    /// The part's name, as the index gives it.
    pub part: String,
    /// What made it: `PYTHON`, or the converter at a commit.
    pub made_by: String,
    /// The kinds of point it covers, such as `cyl`; every kind when absent. A converted point of
    /// another kind is not compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
    /// The SHA-256 of every LDraw file it was made from, by key.
    pub ldraw: BTreeMap<String, String>,
    /// The SHA-256 of every Shadow Library file looked for, by key; `None` for one that was absent.
    pub shadow: BTreeMap<String, Option<String>>,
    /// The points, as the connection-point files hold them.
    pub points: Vec<Written>,
}

/// The reference placements: pairs of reference parts placed by hand, and whether their grids
/// share a cube when placed so (CHK-6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placements {
    /// The pairs.
    pub pairs: Vec<Pair>,
}

/// Two placed parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    /// What the pair shows, such as `a 2x2 brick square on another`.
    pub name: String,
    /// The first part.
    pub a: Placed,
    /// The second part.
    pub b: Placed,
    /// Whether their grids share a cube.
    pub overlap: bool,
}

/// A part and where it is placed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    /// The part's name.
    pub part: String,
    /// Its origin, in LDU.
    pub position: Point,
    /// Its rotation, row by row.
    pub rotation: [f64; 9],
}

impl Placed {
    /// Where the part is placed.
    #[must_use]
    pub fn placement(&self) -> Placement {
        Placement {
            position: self.position,
            rotation: self.rotation,
        }
    }
}

impl ShapeReference {
    /// The LDraw files it was made from that differ in `library`: changed, or gone.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read.
    pub fn stale(&self, library: &Library) -> Result<Vec<String>> {
        changed(self.ldraw.iter().map(|(key, sha)| (key, Some(sha))), library, "")
    }
}

impl PointsReference {
    /// The files it was made from that differ now: an LDraw file changed or gone, or a Shadow Library
    /// file changed, gone, or present where it was absent.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read.
    pub fn stale(&self, library: &Library, shadow: &Library) -> Result<Vec<String>> {
        let mut found = changed(self.ldraw.iter().map(|(key, sha)| (key, Some(sha))), library, "")?;
        found.extend(changed(
            self.shadow.iter().map(|(key, sha)| (key, sha.as_ref())),
            shadow,
            "the Shadow Library's ",
        )?);
        Ok(found)
    }
}

/// Each key whose file in `library` is not as `made_from` gives it, named with `prefix`.
fn changed<'a>(
    made_from: impl Iterator<Item = (&'a String, Option<&'a String>)>,
    library: &Library,
    prefix: &str,
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for (key, sha) in made_from {
        let now = if library.contains(key) {
            Some(sha256_bytes(&library.bytes(key)?))
        } else {
            None
        };
        if now.as_ref() != sha {
            found.push(format!("{prefix}{key}"));
        }
    }
    Ok(found)
}

/// The SHA-256 of each file under `keys` in `library`, `None` for one it lacks.
///
/// # Errors
///
/// Fails when a file cannot be read.
pub fn checksums(library: &Library, keys: &BTreeSet<String>) -> Result<BTreeMap<String, Option<String>>> {
    keys.iter()
        .map(|key| {
            let sha = if library.contains(key) {
                Some(sha256_bytes(&library.bytes(key)?))
            } else {
                None
            };
            Ok((key.clone(), sha))
        })
        .collect()
}

/// The keys of every LDraw file the file under `key` reaches through its references, itself
/// included.
///
/// # Errors
///
/// Fails when a file it reaches is missing or does not parse.
pub fn reached(library: &Library, key: &str) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let mut next = vec![key.to_owned()];
    while let Some(key) = next.pop() {
        if !found.insert(key.clone()) {
            continue;
        }
        for line in library.read(&key)?.lines {
            if let Line::Reference { file, .. } = line {
                next.push(Library::key(&file));
            }
        }
    }
    Ok(found)
}

/// The keys of every Shadow Library file looked for when gathering the points of a part that
/// reaches `ldraw`: each of those keys, and the files that the ones present include.
///
/// # Errors
///
/// Fails when a Shadow Library file cannot be read or does not parse.
pub fn looked_for(shadow: &Library, ldraw: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut found = ldraw.clone();
    for key in ldraw.iter().filter(|key| shadow.contains(key)) {
        let lines = meta::parse(&shadow.text(key)?).with_context(|| format!("reading the Shadow Library's {key}"))?;
        for line in lines {
            if let Meta::Include { key, .. } = line {
                found.insert(key);
            }
        }
    }
    Ok(found)
}

/// Reads every shape reference in `references`, sorted by part.
///
/// # Errors
///
/// Fails when a file cannot be read or does not hold a reference to the part its name says.
pub fn read_shapes(references: &Path) -> Result<Vec<ShapeReference>> {
    read_folder(&references.join(SHAPES_FOLDER), |reference: &ShapeReference| {
        &reference.part
    })
}

/// Reads every connection-point reference in `references`, sorted by part.
///
/// # Errors
///
/// Fails when a file cannot be read or does not hold a reference to the part its name says.
pub fn read_points(references: &Path) -> Result<Vec<PointsReference>> {
    read_folder(&references.join(POINTS_FOLDER), |reference: &PointsReference| {
        &reference.part
    })
}

/// Reads the reference placements in `references`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold placements.
pub fn read_placements(references: &Path) -> Result<Placements> {
    read_json(&references.join(PLACEMENTS_FILE))
}

/// Writes a shape reference into `references`, as `<part>.json` in its folder.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_shape(references: &Path, reference: &ShapeReference) -> Result<()> {
    write_json(&references.join(SHAPES_FOLDER), &reference.part, reference)
}

/// Writes a connection-point reference into `references`, as `<part>.json` in its folder.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_points(references: &Path, reference: &PointsReference) -> Result<()> {
    write_json(&references.join(POINTS_FOLDER), &reference.part, reference)
}

fn read_folder<T: DeserializeOwned>(folder: &Path, part: impl Fn(&T) -> &String) -> Result<Vec<T>> {
    let mut paths: Vec<_> = fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        let reference: T = read_json(&path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if path.extension().is_none_or(|extension| extension != "json") || *part(&reference) != name {
            bail!("{} is not the reference of the part its name says", path.display());
        }
        found.push(reference);
    }
    Ok(found)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}

fn write_json(folder: &Path, part: &str, value: &impl Serialize) -> Result<()> {
    fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let path = folder.join(format!("{part}.json"));
    let mut text = serde_json::to_string(value)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test reference_files
```

Expected: 6 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/reference_files.rs src/ldraw/library.rs src/connections/convert.rs src/lib.rs src/references.rs \
  src/references/files.rs
git commit -m "feat(references): read reference files and tell when one is stale"
```

Expected: one commit.

### Task 3: Compare a shape and a part's points with their references

**Implements:** CHK-2, CHK-5

**Test:** `cargo test --locked --test compare`

**Files:** `tests/compare.rs`, `src/references.rs`, `src/references/compare.rs`

**Interfaces:**
- Consumes: `shapes::check::{check, ROUNDING, ShapeCheck}` and `shapes::glb::Decoded` from plan 2; `ldraw::resolve::{Resolved, Triangle}` from plan 2; `connections::convert::Written` from plan 3; `ShapeReference` and `PointsReference` from Task 2.
- Produces: `references::compare::{POSITION_TOLERANCE, ORIENTATION_TOLERANCE, DEFAULTS, compare_shape, compare_points}`: `compare_shape(&reference, &decoded) -> Result<ShapeCheck>` and `compare_points(&reference, &converted) -> Result<()>`, each failing with what differs.

- [ ] **Step 1: Write the failing test**

```rust path=tests/compare.rs
//! CHK-2 and CHK-5: a decoded shape is compared with its reference triangles as CHK-1 compares it
//! with its resolved ones, and a part's points with its reference points, each matched once.

use std::collections::BTreeMap;

use brick_part_data::connections::convert::Written;
use brick_part_data::references::compare::{compare_points, compare_shape};
use brick_part_data::references::files::{PointsReference, ShapeReference};
use brick_part_data::shapes::glb::Decoded;

const STEP: f64 = 1.0 / 64.0;
const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// A shape of two triangles in color 16, as the GLB would decode it.
fn decoded() -> Decoded {
    Decoded {
        positions: vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 0.0, 20.0], [20.0, 0.0, 20.0]],
        faces: vec![(16, vec![[0, 1, 2], [1, 3, 2]])],
        lines: Vec::new(),
        step: STEP,
        copyright: String::new(),
    }
}

fn shape(triangles: Vec<(u32, [f64; 9])>) -> ShapeReference {
    ShapeReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        ldraw: BTreeMap::new(),
        credits: BTreeMap::new(),
        triangles,
    }
}

#[test]
fn a_shape_matches_its_reference_within_half_a_step() {
    let near = 0.004;
    let reference = shape(vec![
        (16, [near, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0]),
        (16, [20.0, 0.0, 0.0, 20.0, 0.0, 20.0, 0.0, -near, 20.0]),
        (16, [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 2.0, 0.0, 2.0]),
    ]);
    let checked = compare_shape(&reference, &decoded()).unwrap();
    assert_eq!((checked.triangles, checked.zero_area, checked.duplicates), (2, 1, 0));
}

#[test]
fn a_shape_that_lacks_a_reference_triangle_or_holds_another_fails() {
    let one = shape(vec![(16, [0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0])]);
    let error = format!("{:#}", compare_shape(&one, &decoded()).unwrap_err());
    assert!(error.starts_with("compared with its reference (CHK-2)"), "{error}");
    assert!(error.contains("1 in it that the part does not resolve to"), "{error}");

    let other_color = shape(vec![
        (4, [0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0]),
        (16, [20.0, 0.0, 0.0, 20.0, 0.0, 20.0, 0.0, 0.0, 20.0]),
    ]);
    let error = format!("{:#}", compare_shape(&other_color, &decoded()).unwrap_err());
    assert!(error.contains("1 triangles missing from the GLB"), "{error}");
}

fn point(kind: &str, position: [f64; 3], values: &[(&str, &str)]) -> Written {
    Written {
        kind: kind.to_owned(),
        position,
        orientation: IDENTITY,
        values: values
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

fn points(types: Option<&[&str]>, points: Vec<Written>) -> PointsReference {
    PointsReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        types: types.map(|types| types.iter().map(|kind| (*kind).to_owned()).collect()),
        ldraw: BTreeMap::new(),
        shadow: BTreeMap::new(),
        points,
    }
}

#[test]
fn points_match_with_the_default_values_numbers_as_numbers_and_words_in_any_case() {
    let reference = points(
        Some(&["cyl"]),
        vec![
            point(
                "cyl",
                [10.0, 0.0, -10.0],
                &[
                    ("gender", "m"),
                    ("caps", "one"),
                    ("center", "false"),
                    ("secs", "R 6.0 4.0"),
                ],
            ),
            point("cyl", [-10.0, 24.0, 10.0], &[("gender", "F"), ("secs", "R 6 20")]),
        ],
    );
    let converted = [
        point(
            "cyl",
            [-10.0, 24.0, 10.0],
            &[("gender", "F"), ("secs", "R  6   20"), ("id", "x")],
        ),
        point("cyl", [10.0 + 0.007, 0.0, -10.0], &[("secs", "R 6 4")]),
        point("clp", [0.0, 0.0, 0.0], &[]),
    ];
    compare_points(&reference, &converted).unwrap();
}

#[test]
fn a_point_missing_or_extra_or_out_of_place_fails() {
    let reference = points(None, vec![point("cyl", [0.0, 0.0, 0.0], &[("gender", "F")])]);
    let message = |converted: &[Written]| compare_points(&reference, converted).unwrap_err().to_string();
    assert_eq!(
        message(&[]),
        "CHK-5: 1 reference points have no converted point, 0 converted points are not in the reference"
    );
    let far = point("cyl", [0.01, 0.0, 0.0], &[("gender", "F")]);
    assert_eq!(
        message(std::slice::from_ref(&far)),
        "CHK-5: 1 reference points have no converted point, 1 converted points are not in the reference"
    );
    let male = point("cyl", [0.0, 0.0, 0.0], &[]);
    assert!(message(&[male]).starts_with("CHK-5: 1 reference points"));
    let twice = point("cyl", [0.0, 0.0, 0.0], &[("gender", "F")]);
    assert_eq!(
        message(&[twice.clone(), twice]),
        "CHK-5: 0 reference points have no converted point, 1 converted points are not in the reference"
    );
    let clip = point("clp", [0.0, 0.0, 0.0], &[("gender", "F")]);
    assert!(message(&[clip]).ends_with("1 converted points are not in the reference"));
}

#[test]
fn a_turned_point_does_not_match() {
    let reference = points(None, vec![point("cyl", [0.0; 3], &[])]);
    let mut turned = point("cyl", [0.0; 3], &[]);
    turned.orientation = [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0];
    assert!(compare_points(&reference, &[turned]).is_err());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test compare
```

Expected: it does not compile: `references` has no `compare` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/references.rs
<<<<<<< find
pub mod files;
=======
pub mod compare;
pub mod files;
>>>>>>> replace
```

```rust path=src/references/compare.rs
//! Comparing a build's outputs with their references: a decoded shape with its reference triangles
//! (CHK-2), and a part's connection points with its reference points (CHK-5).

use anyhow::{Context, Result, bail};

use crate::connections::convert::Written;
use crate::ldraw::resolve::{Resolved, Triangle};
use crate::references::files::{PointsReference, ShapeReference};
use crate::shapes::check::{ROUNDING, ShapeCheck, check};
use crate::shapes::glb::Decoded;

/// How far a converted point's position may be from its reference's, in LDU: half the 1/64 LDU the
/// files round positions to, plus `ROUNDING`.
pub const POSITION_TOLERANCE: f64 = 1.0 / 128.0 + ROUNDING;
/// How far an entry of a converted point's orientation may be from its reference's: the files round
/// orientations to six decimals.
pub const ORIENTATION_TOLERANCE: f64 = 0.000_001;
/// The values LDCad gives a point whose line leaves them out. A reference that holds one of them is
/// matched by a converted point that leaves it out.
pub const DEFAULTS: [(&str, &str); 4] = [
    ("caps", "one"),
    ("center", "false"),
    ("gender", "M"),
    ("slide", "false"),
];

/// Compares a decoded shape with its reference, as CHK-1 compares it with the part's resolved
/// triangles: every reference triangle with an area at the shape's step is in the shape, each corner
/// within half a step plus `ROUNDING`, and the shape holds no other.
///
/// # Errors
///
/// Fails, saying what differs, when they differ.
pub fn compare_shape(reference: &ShapeReference, decoded: &Decoded) -> Result<ShapeCheck> {
    let resolved = Resolved {
        triangles: reference
            .triangles
            .iter()
            .map(|(color, c)| Triangle {
                color: *color,
                corners: [[c[0], c[1], c[2]], [c[3], c[4], c[5]], [c[6], c[7], c[8]]],
            })
            .collect(),
        ..Resolved::default()
    };
    check(&resolved, decoded).context("compared with its reference (CHK-2)")
}

/// Compares a part's converted points with its reference: each reference point is matched by its
/// own converted point of the same kind, its position within `POSITION_TOLERANCE`, its orientation
/// within `ORIENTATION_TOLERANCE`, and every value the reference gives it the same, numbers compared
/// as numbers and words without regard to case. A converted point of a kind the reference does not
/// cover is passed over, and so is a value the reference does not give.
///
/// # Errors
///
/// Fails, saying how many points are missing and how many are extra, when they differ.
pub fn compare_points(reference: &PointsReference, converted: &[Written]) -> Result<()> {
    let covered = |point: &&Written| reference.types.as_ref().is_none_or(|types| types.contains(&point.kind));
    let mut left: Vec<&Written> = converted.iter().filter(covered).collect();
    let mut missing = 0;
    for point in &reference.points {
        match left.iter().position(|candidate| same(point, candidate)) {
            Some(found) => {
                left.swap_remove(found);
            }
            None => missing += 1,
        }
    }
    if missing + left.len() > 0 {
        bail!(
            "CHK-5: {missing} reference points have no converted point, {} converted points are not in the reference",
            left.len()
        );
    }
    Ok(())
}

fn same(reference: &Written, converted: &Written) -> bool {
    let near = |a: &[f64], b: &[f64], tolerance: f64| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= tolerance);
    reference.kind == converted.kind
        && near(&reference.position, &converted.position, POSITION_TOLERANCE)
        && near(&reference.orientation, &converted.orientation, ORIENTATION_TOLERANCE)
        && reference.values.iter().all(|(name, value)| {
            converted
                .values
                .get(name)
                .map(String::as_str)
                .or_else(|| {
                    DEFAULTS
                        .iter()
                        .find(|(given, _)| given == name)
                        .map(|(_, value)| *value)
                })
                .is_some_and(|given| same_value(value, given))
        })
}

/// Whether two values say the same: the same words, numbers compared as numbers and words without
/// regard to case, however they are spaced.
fn same_value(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(a, b)| match (a.parse::<f64>(), b.parse::<f64>()) {
                (Ok(a), Ok(b)) => (a - b).abs() <= f64::EPSILON * a.abs().max(1.0),
                _ => a.eq_ignore_ascii_case(b),
            })
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test compare
```

Expected: 5 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/compare.rs src/references.rs src/references/compare.rs
git commit -m "feat(references): compare shapes and connection points with references"
```

Expected: one commit.

### Task 4: Check a build against its references, and remake a reference

**Implements:** CHK-2, CHK-2a, CHK-5, CHK-6

**Test:** `cargo test --locked --test references`

**Files:** `tests/references.rs`, `src/references.rs`, `src/references/check.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: everything Tasks 1 to 3 produce; `shapes::glb::read` and `shapes::convert::SHAPES_FOLDER` from plan 2; `connections::convert::{CONNECTIONS_FOLDER, unique}` and `connections::inherit::Inheritance` from plan 3; `grids::convert::GRIDS_FOLDER` from plan 4; `ldraw::resolve::Resolver` from plan 2; the `BUILD_COMMIT` and `BUILD_DIRTY` the build script of plan 6 records.
- Produces: `references::check::{REPORT_FILE, Report, Outcome, PairOutcome, check, write, made_by_converter, remake}`, with `Report::{fails, stale_parts, made_by_python}`; the commands `references check --build --ldraw --shadow [--references]`, which writes `<build>/references.json` and fails as `Report::fails` says, and `references remake --ldraw --shadow [--references] --part <name>...`. Plan 8's run report reads `references.json` (problems, stale references, the Python converter's share); plan 9's review sample reads its stale parts.

- [ ] **Step 1: Write the failing test**

```rust path=tests/references.rs
//! CHK-2, CHK-2a, CHK-5 and CHK-6: the references command compares a build with its references and
//! fails only on a part that differs from a reference that is not stale, or on a wrong placement; it
//! remakes a reference from what the converter makes of the part now.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// A closed box from `low` to `high`, as LDraw quads.
fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    [
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x0} {y1} {z1} {x1} {y1} {z1} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y0} {z1} {x0} {y1} {z1} {x0} {y1} {z0}"),
        format!("4 16 {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1} {x1} {y0} {z0}"),
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y0} {z0} {x0} {y0} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
    ]
    .join("\n")
        + "\n"
}

/// The sources in `dir`: a 2x2 brick whose shape is a box, with a stud point from the Shadow
/// Library.
fn sources(dir: &Path) {
    let part = |description: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &part("Brick  2 x  2", &format!("1 16 0 0 0 {IDENTITY} box.dat\n")),
            ),
            ("ldraw/p/box.dat", &part("Box", &cuboid([-20, 0, -20], [20, 24, 20]))),
            (
                "shadow/parts/3003.dat",
                "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4] [pos=0 0 0] [grid=C 2 C 2 20 20]\n",
            ),
            ("references/shapes/3003.json", "{}"),
            ("references/points/3003.json", "{}"),
        ],
    );
    placements(dir, false, false);
}

/// The placements: the brick square on another, and one plate down into it; each says it shares
/// cubes as given.
fn placements(dir: &Path, on_top: bool, plate_down: bool) {
    let pair = |name: &str, y: i32, overlap: bool| {
        serde_json::json!({
            "name": name,
            "a": {"part": "3003", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1]},
            "b": {"part": "3003", "position": [0, y, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1]},
            "overlap": overlap,
        })
    };
    let pairs = serde_json::json!({"pairs": [pair("on top", -24, on_top), pair("a plate down", -16, !plate_down)]});
    fs::write(dir.join("references/placements.json"), pairs.to_string()).unwrap();
}

fn run(dir: &Path, args: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let (ldraw, shadow, out) = (path("ldraw"), path("shadow"), path("out"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_brick-part-data"));
    command.args(args).args(["--ldraw", &ldraw]);
    match args.first().copied() {
        Some("shapes" | "grids") => command.args(["--out", &out]),
        Some("connections") => command.args(["--shadow", &shadow, "--out", &out]).args([
            "--pins",
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("sources/pins.json")
                .to_str()
                .unwrap(),
        ]),
        _ => command.args(["--shadow", &shadow, "--references", &path("references")]),
    };
    if args.get(1) == Some(&"check") {
        command.args(["--build", &out]);
    }
    command.output().unwrap()
}

fn build(dir: &Path) {
    for step in ["shapes", "connections", "grids"] {
        let output = run(dir, &[step]);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}

/// Sources, a build, and references remade from it.
fn ready(dir: &Path) {
    sources(dir);
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3003: remade its shape and connection points\n"
    );
}

fn check(dir: &Path) -> (Output, Value) {
    let output = run(dir, &["references", "check"]);
    let report = fs::read_to_string(dir.join("out/references.json")).unwrap();
    (output, serde_json::from_str(&report).unwrap())
}

#[test]
fn a_build_that_matches_its_references_passes() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let shape: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/shapes/3003.json")).unwrap()).unwrap();
    assert!(shape["made_by"].as_str().unwrap().starts_with("the converter"));
    assert_eq!(shape["triangles"].as_array().unwrap().len(), 12);
    assert_eq!(shape["credits"]["CC BY 4.0"], serde_json::json!(["Alice"]));
    assert_eq!(shape["ldraw"].as_object().unwrap().len(), 2);
    let points: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/points/3003.json")).unwrap()).unwrap();
    assert_eq!(points["points"].as_array().unwrap().len(), 4);
    assert_eq!(points["shadow"]["box.dat"], Value::Null);

    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 shapes, 1 connection points and 2 placements compared; 0 stale; \
         0 of 1 shape references made by the spikes' Python converter\n"
    );
    assert_eq!(report["shapes"][0].get("problem"), None);
    assert_eq!(report["placements"][0]["shared"], 0);
    assert!(report["placements"][1]["shared"].as_u64().unwrap() > 0);
}

#[test]
fn a_part_that_differs_from_a_reference_that_is_not_stale_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let path = dir.path().join("references/points/3003.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R 6 4\"", "\"R 6 5\"");
    fs::write(&path, text).unwrap();
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    let problem = report["points"][0]["problem"].as_str().unwrap();
    assert!(problem.starts_with("CHK-5: 4 reference points"), "{problem}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("3003: connection points: CHK-5"));
}

#[test]
fn a_changed_source_makes_the_reference_stale_and_does_not_fail_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let path = dir.path().join("ldraw/p/box.dat");
    let text = fs::read_to_string(&path).unwrap().replace("4 16 ", "4 4 ");
    fs::write(&path, text).unwrap();
    build(dir.path());
    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(report["shapes"][0]["stale"], serde_json::json!(["box.dat"]));
    assert!(report["shapes"][0]["problem"].as_str().unwrap().contains("CHK-2"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("3003: shape reference stale, made from files changed since: box.dat"),
        "{stderr}"
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("; 1 stale;"));
}

#[test]
fn a_placement_that_does_not_come_out_as_written_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    placements(dir.path(), true, true);
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    assert_eq!(
        report["placements"][0]["problem"],
        "CHK-6: the grids share no cube, and should"
    );
    assert!(
        report["placements"][1]["problem"]
            .as_str()
            .unwrap()
            .ends_with("cubes, and should share none")
    );
}

#[test]
fn a_part_missing_from_the_build_fails_against_its_reference() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    fs::remove_file(dir.path().join("out/shapes/3003.glb")).unwrap();
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    assert!(report["shapes"][0]["problem"].as_str().unwrap().starts_with("reading "));
}

#[test]
fn remaking_a_part_with_no_reference_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let output = run(dir.path(), &["references", "remake", "--part", "3001"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("3001 has no reference to remake"));
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test references
```

Expected: 6 failed: the program has no `references` command, so the remake each test starts with exits non-zero.

- [ ] **Step 3: Write the code**

```rust edit path=src/references.rs
<<<<<<< find
pub mod compare;
=======
pub mod check;
pub mod compare;
>>>>>>> replace
```

```rust path=src/references/check.rs
//! The reference checks of a build: its shapes compared with the reference shapes (CHK-2), its
//! connection points with the reference points (CHK-5), and its grids placed as the reference
//! placements say (CHK-6). A reference made from a file that has changed since is stale: it is still
//! compared, but its failure does not fail the build (CHK-2a). Also remaking a reference from the
//! converter's own output, once the owner has looked at the part.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::convert::{CONNECTIONS_FOLDER, Written, unique};
use crate::connections::inherit::Inheritance;
use crate::grids::convert::GRIDS_FOLDER;
use crate::grids::fill::Grid;
use crate::grids::overlap::{align, shared};
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::references::compare::{compare_points, compare_shape};
use crate::references::files::{
    self, PYTHON, PointsReference, ShapeReference, checksums, looked_for, reached, read_placements, read_points,
    read_shapes,
};
use crate::shapes::convert::SHAPES_FOLDER;
use crate::shapes::glb;

/// The file, inside the build's folder, that the reference checks write.
pub const REPORT_FILE: &str = "references.json";

/// What the reference checks found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Each shape reference (CHK-2).
    pub shapes: Vec<Outcome>,
    /// Each connection-point reference (CHK-5).
    pub points: Vec<Outcome>,
    /// Each reference placement (CHK-6).
    pub placements: Vec<PairOutcome>,
}

/// How one part compared with its reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// The part.
    pub part: String,
    /// What made the reference.
    pub made_by: String,
    /// The files the reference was made from that have changed since; empty when it is not stale.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stale: Vec<String>,
    /// How the part differs from its reference, when it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// How one reference placement came out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairOutcome {
    /// What the pair shows.
    pub name: String,
    /// Whether the two grids should share a cube.
    pub overlap: bool,
    /// How many cubes they share, when both grids could be placed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<u64>,
    /// What went wrong, when the pair did not come out as it should.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

impl Report {
    /// Whether the build fails: a part differs from a reference that is not stale, or a placement
    /// did not come out as it should (RUN-2).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.shapes
            .iter()
            .chain(&self.points)
            .any(|outcome| outcome.problem.is_some() && outcome.stale.is_empty())
            || self.placements.iter().any(|pair| pair.problem.is_some())
    }

    /// The parts with a stale reference, which join the review sample (CHK-2a).
    #[must_use]
    pub fn stale_parts(&self) -> BTreeSet<&str> {
        self.shapes
            .iter()
            .chain(&self.points)
            .filter(|outcome| !outcome.stale.is_empty())
            .map(|outcome| outcome.part.as_str())
            .collect()
    }

    /// How many shape references the spikes' Python converter still made, of how many (CHK-2a).
    #[must_use]
    pub fn made_by_python(&self) -> (usize, usize) {
        let python = self.shapes.iter().filter(|outcome| outcome.made_by == PYTHON).count();
        (python, self.shapes.len())
    }
}

/// Checks the build in `build`, made from `library` and `shadow`, against the references in
/// `references`.
///
/// # Errors
///
/// Fails when a reference or a source file cannot be read. A part that differs from its reference
/// is a finding of the report, not an error.
pub fn check(build: &Path, library: &Library, shadow: &Library, references: &Path) -> Result<Report> {
    let mut report = Report::default();
    for reference in read_shapes(references)? {
        let problem = (|| -> Result<()> {
            let path = build.join(SHAPES_FOLDER).join(format!("{}.glb", reference.part));
            let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            compare_shape(&reference, &glb::read(&bytes)?)?;
            Ok(())
        })();
        report.shapes.push(Outcome {
            part: reference.part.clone(),
            made_by: reference.made_by.clone(),
            stale: reference.stale(library)?,
            problem: problem.err().map(|error| format!("{error:#}")),
        });
    }
    for reference in read_points(references)? {
        let problem = (|| -> Result<()> {
            let path = build.join(CONNECTIONS_FOLDER).join(format!("{}.json", reference.part));
            let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            let file: PointsFile =
                serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
            compare_points(&reference, &file.points)
        })();
        report.points.push(Outcome {
            part: reference.part.clone(),
            made_by: reference.made_by.clone(),
            stale: reference.stale(library, shadow)?,
            problem: problem.err().map(|error| format!("{error:#}")),
        });
    }
    for pair in read_placements(references)?.pairs {
        let mut outcome = PairOutcome {
            name: pair.name.clone(),
            overlap: pair.overlap,
            shared: None,
            problem: None,
        };
        let counted = (|| -> Result<u64> {
            let (a, b) = (grid(build, &pair.a.part)?, grid(build, &pair.b.part)?);
            let Some(aligned) = align(&pair.a.placement(), &pair.b.placement()) else {
                bail!("the two parts are not placed so that their grids line up");
            };
            Ok(shared(&a, &b, &aligned))
        })();
        match counted {
            Ok(count) => {
                outcome.shared = Some(count);
                if (count > 0) != pair.overlap {
                    outcome.problem = Some(if pair.overlap {
                        "CHK-6: the grids share no cube, and should".to_owned()
                    } else {
                        format!("CHK-6: the grids share {count} cubes, and should share none")
                    });
                }
            }
            Err(error) => outcome.problem = Some(format!("{error:#}")),
        }
        report.placements.push(outcome);
    }
    Ok(report)
}

/// A connection-point file, as the connections command writes it.
#[derive(Deserialize)]
struct PointsFile {
    points: Vec<Written>,
}

fn grid(build: &Path, part: &str) -> Result<Grid> {
    let path = build.join(GRIDS_FOLDER).join(format!("{part}.grid"));
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Grid::from_bytes(&bytes).with_context(|| format!("reading {}", path.display()))
}

/// Writes the report into the build's folder, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(report: &Report, build: &Path) -> Result<()> {
    let path = build.join(REPORT_FILE);
    let mut text = serde_json::to_string_pretty(report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// What a reference the converter remakes says made it: the converter at the commit it was built
/// from, and whether the working tree had uncommitted changes then (OUT-1a).
#[must_use]
pub fn made_by_converter() -> String {
    let changes = if env!("BUILD_DIRTY") == "true" {
        ", with uncommitted changes"
    } else {
        ""
    };
    match env!("BUILD_COMMIT") {
        "" => format!("the converter, at a commit it could not tell{changes}"),
        commit => format!("the converter at {commit}{changes}"),
    }
}

/// Remakes the references the part `name` has in `references`, from what the converter makes of it
/// now: its resolved triangles and its connection points, with the checksums of the files they come
/// from (CHK-2a). Returns which it remade.
///
/// # Errors
///
/// Fails when the part has no reference, or it cannot be resolved, or a file cannot be read or
/// written.
pub fn remake(library: &Library, shadow: &Library, references: &Path, name: &str) -> Result<Vec<&'static str>> {
    let has = |folder: &str| references.join(folder).join(format!("{name}.json")).exists();
    let (shape, points) = (has(files::SHAPES_FOLDER), has(files::POINTS_FOLDER));
    if !shape && !points {
        bail!("{name} has no reference to remake");
    }
    let key = format!("{name}.dat");
    let ldraw = reached(library, &key)?;
    let ldraw_sums: BTreeMap<String, String> = checksums(library, &ldraw)?
        .into_iter()
        .map(|(key, sha)| (key, sha.unwrap_or_default()))
        .collect();
    let mut remade = Vec::new();
    if shape {
        let resolved = Resolver::new(library).resolve(&key)?;
        let triangles = resolved
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.corners;
                (triangle.color, [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]])
            })
            .collect();
        files::write_shape(
            references,
            &ShapeReference {
                part: name.to_owned(),
                made_by: made_by_converter(),
                ldraw: ldraw_sums.clone(),
                credits: resolved.credits.clone(),
                triangles,
            },
        )?;
        remade.push("shape");
    }
    if points {
        let points = unique(&Inheritance::new(library, shadow).points(&key)?);
        files::write_points(
            references,
            &PointsReference {
                part: name.to_owned(),
                made_by: made_by_converter(),
                types: None,
                ldraw: ldraw_sums,
                shadow: checksums(shadow, &looked_for(shadow, &ldraw)?)?,
                points,
            },
        )?;
        remade.push("connection points");
    }
    Ok(remade)
}
```

```rust edit path=src/main.rs
<<<<<<< find
use anyhow::{Context, Result};
=======
use anyhow::{Context, Result, bail};
>>>>>>> replace
<<<<<<< find
use brick_part_data::package::{archive as release, changes, colors, credits, index};
=======
use brick_part_data::package::{archive as release, changes, colors, credits, index};
use brick_part_data::references::check as references_check;
>>>>>>> replace
<<<<<<< find
        /// The folder to write the archive and its `SHA256SUMS` into.
        #[arg(long)]
        out: PathBuf,
    },
}
=======
        /// The folder to write the archive and its `SHA256SUMS` into.
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a build with the committed references, or remake a reference.
    #[command(subcommand)]
    References(ReferencesCommand),
}

#[derive(Subcommand)]
enum ReferencesCommand {
    /// Compare a build's shapes, connection points and grids with the references, and write what
    /// was found into the build's folder. Fails when a part differs from a reference that is not
    /// stale, or a placement does not come out as it should.
    Check {
        /// The folder the shapes, connections and grids commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The folder of references.
        #[arg(long, default_value = "references")]
        references: PathBuf,
    },
    /// Remake a part's references from what the converter makes of it now, once the owner has looked
    /// at the part.
    Remake {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The folder of references.
        #[arg(long, default_value = "references")]
        references: PathBuf,
        /// A part whose references to remake, by name, such as 3001; repeat for more.
        #[arg(long = "part", required = true)]
        parts: Vec<String>,
    },
}
>>>>>>> replace
<<<<<<< find
        } => package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out),
    }
}
=======
        } => package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out),
        Command::References(command) => references(command),
    }
}

fn references(command: ReferencesCommand) -> Result<()> {
    match command {
        ReferencesCommand::Check {
            build,
            ldraw,
            shadow,
            references,
        } => {
            let report =
                references_check::check(&build, &Library::open(&ldraw)?, &Library::open(&shadow)?, &references)?;
            references_check::write(&report, &build)?;
            for (kind, outcome) in report
                .shapes
                .iter()
                .map(|outcome| ("shape", outcome))
                .chain(report.points.iter().map(|outcome| ("connection points", outcome)))
            {
                if !outcome.stale.is_empty() {
                    eprintln!(
                        "{}: {kind} reference stale, made from files changed since: {}",
                        outcome.part,
                        outcome.stale.join(", ")
                    );
                }
                if let Some(problem) = &outcome.problem {
                    eprintln!("{}: {kind}: {problem}", outcome.part);
                }
            }
            for pair in &report.placements {
                if let Some(problem) = &pair.problem {
                    eprintln!("{}: {problem}", pair.name);
                }
            }
            let (python, shapes) = report.made_by_python();
            println!(
                "{shapes} shapes, {} connection points and {} placements compared; {} stale; \
                 {python} of {shapes} shape references made by the spikes' Python converter",
                report.points.len(),
                report.placements.len(),
                report.stale_parts().len()
            );
            if report.fails() {
                bail!("a part differs from its reference, or a placement is wrong");
            }
        }
        ReferencesCommand::Remake {
            ldraw,
            shadow,
            references,
            parts,
        } => {
            let (library, shadow) = (Library::open(&ldraw)?, Library::open(&shadow)?);
            for part in &parts {
                let remade = references_check::remake(&library, &shadow, &references, part)?;
                println!("{part}: remade its {}", remade.join(" and "));
            }
        }
    }
    Ok(())
}
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
Rebrickable's part and color numbers to them, and packages it all as a release. From an unpacked
LDraw library, all parts, or one:
=======
Rebrickable's part and color numbers to them, packages it all as a release, and checks a build against
references committed in `references/`. From an unpacked LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
the parts added, removed, renamed and changed since; the first release is `1.0.0`.
=======
the parts added, removed, renamed and changed since; the first release is `1.0.0`.

From the folder the `shapes`, `connections` and `grids` commands wrote into, and the unpacked LDraw
library and Shadow Library:

```sh
cargo run --release -- references check --build <folder> --ldraw <library>/ldraw --shadow <shadow library>
```

It compares the shapes and connection points of the parts in `references/` with their references,
and places pairs of them as `references/placements.json` says to see whether their solid grids share
a cube. What it found goes in `<folder>/references.json`. It fails when a part differs from its
reference, unless a source file the reference was made from has changed since: then the reference is
stale, and is reported instead, until it is remade (see `references/README.md`).
>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test references
```

Expected: 6 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/references.rs src/references.rs src/references/check.rs src/main.rs README.md
git commit -m "feat(references): check a build against its references"
```

Expected: one commit.

### Task 5: Commit the references

**Implements:** CHK-2, CHK-5, CHK-6

**Test:** `cargo test --locked --test reference_facts`

**Files:** `tests/reference_facts.rs`, `references/README.md`, `references/placements.json`, `cspell.json`, `.cspell/brick-part-data.txt`; and, made by Step 4's command rather than written from a block, `references/shapes/*.json` (61 files) and `references/points/{3003,3701,2780}.json`.

**Interfaces:**
- Consumes: `references::files::{read_shapes, read_points, read_placements}` from Task 2; the `references` command from Task 4; the sources release `sources-2026-12-15-1`; the spikes' Python converter, handed over by the owner for this one use (CHK-2).
- Produces: the committed folder `references/`, which the `references check` command reads by default.

- [ ] **Step 1: Write the failing test**

```rust path=tests/reference_facts.rs
//! CHK-2, CHK-5 and CHK-6: the committed references hold what the checks need. At least 50 shape
//! references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; and the demo's placements.

use std::path::{Path, PathBuf};

use brick_part_data::connections::convert::Written;
use brick_part_data::references::files::{PointsReference, read_placements, read_points, read_shapes};

fn references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("references")
}

fn points(part: &str) -> PointsReference {
    read_points(&references())
        .unwrap()
        .into_iter()
        .find(|reference| reference.part == part)
        .unwrap()
}

fn value<'a>(point: &'a Written, name: &str) -> &'a str {
    point.values.get(name).map_or("", String::as_str)
}

/// Whether two positions are the same, to well within the 1/64 LDU the files round to.
fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// The direction of a point's own y axis, along which LDCad runs its cylinder.
fn axis(point: &Written) -> [f64; 3] {
    let o = point.orientation;
    [o[1], o[4], o[7]]
}

#[test]
fn there_are_at_least_fifty_shape_references_with_their_sources_and_credits() {
    let shapes = read_shapes(&references()).unwrap();
    assert!(shapes.len() >= 50, "{} shape references", shapes.len());
    for part in [
        "3003", "3701", "2780", "3001", "3020", "3039", "15068", "32523", "3937c01",
    ] {
        assert!(
            shapes.iter().any(|reference| reference.part == part),
            "no reference for {part}"
        );
    }
    for reference in &shapes {
        assert!(
            reference.ldraw.contains_key(&format!("{}.dat", reference.part)),
            "{}",
            reference.part
        );
        assert!(
            !reference.credits.is_empty() && !reference.triangles.is_empty(),
            "{}",
            reference.part
        );
    }
}

#[test]
fn the_2x2_brick_has_four_studs_on_top_lined_up_with_four_sockets_underneath() {
    let reference = points("3003");
    let studs: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "gender") == "M")
        .collect();
    assert_eq!(studs.len(), 4);
    for stud in &studs {
        assert_eq!(stud.position[1], 0.0);
        assert_eq!(stud.position[0].abs(), 10.0);
        assert_eq!(stud.position[2].abs(), 10.0);
        let below = [stud.position[0], 24.0, stud.position[2]];
        let sockets = reference
            .points
            .iter()
            .filter(|point| value(point, "gender") == "F" && near(point.position, below))
            .count();
        assert_eq!(sockets, 1, "{:?}", stud.position);
    }
}

#[test]
fn the_technic_bricks_three_holes_are_20_ldu_apart_with_parallel_axes() {
    let reference = points("3701");
    let mut holes: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "id") == "connhole")
        .collect();
    holes.sort_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    assert_eq!(holes.len(), 3);
    for pair in holes.windows(2) {
        assert_eq!(pair[1].position[0] - pair[0].position[0], 20.0);
        assert_eq!(pair[1].position[1..], pair[0].position[1..]);
        assert_eq!(axis(pair[1]), axis(pair[0]));
    }
}

#[test]
fn the_pin_has_a_connection_at_each_end_along_one_axis() {
    let reference = points("2780");
    let pins: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "gender") == "M")
        .collect();
    assert_eq!(pins.len(), 1);
    let pin = pins[0];
    assert_eq!(value(pin, "center"), "true");
    let words: Vec<&str> = value(pin, "secs").split_whitespace().collect();
    let lengths: Vec<f64> = words.chunks(3).map(|section| section[2].parse().unwrap()).collect();
    let reversed: Vec<f64> = lengths.iter().rev().copied().collect();
    assert_eq!(lengths, reversed, "the sections are the same from either end");
    assert_eq!(lengths.iter().sum::<f64>(), 40.0, "20 LDU to each side of its center");
}

#[test]
fn the_placements_are_the_demos() {
    let placements = read_placements(&references()).unwrap();
    let overlapping: Vec<&str> = placements
        .pairs
        .iter()
        .filter(|pair| pair.overlap)
        .map(|pair| pair.name.as_str())
        .collect();
    assert_eq!(
        overlapping,
        [
            "a 2x2 brick on another, half a stud off sideways",
            "a 2x2 brick on another, one plate down into it",
            "a Technic pin pushed into the middle of a Technic brick's hole",
        ]
    );
    assert_eq!(placements.pairs.len(), 7);
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test reference_facts
```

Expected: 5 failed: `references/` does not exist, so each read fails with `reading .../references/...`.

- [ ] **Step 3: Write the README, the placements and the spelling settings**

````markdown path=references/README.md
# References

What a build's outputs are checked against before a release, by `brick-part-data references check`.

- `shapes/` holds one file a part: every triangle the part's LDraw files resolve to, each as its
  LDraw color and its three corners in LDU. A build's shape for the part must hold each of them,
  as the shape checks compare it with the part's own triangles (CHK-2). There are at least 50:
  bricks, plates, tiles, slopes, curved parts, Technic parts and assemblies.
- `points/` holds one file a part: the part's connection points, as the build's connection-point
  files hold them. A build's points for the part must match them (CHK-5). `types`, when present,
  names the kinds of point the file covers; points of other kinds are not compared.
- `placements.json` places pairs of these parts by hand, each as a position and a rotation in LDU,
  as an LDraw reference gives them (-y is up), and says whether their solid grids share a cube
  when placed so (CHK-6). The pairs are the two-scenario demo's: a 2x2 brick square on another,
  and a Technic pin seated in a Technic brick's hole with a second brick on its free end; and the
  same parts pushed into each other, which must share cubes.

Each file in `shapes/` and `points/` keeps the SHA-256 of every source file it was made from:
`ldraw` for the LDraw files, `shadow` for the Shadow Library files looked for, `null` for one that
was absent. `made_by` says what made it.

## How they were made

The files in `shapes/` and `points/` were made once, from the sources release
`sources-2026-12-15-1`, by the spikes' Python converter, which is not kept in this repository.
It made them apart from this converter, so that the shape check does not compare the converter
with itself.

When a sources update changes a file a reference was made from, the check reports the reference as
stale, still compares it, and does not fail the build on it (CHK-2a). Once the owner has looked at
the part on the review page, remake its references from what the converter makes of it now, and
commit them in a commit that names the parts:

```sh
brick-part-data references remake --ldraw <ldraw> --shadow <shadow library> --part 3001
```

A remade reference says `made_by` the converter at its commit. The run report gives the share of
shape references the Python converter still made.

The command remakes only the references a part already has. To add a part to a list, once the owner
has looked at it, write `{}` as its file in `shapes/` or `points/`, then remake it.

## Licenses

The files in `shapes/` come from the LDraw Parts Library, https://library.ldraw.org: each file is
under the licenses of the LDraw files it was made from, CC BY 4.0 or CC BY 2.0, and names their
authors under `credits`. The files in `points/` come from the LDCad Shadow Library,
https://github.com/RolandMelkert/LDCadShadowLibrary, under CC BY-SA 4.0, placed by the LDraw files
of the part. `placements.json` is this repository's, under its MIT license.
````

```json path=references/placements.json
{
  "pairs": [
    {
      "name": "a 2x2 brick square on another",
      "a": { "part": "3003", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "3003", "position": [0, -24, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "overlap": false
    },
    {
      "name": "a 2x2 brick on another, half a stud off sideways",
      "a": { "part": "3003", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "3003", "position": [10, -24, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "overlap": true
    },
    {
      "name": "a 2x2 brick on another, one plate down into it",
      "a": { "part": "3003", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "3003", "position": [0, -16, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "overlap": true
    },
    {
      "name": "a Technic pin seated in a Technic brick's middle hole",
      "a": { "part": "3701", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "2780", "position": [0, 10, -10], "rotation": [0, 0, -1, 0, 1, 0, 1, 0, 0] },
      "overlap": false
    },
    {
      "name": "a second Technic brick on the pin's free end",
      "a": { "part": "3701", "position": [0, 0, -20], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "2780", "position": [0, 10, -10], "rotation": [0, 0, -1, 0, 1, 0, 1, 0, 0] },
      "overlap": false
    },
    {
      "name": "the two Technic bricks side by side on the pin",
      "a": { "part": "3701", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "3701", "position": [0, 0, -20], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "overlap": false
    },
    {
      "name": "a Technic pin pushed into the middle of a Technic brick's hole",
      "a": { "part": "3701", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
      "b": { "part": "2780", "position": [0, 10, 0], "rotation": [0, 0, -1, 0, 1, 0, 1, 0, 0] },
      "overlap": true
    }
  ]
}
```

```json edit path=cspell.json
<<<<<<< find
    "docs/specs/2026-12-14-part-data-converter-design.md"
  ],
=======
    "docs/specs/2026-12-14-part-data-converter-design.md",
    "references/shapes/**",
    "references/points/**"
  ],
>>>>>>> replace
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
clippy
corz
=======
clippy
connhole
corz
>>>>>>> replace
```

- [ ] **Step 4: Make the shape and point references with the spikes' Python converter**

The owner hands over the spikes' Python converter for this one use. It is not changed and not brought into the repository: the script below, kept outside the repository and not committed, imports its resolver (`formats.Resolver`, the one that matched the Rust spike on every part) and its connection-point reader (`convert.Library`), and only writes what they give in the reference format, with the SHA-256 of every file they read and the authors and licenses of the LDraw files. `$PROOF` is the folder of the spikes' tools and `$PYTHON` the Python they run under, both given by the owner and written nowhere in the repository; `$D` is an empty folder outside the repository. Save the script as `$D/make_references.py`:

<!-- cspell:disable -->

```python
"""Throwaway: run the spikes' Python converter once and write CHK-2/CHK-5 references.

    python -I make_references.py <proof_tools_dir> <ldraw_root> <shadow_root> <out_dir> shapes|points <part>...

Changes nothing in the converter: it imports formats.Resolver (shapes) and convert.Library (points)
and only writes their results in the reference format, with the SHA-256 of every file they read.
"""
import hashlib, json, os, sys

tools, ldraw_root, shadow_root, out, what, *parts = sys.argv[1:]
sys.path.insert(0, tools)
import convert, formats  # noqa: E402

MADE_BY = "the spikes' Python converter"


class Seen(dict):
    """The library index, noting every key looked up, found or not."""

    def __init__(self, found):
        super().__init__(found)
        self.looked = set()

    def get(self, key, default=None):
        self.looked.add(key)
        return super().get(key, default)

    def __contains__(self, key):
        self.looked.add(key)
        return super().__contains__(key)

    def __getitem__(self, key):
        self.looked.add(key)
        return super().__getitem__(key)


def sha(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def hashes(seen):
    return {key: (sha(dict.__getitem__(seen, key)) if dict.__contains__(seen, key) else None) for key in sorted(seen.looked)}


def licenses(text):
    """The license names a `!LICENSE` line's file is credited under, by the converter's own rule."""
    names = []
    if "CC BY 2.0" in text or "CCAL version 2.0" in text:
        names.append("CC BY 2.0")
    if "CC BY 4.0" in text:
        names.append("CC BY 4.0")
    return names or [text or "no license stated"]


def credits(seen):
    """The authors of every LDraw file read, under each license those files carry."""
    found = {}
    for key in sorted(seen.looked):
        if not dict.__contains__(seen, key):
            continue
        author = license = ""
        for number, line in enumerate(convert.read_lines(dict.__getitem__(seen, key))):
            words = line.split()
            if not words:
                continue
            if words[0] != "0":
                break
            rest = line[1:].strip()
            if number > 0 and rest.startswith("Author:"):
                author = rest[len("Author:"):].strip()
            elif number > 0 and rest.startswith("!LICENSE"):
                license = rest[len("!LICENSE"):].strip()
        for name in licenses(license):
            found.setdefault(name, set()).update([author] if author else [])
    return {name: sorted(authors) for name, authors in sorted(found.items())}


def write(folder, name, data):
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, name + ".json"), "w", encoding="utf-8", newline="\n") as handle:
        json.dump(data, handle, indent=None, separators=(",", ":"))
        handle.write("\n")


ldraw_index = convert.index(ldraw_root)
shadow_index = convert.index(shadow_root)
for name in parts:
    key = name + ".dat"
    if what == "shapes":
        seen = Seen(ldraw_index)
        tris, cols, _lines, _conds, _studs = formats.Resolver(seen, False, False).get(key)
        triangles = [[int(c), [float(v) for v in t.ravel()]] for t, c in zip(tris, cols)]
        ldraw = {k: v for k, v in hashes(seen).items() if v is not None}
        write(os.path.join(out, "shapes"), name, {"part": name, "made_by": MADE_BY, "ldraw": ldraw, "credits": credits(seen), "triangles": triangles})
        print(f"{name}: {len(triangles)} triangles from {len(ldraw)} files")
    else:
        library = convert.Library.__new__(convert.Library)
        library.ldraw, library.shadow = Seen(ldraw_index), Seen(shadow_index)
        library._lines, library._conns = {}, {}
        points = []
        for c in library.conns(key):
            values = {"gender": c["gender"], "caps": c["caps"], "center": str(c["center"]).lower(),
                      "slide": str(c["slide"]).lower(),
                      "secs": " ".join(f"{s['shape']} {s['r']!r} {s['len']!r}" for s in c["secs"])}
            if c["id"]:
                values["id"] = c["id"]
            points.append({"type": "cyl", "position": list(c["pos"]),
                           "orientation": [v for row in c["rot"] for v in row], "values": values})
        write(os.path.join(out, "points"), name, {
            "part": name, "made_by": MADE_BY, "types": ["cyl"],
            "ldraw": {k: v for k, v in hashes(library.ldraw).items() if v is not None},
            "shadow": hashes(library.shadow), "points": points})
        print(f"{name}: {len(points)} points")
```

<!-- cspell:enable -->

Then, from the repository root, in bash:

```sh
cargo build --release --locked
B=./target/release/brick-part-data
gh release download sources-2026-12-15-1 --pattern complete.zip --pattern shadow-library.zip --dir "$D"
$B sources unpack --archive "$D/complete.zip" --dest "$D/library"
$B sources unpack --archive "$D/shadow-library.zip" --dest "$D/shadow"
SHADOW=$(echo "$D"/shadow/LDCadShadowLibrary-*)
PARTS=(3001 3003 3004 3005 3008 3009 3010 2357 3622 3062b 3245c 3941 85080 6091 3020 3021 3022 3024 3710 3795 3034 3832 3460 2420 3070b 3069b 87079 3039 3040b 3298 4286 3044c 54200 15068 11477 93273 61678 50950 4740 3701 2780 3700 3894 32523 32316 32278 32009 6558 3673 43093 32054 3713 4519 32062 3648b 3937c01 73983 3680c01 3081cc01 245c02 3829c01)
"$PYTHON" -I "$D/make_references.py" "$PROOF" "$D/library/ldraw" "$SHADOW" references shapes "${PARTS[@]}"
"$PYTHON" -I "$D/make_references.py" "$PROOF" "$D/library/ldraw" "$SHADOW" references points 3003 3701 2780
```

Expected: 61 lines such as `3001: 700 triangles from 10 files`, the last `3829c01: 980 triangles from 23 files`; then `3003: 9 points`, `3701: 15 points`, `2780: 2 points`. `references/` holds 61 files in `shapes/`, about 3.8 MB, and 3 in `points/`.

- [ ] **Step 5: Run it to see it pass, and check the reference parts' build**

```sh
cargo test --locked --test reference_facts
P=$(for f in references/shapes/*.json; do printf -- '--part %s ' "$(basename "$f" .json)"; done)
$B shapes --ldraw "$D/library/ldraw" --out "$D/out" $P
$B connections --ldraw "$D/library/ldraw" --shadow "$SHADOW" --pins sources/pins.json --out "$D/out" $P
$B grids --ldraw "$D/library/ldraw" --out "$D/out" $P
$B references check --build "$D/out" --ldraw "$D/library/ldraw" --shadow "$SHADOW"
jq -c '.placements[] | [.name, .shared]' "$D/out/references.json"
```

Expected: 5 passed; `61 shapes written`, `61 parts with connection points`, `61 grids written`; the check exits 0 and prints `61 shapes, 3 connection points and 7 placements compared; 0 stale; 61 of 61 shape references made by the spikes' Python converter`; the placements share 0, 216, 3248, 0, 0, 0 and 78 cubes, in the order `placements.json` gives them.

- [ ] **Step 6: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 7: Commit**

```sh
git add tests/reference_facts.rs references cspell.json .cspell/brick-part-data.txt
git commit -m "feat(references): add the reference shapes, points and placements"
```

Expected: one commit, with 61 files in `references/shapes/` and 3 in `references/points/`.

### Task 6: Check the references on the pinned sources

**Implements:** CHK-2, CHK-2a, CHK-5, CHK-6

**Check:** On the pinned sources release, the reference parts' build passes the reference checks, and a changed source makes a reference stale without failing the build. The owner runs the commands of Task 5's Step 5 (the build and the check), and sees `61 shapes, 3 connection points and 7 placements compared; 0 stale; 61 of 61 shape references made by the spikes' Python converter`, exit 0. They open `references/points/3003.json` and see four `M` points at height 0 and four `F` points at 24 under them, and `references/shapes/3001.json` with `made_by` the spikes' Python converter, its `ldraw` checksums and its `credits`. Then, on a copy of the library with a comment added to the stud primitive, the check reports the 29 shape references that reach `stud.dat`, and 3003's connection points, as stale, and still exits 0. Last, remaking `3003` into a copy of `references/` gives the same triangles as the Python converter's file, in another order, and the same checksums, with `made_by` the converter at the branch's commit. The commands, with `$B`, `$D` and `$SHADOW` as in Task 5:

```sh
cp -r "$D/library" "$D/changed"
echo "0 // changed" >> "$D/changed/ldraw/p/stud.dat"
$B references check --build "$D/out" --ldraw "$D/changed/ldraw" --shadow "$SHADOW"
jq '[.shapes[] | select(.stale) | .part] | length' "$D/out/references.json"
cp -r references "$D/remade" && echo '{}' > "$D/remade/shapes/3003.json"
$B references remake --ldraw "$D/library/ldraw" --shadow "$SHADOW" --references "$D/remade" --part 3003
diff <(jq -c '(.triangles | sort), .ldraw' references/shapes/3003.json) \
  <(jq -c '(.triangles | sort), .ldraw' "$D/remade/shapes/3003.json")
```

Expected: the check prints a `shape reference stale, made from files changed since: stud.dat` line for each of 29 parts and `3003: connection points reference stale, made from files changed since: stud.dat`, then `61 shapes, 3 connection points and 7 placements compared; 29 stale; 61 of 61 shape references made by the spikes' Python converter`, and exits 0; `jq` prints `29`; the remake prints `3003: remade its shape and connection points`; `diff` prints nothing.
