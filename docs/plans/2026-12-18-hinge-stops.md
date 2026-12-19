# Where a hinge stops: implementation plan

<!-- cspell:words cacheinfo genderofs isize lckhng peekable signum -->

**Goal:** Give each release a file that says, for every hinge two parts can make, the angles at which it is free to turn, or why they are not known, worked out from the parts' drawn shapes.

**Architecture:** A new module, `joints`, reads the finger points of a build's connection files, finds the pairs that make a hinge, fills both parts in with cubes of 1/8 LDU, and turns one about the hinge's line a degree at a time. A new command, `joints`, runs it after `grids`, checks the pairs whose stops are known, puts in the corrections from `by-hand/stops.json`, and writes a working list. `package` publishes `joints/joints.json` from that list and compares it with the release before; the run report counts the hinges, and the review page draws a sample at their stops.

**Spec:** docs/specs/2026-12-18-joint-stops-design.md

**Implements:** JNT-1, JNT-4, JNT-5, STP-1, STP-2, STP-3, STP-3a, STP-4, STP-6, STP-7, STP-8, FIL-1, FIL-1a, FIL-2, FIL-3, FIL-4, FIL-5, FIL-6, FIX-1, FIX-2, FIX-3, FIX-4, VER-1, VER-2, VER-3, VER-4, VER-5, VER-6, VER-7, VER-8

This is the second of three stacked plans for the spec, each its own pull request: the missing points came first, and ball joints come last. Some of the IDs above cover both kinds of joint. This plan builds their hinge part, and the last plan adds the ball's: the 16 tilts in the file and its readme, `out`, the third pair of VER-1, the ball's reasons, counts and corrections.

All of this code was written and run in a scratch copy of the branch first. Each task's state passed the formatter, clippy, the whole test suite and the spelling check. A whole release was then built from the pinned sources against release 2.0.0, on 4 threads: 5,116 hinges in 13 minutes of a 15-minute build, with at most 4.3 GB of memory. The three known pairs are right, and no part's shape or solid grid changed. 3,676 of the hinges have an angle known at least one way; of the 1,440 that have none, 912 are of the control stick `73587a` and its prints, which are drawn already joined. `joints.json` is 360 KB, or 22 KB with gzip.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`; for Task 5 also `npm run viewer:types` and `npm run viewer:test`. No new dependency.
- American spelling in everything written.
- JNT-1: two finger points pair when their `group` and `radius` are the same, or both lack one, and either the same `seq` with one `genderofs` `M` and the other `F`, or a single finger with `genderofs` `M` in a gap whose width is within 0.5 LDU of it.
- STP-2, STP-7: cubes of 0.125 LDU, centered on whole multiples of it; the halves meet when a cube deeper than the allowance in one has its center nearest to one deeper than it in the other. The allowance is 0.15 LDU, or 0.3 when the `group` is `lckHng`.
- STP-4: free ranges whose ends are at most 6 degrees apart are joined, then those at most 6 degrees wide are dropped, then an end within 3 degrees of a right angle is set to it.
- STP-8: a locking hinge with no free range wider than 22 degrees is `catches`.
- VER-1, VER-7: `3938` on `3937`, `same`, 0 to 90 exactly; `4275b` with `4276b`, `opposite`, -108 to 108, each end give or take 2; `30383` in `30365`, `same`, from -53, give or take 2, to 90 or at most 94.
- VER-6: at most 60 minutes on GitHub's standard runner, with 4 threads and 16 GB.
- FIL-4: no format change. FIL-5: `joints/` is under CC BY-SA 4.0.
- No machine, person's computer or other project's repository or work item is named in anything committed.

## Decisions

Each is the session's call.

- **A command of its own writes a working list, and `package` publishes from it,** as for shapes, connections and grids. The list also holds each point's position and what became of the checks, which a reader does not need.
- **`by-hand/stops.json` holds both the known pairs and the corrections.** Both are facts about joints set by a person, and both need the files their parts were made from, so `sources.json` and `by-hand record` serve them as they serve the points. The corrections start empty: the first build showed none it needs.
- **`sources.json` gains six lines, made by the command and not printed here.** They are 44 KB of checksums. Task 3 gives the SHA-256 the file must have, and records it as an amendment with that reason, as plan 1 did.
- **No shortcut.** STP-2 allows looking every 4 degrees first. Trying every degree is fast enough, so nothing has to be proved about a shortcut, and STP-2's fixed list is not needed.
- **Each part is filled in once for each allowance, and kept as blocks of 8 cubes a side,** the empty and the full ones stored once. Kept as plain lists of cubes, the parts took more memory than a computer has.
- **The size limit of STP-6 is 3,000,000,000 cubes in a part's box.** A part over 500,000,000 is filled in alone, so that four threads never hold several at once. Four ways of joints are `skipped`: those of `75174c01`.
- **When both halves have a reason, the first half's is given.**
- **A wrong known pair fails the `joints` command once its list is written,** and fails `build` at the end, with the archive, the report and the page written, as the other checks do.
- **A correction that names a way the hinge does not go together is treated as naming no hinge** (FIX-4). One that names two is refused.
- **"Changed by more than 5 degrees" (VER-3) also lists a stop that came or went,** and a hinge with another number of free ranges. Angles are compared round the circle, so a range written a whole turn away counts as the same.
- **When the release before has no joints file, `joints` in `changes.json` and `moved` in the run report are `null`** (FIL-1a).
- **The page draws up to 20 hinges with a stop beside every hinge of the three known pairs.** One with no stop shows nothing to look at. The second half is blue, with a button for each end of each free range; a way with no known stop is drawn at 0.

## Review focus

- **The allowances are right for real parts.** No test can tell. The owner looks at the sample and at `30383` in `30365` (VER-7) on the review page: Task 6.
- **The filling of the solid grids was rewritten to go by rows, so that the finer one is fast enough.** Every grid must stay as it was. `tests/fill.rs` pins its results, and Task 6 checks that no grid of release 2.0.0 changed.
- **A row with no widths, or a `seq` that does not read.** It makes no hinge, and does not fail the build. Pinned by `reads_no_row_from_a_point_that_gives_none` (Task 1).
- **The angle turns the wrong way round.** Then every reader mirrors the stops. Pinned by `turns_the_second_half_about_the_y_of_the_first_half_by_the_right_hand_rule` (Task 2), with the readme's words pinned in Task 4.
- **The runner is slower, or has less memory to spare, than the trial.** Measured at the end of Task 3.

### Task 1: Find the finger points that make a hinge

**Implements:** JNT-1, JNT-4, JNT-5, VER-2, VER-8

**Test:** `cargo test --locked --test joint_pairs`

**Files:**
- Create: `src/joints.rs`, `src/joints/pairs.rs`, `src/joints/row.rs`
- Modify: `.cspell/brick-part-data.txt`, `src/lib.rs`
- Test: `tests/joint_pairs.rs`

**Interfaces:**
- Consumes: `connections::convert::Written`, a point as its file holds it.
- Produces: `joints::row::Row` (`read`, `allowance`, `locking`, `gaps`, `place`, `reads_both_ways`), `joints::row::{distance, SAME_PLACE}`, `joints::pairs::{Pair, pairs}`.

- [ ] **Step 1: Write the failing tests: the rules of JNT-1 with pairs that must not match, JNT-4, JNT-5, the order of an uneven row, and STP-7's allowances**

```rust path=tests/joint_pairs.rs
//! JNT-1, JNT-4, JNT-5, STP-3a and STP-7: which finger points of two parts make a hinge joint, where the
//! rows and gaps of fingers lie, and how deep a joint's halves may go into each other.

use std::collections::BTreeMap;

use brick_part_data::connections::convert::Written;
use brick_part_data::joints::pairs::{Pair, pairs};
use brick_part_data::joints::row::Row;
use serde_json::{Value, json};

const UPRIGHT: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// Turned so that the point's y runs toward the part's -x, as the parts the spec names have it.
const ALONG_X: [f64; 9] = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn point(position: [f64; 3], orientation: [f64; 9], values: &Value) -> Written {
    serde_json::from_value(json!({ "type": "fgr", "position": position, "orientation": orientation, "values": values }))
        .unwrap()
}

/// A row at `height` along y, with `gender` M when a finger comes first.
fn row(height: f64, gender: &str, seq: &str) -> Written {
    point([0.0, height, 0.0], UPRIGHT, &json!({ "genderofs": gender, "seq": seq }))
}

/// `row` with another value.
fn with(mut row: Written, name: &str, value: &str) -> Written {
    row.values.insert(name.to_owned(), value.to_owned());
    row
}

fn read(points: &[Written]) -> Vec<Row> {
    points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| Row::read(at, point))
        .collect()
}

fn found(parts: &[(&str, &[Written])]) -> Vec<Pair> {
    let parts: BTreeMap<String, Vec<Row>> = parts
        .iter()
        .map(|(name, points)| ((*name).to_owned(), read(points)))
        .collect();
    pairs(&parts)
}

fn pair(first: (&str, usize), second: (&str, usize), gap: Option<usize>) -> Pair {
    Pair {
        first: (first.0.to_owned(), first.1),
        second: (second.0.to_owned(), second.1),
        gap,
    }
}

#[test]
fn pairs_whole_rows_of_the_same_widths_one_starting_with_a_finger() {
    let base = row(0.0, "F", "18 4 18");
    let top = || row(0.0, "M", "18 4 18");
    assert_eq!(
        found(&[("a", &[base]), ("b", &[top()])]),
        [pair(("b", 0), ("a", 0), None)]
    );
    for other in [
        row(0.0, "M", "18 4 18"),
        row(0.0, "F", "18 4 17"),
        row(0.0, "F", "18 4 18 4"),
        with(row(0.0, "F", "18 4 18"), "radius", "4"),
        with(row(0.0, "F", "18 4 18"), "group", "hgBrC"),
    ] {
        assert_eq!(
            found(&[("a", std::slice::from_ref(&other)), ("b", &[top()])]),
            [],
            "{other:?}"
        );
    }
}

#[test]
fn pairs_rows_whose_group_and_radius_are_the_same_whatever_the_case() {
    let half =
        |gender: &str, group: &str, radius: &str| with(with(row(0.0, gender, "4 4"), "group", group), "radius", radius);
    let of =
        |radius: &str, group: &str| found(&[("a", &[half("M", "hgBrC", "4")]), ("b", &[half("F", group, radius)])]);
    assert_eq!(of("4.0", "HGBrC"), [pair(("a", 0), ("b", 0), None)]);
    assert_eq!(of("5", "hgBrC"), []);
    assert_eq!(of("4", "other"), []);
}

#[test]
fn puts_a_single_finger_in_each_gap_it_fits_to_half_an_ldu() {
    let finger = row(0.0, "M", "8");
    let of = |gender: &str, seq: &str| {
        found(&[
            ("finger", std::slice::from_ref(&finger)),
            ("row", &[row(0.0, gender, seq)]),
        ])
    };
    let gap = |gap: usize| pair(("finger", 0), ("row", 0), Some(gap));
    assert_eq!(of("M", "4 8 4"), [gap(0)]);
    assert_eq!(of("M", "4 8.5 4 7.5 4 8 4"), [gap(0), gap(1), gap(2)]);
    assert_eq!(of("M", "4 8.6 4 7.4 4"), []);
    assert_eq!(of("F", "8 4 8"), [gap(0), gap(1)]);
    // One gap alone pairs whole, by the first rule.
    assert_eq!(of("F", "8"), [pair(("finger", 0), ("row", 0), None)]);
    let female = found(&[("a", &[row(0.0, "F", "8")]), ("b", &[row(0.0, "M", "4 8 4")])]);
    assert_eq!(female, [], "a gap goes in no gap");
}

#[test]
fn pairs_a_part_with_another_of_its_own_kind() {
    assert_eq!(
        found(&[("a", &[row(0.0, "M", "4 4"), row(90.0, "F", "4 4")])]),
        [pair(("a", 0), ("a", 1), None)]
    );
}

#[test]
fn reads_no_row_from_a_point_that_gives_none() {
    let mut ball = row(0.0, "M", "8");
    ball.kind = "gen".to_owned();
    for point in [
        ball,
        row(0.0, "M", ""),
        row(0.0, "M", "4 wide"),
        row(0.0, "M", "4 0 4"),
        row(0.0, "N", "8"),
    ] {
        assert_eq!(Row::read(0, &point), None, "{point:?}");
    }
}

#[test]
fn lists_a_point_held_twice_once_and_keeps_one_that_is_not_the_same() {
    let part = [
        row(0.0, "M", "4 4"),
        row(0.9, "M", "4 4"),
        row(1.1, "M", "4 4"),
        with(row(0.0, "M", "4 4"), "group", "other"),
    ];
    let mate = [row(0.0, "F", "4 4")];
    assert_eq!(
        found(&[("part", &part), ("mate", &mate)]),
        [
            pair(("part", 0), ("mate", 0), None),
            pair(("part", 2), ("mate", 0), None)
        ]
    );
}

#[test]
fn leaves_out_the_joint_an_assembly_already_has() {
    let joined = [row(0.0, "M", "4 4"), row(0.5, "F", "4 4")];
    let apart = [row(0.0, "M", "4 4"), row(1.5, "F", "4 4")];
    let mate = [row(0.0, "F", "4 4")];
    assert_eq!(found(&[("joined", &joined), ("mate", &mate)]), []);
    assert_eq!(
        found(&[("apart", &apart), ("mate", &mate)]),
        [
            pair(("apart", 0), ("apart", 1), None),
            pair(("apart", 0), ("mate", 0), None)
        ]
    );
}

#[test]
fn leaves_open_the_gap_of_an_assembly_that_is_not_filled() {
    // The gaps of the row, from the top: 10 to 2, and -2 to -10. A finger is in the second.
    let assembly = [row(0.0, "M", "4 8 4 8 4"), row(-6.0, "M", "8")];
    let finger = [row(0.0, "M", "8")];
    assert_eq!(
        found(&[("assembly", &assembly), ("finger", &finger)]),
        [pair(("finger", 0), ("assembly", 0), Some(0))]
    );
}

#[test]
fn centers_an_uneven_row_on_its_point_unless_told_not_to() {
    // 30263's row at x -51: fingers from -60 to -54 and -46 to -42, so its gap's middle is at -50.
    let centered = point(
        [-51.0, 25.0, 230.0],
        ALONG_X,
        &json!({ "genderofs": "M", "seq": "6 8 4" }),
    );
    // 4715's at x -19: a finger to -16, then its gap to -12.
    let from_its_end = point(
        [-19.0, 0.0, 0.0],
        ALONG_X,
        &json!({ "center": "false", "genderofs": "M", "seq": "3 4 4" }),
    );
    let rows = read(&[centered, from_its_end]);
    assert_eq!(rows[0].middle, [-51.0, 25.0, 230.0]);
    assert_eq!(rows[0].gaps(), [(-1.0, 8.0)]);
    assert_eq!(rows[0].place(-1.0), [-50.0, 25.0, 230.0]);
    assert_eq!(rows[1].middle, [-13.5, 0.0, 0.0]);
    assert_eq!(rows[1].gaps(), [(0.5, 4.0)]);
    assert_eq!(rows[1].place(0.5), [-14.0, 0.0, 0.0]);
}

#[test]
fn goes_together_both_ways_only_when_the_row_reads_the_same_from_either_end() {
    for (seq, both) in [("4 8 4", true), ("8", true), ("4 8 6", false), ("4 4", false)] {
        assert_eq!(read(&[row(0.0, "M", seq)])[0].reads_both_ways(), both, "{seq}");
    }
}

#[test]
fn lets_the_halves_of_a_locking_hinge_go_deeper_into_each_other() {
    for seq in ["4.5 8 4.5", "8"] {
        let of = |row: Written| read(&[row])[0].allowance();
        assert_eq!(of(with(row(0.0, "M", seq), "group", "lckHng")), 0.3, "{seq}");
        assert_eq!(of(with(row(0.0, "M", seq), "group", "hgBrC")), 0.15, "{seq}");
        assert_eq!(of(row(0.0, "M", seq)), 0.15, "{seq}");
    }
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test joint_pairs`
Expected: FAIL: `joints` is not in the crate.

- [ ] **Step 3: Read the rows and pair them**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
kapoulkine
=======
kapoulkine
lckhng
>>>>>>> replace
```

```rust path=src/joints.rs
//! Joints: which finger points of two parts make a hinge (JNT-1, JNT-4, JNT-5).

pub mod pairs;
pub mod row;
```

```rust path=src/joints/pairs.rs
//! Which finger points of two parts make a hinge joint (JNT-1, JNT-4, JNT-5).

use std::collections::{BTreeMap, BTreeSet};

use crate::joints::row::{Row, SAME_PLACE, distance};

/// A hinge joint two parts can make: the rows that pair, by part and by the row's place in that part's
/// list, the first half's first (STP-3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pair {
    /// The half whose row starts with a finger, or is the single finger of JNT-1 item 2.
    pub first: (String, usize),
    /// The other half.
    pub second: (String, usize),
    /// The gap of the second half's row the single finger goes in, from 0 in the order of its widths;
    /// none when the two whole rows pair.
    pub gap: Option<usize>,
}

/// The rows of one part that can still join another, and the gaps of theirs that are filled.
struct Open<'a> {
    part: &'a str,
    rows: Vec<(usize, &'a Row)>,
    filled: BTreeSet<(usize, usize)>,
}

impl<'a> Open<'a> {
    /// Leaves out the rows that repeat one before them (JNT-5), and those already joined inside the part
    /// (JNT-4).
    fn new(part: &'a str, all: &'a [Row]) -> Self {
        let mut rows: Vec<(usize, &Row)> = Vec::new();
        for (at, row) in all.iter().enumerate() {
            if !rows.iter().any(|(_, kept)| kept.repeats(row)) {
                rows.push((at, row));
            }
        }
        let mut joined = BTreeSet::new();
        let mut filled = BTreeSet::new();
        for (a, first) in &rows {
            for (b, second) in &rows {
                if !first.in_line(second) {
                    continue;
                }
                let meets = |offset: f64| distance(&first.middle, &second.place(offset)) <= SAME_PLACE;
                if whole(first, second) {
                    if meets(0.0) {
                        joined.extend([*a, *b]);
                    }
                    continue;
                }
                let gaps = second.gaps();
                for gap in single(first, second) {
                    if meets(gaps[gap].0) {
                        joined.insert(*a);
                        filled.insert((*b, gap));
                        if gaps.len() == 1 {
                            joined.insert(*b);
                        }
                    }
                }
            }
        }
        rows.retain(|(at, _)| !joined.contains(at));
        Self { part, rows, filled }
    }
}

/// Whether the two rows pair whole, `first` starting with a finger (JNT-1 item 1).
fn whole(first: &Row, second: &Row) -> bool {
    first.finger_first() && !second.finger_first() && first.mates(second) && first.as_wide(second)
}

/// The gaps of `second` that `first`, if it is a single finger, goes in (JNT-1 item 2).
fn single(first: &Row, second: &Row) -> Vec<usize> {
    if first.single_finger() && first.mates(second) {
        second.gaps_for(first)
    } else {
        Vec::new()
    }
}

/// Every hinge joint two of `parts` can make, sorted; each part is given with its rows. A part can join
/// another of its own kind.
#[must_use]
pub fn pairs(parts: &BTreeMap<String, Vec<Row>>) -> Vec<Pair> {
    let open: Vec<Open> = parts.iter().map(|(part, rows)| Open::new(part, rows)).collect();
    let mut found = Vec::new();
    for a in &open {
        for (first_at, first) in a.rows.iter().filter(|(_, row)| row.finger_first()) {
            for b in &open {
                for (second_at, second) in &b.rows {
                    let gaps: Vec<Option<usize>> = if whole(first, second) {
                        vec![None]
                    } else {
                        single(first, second)
                            .into_iter()
                            .filter(|gap| !b.filled.contains(&(*second_at, *gap)))
                            .map(Some)
                            .collect()
                    };
                    found.extend(gaps.into_iter().map(|gap| Pair {
                        first: (a.part.to_owned(), *first_at),
                        second: (b.part.to_owned(), *second_at),
                        gap,
                    }));
                }
            }
        }
    }
    found.sort();
    found
}
```

```rust path=src/joints/row.rs
//! Rows of hinge fingers, read from a part's finger points: the line each turns about, its widths, and
//! what it must share with another to pair with it (JNT-1, JNT-4, JNT-5).

use crate::connections::convert::Written;
use crate::ldraw::file::Point;

/// How near, in LDU, two places count as the same one (JNT-4, JNT-5, FIL-1a).
pub const SAME_PLACE: f64 = 1.0;
/// How far the cosine between two directions may be from 1 and still count as along one line: less
/// than a degree.
const SAME_LINE: f64 = 1e-4;
/// How far two lengths may differ, in LDU, and still be the same.
const SAME_LENGTH: f64 = 1e-6;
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
fn unit(vector: Point) -> Option<Point> {
    let length = dot(&vector, &vector).sqrt();
    (length > SAME_LENGTH).then(|| vector.map(|value| value / length))
}
```

```rust edit path=src/lib.rs
<<<<<<< find
pub mod grids;
=======
pub mod grids;
pub mod joints;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joint_pairs`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add .cspell/brick-part-data.txt src/joints.rs src/joints/pairs.rs src/joints/row.rs src/lib.rs tests/joint_pairs.rs
git commit -m "feat(joints): find the finger points that make a hinge"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Work out where every hinge stops

**Implements:** STP-1, STP-2, STP-3, STP-3a, STP-4, STP-6, STP-7, STP-8, VER-2, VER-5, VER-8

**Test:** `cargo test --locked --test joint_ranges --test joints --test fill`

**Files:**
- Create: `src/joints/convert.rs`, `src/joints/half.rs`, `src/joints/hinge.rs`
- Modify: `.cspell/brick-part-data.txt`, `README.md`, `src/grids/fill.rs`, `src/joints.rs`, `src/main.rs`
- Test: `tests/joint_ranges.rs`, `tests/joints.rs`

**Interfaces:**
- Consumes: `Row` and `pairs` (Task 1); `grids::fill`, `grids::overlap::Placement`, `ldraw::resolve::Resolver`.
- Produces: `grids::fill::{flooded, Filled, Flooded}` inside the crate; `joints::half::Half`; `joints::hinge::{Way, place, free, ranges}`; `joints::convert::{Hinge, Stops, Reason, Joints, Counts, count, rows, work_out, write_list, read_list}`; the `joints` command.

- [ ] **Step 1: Write the failing tests: the ranges a turn gives, and small hinges whose stops geometry gives, run through the commands**

```rust path=tests/joint_ranges.rs
//! STP-3 and STP-4: the free ranges a hinge's whole free degrees make, and where a turned half goes.

use brick_part_data::joints::hinge::{Way, place, ranges};
use brick_part_data::joints::row::Row;
use serde_json::json;

/// The free ranges of a hinge free only from the first to the last degree of each of `free`; a degree can
/// be named a turn away.
fn tidied(free: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let is_free = |angle: i32| {
        free.iter().any(|[start, end]| {
            [angle - 360, angle, angle + 360]
                .iter()
                .any(|angle| (start..=end).contains(&angle))
        })
    };
    let mut degrees = [false; 360];
    for (angle, degree) in (-180..).zip(&mut degrees) {
        *degree = is_free(angle);
    }
    ranges(&degrees)
}

#[test]
fn gives_a_range_across_0_and_one_across_180() {
    assert_eq!(tidied(&[[-100, 50]]), [[-100, 50]]);
    assert_eq!(tidied(&[[72, 288]]), [[72, 288]]);
    assert_eq!(tidied(&[[150, 200], [-100, 20]]), [[-100, 20], [150, 200]]);
}

#[test]
fn gives_a_hinge_that_never_stops_one_whole_turn_and_one_always_stopped_none() {
    assert_eq!(tidied(&[[-180, 179]]), [[0, 360]]);
    assert_eq!(tidied(&[]), [[0; 2]; 0]);
}

#[test]
fn joins_two_ranges_whose_ends_are_at_most_6_degrees_apart() {
    assert_eq!(tidied(&[[-40, 10], [16, 50]]), [[-40, 50]]);
    assert_eq!(tidied(&[[-40, 10], [17, 50]]), [[-40, 10], [17, 50]]);
}

#[test]
fn joins_a_range_to_itself_when_its_own_ends_nearly_meet() {
    assert_eq!(tidied(&[[-160, 194]]), [[0, 360]]);
    assert_eq!(tidied(&[[-160, 193]]), [[-160, 193]]);
}

#[test]
fn drops_a_range_at_most_6_degrees_wide() {
    assert_eq!(tidied(&[[-40, 10], [20, 26]]), [[-40, 10]]);
    assert_eq!(tidied(&[[-40, 10], [20, 27]]), [[-40, 10], [20, 27]]);
}

#[test]
fn joins_before_it_drops() {
    assert_eq!(tidied(&[[20, 24], [30, 34]]), [[20, 34]]);
}

#[test]
fn sets_an_end_within_3_degrees_of_a_right_angle_to_it() {
    assert_eq!(tidied(&[[-3, 87]]), [[0, 90]]);
    assert_eq!(tidied(&[[3, 93]]), [[0, 90]]);
    assert_eq!(tidied(&[[-4, 86]]), [[-4, 86]]);
    assert_eq!(tidied(&[[-93, 183]]), [[-90, 180]]);
}

#[test]
fn starts_every_range_from_minus_180_to_179() {
    assert_eq!(tidied(&[[178, 230]]), [[-180, -130]]);
    assert_eq!(tidied(&[[-178, -130]]), [[-180, -130]]);
}

#[test]
fn turns_the_second_half_about_the_y_of_the_first_half_by_the_right_hand_rule() {
    let row = |position: [f64; 3]| {
        let point = serde_json::from_value(json!({
            "type": "fgr", "position": position, "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
            "values": { "genderofs": "M", "seq": "8" },
        }))
        .unwrap();
        Row::read(0, &point).unwrap()
    };
    let (first, second) = (row([10.0, 0.0, 0.0]), row([0.0, 5.0, 0.0]));
    let at = |way: Way, angle: i32, place_in_second: [f64; 3]| {
        let placed = place((&first, first.middle), (&second, second.middle), way, angle);
        [0, 1, 2].map(|axis| {
            let turned: f64 = (0..3)
                .map(|from| placed.rotation[3 * axis + from] * place_in_second[from])
                .sum();
            (turned + placed.position[axis]).round()
        })
    };
    // The middles meet whatever the angle; a place 3 LDU along the second half's x shows the turn.
    for way in [Way::Same, Way::Opposite] {
        assert_eq!(at(way, 37, [0.0, 5.0, 0.0]), [10.0, 0.0, 0.0]);
        assert_eq!(at(way, 0, [3.0, 5.0, 0.0]), [13.0, 0.0, 0.0]);
        assert_eq!(at(way, 90, [3.0, 5.0, 0.0]), [10.0, 0.0, -3.0]);
    }
    assert_eq!(at(Way::Same, 0, [0.0, 7.0, 0.0]), [10.0, 2.0, 0.0]);
    assert_eq!(at(Way::Opposite, 0, [0.0, 7.0, 0.0]), [10.0, -2.0, 0.0]);
}
```

```rust path=tests/joints.rs
//! STP-1, STP-2, STP-6 to STP-8 and VER-5 from the command line: the joints command works out where small
//! hinges with known stops stop, says why when it cannot, and gives the same list on any number of
//! threads.

use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A box: its lowest and its highest corner.
type Cuboid = [[f64; 3]; 2];

/// The faces of `cuboid` as LDraw quads, the one at its lowest x open by a slit half an LDU wide when
/// `slit`.
fn faces(cuboid: Cuboid, slit: bool) -> String {
    let [[x0, y0, z0], [x1, y1, z1]] = cuboid;
    let mut text = String::new();
    let mut quad = |corners: [[f64; 3]; 4]| {
        write!(text, "4 16").unwrap();
        for corner in corners {
            write!(text, " {} {} {}", corner[0], corner[1], corner[2]).unwrap();
        }
        text.push('\n');
    };
    quad([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]);
    quad([[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]);
    quad([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]]);
    quad([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]);
    quad([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]);
    let middle = f64::midpoint(z0, z1);
    let sides = if slit {
        vec![(z0, middle - 0.25), (middle + 0.25, z1)]
    } else {
        vec![(z0, z1)]
    };
    for (low, high) in sides {
        quad([[x0, y0, low], [x0, y1, low], [x0, y1, high], [x0, y0, high]]);
    }
    text
}

/// A part of `cuboids`, with the finger points `points` gives as Shadow Library lines' values.
struct Part<'a> {
    name: &'a str,
    cuboids: &'a [Cuboid],
    slit: bool,
    points: &'a [&'a str],
}

/// A finger 4 LDU wide along y about the origin, with an arm out to x 12.
const FINGER: Cuboid = [[-2.0, -2.0, -2.0], [12.0, 2.0, 2.0]];
/// The same, half an LDU wider on each side, so a place in the middle of that is a quarter of an LDU deep in
/// both halves: deeper than the allowance of a plain hinge, not than that of a locking one.
const WIDE_FINGER: Cuboid = [[-2.0, -2.5, -2.0], [12.0, 2.5, 2.0]];
/// Two prongs round a gap 4 LDU wide, and the wall at x -6 they stand on.
const FORK: [Cuboid; 3] = [
    [[-14.0, 2.0, -2.0], [2.0, 4.0, 2.0]],
    [[-14.0, -4.0, -2.0], [2.0, -2.0, 2.0]],
    [[-14.0, -4.0, -2.0], [-6.0, 4.0, 2.0]],
];
/// A slot that holds an arm from both sides, 3.5 LDU from the hinge's line, and from behind.
const SLOT: [Cuboid; 3] = [
    [[-14.0, -4.0, 3.5], [14.0, 4.0, 14.0]],
    [[-14.0, -4.0, -14.0], [14.0, 4.0, -3.5]],
    [[-14.0, -4.0, -4.0], [-6.0, 4.0, 4.0]],
];

/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then builds them with every command
/// the joints command needs.
fn build(dir: &Path, parts: &[Part]) {
    for part in parts {
        let mut text = format!(
            "0 {}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n",
            part.name
        );
        for cuboid in part.cuboids {
            text.push_str(&faces(*cuboid, part.slit));
        }
        let mut shadow = String::new();
        for point in part.points {
            writeln!(shadow, "0 !LDCAD SNAP_FGR {point}").unwrap();
        }
        write_files(
            dir,
            &[
                (&format!("ldraw/parts/{}.dat", part.name), &text),
                (&format!("shadow/parts/{}.dat", part.name), &shadow),
            ],
        );
    }
    fs::create_dir_all(dir.join("ldraw/p")).unwrap();
    write_files(
        dir,
        &[
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
        ],
    );
    let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
    for args in [
        &["shapes", "--ldraw", "ldraw", "--out", "out"][..],
        &[
            "connections",
            "--ldraw",
            "ldraw",
            "--shadow",
            "shadow",
            "--pins",
            pins,
            "--out",
            "out",
        ],
        &["grids", "--ldraw", "ldraw", "--out", "out"],
    ] {
        succeeds(&command(dir, "4", args));
    }
}

fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
}

/// The hinges the joints command lists.
fn hinges(dir: &Path) -> Vec<Value> {
    let text = fs::read_to_string(dir.join("out/joints.json")).unwrap();
    let mut list: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(list["hinges"].take()).unwrap()
}

/// What the list says of the hinge of `first` and `second`.
fn hinge(hinges: &[Value], first: &str, second: &str) -> Value {
    let mut found = hinges.iter().filter(|hinge| hinge["parts"] == json!([first, second]));
    let hinge = found
        .next()
        .unwrap_or_else(|| panic!("no hinge of {first} and {second}"));
    assert!(found.next().is_none(), "{first} and {second} make more than one");
    hinge.clone()
}

/// Asserts that `stops` is one free range from `start` to `end`, give or take 3 degrees.
fn assert_range(stops: &Value, start: i32, end: i32) {
    let ranges: Vec<[i32; 2]> = serde_json::from_value(stops.clone()).unwrap_or_else(|_| panic!("{stops}"));
    let [range] = ranges[..] else {
        panic!("{stops}");
    };
    assert!((range[0] - start).abs() <= 3 && (range[1] - end).abs() <= 3, "{stops}");
}

#[test]
fn stops_a_hinge_where_its_halves_meet() {
    let dir = tempfile::tempdir().unwrap();
    build(
        dir.path(),
        &[
            Part {
                name: "finger",
                cuboids: &[FINGER],
                slit: false,
                points: &["[genderOfs=M] [seq=4]"],
            },
            // The same finger, its x direction turned half round.
            Part {
                name: "turned",
                cuboids: &[FINGER],
                slit: false,
                points: &["[genderOfs=M] [seq=4] [ori=-1 0 0 0 1 0 0 0 -1]"],
            },
            Part {
                name: "fork",
                cuboids: &FORK,
                slit: false,
                points: &["[genderOfs=M] [seq=2 4 2]"],
            },
        ],
    );
    let output = joints(dir.path(), "4");
    succeeds(&output);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("2 hinge joints in "));
    let hinges = hinges(dir.path());
    let straight = hinge(&hinges, "finger", "fork");
    assert_eq!(straight["points"], json!([0, 0]));
    assert_eq!(straight["gap"], 0);
    // With the allowance of 0.15 taken off both, the arm's edge is 1.85 LDU from its middle, and the wall's
    // corner 6.15 behind the hinge and 1.85 to the side. They meet at 180 - 2 * atan(1.85 / 6.15) degrees.
    for way in ["same", "opposite"] {
        assert_range(&straight[way], -147, 147);
    }
    let turned = hinge(&hinges, "turned", "fork");
    for way in ["same", "opposite"] {
        assert_range(&turned[way], 33, 327);
    }
}

#[test]
fn lets_only_the_halves_of_a_locking_hinge_overlap_by_half_an_ldu() {
    let dir = tempfile::tempdir().unwrap();
    // Two rows that pair whole: a finger above a gap, and a gap above a finger.
    let above: Cuboid = [[-2.0, -0.5, -2.0], [12.0, 4.0, 2.0]];
    let below: Cuboid = [[-12.0, -4.0, -2.0], [2.0, 0.0, 2.0]];
    let locking = "[genderOfs=M] [seq=4] [group=lckHng]";
    let grouped = "[genderOfs=M] [seq=4] [group=hgBrC]";
    let part = |name, cuboids, points| Part {
        name,
        cuboids,
        slit: false,
        points,
    };
    build(
        dir.path(),
        &[
            part("finger", &[WIDE_FINGER], &["[genderOfs=M] [seq=4]"]),
            part("finger-grouped", &[WIDE_FINGER], &[grouped]),
            part("finger-locking", &[WIDE_FINGER], &[locking]),
            part("fork", &FORK, &["[genderOfs=M] [seq=2 4 2]"]),
            part("fork-grouped", &FORK, &["[genderOfs=M] [seq=2 4 2] [group=hgBrC]"]),
            part("fork-locking", &FORK, &["[genderOfs=M] [seq=2 4 2] [group=lckHng]"]),
            part("above", &[above], &["[genderOfs=M] [seq=4 4]"]),
            part("above-locking", &[above], &["[genderOfs=M] [seq=4 4] [group=lckHng]"]),
            part("below", &[below], &["[genderOfs=F] [seq=4 4]"]),
            part("below-locking", &[below], &["[genderOfs=F] [seq=4 4] [group=lckHng]"]),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let hinges = hinges(dir.path());
    assert_eq!(hinge(&hinges, "finger", "fork")["same"], "blocked");
    assert_eq!(hinge(&hinges, "finger-grouped", "fork-grouped")["same"], "blocked");
    assert_range(&hinge(&hinges, "finger-locking", "fork-locking")["same"], -150, 150);
    assert_eq!(hinge(&hinges, "above", "below")["same"], "blocked");
    let whole = hinge(&hinges, "above-locking", "below-locking");
    assert_eq!(whole["same"], json!([[0, 360]]));
    assert_eq!(
        whole.get("opposite"),
        None,
        "a row that reads one way goes together one way"
    );
}

#[test]
fn says_a_locking_hinge_held_at_one_click_catches_and_keeps_a_plain_ones_range() {
    let dir = tempfile::tempdir().unwrap();
    let part = |name, cuboids, points| Part {
        name,
        cuboids,
        slit: false,
        points,
    };
    build(
        dir.path(),
        &[
            part("finger", &[FINGER], &["[genderOfs=M] [seq=4]"]),
            part("finger-locking", &[FINGER], &["[genderOfs=M] [seq=4] [group=lckHng]"]),
            part("slot", &SLOT, &["[genderOfs=M] [seq=2 4 2]"]),
            part("slot-locking", &SLOT, &["[genderOfs=M] [seq=2 4 2] [group=lckHng]"]),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let hinges = hinges(dir.path());
    let plain = hinge(&hinges, "finger", "slot");
    assert_range(&plain["same"], -7, 7);
    let locking = hinge(&hinges, "finger-locking", "slot-locking");
    assert_eq!(
        (&locking["same"], &locking["opposite"]),
        (&json!("catches"), &json!("catches"))
    );
}

#[test]
fn trusts_no_solid_that_is_hollow_at_the_joint_and_one_that_is_hollow_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    // A block 60 LDU off whose solid leaks out by a slit too narrow for the solid grid to show.
    let far: Cuboid = [[-2.0, 58.0, -2.0], [12.0, 62.0, 2.0]];
    let part = |name, cuboids, slit, points| Part {
        name,
        cuboids,
        slit,
        points,
    };
    build(
        dir.path(),
        &[
            part("hollow", &[FINGER], true, &["[genderOfs=M] [seq=4]"]),
            part("fork", &FORK, false, &["[genderOfs=M] [seq=2 4 2]"]),
        ],
    );
    let text = fs::read_to_string(dir.path().join("ldraw/parts/hollow.dat")).unwrap();
    // The finger drawn closed, with the leaking block beside it.
    let both = faces(FINGER, false) + &faces(far, true);
    let header: String = text.lines().take(4).flat_map(|line| [line, "\n"]).collect();
    write_files(
        dir.path(),
        &[
            ("ldraw/parts/elsewhere.dat", &(header + &both)),
            (
                "shadow/parts/elsewhere.dat",
                "0 !LDCAD SNAP_FGR [genderOfs=M] [seq=4]\n0 !LDCAD SNAP_FGR [genderOfs=M] [seq=4] [pos=0 60 0]\n",
            ),
        ],
    );
    build(dir.path(), &[]);
    succeeds(&joints(dir.path(), "4"));
    let hinges = hinges(dir.path());
    assert_eq!(hinge(&hinges, "hollow", "fork")["same"], "no-solid");
    let elsewhere: Vec<&Value> = hinges
        .iter()
        .filter(|hinge| hinge["parts"] == json!(["elsewhere", "fork"]))
        .collect();
    assert_eq!(elsewhere.len(), 2);
    assert_range(&elsewhere[0]["same"], -147, 147);
    assert_eq!(elsewhere[1]["same"], "no-solid");
}

#[test]
fn gives_the_same_list_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    let part = |name, cuboids, points| Part {
        name,
        cuboids,
        slit: false,
        points,
    };
    build(
        dir.path(),
        &[
            part("a", &[FINGER], &["[genderOfs=M] [seq=4]"]),
            part("b", &[FINGER], &["[genderOfs=M] [seq=4]"]),
            part("fork", &FORK, &["[genderOfs=M] [seq=2 4 2]"]),
        ],
    );
    succeeds(&joints(dir.path(), "1"));
    let one = hinges(dir.path());
    succeeds(&joints(dir.path(), "8"));
    assert_eq!(one, hinges(dir.path()));
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test joint_ranges --test joints --test fill`
Expected: FAIL: `joints::hinge` is not in the crate, and there is no `joints` command.

- [ ] **Step 3: Fill the parts in, turn them, and list the stops**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
serde
=======
serde
signum
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
each part's shape, its connection points, and its solid form.
=======
each part's shape, its connection points, its solid form, and where a hinge of two parts stops.
>>>>>>> replace
<<<<<<< find
solid grid for telling when parts overlap, writes the tables that lead renamed parts and
=======
solid grid for telling when parts overlap, works out which parts make a hinge and the angles at which it
stops, writes the tables that lead renamed parts and
>>>>>>> replace
<<<<<<< find
checksums, its size and whether it is suspect, or why it has none.
=======
checksums, its size and whether it is suspect, or why it has none.

From an unpacked LDraw library, and the folder the three commands above wrote into:

```sh
cargo run --release -- joints --ldraw <library>/ldraw --build <folder>
```

It finds every two finger points that make a hinge, fills in both parts with cubes of 1/8 LDU, and turns one
about the hinge's line, a degree at a time, to find the angles at which the two do not meet. All parts take
about 15 minutes on four threads and 5 GB of memory. `<folder>/joints.json` lists every hinge with its free
ranges or why they are not known.
>>>>>>> replace
````

```rust edit path=src/grids/fill.rs
<<<<<<< find
pub fn fill(triangles: &[Triangle]) -> Result<Fill> {
=======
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
>>>>>>> replace
<<<<<<< find
    let triangles: Vec<&[Point; 3]> = triangles
=======
    let triangles: Vec<[Point; 3]> = triangles
>>>>>>> replace
<<<<<<< find
        .map(|triangle| &triangle.corners)
=======
        .map(|triangle| {
            triangle
                .corners
                .map(|corner| corner.map(|value| value * f64::from(per_ldu)))
        })
>>>>>>> replace
<<<<<<< find
    let Some((low, high)) = cube_bounds(triangles.iter().copied()) else {
=======
    let Some((low, high)) = cube_bounds(triangles.iter()) else {
>>>>>>> replace
<<<<<<< find
    if cubes > CUBE_LIMIT {
        return Ok(Fill::TooBig(cubes));
=======
    if cubes > limit {
        return Ok(Flooded::TooBig(cubes));
>>>>>>> replace
<<<<<<< find
    Ok(space.shrink(&mut state).map_or(Fill::Empty, Fill::Solid))
=======
    Ok(Flooded::Filled(Filled { space, state }))
>>>>>>> replace
<<<<<<< find
/// flood starts from one cube of that layer and never steps off the box.
=======
/// flood starts from one cube of that layer and never steps off the box. It goes by whole runs of cubes
/// along x, so what it has yet to visit stays small however big the box is.
>>>>>>> replace
<<<<<<< find
    let start = space.strides.iter().sum::<usize>();
    state[start] = OUTSIDE;
    let mut stack = vec![to_u32(start)];
=======
    let mut stack = vec![to_u32(space.strides.iter().sum::<usize>())];
>>>>>>> replace
<<<<<<< find
        for stride in space.strides {
            for next in [index - stride, index + stride] {
                if state[next] == EMPTY {
                    state[next] = OUTSIDE;
                    stack.push(to_u32(next));
=======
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
>>>>>>> replace
<<<<<<< find

fn to_usize(value: u32) -> usize {
=======

fn to_i64(value: usize) -> i64 {
    i64::try_from(value).expect("the box is under the limit")
}

fn to_usize(value: u32) -> usize {
>>>>>>> replace
```

```rust edit path=src/joints.rs
<<<<<<< find
//! Joints: which finger points of two parts make a hinge (JNT-1, JNT-4, JNT-5).

pub mod pairs;
=======
//! Joints: which finger points of two parts make a hinge, and where the hinge stops, worked out by
//! turning one part about the hinge's line until the two meet (JNT-1, JNT-4, JNT-5, STP-1 to STP-4, STP-6
//! to STP-8).

pub mod convert;
pub mod half;
pub mod hinge;
pub mod pairs;
>>>>>>> replace
```

```rust path=src/joints/convert.rs
//! Working out every hinge joint of a build: which parts make one, the stops of each, and the list the
//! package command and the checks read them from (STP-1, STP-6, STP-8).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::convert::{LIST_FILE as CONNECTIONS_LIST, Written};
use crate::grids::convert::LIST_FILE as GRIDS_LIST;
use crate::grids::fill::{Flooded, Grid, flooded};
use crate::joints::half::{Half, PER_LDU, hollow};
use crate::joints::hinge::{self, Way};
use crate::joints::pairs::{Pair, pairs};
use crate::joints::row::Row;
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::shapes::convert::LIST_FILE as SHAPES_LIST;

/// The list of joints, inside the output folder: a working file, not in the archive.
pub const LIST_FILE: &str = "joints.json";
/// The most cubes of STP-2's solid a part's bounding box may hold: more, and its joints are not worked
/// out (STP-6). At a byte a cube, the largest takes 3 GB while it is filled in.
pub const CUBE_LIMIT: u64 = 3_000_000_000;
/// The most cubes a part may hold to be filled in beside others, one a thread, so that four at once stay
/// well inside the memory of the runner that builds a release.
const TOGETHER_LIMIT: u64 = 500_000_000;
/// How wide, in degrees, a locking hinge's free range may be and still be no more than one click (STP-8).
const ONE_CLICK: i32 = 22;

/// Why a joint's stops are not worked out (STP-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// A half has no solid to trust.
    NoSolid,
    /// The halves meet at every angle, or all but a few.
    Blocked,
    /// The drawn teeth of a locking hinge hold it at one click.
    Catches,
    /// A half is too big to fill in.
    Skipped,
    /// A correction says its stops are not to be trusted.
    ByHand,
}

impl Reason {
    /// Its name, as a release gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::NoSolid => "no-solid",
            Self::Blocked => "blocked",
            Self::Catches => "catches",
            Self::Skipped => "skipped",
            Self::ByHand => "by-hand",
        }
    }
}

/// What is known of where a joint stops, one way of going together: its free ranges, in degrees, or why
/// they are not worked out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Stops {
    /// Its free ranges, each from its first angle to its last.
    Free(Vec<[i32; 2]>),
    /// Why they are not worked out.
    Unknown(Reason),
}

impl Stops {
    /// What is known, in words: the free ranges, or the reason there are none.
    #[must_use]
    pub fn in_words(&self) -> String {
        match self {
            Self::Free(ranges) => {
                let ranges: Vec<String> = ranges.iter().map(|[start, end]| format!("{start} to {end}")).collect();
                ranges.join(" and ")
            }
            Self::Unknown(reason) => format!("no known angle (`{}`)", reason.name()),
        }
    }

    /// What a count of joints files them under: `stops`, `free` when the hinge never stops, or the reason
    /// they are not worked out.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Free(ranges) if *ranges == [[0, 360]] => "free",
            Self::Free(_) => "stops",
            Self::Unknown(reason) => reason.name(),
        }
    }
}

/// A hinge joint and its stops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hinge {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// Where those points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// The gap of the second half's row the first half's finger goes in, from 0, when it is a single
    /// finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// Its stops with the two y directions the same way.
    pub same: Stops,
    /// Its stops with them opposite ways, when the halves go together so too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opposite: Option<Stops>,
}

impl Hinge {
    /// What is known of its stops when its halves go together `way`; none when they do not go so.
    #[must_use]
    pub fn stops(&self, way: Way) -> Option<&Stops> {
        match way {
            Way::Same => Some(&self.same),
            Way::Opposite => self.opposite.as_ref(),
        }
    }

    /// Each way its halves go together, with what is known of its stops.
    pub fn ways(&self) -> impl Iterator<Item = (Way, &Stops)> {
        [Way::Same, Way::Opposite]
            .into_iter()
            .filter_map(|way| Some((way, self.stops(way)?)))
    }
}

/// Every hinge joint of a build, as its list holds them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Joints {
    /// The hinge joints, sorted by their parts, their points and their gap.
    pub hinges: Vec<Hinge>,
    /// How long working them out took, in seconds.
    pub seconds: f64,
}

/// How many joints of a kind there are, and how many of each way they go together have stops, never
/// stop (`free`), or are not worked out, by reason.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// The joints.
    pub joints: usize,
    /// The ways, by what is known of their stops.
    pub ways: BTreeMap<String, usize>,
}

/// A part's entry in the lists the other commands wrote.
#[derive(Deserialize)]
struct Listed {
    name: String,
    shape: Option<serde_json::Value>,
    connections: Option<File>,
    grid: Option<File>,
}

#[derive(Deserialize)]
struct File {
    file: String,
    #[serde(default)]
    suspect: bool,
}

#[derive(Deserialize)]
struct List {
    parts: Vec<Listed>,
}

#[derive(Deserialize)]
struct PointsFile {
    points: Vec<Written>,
}

/// One row of a part, as the other half meets it.
type Halves = Vec<Result<Arc<Half>, Reason>>;

/// The rows of fingers of each part of the build in `build` that has a shape.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub fn rows(build: &Path) -> Result<BTreeMap<String, Vec<Row>>> {
    let shaped: BTreeSet<String> = read::<List>(&build.join(SHAPES_LIST))?
        .parts
        .into_iter()
        .filter(|part| part.shape.is_some())
        .map(|part| part.name)
        .collect();
    let mut found = BTreeMap::new();
    for part in read::<List>(&build.join(CONNECTIONS_LIST))?.parts {
        let Some(file) = part.connections.filter(|_| shaped.contains(&part.name)) else {
            continue;
        };
        let rows: Vec<Row> = read::<PointsFile>(&build.join(&file.file))?
            .points
            .iter()
            .enumerate()
            .filter_map(|(at, point)| Row::read(at, point))
            .collect();
        if !rows.is_empty() {
            found.insert(part.name, rows);
        }
    }
    Ok(found)
}

/// Works out every hinge joint of the build in `build`, whose parts are in `library`, sorted by its parts,
/// its points and its gap.
///
/// # Errors
///
/// Fails when a file the other commands wrote cannot be read, or a part no longer resolves.
pub fn work_out(library: &Library, build: &Path) -> Result<Vec<Hinge>> {
    let rows = rows(build)?;
    let pairs = pairs(&rows);
    let grids: BTreeMap<String, File> = read::<List>(&build.join(GRIDS_LIST))?
        .parts
        .into_iter()
        .filter_map(|part| Some((part.name, part.grid?)))
        .collect();
    let resolver = Resolver::new(library);
    let used: BTreeSet<&str> = pairs
        .iter()
        .flat_map(|pair| [pair.first.0.as_str(), pair.second.0.as_str()])
        .collect();
    let fill_in = |part: &str, limit: u64| -> Result<Option<Halves>> {
        let rows = &rows[part];
        let Some(grid) = grids.get(part).filter(|grid| !grid.suspect) else {
            return Ok(Some(vec![Err(Reason::NoSolid); rows.len()]));
        };
        let path = build.join(&grid.file);
        let grid = Grid::from_bytes(&fs::read(&path).with_context(|| format!("reading {}", path.display()))?)?;
        let part_shape = resolver.resolve(&format!("{part}.dat"))?;
        let Flooded::Filled(filled) = flooded(&part_shape.triangles, PER_LDU, limit)? else {
            return Ok(None);
        };
        let mut made: Vec<(f64, Arc<Half>)> = Vec::new();
        let mut halves = Vec::new();
        for row in rows {
            if hollow(&filled, &grid, row) {
                halves.push(Err(Reason::NoSolid));
                continue;
            }
            let allowance = row.allowance();
            let known = made.iter().position(|(other, _)| other.total_cmp(&allowance).is_eq());
            let known = known.unwrap_or_else(|| {
                made.push((allowance, Arc::new(Half::new(&filled, allowance))));
                made.len() - 1
            });
            halves.push(Ok(Arc::clone(&made[known].1)));
        }
        Ok(Some(halves))
    };
    let mut halves: BTreeMap<&str, Option<Halves>> = used
        .par_iter()
        .map(|part| Ok((*part, fill_in(part, TOGETHER_LIMIT)?)))
        .collect::<Result<_>>()?;
    for (part, halves) in halves.iter_mut().filter(|(_, halves)| halves.is_none()) {
        *halves = fill_in(part, CUBE_LIMIT)?;
    }
    Ok(pairs.par_iter().map(|pair| stops(pair, &rows, &halves)).collect())
}

fn stops(pair: &Pair, rows: &BTreeMap<String, Vec<Row>>, halves: &BTreeMap<&str, Option<Halves>>) -> Hinge {
    let Pair { first, second, gap } = pair;
    let (first_row, second_row) = (&rows[&first.0][first.1], &rows[&second.0][second.1]);
    let offset = gap.map_or(0.0, |gap| second_row.gaps()[gap].0);
    let half = |(part, at): &(String, usize)| match &halves[part.as_str()] {
        Some(halves) => halves[*at].as_ref().map_err(|reason| *reason),
        None => Err(Reason::Skipped),
    };
    let work_out = |way: Way| {
        let (a, b) = match (half(first), half(second)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(reason), _) | (_, Err(reason)) => return Stops::Unknown(reason),
        };
        let free = hinge::free(a, b, |angle| {
            hinge::place(
                (first_row, first_row.middle),
                (second_row, second_row.place(offset)),
                way,
                angle,
            )
        });
        let ranges = hinge::ranges(&free);
        if ranges.is_empty() {
            Stops::Unknown(Reason::Blocked)
        } else if first_row.locking() && ranges.iter().all(|[start, end]| end - start <= ONE_CLICK) {
            Stops::Unknown(Reason::Catches)
        } else {
            Stops::Free(ranges)
        }
    };
    Hinge {
        parts: [first.0.clone(), second.0.clone()],
        points: [first_row.point, second_row.point],
        positions: [first_row.position, second_row.position],
        gap: *gap,
        same: work_out(Way::Same),
        opposite: (gap.is_some() || first_row.reads_both_ways()).then(|| work_out(Way::Opposite)),
    }
}

/// Counts `hinges`, and each way they go together by what is known of its stops.
#[must_use]
pub fn count(hinges: &[Hinge]) -> Counts {
    let mut counts = Counts {
        joints: hinges.len(),
        ..Counts::default()
    };
    for (_, stops) in hinges.iter().flat_map(Hinge::ways) {
        *counts.ways.entry(stops.kind().to_owned()).or_default() += 1;
    }
    counts
}

/// Writes the list of joints into `out`, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(joints: &Joints, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string(joints)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads the list of joints of the build in `build`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold one.
pub fn read_list(build: &Path) -> Result<Joints> {
    read(&build.join(LIST_FILE))
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

```rust path=src/joints/half.rs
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
fn each(low: [i64; 3], high: [i64; 3], mut f: impl FnMut([i64; 3])) {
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
```

```rust path=src/joints/hinge.rs
//! Turning a hinge: how its two halves go together, the angles at which they do not meet, and the free
//! ranges those make (STP-2 to STP-4).

use serde::{Deserialize, Serialize};

use crate::grids::overlap::Placement;
use crate::joints::half::{Half, PER_LDU, cube, to_f64};
use crate::joints::row::{Row, along, cross};
use crate::ldraw::file::Point;

/// The whole degrees of a turn.
const TURN: i32 = 360;
/// A value for each whole degree of a turn, from -180 on.
pub type Degrees = [bool; 360];
/// The widest stretch, in degrees, free or not, that is tidied away (STP-4).
const NARROW: i32 = 6;
/// How near a right angle an end is set to it, in degrees. The owner's decision (STP-4).
const SQUARE_WITHIN: i32 = 3;

/// How the two halves go together (STP-3a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Their y directions the same way.
    Same,
    /// Their y directions opposite ways.
    Opposite,
}

impl Way {
    /// Its name, as a release gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Opposite => "opposite",
        }
    }
}

/// Where the second half is, in the first half's coordinates, when its joint's place `second_at` is at
/// the first's, `first_at`, and it is turned to `angle`, in degrees (STP-3).
#[must_use]
pub fn place(first: (&Row, Point), second: (&Row, Point), way: Way, angle: i32) -> Placement {
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    let [x, y, z] = &first.0.axes;
    let turned_x = [0, 1, 2].map(|axis| cos * x[axis] - sin * z[axis]);
    let turned_y = match way {
        Way::Same => *y,
        Way::Opposite => y.map(|value| -value),
    };
    let turned = [turned_x, turned_y, cross(&turned_x, &turned_y)];
    let mut rotation = [0.0; 9];
    for row in 0..3 {
        for column in 0..3 {
            rotation[3 * row + column] = (0..3).map(|axis| turned[axis][row] * second.0.axes[axis][column]).sum();
        }
    }
    let moved = apply(&rotation, &[0.0; 3], &second.1);
    Placement {
        position: along(&first.1, &moved, -1.0),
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
        let meets = |at: [i64; 3]| other.is_deep(apply(&placement.rotation, &moved, &at.map(to_f64)).map(cube));
        if !self.last.is_some_and(meets) {
            let near = |middle: [f64; 3]| other.is_near(apply(&placement.rotation, &moved, &middle).map(cube));
            self.last = self.half.find_outer(near, meets);
        }
        self.last.is_some()
    }
}

/// At which whole degrees, from -180 to 179, the halves do not meet. `place` says where the second half
/// is in the first's coordinates at each.
#[must_use]
pub fn free(first: &Half, second: &Half, place: impl Fn(i32) -> Placement) -> Degrees {
    let mut of_first = Finder {
        half: first,
        last: None,
    };
    let mut of_second = Finder {
        half: second,
        last: None,
    };
    let mut free = [false; 360];
    for (angle, free) in (-TURN / 2..).zip(&mut free) {
        let placement = place(angle);
        *free = !of_second.meets(first, &placement) && !of_first.meets(second, &undo(&placement));
    }
    free
}

/// The free ranges of a hinge that is free at the whole degrees `free` gives, from -180 on, tidied: each
/// from its first degree to its last, sorted, or 0 to 360 alone when the hinge never stops (STP-3,
/// STP-4).
#[must_use]
pub fn ranges(free: &Degrees) -> Vec<[i32; 2]> {
    // Two ends 6 degrees apart have 5 degrees between them that are not free.
    let joined = without_runs(free, false, NARROW - 1);
    let kept = without_runs(&joined, true, NARROW + 1);
    if !kept.contains(&false) {
        return vec![[0, TURN]];
    }
    let mut ranges: Vec<[i32; 2]> = runs(&kept, true)
        .into_iter()
        .map(|(start, length)| {
            let [start, end] = [start, start + length - 1].map(square);
            if start >= TURN / 2 {
                [start - TURN, end - TURN]
            } else {
                [start, end]
            }
        })
        .collect();
    ranges.sort_unstable();
    ranges
}

/// `angle`, or the right angle it is near (STP-4).
fn square(angle: i32) -> i32 {
    let near = (angle + TURN / 8).div_euclid(TURN / 4) * (TURN / 4);
    if (angle - near).abs() <= SQUARE_WITHIN {
        near
    } else {
        angle
    }
}

/// `free` with every run of `value` that is at most `most` degrees long turned into the other.
fn without_runs(free: &Degrees, value: bool, most: i32) -> Degrees {
    let mut changed = *free;
    for (start, length) in runs(free, value) {
        if length <= most {
            for angle in start..start + length {
                changed[place_of(angle)] = !value;
            }
        }
    }
    changed
}

/// Each run of `value` round the circle: its first degree, from -180 to 179, and how many it has. None
/// when the whole circle is one.
fn runs(free: &Degrees, value: bool) -> Vec<(i32, i32)> {
    let at = |angle: i32| free[place_of(angle)] == value;
    (-TURN / 2..TURN / 2)
        .filter(|angle| at(*angle) && !at(angle - 1))
        .map(|start| {
            let end = (start..start + TURN).find(|angle| !at(*angle)).unwrap_or(start + TURN);
            (start, end - start)
        })
        .collect()
}

/// The place of `angle` in a list of the whole degrees from -180 on.
fn place_of(angle: i32) -> usize {
    usize::try_from((angle + TURN / 2).rem_euclid(TURN)).expect("a remainder is never negative")
}
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::grids::convert as grids_convert;
=======
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::joints::convert as joints_convert;
>>>>>>> replace
<<<<<<< find
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Write the renames table, where every name a design can use ends and the catalog table, from the
=======
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Work out every hinge joint two converted parts can make and where it stops, and list them.
    Joints {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder the shapes, connections and grids commands wrote into, to write the list into.
        #[arg(long)]
        build: PathBuf,
    },
    /// Write the renames table, where every name a design can use ends and the catalog table, from the
>>>>>>> replace
<<<<<<< find
        } => grids(&ldraw, &out, &parts, renames.as_deref()),
=======
        } => grids(&ldraw, &out, &parts, renames.as_deref()),
        Command::Joints { ldraw, build } => joints(&ldraw, &build),
>>>>>>> replace
<<<<<<< find

fn connections(
=======

/// Works out the joints of the build in `build`, and lists them there (STP-1).
fn joints(ldraw: &Path, build: &Path) -> Result<()> {
    let started = Instant::now();
    let library = Library::open(ldraw)?;
    let joints = joints_convert::Joints {
        hinges: joints_convert::work_out(&library, build)?,
        seconds: started.elapsed().as_secs_f64(),
    };
    joints_convert::write_list(&joints, build)?;
    let counts = joints_convert::count(&joints.hinges);
    let ways: Vec<String> = counts
        .ways
        .iter()
        .map(|(kind, count)| format!("{count} {kind}"))
        .collect();
    println!(
        "{} hinge joints in {:.0} s; by way: {}",
        counts.joints,
        joints.seconds,
        ways.join(", ")
    );
    Ok(())
}

fn connections(
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joint_ranges --test joints --test fill`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add .cspell/brick-part-data.txt README.md src/grids/fill.rs src/joints.rs src/joints/convert.rs src/joints/half.rs src/joints/hinge.rs src/main.rs tests/joint_ranges.rs tests/joints.rs
git commit -m "feat(joints): work out where every hinge stops"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Check the known hinges and correct others by hand

**Implements:** FIX-1, FIX-2, FIX-3, FIX-4, VER-1, VER-2, VER-6, VER-7

**Test:** `cargo test --locked --test joints_by_hand --test joints --test by_hand --test by_hand_points --test build`

**Files:**
- Create: `by-hand/stops.json`, `src/joints/by_hand.rs`
- Modify: `.cspell/brick-part-data.txt`, `README.md`, `by-hand/README.md`, `by-hand/sources.json`, `src/connections/by_hand.rs`, `src/joints.rs`, `src/joints/convert.rs`, `src/main.rs`
- Test: `tests/build.rs`, `tests/by_hand.rs`, `tests/by_hand_points.rs`, `tests/joints.rs`, `tests/joints_by_hand.rs`

**Interfaces:**
- Consumes: `Hinge`, `work_out` (Task 2); `connections::by_hand::{Sources, record}`, `references::files::changed`.
- Produces: `joints::by_hand::{ByHand, Check, Correction, Report, Outcome, read, settle}`; `connections::by_hand::parts`; `Hinge::by_hand`, `Joints::by_hand`; the `--by-hand` option of `joints`; `build` runs the step and fails on a wrong pair.

- [ ] **Step 1: Write the failing tests: the committed file, corrections that apply, go stale, are lost or mistaken, and known pairs right, wrong and stale**

```rust edit path=tests/build.rs
<<<<<<< find
            ),
            ("limits.json", r#"{ "overlap_percent": null }"#),
=======
            ),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            ("limits.json", r#"{ "overlap_percent": null }"#),
>>>>>>> replace
```

```rust edit path=tests/by_hand.rs
<<<<<<< find
            ("by-hand/points.json", &points.to_string()),
=======
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
>>>>>>> replace
<<<<<<< find
    assert!(error.starts_with("gone has no points in "), "{error}");
=======
    assert!(error.ends_with("sets nothing by hand for gone"), "{error}");
>>>>>>> replace
```

```rust edit path=tests/by_hand_points.rs
<<<<<<< find
    let parts: BTreeSet<&str> = points.parts.iter().map(|entry| entry.part.as_str()).collect();
    assert_eq!(sources.keys().map(String::as_str).collect::<BTreeSet<_>>(), parts);
=======
    for entry in &points.parts {
        assert!(sources.contains_key(&entry.part), "{}", entry.part);
    }
>>>>>>> replace
```

```rust edit path=tests/joints.rs
<<<<<<< find
//! STP-1, STP-2, STP-6 to STP-8 and VER-5 from the command line: the joints command works out where small
//! hinges with known stops stop, says why when it cannot, and gives the same list on any number of
//! threads.
=======
//! STP-1, STP-2, STP-6 to STP-8, VER-1, VER-5 and FIX-1 from the command line: the joints command works
//! out where small hinges with known stops stop, says why when it cannot, gives the same list on any
//! number of threads, puts corrections in, and fails, once the list is written, when a pair whose stops
//! are known comes out wrong.
>>>>>>> replace
<<<<<<< find
            ("by-hand/sources.json", "{}"),
=======
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
>>>>>>> replace
<<<<<<< find
    assert_eq!(one, hinges(dir.path()));
}

=======
    assert_eq!(one, hinges(dir.path()));
}

#[test]
fn corrects_a_joint_by_hand_and_fails_when_a_known_one_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let part = |name, cuboids, points| Part {
        name,
        cuboids,
        slit: false,
        points,
    };
    build(
        dir.path(),
        &[
            part("finger", &[FINGER], &["[genderOfs=M] [seq=4]"]),
            part("fork", &FORK, &["[genderOfs=M] [seq=2 4 2]"]),
        ],
    );
    let half = |part: &str| json!({ "part": part, "type": "fgr", "position": [0.0, 0.0, 0.0] });
    let by_hand = |end: [i32; 2]| {
        json!({
            "checks": [ { "parts": ["finger", "fork"], "way": "same", "start": [-150, -144], "end": end } ],
            "corrections": [ { "halves": [half("finger"), half("fork")], "gap": 0, "way": "same",
                               "stops": [[-90, 90]], "why": "A test." } ],
        })
        .to_string()
    };
    write_files(dir.path(), &[("by-hand/stops.json", &by_hand([144, 150]))]);
    let unrecorded = joints(dir.path(), "4");
    assert!(
        String::from_utf8_lossy(&unrecorded.stderr)
            .contains("finger is set by hand, but sources.json lacks its files: run `by-hand record --part finger`")
    );
    succeeds(&command(dir.path(), "4", &["by-hand", "record", "--ldraw", "ldraw"]));
    // The check looks at what was worked out, before the correction.
    succeeds(&joints(dir.path(), "4"));
    let corrected = hinge(&hinges(dir.path()), "finger", "fork");
    assert_eq!(corrected["same"], json!([[-90, 90]]));
    assert_eq!(corrected["by_hand"], json!(["same"]));
    write_files(dir.path(), &[("by-hand/stops.json", &by_hand([90, 90]))]);
    fs::remove_file(dir.path().join("out/joints.json")).unwrap();
    let wrong = joints(dir.path(), "4");
    assert!(!wrong.status.success());
    let stderr = String::from_utf8_lossy(&wrong.stderr);
    assert!(stderr.contains("finger with fork, same: free at "), "{stderr}");
    assert!(
        stderr.contains("a pair whose stops are known does not stop there"),
        "{stderr}"
    );
    assert!(dir.path().join("out/joints.json").is_file());
}

>>>>>>> replace
```

```rust path=tests/joints_by_hand.rs
//! FIX-1 to FIX-4, VER-1 and VER-7: the committed checks and corrections read and have their files; a
//! correction replaces what was worked out and says so; one whose files changed is stale or lost, and one
//! that names no joint fails; a known pair is wrong only when its stops are, and fails the build only
//! when its files are unchanged.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use brick_part_data::connections::by_hand::{Sources, parts, read_sources};
use brick_part_data::joints::by_hand::{ByHand, Report, STOPS_FILE, read, settle};
use brick_part_data::joints::convert::{Hinge, Reason, Stops};
use brick_part_data::joints::hinge::Way;
use brick_part_data::ldraw::library::Library;
use brick_part_data::sources::pins::sha256_bytes;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A hinge of a finger in a row at `height`, in its gap `gap`, free from -50 to 50 both ways.
fn hinge(height: f64, gap: usize) -> Hinge {
    Hinge {
        parts: ["finger".to_owned(), "row".to_owned()],
        points: [0, 3],
        positions: [[0.0, 0.0, 0.0], [0.0, height, 0.0]],
        gap: Some(gap),
        same: Stops::Free(vec![[-50, 50]]),
        opposite: Some(Stops::Free(vec![[-50, 50]])),
        by_hand: Vec::new(),
    }
}

/// A correction of the hinge at `height`, `same`, to `stops`.
fn correction(height: f64, gap: usize, stops: &Value) -> Value {
    json!({ "halves": [ { "part": "finger", "type": "fgr", "position": [0.0, 0.0, 0.0] },
                        { "part": "row", "type": "fgr", "position": [0.0, height, 0.0] } ],
            "gap": gap, "way": "same", "stops": stops, "why": "A test." })
}

fn by_hand(checks: &Value, corrections: &[Value]) -> ByHand {
    serde_json::from_value(json!({ "checks": checks, "corrections": corrections })).unwrap()
}

/// Settles `by_hand` with `hinges`, in a library whose `row` has changed since when `changed`.
fn settled(by_hand: &ByHand, changed: bool, hinges: &mut [Hinge]) -> anyhow::Result<Report> {
    let dir = tempfile::tempdir().unwrap();
    write_files(
        dir.path(),
        &[("parts/finger.dat", "0 Finger\n"), ("parts/row.dat", "0 Row\n")],
    );
    let row = if changed { "0 Another row\n" } else { "0 Row\n" };
    let sources: Sources = [("finger", "0 Finger\n"), ("row", row)]
        .map(|(part, text)| {
            let files = BTreeMap::from([(format!("{part}.dat"), sha256_bytes(text.as_bytes()))]);
            (part.to_owned(), files)
        })
        .into();
    settle(by_hand, &sources, &Library::open(dir.path()).unwrap(), hinges)
}

#[test]
fn reads_the_committed_file_whose_parts_all_have_their_files() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("by-hand");
    let committed = read(&folder).unwrap();
    let checks: Vec<(&str, &str, Way)> = committed
        .checks
        .iter()
        .map(|check| (check.parts[0].as_str(), check.parts[1].as_str(), check.way))
        .collect();
    assert_eq!(
        checks,
        [
            ("3938", "3937", Way::Same),
            ("4275b", "4276b", Way::Opposite),
            ("30383", "30365", Way::Same)
        ]
    );
    let sources = read_sources(&folder).unwrap();
    for part in committed.parts() {
        assert!(sources.contains_key(&part), "{part}");
    }
    assert!(sources.keys().eq(parts(&folder).unwrap().iter()));
}

#[test]
fn replaces_the_stops_of_the_one_joint_and_way_a_correction_names() {
    let mut hinges = [hinge(9.0, 0), hinge(9.0, 1), hinge(20.0, 0)];
    // Half an LDU off, as a point can move by when its part's file changes.
    let set = by_hand(&json!([]), &[correction(9.5, 1, &json!([[0, 90]]))]);
    let report = settled(&set, false, &mut hinges).unwrap();
    assert_eq!(hinges[1].same, Stops::Free(vec![[0, 90]]));
    assert_eq!(hinges[1].opposite, hinge(9.0, 1).opposite);
    assert_eq!(hinges[1].by_hand, [Way::Same]);
    assert_eq!([&hinges[0], &hinges[2]], [&hinge(9.0, 0), &hinge(20.0, 0)]);
    assert_eq!(report.corrected.len(), 1);
    assert_eq!((report.stale.len(), report.lost.len()), (0, 0));
}

#[test]
fn says_of_stops_not_to_be_trusted_that_they_are_not_known() {
    let mut hinges = [hinge(9.0, 0)];
    let set = by_hand(&json!([]), &[correction(9.0, 0, &json!("by-hand"))]);
    settled(&set, false, &mut hinges).unwrap();
    assert_eq!(hinges[0].same, Stops::Unknown(Reason::ByHand));
}

#[test]
fn applies_a_correction_whose_files_changed_and_lists_it() {
    let mut hinges = [hinge(9.0, 0)];
    let set = by_hand(&json!([]), &[correction(9.0, 0, &json!([[0, 90]]))]);
    let report = settled(&set, true, &mut hinges).unwrap();
    assert_eq!(hinges[0].same, Stops::Free(vec![[0, 90]]));
    assert_eq!(report.stale.values().collect::<Vec<_>>(), [&["row.dat"]]);
}

#[test]
fn leaves_out_a_correction_lost_to_changed_files_and_fails_on_a_mistaken_one() {
    let mut hinges = [hinge(9.0, 0)];
    let set = by_hand(&json!([]), &[correction(30.0, 0, &json!([[0, 90]]))]);
    let report = settled(&set, true, &mut hinges).unwrap();
    assert_eq!(report.lost.values().collect::<Vec<_>>(), [&["row.dat"]]);
    assert_eq!(hinges[0], hinge(9.0, 0));
    let error = settled(&set, false, &mut hinges).unwrap_err().to_string();
    assert!(error.contains("is no joint, and none of its files changed"), "{error}");
    let set = by_hand(&json!([]), &[correction(9.0, 0, &json!([[0, 90]]))]);
    let error = settled(&set, false, &mut [hinge(9.0, 0), hinge(9.5, 0)])
        .unwrap_err()
        .to_string();
    assert!(error.contains("is more than one joint"), "{error}");
}

#[test]
fn finds_a_known_pair_wrong_when_a_joint_of_it_stops_elsewhere() {
    let check = |start: [i32; 2], end: [i32; 2]| {
        by_hand(
            &json!([ { "parts": ["finger", "row"], "way": "same", "start": start, "end": end } ]),
            &[],
        )
    };
    let of = |set: &ByHand, changed: bool, hinges: &mut [Hinge]| settled(set, changed, hinges).unwrap();
    let right = of(&check([-52, -48], [50, 50]), false, &mut [hinge(9.0, 0)]);
    assert_eq!((right.checks[0].problem.as_deref(), right.fails()), (None, false));
    let wrong = of(&check([-52, -48], [51, 55]), false, &mut [hinge(9.0, 0)]);
    assert_eq!(
        (wrong.checks[0].problem.as_deref(), wrong.fails()),
        (Some("free at -50 to 50, not from [-52, -48] to [51, 55]"), true)
    );
    let stale = of(&check([-52, -48], [51, 55]), true, &mut [hinge(9.0, 0)]);
    assert!(stale.checks[0].problem.is_some() && !stale.fails());
    assert_eq!(stale.checks[0].stale, ["row.dat"]);
    let none = of(&check([-52, -48], [50, 50]), false, &mut []);
    assert_eq!(none.checks[0].problem.as_deref(), Some("they make no joint"));
    let mut second = hinge(20.0, 0);
    second.same = Stops::Free(vec![[-50, 50], [100, 120]]);
    assert!(of(&check([-52, -48], [50, 50]), false, &mut [hinge(9.0, 0), second]).fails());
}

#[test]
fn refuses_stops_that_are_neither_free_ranges_nor_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    for (stops, good) in [
        (json!([[0, 360]]), true),
        (json!([[-100, -20], [150, 200]]), true),
        (json!("by-hand"), true),
        (json!("blocked"), false),
        (json!([]), false),
        (json!([[90, 0]]), false),
        (json!([[180, 200]]), false),
        (json!([[i32::MAX, i32::MAX]]), false),
        (json!([[10, 20], [-40, -30]]), false),
        (json!([[-100, 20], [150, 261]]), false),
    ] {
        let file = json!({ "checks": [], "corrections": [correction(9.0, 0, &stops)] });
        fs::write(dir.path().join(STOPS_FILE), file.to_string()).unwrap();
        assert_eq!(read(dir.path()).is_ok(), good, "{stops}");
    }
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test joints_by_hand --test joints --test by_hand --test by_hand_points --test build`
Expected: FAIL: `joints::by_hand` is not in the crate.

- [ ] **Step 3: Read what is set by hand, settle it, and run the step in a build**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
pearlescent
=======
pearlescent
peekable
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
ranges or why they are not known.
=======
ranges or why they are not known. The command checks the pairs whose stops are known and puts in the
corrections, both from `by-hand/stops.json` (see `by-hand/README.md`), and fails, once the list is written,
when a known pair stops elsewhere though its LDraw files have not changed.
>>>>>>> replace
<<<<<<< find
connection points and their solid grids, and lists the files the draft release must hold, for looking
over before the release is published. Given the previous release's unpacked archive with `--previous`, it
=======
connection points and their solid grids, and lists the files the draft release must hold, for looking over
before the release is published. Given the previous release's unpacked archive with `--previous`, it
>>>>>>> replace
<<<<<<< find
its own shape, and each print that does not sit on its plain part. The page's sample takes some of each
of these. It fails, once all is written, when a part differs from a reference that is not stale, a
placement is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, or
`3660`, a common old part that once led nowhere, does not end at an exact shape.
=======
its own shape, and each print that does not sit on its plain part. The page's sample takes some of each of
these. It fails, once all is written, when a part differs from a reference that is not stale, a placement
is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, a hinge whose stops
are known stops elsewhere, or `3660`, a common old part that once led nowhere, does not end at an exact
shape.
>>>>>>> replace
```

````markdown edit path=by-hand/README.md
<<<<<<< find
- `sources.json` keeps the SHA-256 of every LDraw file each of those parts was made from when its
  points were last looked at. A command writes it; don't edit it.
=======
- `stops.json` holds two lists about hinges. `checks` names pairs whose stops are known, with the lowest and
  the highest angle their one free range may start and end at: a build fails when one stops elsewhere.
  `corrections` replaces what a build works out for one hinge, one way of going together.
- `sources.json` keeps the SHA-256 of every LDraw file each part named in the other two was made from when
  what is set for it was last looked at. A command writes it; don't edit it.
>>>>>>> replace
<<<<<<< find
mirrored keeps them.
=======
mirrored keeps them.

## Correcting a hinge

An entry of `corrections` names each half's point by part, type and position, the half whose row starts
with a finger first, as `joints/joints.json` in a release has them; a `gap`, when that half is a single finger;
and the `way`, `same` or `opposite`. `stops` gives the free ranges, or `"by-hand"` when what is worked out is not
to be trusted, so that the hinge has no known stop. `why` says why.

```json
{
  "halves": [
    { "part": "3938", "type": "fgr", "position": [0, 10, 0] },
    { "part": "3937", "type": "fgr", "position": [0, 10, 0] }
  ],
  "way": "same",
  "stops": [[0, 90]],
  "why": "Measured on the real parts."
}
```

Then run the command below for both parts. The checks look at what the build worked out, before any correction.
>>>>>>> replace
<<<<<<< find
  command above, which also drops the files of any part with no entry: for the new name, or, after a
=======
  command above, which also drops the files of any part nothing is set for: for the new name, or, after a
>>>>>>> replace
<<<<<<< find
the build. To add a part, write its entry, then run the command above for it.
=======
the build. To add a part, write its entry, then run the command above for it.

Corrections and checks of hinges follow the same rule. A stale correction still applies, and a lost one is left
out: the build and its run report list both. A correction that names no hinge, though none of its parts' files
changed, fails the build. A stale check that comes out wrong is reported, and does not fail it.
>>>>>>> replace
````

```json path=by-hand/stops.json
{
  "checks": [
    { "parts": ["3938", "3937"], "way": "same", "start": [0, 0], "end": [90, 90] },
    { "parts": ["4275b", "4276b"], "way": "opposite", "start": [-110, -106], "end": [106, 110] },
    { "parts": ["30383", "30365"], "way": "same", "start": [-55, -51], "end": [90, 94] }
  ],
  "corrections": []
}
```

```rust edit path=src/connections/by_hand.rs
<<<<<<< find
use crate::connections::inherit::{Connection, Inheritance};
=======
use crate::connections::inherit::{Connection, Inheritance};
use crate::joints;
>>>>>>> replace
<<<<<<< find
/// Keeps, in `folder`, the SHA-256 of every LDraw file each of `parts` is made from now, once their
/// points have been looked at. The other parts' stay as they are, but those of a part with no entry in
/// the points file are dropped.
=======
/// Every part `folder` sets something by hand for: its points, or where a joint of it stops.
>>>>>>> replace
<<<<<<< find
/// Fails when a part has no points in `folder`, a file it is made from is missing or does not parse, or
=======
/// Fails when either file cannot be read.
pub fn parts(folder: &Path) -> Result<BTreeSet<String>> {
    let mut parts = joints::by_hand::read(folder)?.parts();
    parts.extend(read_points(folder)?.parts.into_iter().map(|entry| entry.part));
    Ok(parts)
}

/// Keeps, in `folder`, the SHA-256 of every LDraw file each of `parts` is made from now, once what is set
/// by hand for them has been looked at. The other parts' stay as they are, but those of a part nothing is
/// set by hand for are dropped.
///
/// # Errors
///
/// Fails when `folder` sets nothing by hand for a part, a file it is made from is missing or does not parse, or
>>>>>>> replace
<<<<<<< find
    let points = read_points(folder)?;
=======
    let named = self::parts(folder)?;
>>>>>>> replace
<<<<<<< find
    sources.retain(|part, _| points.parts.iter().any(|entry| entry.part == *part));
=======
    sources.retain(|part, _| named.contains(part));
>>>>>>> replace
<<<<<<< find
        if !points.parts.iter().any(|entry| entry.part == *part) {
            bail!("{part} has no points in {}", folder.join(POINTS_FILE).display());
=======
        if !named.contains(part) {
            bail!("{} sets nothing by hand for {part}", folder.display());
>>>>>>> replace
```

```rust edit path=src/joints.rs
<<<<<<< find
//! to STP-8).

pub mod convert;
=======
//! to STP-8), and what is set by hand about them (FIX-1 to FIX-4).

pub mod by_hand;
pub mod convert;
>>>>>>> replace
```

```rust path=src/joints/by_hand.rs
//! What is set by hand about joints: the pairs whose stops are known, which a build is checked against
//! (VER-1, VER-7), and the corrections that replace what a build works out (FIX-1 to FIX-4). Both rest
//! on the LDraw files their parts were made from, kept beside the points placed by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{SOURCES_FILE, Sources};
use crate::joints::convert::{Hinge, Reason, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance};
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::references::files::changed;

/// The file, inside the folder of what is set by hand, that holds the checks and the corrections.
pub const STOPS_FILE: &str = "stops.json";

/// What is set by hand about joints.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByHand {
    /// The pairs whose stops are known.
    pub checks: Vec<Check>,
    /// The corrections.
    pub corrections: Vec<Correction>,
}

/// A pair whose stops are known: every joint of its two parts has one free range.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// How they go together.
    pub way: Way,
    /// The lowest and the highest angle the range may start at.
    pub start: [i32; 2],
    /// The lowest and the highest angle it may end at.
    pub end: [i32; 2],
}

/// A correction of one joint, one way of going together.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    /// The two halves, the first half first.
    pub halves: [Place; 2],
    /// The gap the first half's finger goes in, when it is a single finger.
    #[serde(default)]
    pub gap: Option<usize>,
    /// How the halves go together.
    pub way: Way,
    /// The free ranges, or `by-hand` when what is worked out is not to be trusted.
    pub stops: Stops,
    /// Why it is corrected.
    pub why: String,
}

/// A connection point, named by what does not move when a part's list of points changes.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The part's name.
    pub part: String,
    /// The point's type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Where it is, in the part's coordinates.
    pub position: Point,
}

/// What became of the checks and the corrections in a build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// What each check found.
    pub checks: Vec<Outcome>,
    /// The joints corrected.
    pub corrected: Vec<String>,
    /// Of those, the ones whose parts' files have changed since, with those files.
    pub stale: BTreeMap<String, Vec<String>>,
    /// The corrections left out, since the build has no such joint and its parts' files have changed,
    /// with those files.
    pub lost: BTreeMap<String, Vec<String>>,
}

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// How they go together.
    pub way: Way,
    /// The parts' files that have changed since the check was made.
    pub stale: Vec<String>,
    /// What is wrong, if anything.
    pub problem: Option<String>,
}

impl Report {
    /// Whether a pair whose files have not changed came out wrong.
    #[must_use]
    pub fn fails(&self) -> bool {
        self.checks
            .iter()
            .any(|check| check.problem.is_some() && check.stale.is_empty())
    }
}

impl ByHand {
    /// Every part a check or a correction names.
    #[must_use]
    pub fn parts(&self) -> BTreeSet<String> {
        let checked = self.checks.iter().flat_map(|check| &check.parts);
        let corrected = self.corrections.iter().flat_map(|correction| &correction.halves);
        checked.chain(corrected.map(|half| &half.part)).cloned().collect()
    }
}

impl Correction {
    /// The joint it corrects and the way, in words.
    #[must_use]
    pub fn label(&self) -> String {
        let [first, second] = &self.halves;
        let gap = self.gap.map_or_else(String::new, |gap| format!(", gap {gap}"));
        format!(
            "{} at {:?} with {} at {:?}{gap}, {}",
            first.part,
            first.position,
            second.part,
            second.position,
            self.way.name()
        )
    }

    fn corrects(&self, hinge: &Hinge) -> bool {
        let mut halves = self.halves.iter().zip(&hinge.parts).zip(&hinge.positions);
        self.gap == hinge.gap
            && hinge.stops(self.way).is_some()
            && halves.all(|((half, part), position)| {
                half.kind == "fgr" && half.part == *part && distance(&half.position, position) <= SAME_PLACE
            })
    }
}

/// Reads what is set by hand about joints in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read, or a correction gives stops that are neither free ranges as a
/// release holds them nor `by-hand`.
pub fn read(folder: &Path) -> Result<ByHand> {
    let path = folder.join(STOPS_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let by_hand: ByHand = serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    for correction in &by_hand.corrections {
        let good = match &correction.stops {
            Stops::Free(ranges) => *ranges == [[0, 360]] || are_ranges(ranges),
            Stops::Unknown(reason) => *reason == Reason::ByHand,
        };
        if !good {
            bail!(
                "{}: the stops of {} are neither free ranges nor `by-hand`",
                path.display(),
                correction.label()
            );
        }
    }
    Ok(by_hand)
}

/// Whether `ranges` are free ranges as STP-3 gives them: in order and apart, each starting from -180 to
/// 179 and ending above its start, none reaching round to the first.
fn are_ranges(ranges: &[[i32; 2]]) -> bool {
    let starts_next = ranges.iter().skip(1).map(|[start, _]| *start);
    ranges.first().is_some_and(|[first, _]| {
        ranges
            .iter()
            .zip(starts_next.chain([first.saturating_add(360)]))
            .all(|([start, end], next)| (-180..180).contains(start) && start < end && *end < next)
    })
}

/// Checks `hinges`, as the build worked them out, against the pairs whose stops are known, then puts the
/// corrections in. `sources` gives the files each part was made from when they were set.
///
/// # Errors
///
/// Fails when a part has no files in `sources`, when a correction names no joint though its parts'
/// files are unchanged, or more than one, or when a file cannot be read.
pub fn settle(by_hand: &ByHand, sources: &Sources, library: &Library, hinges: &mut [Hinge]) -> Result<Report> {
    let changes = |parts: [&String; 2]| -> Result<Vec<String>> {
        let mut files = BTreeMap::new();
        for part in parts {
            let Some(own) = sources.get(part) else {
                bail!("{part} is set by hand, but {SOURCES_FILE} lacks its files: run `by-hand record --part {part}`");
            };
            files.extend(own);
        }
        changed(files.into_iter().map(|(key, sha)| (key, Some(sha))), library, "")
    };
    let mut report = Report::default();
    for check in &by_hand.checks {
        let [first, second] = &check.parts;
        report.checks.push(Outcome {
            parts: check.parts.clone(),
            way: check.way,
            stale: changes([first, second])?,
            problem: problem(check, hinges),
        });
    }
    for correction in &by_hand.corrections {
        let label = correction.label();
        let [first, second] = &correction.halves;
        let changes = changes([&first.part, &second.part])?;
        let mut found = hinges.iter_mut().filter(|hinge| correction.corrects(hinge));
        match (found.next(), found.next()) {
            (Some(hinge), None) => {
                hinge.correct(correction.way, correction.stops.clone());
                if !changes.is_empty() {
                    report.stale.insert(label.clone(), changes);
                }
                report.corrected.push(label);
            }
            (None, _) if changes.is_empty() => {
                bail!(
                    "{label} is corrected by hand, but is no joint, and none of its files changed: the entry is wrong"
                )
            }
            (None, _) => {
                report.lost.insert(label, changes);
            }
            (Some(_), Some(_)) => bail!("{label} is corrected by hand, but is more than one joint"),
        }
    }
    Ok(report)
}

/// What is wrong with the joints of the pair `check` names, if anything.
fn problem(check: &Check, hinges: &[Hinge]) -> Option<String> {
    let within = |[low, high]: [i32; 2], angle: i32| (low..=high).contains(&angle);
    let mut joints = hinges.iter().filter(|hinge| hinge.parts == check.parts).peekable();
    if joints.peek().is_none() {
        return Some("they make no joint".to_owned());
    }
    joints.find_map(|hinge| {
        let stops = hinge.stops(check.way);
        let holds = matches!(stops, Some(Stops::Free(ranges))
            if matches!(ranges[..], [[start, end]] if within(check.start, start) && within(check.end, end)));
        (!holds).then(|| {
            format!(
                "free at {}, not from {:?} to {:?}",
                stops.map_or_else(|| "nothing".to_owned(), Stops::in_words),
                check.start,
                check.end
            )
        })
    })
}
```

```rust edit path=src/joints/convert.rs
<<<<<<< find
use crate::grids::fill::{Flooded, Grid, flooded};
=======
use crate::grids::fill::{Flooded, Grid, flooded};
use crate::joints::by_hand::Report;
>>>>>>> replace
<<<<<<< find
    pub opposite: Option<Stops>,
=======
    pub opposite: Option<Stops>,
    /// The ways whose stops were set by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_hand: Vec<Way>,
>>>>>>> replace
<<<<<<< find
            .filter_map(|way| Some((way, self.stops(way)?)))
    }
}
=======
            .filter_map(|way| Some((way, self.stops(way)?)))
    }

    /// Puts `stops`, set by hand, in place of what was worked out for `way` (FIX-2).
    pub(crate) fn correct(&mut self, way: Way, stops: Stops) {
        match way {
            Way::Same => self.same = stops,
            Way::Opposite => self.opposite = Some(stops),
        }
        if !self.by_hand.contains(&way) {
            self.by_hand.push(way);
        }
    }
}
>>>>>>> replace
<<<<<<< find
    pub hinges: Vec<Hinge>,
=======
    pub hinges: Vec<Hinge>,
    /// What became of the checks and the corrections.
    pub by_hand: Report,
>>>>>>> replace
<<<<<<< find
        opposite: (gap.is_some() || first_row.reads_both_ways()).then(|| work_out(Way::Opposite)),
=======
        opposite: (gap.is_some() || first_row.reads_both_ways()).then(|| work_out(Way::Opposite)),
        by_hand: Vec::new(),
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::joints::convert as joints_convert;
=======
use brick_part_data::joints::{by_hand as stops_by_hand, convert as joints_convert};
>>>>>>> replace
<<<<<<< find
    /// Work out every hinge joint two converted parts can make and where it stops, and list them.
=======
    /// Work out every hinge joint two converted parts can make and where it stops, check the pairs whose
    /// stops are known, put in what is corrected by hand, and list them. Fails, once the list is written,
    /// when a pair whose files have not changed does not stop where it should.
>>>>>>> replace
<<<<<<< find
        ldraw: PathBuf,
        /// The folder the shapes, connections and grids commands wrote into, to write the list into.
=======
        ldraw: PathBuf,
        /// The folder of what is set by hand, which holds the known stops and the corrections.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// The folder the shapes, connections and grids commands wrote into, to write the list into.
>>>>>>> replace
<<<<<<< find
    /// lacks a name, leads one nowhere, or does not agree with the index, or 3660 does not end at an
    /// exact shape.
=======
    /// lacks a name, leads one nowhere, or does not agree with the index, 3660 does not end at an
    /// exact shape, or a pair whose stops are known does not stop there.
>>>>>>> replace
<<<<<<< find
    /// Keep the SHA-256 of every LDraw file a part is made from now, once its points have been looked
    /// at, so a later build can tell when one changes.
=======
    /// Keep the SHA-256 of every LDraw file a part is made from now, once what is set by hand for it has
    /// been looked at, so a later build can tell when one changes.
>>>>>>> replace
<<<<<<< find
        /// A part whose files to keep, by name, such as 44568; repeat for more. Every part given points
        /// when none is given.
=======
        /// A part whose files to keep, by name, such as 44568; repeat for more. Every part something is
        /// set by hand for when none is given.
>>>>>>> replace
<<<<<<< find
        Command::Joints { ldraw, build } => joints(&ldraw, &build),
=======
        Command::Joints { ldraw, by_hand, build } => {
            if joints(&ldraw, &by_hand, &build)?.by_hand.fails() {
                bail!("{WRONG_STOP}");
            }
            Ok(())
        }
>>>>>>> replace
<<<<<<< find
const NOT_DRAWN: &str = "3660 does not end at an exact shape";
=======
const NOT_DRAWN: &str = "3660 does not end at an exact shape";
/// Why the build fails when a hinge whose stops are known comes out wrong (VER-1, VER-7).
const WRONG_STOP: &str = "a pair whose stops are known does not stop there";
>>>>>>> replace
<<<<<<< find
    grids(&ldraw, &build, &[], Some(&renames_file))?;
=======
    grids(&ldraw, &build, &[], Some(&renames_file))?;
    let joints = joints(&ldraw, &args.by_hand, &build)?;
>>>>>>> replace
<<<<<<< find
        ),
    ]
=======
        ),
        (joints.by_hand.fails(), WRONG_STOP),
    ]
>>>>>>> replace
<<<<<<< find
                by_hand::read_points(&by_hand)?
                    .parts
                    .into_iter()
                    .map(|entry| entry.part)
                    .collect()
=======
                by_hand::parts(&by_hand)?.into_iter().collect()
>>>>>>> replace
<<<<<<< find
/// Works out the joints of the build in `build`, and lists them there (STP-1).
fn joints(ldraw: &Path, build: &Path) -> Result<()> {
=======
/// Works out the joints of the build in `build`, checks and corrects them by what is set by hand in
/// `by_hand`, and lists them there (STP-1, FIX-1, VER-1).
fn joints(ldraw: &Path, by_hand: &Path, build: &Path) -> Result<joints_convert::Joints> {
>>>>>>> replace
<<<<<<< find
    let library = Library::open(ldraw)?;
    let joints = joints_convert::Joints {
        hinges: joints_convert::work_out(&library, build)?,
=======
    let library = Library::open(ldraw)?;
    let set = stops_by_hand::read(by_hand)?;
    let mut hinges = joints_convert::work_out(&library, build)?;
    let report = stops_by_hand::settle(&set, &by_hand::read_sources(by_hand)?, &library, &mut hinges)?;
    let joints = joints_convert::Joints {
        hinges,
        by_hand: report,
>>>>>>> replace
<<<<<<< find
    joints_convert::write_list(&joints, build)?;
=======
    joints_convert::write_list(&joints, build)?;
    for check in &joints.by_hand.checks {
        let [first, second] = &check.parts;
        if !check.stale.is_empty() {
            eprintln!(
                "{first} with {second}: known stops stale: files changed since: {}",
                check.stale.join(", ")
            );
        }
        if let Some(problem) = &check.problem {
            eprintln!("{first} with {second}, {}: {problem}", check.way.name());
        }
    }
    for (what, entries) in [("stale", &joints.by_hand.stale), ("lost", &joints.by_hand.lost)] {
        for (joint, files) in entries {
            eprintln!(
                "{joint}: corrected by hand, {what}: files changed since: {}",
                files.join(", ")
            );
        }
    }
>>>>>>> replace
<<<<<<< find
        "{} hinge joints in {:.0} s; by way: {}",
=======
        "{} hinge joints in {:.0} s; by way: {}; {} corrected by hand",
>>>>>>> replace
<<<<<<< find
        ways.join(", ")
    );
    Ok(())
}
=======
        ways.join(", "),
        joints.by_hand.corrected.len()
    );
    Ok(joints)
}
>>>>>>> replace
```

- [ ] **Step 4: Keep the checksums of the files the checked parts are made from**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --dir <scratch>
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw \
  --part 3937 --part 3938 --part 4275b --part 4276b --part 30365 --part 30383
sha256sum by-hand/sources.json
```
Expected: the archive's SHA-256 is `5aa29ab0e89f8956922eb3ccee8bdc98b99c1b51f2766ca3419315b9ad210241`, as `sources/pins.json` has it; the command prints `kept the files of 6 parts`; and the file's SHA-256 is `0c9dce69b22331d1019630cf86f5a1d38fed18472771a6482397ea5ba8be605f`. Record the file as an amendment: "written by the command this task names, with the SHA-256 the plan gives".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joints_by_hand --test joints --test by_hand --test by_hand_points --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add .cspell/brick-part-data.txt README.md by-hand/README.md by-hand/sources.json by-hand/stops.json src/connections/by_hand.rs src/joints.rs src/joints/by_hand.rs src/joints/convert.rs src/main.rs tests/build.rs tests/by_hand.rs tests/by_hand_points.rs tests/joints.rs tests/joints_by_hand.rs
git commit -m "feat(joints): check the known hinges and correct others by hand"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

- [ ] **Step 7: Measure the step on GitHub's runner, before Task 4**

VER-6 asks for this before anything is built on the step. The release workflow runs only from `main`, so a throwaway branch, `measure/hinge-stops`, carries this branch's commit and one more file. It starts one run, which only reads the repository and makes no release, and the branch is deleted after. The owner's approval of this plan covers pushing it, its one run, and deleting it; nothing else is pushed for the measurement.

Write this to `<scratch>/measure.yml`:

```yaml
name: Measure the joints step
on:
  push:
    branches: [measure/hinge-stops]
permissions: {}
jobs:
  measure:
    runs-on: ubuntu-24.04
    timeout-minutes: 180
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - name: Build a release, and keep none of it
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
        run: |
          gh release download "$(jq --raw-output .release sources/pins.json)" --dir sources-release
          npm ci --no-audit --no-fund
          npm run viewer
          cargo build --release --locked
          ./target/release/brick-part-data build --sources sources-release --pins sources/pins.json \
            --version 2.0.0 --work work --out out
          jq .run out/run-report.json
```

Then push a commit that adds it to this branch's, without changing the worktree or its index:

```sh
export GIT_INDEX_FILE=<scratch>/index
git read-tree HEAD
git update-index --add --cacheinfo "100644,$(git hash-object -w <scratch>/measure.yml),.github/workflows/measure.yml"
commit="$(git commit-tree "$(git write-tree)" -p HEAD -m "ci: measure the joints step")"
unset GIT_INDEX_FILE
git push origin "$commit:refs/heads/measure/hinge-stops"
gh run list --workflow measure.yml --limit 1
gh run watch <the run's id> --exit-status
gh run view <the run's id> --log | grep -E "hinge joints in|peak_memory_bytes|\"seconds\""
git push origin --delete measure/hinge-stops
```
Expected: the run passes; its log has a line `5116 hinge joints in <n> s` with `<n>` at most 3600, and `peak_memory_bytes` is well under the runner's 16 GB. Record both figures with `work_ruling`. If the step takes longer than 60 minutes, or the run ends for lack of memory, stop before Task 4 and tell the owner, who decides what to leave out (VER-6).

### Task 4: Put the hinges and their stops in a release

**Implements:** FIL-1, FIL-1a, FIL-2, FIL-3, FIL-4, FIL-5, FIL-6, FIX-2, VER-3

**Test:** `cargo test --locked --test package_joints --test package --test changes --test credits`

**Files:**
- Create: `src/package/joints.rs`
- Modify: `README.md`, `src/main.rs`, `src/package.rs`, `src/package/archive.rs`, `src/package/changes.rs`, `src/package/credits.rs`
- Test: `tests/changes.rs`, `tests/credits.rs`, `tests/package.rs`, `tests/package_joints.rs`

**Interfaces:**
- Consumes: `read_list`, `Hinge`, `Stops` (Tasks 2 and 3); `package::{archive, changes, credits}`.
- Produces: `joints/joints.json` in the archive; `package::joints::{Joints, Entry, Difference, Counts, Moved, build, read, compare, write, write_moved}`; `joints` in `changes.json`; `moved-stops.json`, a working file.

- [ ] **Step 1: Write the failing tests: the file and reading it back, the comparison of two releases, the archive, the change list, and what the readme and credits say**

```rust edit path=tests/changes.rs
<<<<<<< find
                "catalog": null })
=======
                "catalog": null, "joints": null })
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only, the points brick-part-data placed there by hand included.",
=======
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
>>>>>>> replace
<<<<<<< find
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
=======
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
        "## Hinges and where they stop\n",
        "- the same `seq`, one with `genderofs` `M` and the other with `F`; or\n",
        "A reader still pairs\npoints of every other type itself",
        "The angle is the turn about the first\nhalf's y direction, by the right-hand rule, from its x direction to the second half's.",
        "mean\nthe same: no known stop, so it turns freely.",
        "A joint that a design places outside every free range is not to be moved or refused, only left without a\nstop.",
        "They come from drawn shapes, not\nfrom real parts, so they can be a few degrees off. A release has no friction and no click steps.",
        "- `joints/`: CC BY-SA 4.0 too",
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
            ("by-hand/sources.json", "{}"),
=======
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
>>>>>>> replace
<<<<<<< find
/// Runs the shapes, connections, grids, tables and overlap commands into `out`, on `threads`
=======
/// Runs the shapes, connections, grids, joints, tables and overlap commands into `out`, on `threads`
>>>>>>> replace
<<<<<<< find
    let steps: [&[&str]; 5] = [
=======
    let steps: [&[&str]; 6] = [
>>>>>>> replace
<<<<<<< find
        &["grids", "--ldraw", "ldraw", "--out", out],
=======
        &["grids", "--ldraw", "ldraw", "--out", out],
        &["joints", "--ldraw", "ldraw", "--build", out],
>>>>>>> replace
<<<<<<< find
             out-release/part-data-2.0.0.zip: 16 files, SHA-256 {sha256}\n"
=======
             0 hinge joints; no release before to compare them with\n\
             out-release/part-data-2.0.0.zip: 17 files, SHA-256 {sha256}\n"
>>>>>>> replace
<<<<<<< find
        "grids/3004.grid",
=======
        "grids/3004.grid",
        "joints/joints.json",
>>>>>>> replace
<<<<<<< find
                "catalog": { "redrawn": 1, "listed_in": "run-report.json" } })
    );
    assert_eq!(
=======
                "catalog": { "redrawn": 1, "listed_in": "run-report.json" },
                "joints": { "added": 0, "removed": 0, "changed": 0 } })
    );
    assert_eq!(json(&dir.path().join("before/moved-stops.json")), Value::Null);
    assert_eq!(json(&dir.path().join("next/moved-stops.json")), json!([]));
    assert_eq!(
>>>>>>> replace
```

```rust path=tests/package_joints.rs
//! FIL-1, FIL-1a, FIX-2 and VER-3: the joints file of a release holds each hinge by its parts' names, and
//! is read back with its points' positions; two releases' joints are compared by parts, positions and
//! gap, and the stops that moved by more than 5 degrees are listed.

use brick_part_data::joints::convert::{Hinge, Reason, Stops};
use brick_part_data::joints::hinge::Way;
use brick_part_data::package::joints::{Counts, build, compare, read, write};
use brick_part_data::package::version::Version;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn hinge(second: &str, same: Stops) -> Hinge {
    Hinge {
        parts: ["finger".to_owned(), second.to_owned()],
        points: [0, 1],
        positions: [[0.0, 0.0, 0.0], [0.0, 9.0, 0.0]],
        gap: None,
        same,
        opposite: None,
        by_hand: Vec::new(),
    }
}

fn free(start: i32, end: i32) -> Stops {
    Stops::Free(vec![[start, end]])
}

#[test]
fn writes_each_hinge_under_its_parts_names_and_reads_it_back() {
    let hinges = [
        Hinge {
            gap: Some(1),
            opposite: Some(Stops::Unknown(Reason::NoSolid)),
            by_hand: vec![Way::Same],
            ..hinge("fork", free(0, 90))
        },
        hinge("row", Stops::Unknown(Reason::Catches)),
    ];
    let dir = tempfile::tempdir().unwrap();
    let point = |height: f64| json!({ "position": [0.0, height, 0.0] });
    let row = json!({ "points": [point(0.0), point(9.0)] }).to_string();
    write_files(
        dir.path(),
        &[
            ("connections/finger.json", &row),
            ("connections/fork.json", &row),
            ("connections/row.json", &row),
        ],
    );
    assert_eq!(read(dir.path()).unwrap(), None, "a release from before it had the file");
    write(&build(&hinges, Version::parse("2.0.1").unwrap()), dir.path()).unwrap();
    let text = std::fs::read_to_string(dir.path().join("joints/joints.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        json!({ "format_version": 2, "version": "2.0.1", "hinges": { "finger": {
            "fork": [ { "points": [0, 1], "gap": 1, "same": [[0, 90]], "opposite": "no-solid", "by_hand": ["same"] } ],
            "row": [ { "points": [0, 1], "same": "catches" } ] } } })
    );
    assert_eq!(read(dir.path()).unwrap().unwrap(), hinges);
    write_files(dir.path(), &[("connections/row.json", r#"{ "points": [] }"#)]);
    assert_eq!(
        read(dir.path()).unwrap_err().to_string(),
        "joints/joints.json names a point row does not have"
    );
}

#[test]
fn counts_the_joints_added_removed_and_changed() {
    let before = [
        hinge("a", free(0, 90)),
        hinge("b", free(0, 90)),
        hinge("c", free(0, 90)),
    ];
    let moved = |by: f64| {
        let mut hinge = hinge("a", free(0, 90));
        hinge.positions[1][1] += by;
        // Its place in the part's list is not compared.
        hinge.points[1] = 7;
        hinge
    };
    let counts = |now: &[Hinge]| compare(&before, now).counts;
    let of = |added, removed, changed| Counts {
        added,
        removed,
        changed,
    };
    assert_eq!(counts(&before), of(0, 0, 0));
    assert_eq!(
        counts(&[moved(0.9), hinge("b", free(0, 91)), hinge("d", free(0, 90))]),
        of(1, 1, 1)
    );
    assert_eq!(counts(&[moved(1.1)]), of(1, 3, 0));
    let gap = Hinge {
        gap: Some(0),
        ..hinge("a", free(0, 90))
    };
    assert_eq!(counts(&[gap]), of(1, 3, 0));
}

#[test]
fn lists_the_stops_that_moved_by_more_than_5_degrees_or_came_or_went() {
    let blocked = || Stops::Unknown(Reason::Blocked);
    for (before, now, moved) in [
        (free(0, 90), free(5, 85), false),
        (free(0, 90), free(6, 90), true),
        (free(0, 90), free(0, 96), true),
        // The same range, written a turn away.
        (free(-180, -20), free(178, 338), false),
        (free(0, 90), blocked(), true),
        (blocked(), free(0, 360), true),
        (blocked(), Stops::Unknown(Reason::Catches), false),
        (free(0, 90), Stops::Free(vec![[0, 40], [50, 90]]), true),
        // Nearly the same ends, but free all the way round in one and hardly at all in the other.
        (free(0, 360), free(0, 8), true),
    ] {
        let found = compare(&[hinge("a", before.clone())], &[hinge("a", now.clone())]).moved;
        assert_eq!(found.len(), usize::from(moved), "{before:?} {now:?}");
        if let Some(joint) = found.into_iter().next() {
            assert_eq!(
                (joint.way, joint.previous, joint.now),
                (Way::Same, Some(before), Some(now))
            );
        }
    }
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test package_joints --test package --test changes --test credits`
Expected: FAIL: `package::joints` is not in the crate.

- [ ] **Step 3: Write the file, compare it, and say what it is**

```markdown edit path=README.md
<<<<<<< find
It writes the index, the lookup, the color table, the change list, the credits, a readme and the license
texts into `<folder>`, then packs them with every part's files into `<release>/part-data-2.0.0.zip`,
beside a `SHA256SUMS` that lists its checksum. The lookup maps every name a design can use to what it
draws, in a few characters: a part drawn as itself, with which files it has; a part drawn in its place,
as a rename or as the plain part of a print, with how it is placed and colored; or no shape, with why.
The command fails, once all is written, when the lookup lacks a name a design can use, holds a name that
leads to no part drawn as itself, or does not agree with the index on a part's files. The index gives
every part's files with their checksums, whether its grid is suspect, its authors and licenses, and why
it lacks any output; it also records the converter's commit, the Rust toolchain and the pins it was built
from, and the check results the next release compares against: the overlap check's share and pairs, the
set models' names with no shape, and the share of Rebrickable's part numbers that reach a shape. The
version is `MAJOR.MINOR.PATCH`: MAJOR is the index's format version, MINOR goes up when the sources
change, and PATCH when only the converter does. Given the previous release's index with `--previous`, in
its unpacked archive, the command checks the version follows it and lists the parts added, removed,
renamed and changed since, and counts Rebrickable's part numbers that draw another part, which
`<folder>/redrawn.json` and the run report list; the first release of a format version is `<format>.0.0`,
and this format's is `2.0.0`.
=======
It writes the index, the lookup, the joints, the color table, the change list, the credits, a readme and
the license texts into `<folder>`, then packs them with every part's files into
`<release>/part-data-2.0.0.zip`, beside a `SHA256SUMS` that lists its checksum. The lookup maps every name
a design can use to what it draws, in a few characters: a part drawn as itself, with which files it has; a
part drawn in its place, as a rename or as the plain part of a print, with how it is placed and colored;
or no shape, with why. The command fails, once all is written, when the lookup lacks a name a design can
use, holds a name that leads to no part drawn as itself, or does not agree with the index on a part's
files. The index gives every part's files with their checksums, whether its grid is suspect, its authors
and licenses, and why it lacks any output; it also records the converter's commit, the Rust toolchain and
the pins it was built from, and the check results the next release compares against: the overlap check's
share and pairs, the set models' names with no shape, and the share of Rebrickable's part numbers that
reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is the index's format version, MINOR goes up when
the sources change, and PATCH when only the converter does. Given the previous release's index with
`--previous`, in its unpacked archive, the command checks the version follows it and lists the parts
added, removed, renamed and changed since, and counts Rebrickable's part numbers that draw another part,
which `<folder>/redrawn.json` and the run report list, and the joints added, removed and changed, as long
as that release has a joints file, with those whose stops moved by more than 5 degrees in
`<folder>/moved-stops.json`; the first release of a format version is `<format>.0.0`, and this format's is
`2.0.0`.
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::package::{archive as release, changes, colors, credits, drawn, index, lookup};
=======
use brick_part_data::package::{
    archive as release, changes, colors, credits, drawn, index, joints as package_joints, lookup,
};
>>>>>>> replace
<<<<<<< find
        /// The folder the shapes, connections, grids and tables commands wrote into.
=======
        /// The folder the shapes, connections, grids, joints and tables commands wrote into.
>>>>>>> replace
<<<<<<< find
        /// The index of the release before this one, in its unpacked archive, beside its catalog table
        /// and its lookup; none for the first release.
=======
        /// The index of the release before this one, in its unpacked archive, beside its catalog
        /// table, its lookup and its joints; none for the first release.
>>>>>>> replace
<<<<<<< find
    /// table, catalog table and lookup. None for the first release.
=======
    /// table, catalog table, lookup and joints. None for the first release.
>>>>>>> replace
<<<<<<< find
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
=======
    let joints = joints_convert::read_list(build)?.hinges;
    let before = previous_index
        .and_then(Path::parent)
        .map(package_joints::read)
        .transpose()?;
    let difference = before.flatten().map(|before| package_joints::compare(&before, &joints));
    let mut changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
    changes.joints = difference.as_ref().map(|difference| difference.counts);
    package_joints::write(&package_joints::build(&joints, version), build)?;
    package_joints::write_moved(difference.map(|difference| difference.moved).as_deref(), build)?;
>>>>>>> replace
<<<<<<< find
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
=======
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
    match changes.joints {
        Some(counts) => println!(
            "{} hinge joints: {} added, {} removed, {} changed",
            joints.len(),
            counts.added,
            counts.removed,
            counts.changed
        ),
        None => println!("{} hinge joints; no release before to compare them with", joints.len()),
    }
>>>>>>> replace
```

```rust edit path=src/package.rs
<<<<<<< find
pub mod index;
=======
pub mod index;
pub mod joints;
>>>>>>> replace
```

```rust edit path=src/package/archive.rs
<<<<<<< find
use crate::package::index::{INDEX_FILE, Index, IndexPart, OutputFile};
=======
use crate::package::index::{INDEX_FILE, Index, IndexPart, OutputFile};
use crate::package::joints::JOINTS_FOLDER;
>>>>>>> replace
<<<<<<< find
pub const CONTENTS: [&str; 12] = [
=======
pub const CONTENTS: [&str; 13] = [
>>>>>>> replace
<<<<<<< find
    GRIDS_FOLDER,
=======
    GRIDS_FOLDER,
    JOINTS_FOLDER,
>>>>>>> replace
```

```rust edit path=src/package/changes.rs
<<<<<<< find
//! checksum, the carried renames dropped because the part they led to is gone, and how many of the
//! catalog's part numbers draw another part (PKG-4, PTP-4, TBL-5).
=======
//! checksum, the carried renames dropped because the part they led to is gone, how many of the
//! catalog's part numbers draw another part, and how many joints were added, removed and changed (PKG-4,
//! PTP-4, TBL-5, FIL-1a).
>>>>>>> replace
<<<<<<< find
use crate::package::index::{Index, OutputFile, Previous};
=======
use crate::package::index::{Index, OutputFile, Previous};
use crate::package::joints::Counts;
>>>>>>> replace
<<<<<<< find
    pub catalog: Option<CatalogChange>,
=======
    pub catalog: Option<CatalogChange>,
    /// How many joints were added, removed and changed; none when the release before had no joints file.
    pub joints: Option<Counts>,
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only, the \
         points brick-part-data placed there by hand included.",
=======
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points \
         brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
>>>>>>> replace
<<<<<<< find

/// The readme: what is where in the release, which license covers each file and folder, how a reader
=======

/// The readme's part on hinges: which finger points make one, what its entry holds and how a reader applies its
/// stops (FIL-6).
const HINGES: &str = "\
## Hinges and where they stop

`joints/joints.json` holds `format_version`, `version` and `hinges`, which lists every hinge joint a point
of one part makes with a point of another, or of another copy of the same part, under the first half's
part name, then the second's. Look each name up in `lookup.json` first, so a printed part has the hinges of
its plain part, and an old name those of the part it leads to.

Two connection points of type `fgr`, rows of hinge fingers, make a hinge joint when they have the same
`group`, or neither has one, the same `radius`, or neither has one, and either:

- the same `seq`, one with `genderofs` `M` and the other with `F`; or
- one is a single finger, a `seq` of one width with `genderofs` `M`, and the other's row has a gap
  whose width is within 0.5 LDU of it. Each such gap is a joint of its own.

A row's widths run toward the point's -y, by turns a finger and a gap, a finger first when `genderofs` is
`M`. The row is centered on the point, unless `center` is `false`: then it starts there. The first half is the
one whose row starts with a finger, or the single finger. A joint already made inside an assembly is not
listed, and of two points of a part that are alike and in one place, only the first is. A reader still pairs
points of every other type itself, balls and their sockets included.

Each joint has:

- `points`: each half's point, by its place in `points` in its part's file in `connections/`, from 0.
- `gap`: for a single finger, which gap of the second half's row it goes in, from 0 in the order of `seq`.
- `same`: where the hinge is free to turn when the two points' y directions are the same way, and
  `opposite`: when they are opposite ways, where the halves can go together so too.
- `by_hand`: which of those two were set by hand, if any.

Put the two halves together with their points' y directions along one line and the middles of their rows
at one place, or a single finger's middle at the middle of its gap. The angle is the turn about the first
half's y direction, by the right-hand rule, from its x direction to the second half's. `same` and `opposite`
each list the free ranges of that angle in whole degrees, every one from its first angle, from -180 to 179, to
its last, so a range across 180 reads `[72, 288]`. A hinge that never stops has the one range `[0, 360]`.

In place of the ranges there can be a reason why they are not known: `no-solid` (a half's shape has a gap, so
it has no solid to trust), `blocked` (the halves, as drawn, meet at every angle), `catches` (the drawn teeth of
a locking hinge hold it at one click), `skipped` (a half is too big) or `by-hand` (what was worked out is not to be
trusted). A joint with a reason, one that is not listed and a reason a reader does not know all mean
the same: no known stop, so it turns freely.

A joint that a design places outside every free range is not to be moved or refused, only left without a
stop. The stops cover the joint's own two halves and nothing else nearby. They come from drawn shapes, not
from real parts, so they can be a few degrees off. A release has no friction and no click steps.";

/// The readme: what is where in the release, which license covers each file and folder, how a reader
>>>>>>> replace
<<<<<<< find
/// the lookup, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9,
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2).
=======
/// the lookup, what a hinge's entry holds, and what a suspect grid is, with the threshold this release used
/// (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6).
>>>>>>> replace
<<<<<<< find
  then one bit a cube, from the lowest bit of each byte, x fastest, then y, then z.
=======
  then one bit a cube, from the lowest bit of each byte, x fastest, then y, then z.
- `joints/joints.json`: every hinge two parts can make, with the angles at which it stops (see below).
>>>>>>> replace
<<<<<<< find
  numbers draw another part; the release's `run-report.json`, beside the archive, lists them.
=======
  numbers draw another part; the release's `run-report.json`, beside the archive, lists them. `joints` counts
  the hinges added, removed and changed, and is `null` when the release before had no `joints/joints.json`.
>>>>>>> replace
<<<<<<< find
- `licenses/`: the license texts.
=======
- `licenses/`: the license texts.

{HINGES}
>>>>>>> replace
<<<<<<< find
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
=======
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
- `joints/`: CC BY-SA 4.0 too, since it is worked out from those points.
>>>>>>> replace
```

```rust path=src/package/joints.rs
//! The joints of a release: every hinge joint two parts can make with where it stops, in one file in a
//! folder of its own, and how they differ from those of the release before (FIL-1, FIL-1a, VER-3).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::joints::convert::{Hinge, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance};
use crate::ldraw::file::Point;
use crate::package::index::FORMAT_VERSION;
use crate::package::version::Version;

/// The folder, inside the output folder, that holds the joints. It holds nothing else, so the Shadow
/// Library's share-alike license covers it whole (FIL-5).
pub const JOINTS_FOLDER: &str = "joints";
/// The joints, inside the output folder.
pub const JOINTS_FILE: &str = "joints/joints.json";
/// The joints whose stops moved since the release before, inside the output folder: a working file the
/// run report reads, not in the archive.
pub const MOVED_FILE: &str = "moved-stops.json";
/// How far a stop may be from the release before's, in degrees, and not be listed (VER-3).
const MOVED: i32 = 5;

/// The joints file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Joints {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// The hinge joints, by the first half's part, then the second's.
    pub hinges: BTreeMap<String, BTreeMap<String, Vec<Entry>>>,
}

/// A hinge joint of two parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// The gap of the second half's row the first half's finger goes in, from 0, when it is a single
    /// finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// Its stops with the two y directions the same way.
    pub same: Stops,
    /// Its stops with them opposite ways, when the halves go together so too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opposite: Option<Stops>,
    /// The ways whose stops were set by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_hand: Vec<Way>,
}

/// How the joints differ from those of the release before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Difference {
    /// How many joints were added, removed and changed.
    pub counts: Counts,
    /// The joints whose stops moved.
    pub moved: Vec<Moved>,
}

/// How many joints were added, removed and changed since the release before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// Joints the release before did not have.
    pub added: usize,
    /// Joints it had that are gone.
    pub removed: usize,
    /// Joints in both with another stop, or another reason for having none.
    pub changed: usize,
}

/// A joint whose stops moved by more than `MOVED` degrees one way, or came or went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moved {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// Where its two points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// The gap, when the first half is a single finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// How the halves go together.
    pub way: Way,
    /// What the release before gave; none when it did not give this way.
    pub previous: Option<Stops>,
    /// What this one gives; none when it does not give this way.
    pub now: Option<Stops>,
}

/// The joints file of release `version`, of `hinges`.
#[must_use]
pub fn build(hinges: &[Hinge], version: Version) -> Joints {
    let mut by_part: BTreeMap<String, BTreeMap<String, Vec<Entry>>> = BTreeMap::new();
    for hinge in hinges {
        let [first, second] = hinge.parts.clone();
        by_part
            .entry(first)
            .or_default()
            .entry(second)
            .or_default()
            .push(Entry {
                points: hinge.points,
                gap: hinge.gap,
                same: hinge.same.clone(),
                opposite: hinge.opposite.clone(),
                by_hand: hinge.by_hand.clone(),
            });
    }
    Joints {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        hinges: by_part,
    }
}

/// The hinge joints of the release whose files are in `release`, each point where its connection file
/// puts it; none when the release is from before it had a joints file.
///
/// # Errors
///
/// Fails when the joints file or a connection file it needs cannot be read, or lacks a point it names.
pub fn read(release: &Path) -> Result<Option<Vec<Hinge>>> {
    #[derive(Deserialize)]
    struct Points {
        points: Vec<At>,
    }
    #[derive(Deserialize)]
    struct At {
        position: Point,
    }
    let path = release.join(JOINTS_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let joints: Joints = read_json(&path)?;
    let mut files: HashMap<String, Points> = HashMap::new();
    let mut position = |part: &String, point: usize| -> Result<Point> {
        if !files.contains_key(part) {
            let points = read_json(&release.join(CONNECTIONS_FOLDER).join(format!("{part}.json")))?;
            files.insert(part.clone(), points);
        }
        let point = files[part].points.get(point).map(|at| at.position);
        point.with_context(|| format!("{JOINTS_FILE} names a point {part} does not have"))
    };
    let mut hinges = Vec::new();
    for (first, seconds) in joints.hinges {
        for (second, entries) in seconds {
            for entry in entries {
                hinges.push(Hinge {
                    positions: [position(&first, entry.points[0])?, position(&second, entry.points[1])?],
                    parts: [first.clone(), second.clone()],
                    points: entry.points,
                    gap: entry.gap,
                    same: entry.same,
                    opposite: entry.opposite,
                    by_hand: entry.by_hand,
                });
            }
        }
    }
    Ok(Some(hinges))
}

/// Compares the joints of this release, `now`, with those of the one before. A joint is the same one in
/// both when its parts' names and its gap are the same, and each of its points is where it was, give or
/// take 1 LDU (FIL-1a).
#[must_use]
pub fn compare(previous: &[Hinge], now: &[Hinge]) -> Difference {
    let mut before: HashMap<(&[String; 2], Option<usize>), Vec<&Hinge>> = HashMap::new();
    for hinge in previous {
        before.entry((&hinge.parts, hinge.gap)).or_default().push(hinge);
    }
    let mut difference = Difference::default();
    let mut kept = 0;
    for hinge in now {
        let same_place = |was: &&Hinge| {
            let mut places = was.positions.iter().zip(&hinge.positions);
            places.all(|(was, is)| distance(was, is) <= SAME_PLACE)
        };
        let candidates = before.get_mut(&(&hinge.parts, hinge.gap));
        let Some(was) = candidates.and_then(|was| was.iter().position(same_place).map(|at| was.remove(at))) else {
            difference.counts.added += 1;
            continue;
        };
        kept += 1;
        let both = [Way::Same, Way::Opposite].map(|way| (way, was.stops(way), hinge.stops(way)));
        difference.counts.changed += usize::from(both.iter().any(|(_, was, is)| was != is));
        for (way, was, is) in both {
            if moved(was, is) {
                difference.moved.push(Moved {
                    parts: hinge.parts.clone(),
                    positions: hinge.positions,
                    gap: hinge.gap,
                    way,
                    previous: was.cloned(),
                    now: is.cloned(),
                });
            }
        }
    }
    difference.counts.removed = previous.len() - kept;
    difference
}

/// Whether stops moved by more than `MOVED` degrees, or came or went.
fn moved(was: Option<&Stops>, is: Option<&Stops>) -> bool {
    let (was, is) = match (was, is) {
        (Some(Stops::Free(was)), Some(Stops::Free(is))) => (was, is),
        (Some(Stops::Free(_)), _) | (_, Some(Stops::Free(_))) => return true,
        _ => return false,
    };
    // A range near 180 can be written a whole turn away from where it was.
    let near = |a: i32, b: i32| {
        let apart = (a - b).rem_euclid(360);
        apart.min(360 - apart) <= MOVED
    };
    let alike = |a: &[i32; 2], b: &[i32; 2]| {
        let widths = [a, b].map(|[start, end]| end - start);
        near(a[0], b[0]) && near(a[1], b[1]) && (widths[0] - widths[1]).abs() <= 2 * MOVED
    };
    was.len() != is.len() || !was.iter().all(|was| is.iter().any(|is| alike(was, is)))
}

/// Writes the joints file into its folder in `out`, as JSON on one line.
///
/// # Errors
///
/// Fails when the folder or the file cannot be written.
pub fn write(joints: &Joints, out: &Path) -> Result<()> {
    let folder = out.join(JOINTS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    write_json(&out.join(JOINTS_FILE), joints)
}

/// Writes the joints whose stops moved into `out`, as JSON; none when the release before had no joints
/// file to compare them with.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_moved(moved: Option<&[Moved]>, out: &Path) -> Result<()> {
    write_json(&out.join(MOVED_FILE), &moved)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut text = serde_json::to_string(value)?;
    text.push('\n');
    fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test package_joints --test package --test changes --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add README.md src/main.rs src/package.rs src/package/archive.rs src/package/changes.rs src/package/credits.rs src/package/joints.rs tests/changes.rs tests/credits.rs tests/package.rs tests/package_joints.rs
git commit -m "feat(package): put the hinges and their stops in a release"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 5: Report the hinges and draw a sample at their stops

**Implements:** VER-3, VER-4, VER-7

**Test:** `cargo test --locked --test joints_report --test run_report --test review --test build`

**Files:**
- Create: `review/types/joint.type.ts`, `review/types/pose.type.ts`, `src/checks/joints.rs`
- Modify: `CONTRIBUTING.md`, `README.md`, `review/types/data.type.ts`, `review/viewer.ts`, `src/checks.rs`, `src/checks/report.rs`, `src/checks/review.rs`, `src/checks/sample.rs`, `src/main.rs`
- Test: `tests/build.rs`, `tests/joints_report.rs`, `tests/review.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: `read_list`, `rows`, `count` (Tasks 2 and 3); `MOVED_FILE`, `JOINTS_FILE` (Task 4); `sample::at_random`.
- Produces: `checks::joints::{JointsReport, Drawn, Pose, report, pick, draw, sample}`; `joints` in `run-report.json` and in the page's data; `review::write` takes the joints.

- [ ] **Step 1: Write the failing tests: the counts, the pick, the poses, and the page's data**

```rust edit path=tests/build.rs
<<<<<<< find
    assert!(stdout.contains("3 parts to review in "), "{stdout}");
=======
    assert!(stdout.contains("3 parts and 0 joints to review in "), "{stdout}");
>>>>>>> replace
```

```rust path=tests/joints_report.rs
//! VER-3 and VER-4: the run report counts the ways joints go together by what is known of their stops;
//! the review page draws every joint of a known pair and up to 20 others at random, the version the
//! seed, each at its stops.

use std::collections::BTreeMap;

use brick_part_data::checks::joints::{JOINTS, KNOWN, RANDOM, draw, pick};
use brick_part_data::joints::by_hand::{Outcome, Report};
use brick_part_data::joints::convert::{Hinge, Joints, Reason, Stops, count};
use brick_part_data::joints::hinge::Way;
use brick_part_data::joints::row::Row;
use serde_json::json;

fn hinge(second: &str, same: Stops, opposite: Option<Stops>) -> Hinge {
    Hinge {
        parts: ["finger".to_owned(), second.to_owned()],
        points: [0, 0],
        positions: [[0.0; 3]; 2],
        gap: Some(0),
        same,
        opposite,
        by_hand: Vec::new(),
    }
}

fn stops() -> Stops {
    Stops::Free(vec![[-90, 0], [150, 200]])
}

#[test]
fn counts_each_way_by_what_is_known_of_its_stops() {
    let never = Stops::Free(vec![[0, 360]]);
    let counts = count(&[
        hinge("a", stops(), Some(never.clone())),
        hinge("b", stops(), None),
        hinge(
            "c",
            Stops::Unknown(Reason::Blocked),
            Some(Stops::Unknown(Reason::NoSolid)),
        ),
    ]);
    assert_eq!(counts.joints, 3);
    let expected = [("stops", 2), ("free", 1), ("blocked", 1), ("no-solid", 1)];
    assert_eq!(counts.ways, expected.map(|(kind, ways)| (kind.to_owned(), ways)).into());
}

#[test]
fn picks_the_known_pairs_and_20_others_with_a_stop_by_the_version() {
    let mut hinges: Vec<Hinge> = (0..50)
        .map(|at| hinge(&format!("part{at:02}"), stops(), None))
        .collect();
    hinges.push(hinge("blocked", Stops::Unknown(Reason::Blocked), None));
    hinges.push(hinge("known", Stops::Unknown(Reason::Blocked), None));
    let joints = Joints {
        hinges,
        by_hand: Report {
            checks: vec![Outcome {
                parts: ["finger".to_owned(), "known".to_owned()],
                way: Way::Same,
                stale: Vec::new(),
                problem: None,
            }],
            ..Report::default()
        },
        seconds: 0.0,
    };
    let picked = |version: &str| -> Vec<(String, &str)> {
        pick(&joints, version)
            .into_iter()
            .map(|(hinge, why)| (hinge.parts[1].clone(), why))
            .collect()
    };
    let first = picked("2.0.1");
    assert_eq!(first[0], ("known".to_owned(), KNOWN));
    assert_eq!(first.len(), 1 + JOINTS);
    assert!(first[1..].iter().all(|(part, why)| *why == RANDOM && part != "blocked"));
    assert_eq!(first, picked("2.0.1"));
    assert_ne!(first, picked("2.0.2"));
}

#[test]
fn draws_a_joint_at_the_start_and_the_end_of_each_free_range() {
    let row = |values: serde_json::Value| {
        let point = json!({ "type": "fgr", "position": [0.0, 0.0, 0.0],
                            "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": values });
        vec![Row::read(0, &serde_json::from_value(point).unwrap()).unwrap()]
    };
    let rows: BTreeMap<String, Vec<Row>> = [
        ("finger".to_owned(), row(json!({ "genderofs": "M", "seq": "8" }))),
        // Its gap's middle is 1 LDU above the point.
        ("row".to_owned(), row(json!({ "genderofs": "M", "seq": "4 8 6" }))),
    ]
    .into();
    let drawn = draw(
        &hinge("row", stops(), Some(Stops::Unknown(Reason::Blocked))),
        RANDOM,
        &rows,
    );
    assert_eq!(
        drawn.about,
        "Points 0 and 0, gap 0. Free: same: -90 to 0 and 150 to 200; opposite: no known angle (`blocked`)."
    );
    let labels: Vec<&str> = drawn.poses.iter().map(|pose| pose.label.as_str()).collect();
    assert_eq!(
        labels,
        ["same, -90°", "same, 0°", "same, 150°", "same, 200°", "opposite, 0°"]
    );
    assert_eq!(drawn.poses[1].position, [0.0, -1.0, 0.0]);
    assert_eq!(drawn.poses[1].rotation, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}
```

```rust edit path=tests/review.rs
<<<<<<< find
//! color table, the files the draft release must hold, and the viewer, with all text from the sources
=======
//! color table, each sampled joint with both its parts' shapes and its poses (VER-4), the files the draft
//! release must hold, and the viewer, with all text from the sources
>>>>>>> replace
<<<<<<< find

use brick_part_data::checks::review::{self, REVIEW_FILE, base64, gzip, page, script_json};
=======

use brick_part_data::checks::joints::{Drawn, Pose};
use brick_part_data::checks::review::{self, REVIEW_FILE, base64, gzip, page, script_json};
>>>>>>> replace
<<<<<<< find
    let path = review::write(dir.path(), "1.0.0", &sample, "viewer();", dir.path()).unwrap();
=======
    let path = review::write(dir.path(), "1.0.0", &sample, &[], "viewer();", dir.path()).unwrap();
>>>>>>> replace
<<<<<<< find
    let path = review::write(dir.path(), "1.0.0", &[sampled("3001p01", "a print")], "", dir.path()).unwrap();
=======
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[sampled("3001p01", "a print")],
        &[],
        "",
        dir.path(),
    )
    .unwrap();
>>>>>>> replace
<<<<<<< find
    let path = review::write(dir.path(), "1.0.0", &[sampled("3001p02", "a print")], "", dir.path()).unwrap();
=======
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[sampled("3001p02", "a print")],
        &[],
        "",
        dir.path(),
    )
    .unwrap();
>>>>>>> replace
<<<<<<< find
#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
=======
#[test]
fn writes_each_sampled_joint_with_both_shapes_and_its_poses() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let joint = |second: &str| Drawn {
        parts: ["3001".to_owned(), second.to_owned()],
        about: "Free: same: 0 to 90.".to_owned(),
        why: "picked at random".to_owned(),
        poses: vec![Pose {
            label: "same, 0°".to_owned(),
            position: [0.0, 1.0, 0.0],
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }],
    };
    let path = review::write(dir.path(), "1.0.0", &[], &[joint("3002")], "", dir.path()).unwrap();
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["joints"],
        json!([ { "parts": ["3001", "3002"], "about": "Free: same: 0 to 90.", "why": "picked at random",
                  "poses": [ { "label": "same, 0°", "position": [0.0, 1.0, 0.0],
                               "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } ],
                  "shapes": [base64(&gzip(b"glTF")), base64(&gzip(b"glTF2"))] } ])
    );
    let error = review::write(dir.path(), "1.0.0", &[], &[joint("3001p02")], "", dir.path()).unwrap_err();
    assert_eq!(error.to_string(), "3001p02 is in a sampled joint, but has no shape");
}

#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
>>>>>>> replace
<<<<<<< find
    let path = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], "", dir.path()).unwrap();
=======
    let path = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap();
>>>>>>> replace
<<<<<<< find
    let error = review::write(dir.path(), "1.0.0", &[sampled("9999", "")], "", dir.path()).unwrap_err();
=======
    let error = review::write(dir.path(), "1.0.0", &[sampled("9999", "")], &[], "", dir.path()).unwrap_err();
>>>>>>> replace
<<<<<<< find
    let error = review::write(dir.path(), "1.0.0", &[sampled("3001", "")], "", dir.path()).unwrap_err();
=======
    let error = review::write(dir.path(), "1.0.0", &[sampled("3001", "")], &[], "", dir.path()).unwrap_err();
>>>>>>> replace
<<<<<<< find
    write_files(dir.path(), &[("colors.json", "[]")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], "", dir.path()).unwrap_err();
=======
    write_files(dir.path(), &[("colors.json", "[]")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap_err();
>>>>>>> replace
<<<<<<< find
    write_files(dir.path(), &[("SHA256SUMS", "nonsense\n")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], "", dir.path()).unwrap_err();
=======
    write_files(dir.path(), &[("SHA256SUMS", "nonsense\n")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap_err();
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
    ] });
    let tables = json!({ "left_out": [ { "name": "4000", "reason": "its chain comes back on itself" } ],
=======
    ] });
    let joints = json!({ "hinges": [
        { "parts": ["3001", "3002"], "points": [0, 0], "positions": [[0, 0, 0], [0, 0, 0]], "same": [[0, 90]],
          "opposite": "blocked" },
    ], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
    let tables = json!({ "left_out": [ { "name": "4000", "reason": "its chain comes back on itself" } ],
>>>>>>> replace
<<<<<<< find
            ("connections.json", &connections.to_string()),
=======
            ("connections.json", &connections.to_string()),
            ("joints.json", &joints.to_string()),
            ("joints/joints.json", "{}"),
            ("moved-stops.json", "null"),
>>>>>>> replace
<<<<<<< find
                "unneeded": { "3999": ["ball"] } })
=======
                "unneeded": { "3999": ["ball"] } })
    );
    let joints = serde_json::to_value(&report.joints).unwrap();
    assert_eq!(
        joints["hinges"],
        json!({ "joints": 1, "ways": { "blocked": 1, "stops": 1 } })
    );
    assert_eq!(joints["by_hand"]["stale"], json!({ "a joint": ["stud.dat"] }));
    assert_eq!((&joints["size"]["raw"], &joints["seconds"]), (&json!(2), &json!(2.5)));
    assert_eq!(
        joints["moved"],
        Value::Null,
        "no joints file before to compare them with"
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test joints_report --test run_report --test review --test build`
Expected: FAIL: `checks::joints` is not in the crate.

- [ ] **Step 3: Report them, and draw them**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
   lists, the archive with the SHA-256 the page gives, then look over the parts.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, and
   the run's peak memory.
=======
   lists, the archive with the SHA-256 the page gives, then look over the parts, and the hinges at their
   stops: the two halves touch at each, and do not go into each other.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   hinges whose stops moved, and the run's peak memory.
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
connection points and their solid grids, and lists the files the draft release must hold, for looking over
before the release is published. Given the previous release's unpacked archive with `--previous`, it
carries its renames forward and lists the changes since; given also the folder its archive and run report
were downloaded into, with `--previous-assets`, the run report sets the archive's size and the wall time
against that release's. The run report also gives the size of `lookup.json` as it is, with gzip and with
brotli, how many parts are converted because they are obsolete, a helper file a rename leads to, or
printed with no plain part, and how many of those have connection points, each printed part converted as
its own shape, and each print that does not sit on its plain part. The page's sample takes some of each of
these. It fails, once all is written, when a part differs from a reference that is not stale, a placement
is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, a hinge whose stops
are known stops elsewhere, or `3660`, a common old part that once led nowhere, does not end at an exact
shape.
=======
connection points and their solid grids, and a sample of the hinges at their stops, and lists the files
the draft release must hold, for looking over before the release is published. Given the previous
release's unpacked archive with `--previous`, it carries its renames forward and lists the changes since;
given also the folder its archive and run report were downloaded into, with `--previous-assets`, the run
report sets the archive's size and the wall time against that release's. The run report also gives the
size of `lookup.json` as it is, with gzip and with brotli, how many parts are converted because they are
obsolete, a helper file a rename leads to, or printed with no plain part, and how many of those have
connection points, each printed part converted as its own shape, and each print that does not sit on its
plain part. It counts the hinges that have stops, never stop, or are not worked out, by reason, and gives
the size of `joints.json`, how long the step took, and the joints whose stops moved. The page's sample
takes some of each of these. It fails, once all is written, when a part differs from a reference that is
not stale, a placement is wrong, the share of overlapping pairs is above the limit, the lookup's check
fails, a hinge whose stops are known stops elsewhere, or `3660`, a common old part that once led nowhere,
does not end at an exact shape.
>>>>>>> replace
```

```ts edit path=review/types/data.type.ts
<<<<<<< find
import type { Asset } from "./asset.type.ts";
=======
import type { Asset } from "./asset.type.ts";
import type { Joint } from "./joint.type.ts";
>>>>>>> replace
<<<<<<< find
  parts: Part[];
=======
  parts: Part[];
  joints: Joint[];
>>>>>>> replace
```

```ts path=review/types/joint.type.ts
import type { Pose } from "./pose.type.ts";

/** A sampled joint, as the page holds it: its two parts, the first half's first, and it at each stop. */
export type Joint = {
  parts: [string, string];
  about: string;
  why: string;
  poses: Pose[];
  shapes: [string, string];
};
```

```ts path=review/types/pose.type.ts
/** A joint with its second half turned to an angle: where that half is in the first half's coordinates. */
export type Pose = {
  label: string;
  position: [number, number, number];
  rotation: number[];
};
```

```ts edit path=review/viewer.ts
<<<<<<< find
 * its shape from its GLB, its connection points as markers, and, when asked, its solid grid. Every
 * text from the sources goes into the page as text, never as HTML. `npm run viewer` bundles this file
 * and three.js into the one script the `build` command puts in the page.
=======
 * its shape from its GLB, its connection points as markers, and, when asked, its solid grid. It lists the
 * sampled joints after them, and draws the chosen one turned to each of its stops (VER-4). Every text
 * from the sources goes into the page as text, never as HTML. `npm run viewer` bundles this file and
 * three.js into the one script the `build` command puts in the page.
>>>>>>> replace
<<<<<<< find
import type { GridCubes } from "./types/grid-cubes.type.ts";
=======
import type { GridCubes } from "./types/grid-cubes.type.ts";
import type { Joint } from "./types/joint.type.ts";
>>>>>>> replace
<<<<<<< find
import type { Point } from "./types/point.type.ts";
=======
import type { Point } from "./types/point.type.ts";
import type { Pose } from "./types/pose.type.ts";
>>>>>>> replace
<<<<<<< find
const AXIS_LENGTH = 8;
=======
const AXIS_LENGTH = 8;
/** The color a joint's second half is drawn in where it has the main color, to tell it from the first. */
const SECOND_HALF = 0x4a90d9;
>>>>>>> replace
<<<<<<< find
/** How many times `show` has been called: what loads after another part was chosen is dropped. */
=======
/** How many times a part or a joint was chosen: what loads after another was chosen is dropped. */
>>>>>>> replace
<<<<<<< find
      const bytes = await unpack(part.shape);
      const gltf = await loader.parseAsync(bytes.buffer as ArrayBuffer, "");
=======
      const shape = await load(part.shape);
>>>>>>> replace
<<<<<<< find
      paint(gltf.scene);
      shown.add(gltf.scene);
=======
      shown.add(shape);
>>>>>>> replace
<<<<<<< find
        header.append(text("p", `The shape did not load: ${String(error)}`));
      }
    }
=======
        header.append(text("p", `The shape did not load: ${String(error)}`));
      }
    }
  }
  frame();
}

/**
 * Reads a shape and colors it.
 *
 * @param packed - The GLB, gzipped, in base64.
 * @returns The shape.
 */
async function load(packed: string): Promise<THREE.Object3D> {
  const bytes = await unpack(packed);
  const gltf = await loader.parseAsync(bytes.buffer as ArrayBuffer, "");
  paint(gltf.scene);
  return gltf.scene;
}

/**
 * Where a pose puts a joint's second half.
 *
 * @param pose - The pose.
 * @returns The half's place, as three.js takes it.
 */
function placeOf(pose: Pose): THREE.Matrix4 {
  const turn = pose.rotation;
  const moved = pose.position;
  // Row by row, as a pose gives its rotation.
  return new THREE.Matrix4().set(
    turn[0], turn[1], turn[2], moved[0],
    turn[3], turn[4], turn[5], moved[1],
    turn[6], turn[7], turn[8], moved[2],
    0, 0, 0, 1,
  );
}

/**
 * Shows `joint`: what it is and why it is in the sample, then its two halves, the second in blue, with a
 * button for each of its stops.
 *
 * @param joint - The joint.
 */
async function showJoint(joint: Joint): Promise<void> {
  const showing = ++shows;
  clear();
  const header = element("part");
  header.replaceChildren(
    text("h1", joint.parts.join(" with ")),
    text("p", joint.about),
    text("p", `In the sample: ${joint.why}. The second part is drawn in blue.`),
  );
  try {
    const [first, second] = await Promise.all(joint.shapes.map(load));
    if (showing !== shows) {
      return;
    }
    second.traverse((object) => {
      if (object instanceof THREE.Mesh && (object.material as THREE.Material).name === `ldraw:${MAIN}`) {
        (object.material as THREE.MeshStandardMaterial).color.set(SECOND_HALF);
      }
    });
    const half = new THREE.Group();
    half.matrixAutoUpdate = false;
    half.add(second);
    shown.add(first, half);
    const buttons = joint.poses.map((pose) => {
      const button = text("button", pose.label);
      button.addEventListener("click", () => {
        half.matrix.copy(placeOf(pose));
        half.matrixWorldNeedsUpdate = true;
      });
      return button;
    });
    header.append(...buttons);
    buttons[0]?.click();
  } catch (error) {
    if (showing === shows) {
      header.append(text("p", `The joint did not load: ${String(error)}`));
    }
>>>>>>> replace
<<<<<<< find
/** Lists the files the draft release must hold, then the parts, each a button that shows it, and shows the first. */
=======
/**
 * Lists the files the draft release must hold, then the parts and the joints, each a button that shows it,
 * and shows the first.
 */
>>>>>>> replace
<<<<<<< find
  document.title = `Part data ${data.version}: review of ${data.parts.length} parts`;
=======
  document.title = `Part data ${data.version}: review of ${data.parts.length} parts and ${data.joints.length} joints`;
>>>>>>> replace
<<<<<<< find
  const buttons = data.parts.map((part) => {
    const button = text("button", part.name);
    button.append(text("small", part.description), text("small", part.why.join("; ")));
=======
  const buttons: HTMLButtonElement[] = [];
  /**
   * Adds a button to the list, which shows what it names when pressed and marks itself as the one shown.
   *
   * @param name - The button's name.
   * @param notes - What to say under the name.
   * @param open - Shows what the button names.
   */
  const add = (name: string, notes: string[], open: () => Promise<void>): void => {
    const button = text("button", name);
    button.append(...notes.map((note) => text("small", note)));
>>>>>>> replace
<<<<<<< find
      void show(part);
=======
      void open();
>>>>>>> replace
<<<<<<< find
    return button;
  });
=======
    buttons.push(button);
  };
  for (const part of data.parts) {
    add(part.name, [part.description, part.why.join("; ")], () => show(part));
  }
  for (const joint of data.joints) {
    add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint));
  }
>>>>>>> replace
```

```rust edit path=src/checks.rs
<<<<<<< find

pub mod models;
=======

pub mod joints;
pub mod models;
>>>>>>> replace
```

```rust path=src/checks/joints.rs
//! What the run report says of the joints, and the joints the review page draws at their stops (VER-3,
//! VER-4).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::checks::report::Sizes;
use crate::checks::sample::at_random;
use crate::grids::overlap::Placement;
use crate::joints::by_hand::Report;
use crate::joints::convert::{Counts, Hinge, Joints, Stops, count, read_list, rows};
use crate::joints::hinge;
use crate::joints::row::Row;
use crate::package::joints::{JOINTS_FILE, MOVED_FILE, Moved};

/// How many joints are picked at random for the review page, at most.
pub const JOINTS: usize = 20;
/// Why a joint is on the review page: its pair's stops are known (VER-1, VER-7).
pub const KNOWN: &str = "its stops are known";
/// Why a joint is on the review page: it was picked at random.
pub const RANDOM: &str = "a joint picked at random";

/// The joints in the run report (VER-3).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JointsReport {
    /// The hinge joints.
    pub hinges: Counts,
    /// What became of the checks and the corrections.
    pub by_hand: Report,
    /// The joints whose stops moved by more than 5 degrees since the release before, or came or went; none
    /// when that release had no joints file to compare them with.
    pub moved: Option<Vec<Moved>>,
    /// The joints file's size.
    pub size: Sizes,
    /// How long working out the stops took, in seconds.
    pub seconds: f64,
}

/// A joint on the review page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Drawn {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// What it is, in words: its points, its gap and its stops.
    pub about: String,
    /// Why it is on the page.
    pub why: String,
    /// The joint at each of its stops.
    pub poses: Vec<Pose>,
}

/// A joint with its second half turned to an angle.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pose {
    /// The way and the angle, in words.
    pub label: String,
    /// Where the second half is, in the first half's coordinates.
    pub position: [f64; 3],
    /// How it is turned, row by row.
    pub rotation: [f64; 9],
}

/// The joints in the run report of the build in `build`, whose joints file has the size `size` measures.
///
/// # Errors
///
/// Fails when a file the joints or package command wrote is missing or does not read.
pub fn report(build: &Path, size: impl Fn(&[u8]) -> Result<Sizes>) -> Result<JointsReport> {
    let joints = read_list(build)?;
    let bytes = |name: &str| {
        let path = build.join(name);
        fs::read(&path).with_context(|| format!("reading {}", path.display()))
    };
    Ok(JointsReport {
        hinges: count(&joints.hinges),
        moved: serde_json::from_slice(&bytes(MOVED_FILE)?).with_context(|| format!("reading {MOVED_FILE}"))?,
        size: size(&bytes(JOINTS_FILE)?)?,
        by_hand: joints.by_hand,
        seconds: joints.seconds,
    })
}

/// The joints the review page of release `version` draws, of the build in `build`: those of the pairs
/// whose stops are known, then up to `JOINTS` of the others with a stop, at random.
///
/// # Errors
///
/// Fails when a file the joints or connections command wrote is missing or does not read.
pub fn sample(build: &Path, version: &str) -> Result<Vec<Drawn>> {
    let rows = rows(build)?;
    Ok(pick(&read_list(build)?, version)
        .into_iter()
        .map(|(hinge, why)| draw(hinge, why, &rows))
        .collect())
}

/// The joints of `joints` the review page of release `version` draws, each with why.
#[must_use]
pub fn pick<'a>(joints: &'a Joints, version: &str) -> Vec<(&'a Hinge, &'static str)> {
    let known = |hinge: &Hinge| joints.by_hand.checks.iter().any(|check| check.parts == hinge.parts);
    let has_stops = |hinge: &Hinge| hinge.ways().any(|(_, stops)| stops.kind() == "stops");
    let others: BTreeMap<String, &Hinge> = joints
        .hinges
        .iter()
        .filter(|hinge| !known(hinge) && has_stops(hinge))
        .map(|hinge| (format!("{:?} {:?} {:?}", hinge.parts, hinge.points, hinge.gap), hinge))
        .collect();
    let names: Vec<String> = others.keys().cloned().collect();
    let mut picked: Vec<&Hinge> = at_random(version, RANDOM, &names, JOINTS)
        .into_iter()
        .map(|name| others[name])
        .collect();
    picked.sort_by(|a, b| (&a.parts, a.points, a.gap).cmp(&(&b.parts, b.points, b.gap)));
    let known = joints.hinges.iter().filter(|hinge| known(hinge));
    known
        .map(|hinge| (hinge, KNOWN))
        .chain(picked.into_iter().map(|hinge| (hinge, RANDOM)))
        .collect()
}

/// `hinge` at each of its stops, or at 0 when it has none. `rows` gives its parts' rows of fingers; a hinge
/// whose points or gap they lack has no poses.
#[must_use]
pub fn draw(hinge: &Hinge, why: &str, rows: &BTreeMap<String, Vec<Row>>) -> Drawn {
    let row = |half: usize| {
        let rows = rows.get(&hinge.parts[half]).into_iter().flatten();
        rows.into_iter().find(|row| row.point == hinge.points[half])
    };
    let mut poses = Vec::new();
    let offset = |second: &Row| match hinge.gap {
        Some(gap) => second.gaps().get(gap).map(|(offset, _)| *offset),
        None => Some(0.0),
    };
    if let (Some(first), Some(second)) = (row(0), row(1))
        && let Some(offset) = offset(second)
    {
        for (way, stops) in hinge.ways() {
            let angles: Vec<i32> = match stops {
                Stops::Free(ranges) if stops.kind() == "stops" => ranges.iter().flatten().copied().collect(),
                _ => vec![0],
            };
            poses.extend(angles.into_iter().map(|angle| {
                let Placement { position, rotation } =
                    hinge::place((first, first.middle), (second, second.place(offset)), way, angle);
                Pose {
                    label: format!("{}, {angle}°", way.name()),
                    position,
                    rotation,
                }
            }));
        }
    }
    let gap = hinge.gap.map_or_else(String::new, |gap| format!(", gap {gap}"));
    let stops: Vec<String> = hinge
        .ways()
        .map(|(way, stops)| format!("{}: {}", way.name(), stops.in_words()))
        .collect();
    Drawn {
        parts: hinge.parts.clone(),
        about: format!(
            "Points {} and {}{gap}. Free: {}.",
            hinge.points[0],
            hinge.points[1],
            stops.join("; ")
        ),
        why: why.to_owned(),
        poses,
    }
}
```

```rust edit path=src/checks/report.rs
<<<<<<< find

use crate::checks::overlap::{self, NoShape, Overlap};
=======

use crate::checks::joints::{self, JointsReport};
use crate::checks::overlap::{self, NoShape, Overlap};
>>>>>>> replace
<<<<<<< find
    pub by_hand: by_hand::Report,
=======
    pub by_hand: by_hand::Report,
    /// How many joints have stops, what became of what is set by hand about them, and those whose stops
    /// moved (VER-3).
    pub joints: JointsReport,
>>>>>>> replace
<<<<<<< find
        by_hand: read::<ConnectionsView>(&build.join(connections::LIST_FILE))?.by_hand,
=======
        by_hand: read::<ConnectionsView>(&build.join(connections::LIST_FILE))?.by_hand,
        joints: joints::report(build, sizes)?,
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
//! grid or connection points (CHK-13). Text from the sources reaches the page only inside its JSON,
=======
//! grid or connection points (CHK-13). It holds the sampled joints too, each with both its parts'
//! shapes and where the second is at each stop (VER-4). Text from the sources reaches the page only inside its JSON,
>>>>>>> replace
<<<<<<< find

use crate::checks::prints;
=======

use crate::checks::joints::Drawn;
use crate::checks::prints;
>>>>>>> replace
<<<<<<< find
    parts: Vec<Part<'a>>,
=======
    parts: Vec<Part<'a>>,
    joints: Vec<Joint<'a>>,
}

/// A sampled joint, as the page holds it.
#[derive(Serialize)]
struct Joint<'a> {
    #[serde(flatten)]
    drawn: &'a Drawn,
    /// Each half's GLB, gzipped, in base64, the first half's first.
    shapes: Vec<String>,
>>>>>>> replace
<<<<<<< find
/// Writes the review page of the build in `build`, release `version`, for `sample`, into `out`, with
/// `viewer`, the viewer's script. Returns the page's path.
=======
/// Writes the review page of the build in `build`, release `version`, for `sample` and
/// `joints`, into `out`, with `viewer`, the viewer's script. Returns the page's path.
>>>>>>> replace
<<<<<<< find
/// a sampled part is in neither the index nor the report on the prints, a file of the build cannot be
=======
/// a sampled part is in neither the index nor the report on the prints, a joint's part has no shape, a file of the build cannot be
>>>>>>> replace
<<<<<<< find
pub fn write(build: &Path, version: &str, sample: &[Sampled], viewer: &str, out: &Path) -> Result<PathBuf> {
=======
pub fn write(
    build: &Path,
    version: &str,
    sample: &[Sampled],
    joints: &[Drawn],
    viewer: &str,
    out: &Path,
) -> Result<PathBuf> {
>>>>>>> replace
<<<<<<< find
        .collect();
=======
        .collect();
    let joints = joints
        .iter()
        .map(|drawn| {
            let shape = |name: &String| {
                let shape = by_name.get(name).and_then(|part| part.shape.as_ref());
                read_packed(
                    build,
                    shape.with_context(|| format!("{name} is in a sampled joint, but has no shape"))?,
                )
            };
            let shapes = drawn.parts.iter().map(shape).collect::<Result<_>>()?;
            Ok(Joint { drawn, shapes })
        })
        .collect::<Result<_>>()?;
>>>>>>> replace
<<<<<<< find
        parts,
=======
        parts,
        joints,
>>>>>>> replace
```

```rust edit path=src/checks/sample.rs
<<<<<<< find
fn at_random<'a>(version: &str, reason: &str, names: &'a [String], most: usize) -> Vec<&'a str> {
=======
pub(crate) fn at_random<'a>(version: &str, reason: &str, names: &'a [String], most: usize) -> Vec<&'a str> {
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::{overlap, prints, results, review};
=======
use brick_part_data::checks::{joints as joints_check, overlap, prints, results, review};
>>>>>>> replace
<<<<<<< find
    let page = review::write(&build, &report.version, &sampled, &viewer, &args.out)?;
=======
    let drawn = joints_check::sample(&build, &report.version)?;
    let page = review::write(&build, &report.version, &sampled, &drawn, &viewer, &args.out)?;
>>>>>>> replace
<<<<<<< find
    println!("{} parts to review in {}", sampled.len(), page.display());
=======
    println!(
        "{} parts and {} joints to review in {}",
        sampled.len(),
        drawn.len(),
        page.display()
    );
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joints_report --test run_report --test review --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

Run: `npm run viewer:types && npm run viewer:test && npm run viewer`
Expected: no type error, 6 tests pass, and `target/review/viewer.js` is written.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add CONTRIBUTING.md README.md review/types/data.type.ts review/types/joint.type.ts review/types/pose.type.ts review/viewer.ts src/checks.rs src/checks/joints.rs src/checks/report.rs src/checks/review.rs src/checks/sample.rs src/main.rs tests/build.rs tests/joints_report.rs tests/review.rs tests/run_report.rs
git commit -m "feat(checks): report the hinges and draw a sample at their stops"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 6: A release built from the pinned sources says where its hinges stop, and they look right there

**Implements:** STP-1, STP-7, FIL-1, FIL-1a, FIL-5, FIL-6, VER-1, VER-3, VER-4, VER-5, VER-6, VER-7

**Check:** Build release 2.0.1 from the kept sources of the current pins, with release 2.0.0 as the one before. The build passes. It prints `5116 hinge joints; no release before to compare them with`, and says that 59 parts changed since 2.0.0: plan 1's, with `connections` as their only changed output, so no grid moved. In the archive, `joints/joints.json` gives `3938` with `3937` the range 0 to 90 under `same`, `4275b` with `4276b` -108 to 108 under `opposite`, and `30383` with `30365` -53 to 90 under `same`; `changes.json` has `joints` as `null`; the readme says what a joint's entry holds, and the credits put `joints/` under CC BY-SA 4.0. The run report counts 6906 ways with stops, 28 that never stop, 3258 `blocked`, 24 `no-solid`, 12 `catches` and 4 `skipped`, and gives the file's size and the step's time. A second build with another number of threads gives the same `joints/joints.json`, byte for byte. Then open `review.html`: after the parts are 23 hinges, the three known pairs first. The owner presses each button of each, and looks at whether the gray and the blue half touch there without one going into the other, and above all at `30383` with `30365`, whose allowance was decided from its stops. A stop that looks wrong is a defect to fix, or a correction to add, before validation.

**Interfaces:**
- Consumes: the `build` command (Tasks 3 to 5) on the pinned sources, and release 2.0.0's files.
- Produces: nothing; the owner's check.
