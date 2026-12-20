# Where a ball joint stops: implementation plan

<!-- cspell:words cacheinfo copysign -->

**Goal:** Give each release, for every ball and socket two parts can join by, how far the ball can tilt in 16 directions, or why that is not known, worked out from the parts' drawn shapes.

**Architecture:** The connections command works out, from the part's shape round each ball point, which way the ball's stem leaves it or the socket opens, and writes it as `out`, with `up`. The `joints` command then pairs the ball points, fills in the parts as it does for hinges, and tilts each ball a degree at a time until the halves meet. Corrections, the release's file, the run report and the review page each gain the ball joints beside the hinges.

**Spec:** docs/specs/2026-12-18-joint-stops-design.md

**Implements:** JNT-2, JNT-3, JNT-4, JNT-5, STP-1, STP-2, STP-5, STP-5a, STP-5b, STP-6, FIL-1, FIL-1a, FIL-2, FIL-3, FIL-4, FIL-5, FIL-6, FIX-1, FIX-2, FIX-3, FIX-4, VER-1, VER-2, VER-3, VER-4, VER-5, VER-6

This is the last of three stacked plans for the spec, each its own pull request: the missing points came first, then the hinges. Some of the IDs above cover both kinds of joint, and plan 2 built their hinge part.

All of this code was written and run in a scratch copy of the branch first. Each task's state passed the formatter, clippy, the whole test suite and the spelling check. A whole release was then built from the pinned sources against release 2.0.0, on 4 threads: 5,116 hinges and 4432 ball joints in 21 minutes of a 23-minute build, with at most 5.1 GB of memory. `14417` in `14418` tilts 100 degrees up and down and 39 from side to side, and every hinge has the stops plan 2 gave it. Of the ball joints, 2415 have tilts, 29 turn freely, and the rest say why not: 1488 `no-direction`, 421 `blocked`, 74 `no-solid` and 5 `catches`. `joints.json` is 653 KB, or 40 KB with gzip.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. No new dependency.
- American spelling in everything written.
- JNT-2: two ball points pair when their `group` is the same, or both lack one, and their `bounding` is, with opposite `gender`, and both have `placement` `free`.
- JNT-3: `up` is the part's -y made square to `out`, or its z when `out` is within 5 degrees of up or down.
- STP-2: cubes of 0.125 LDU, centered on whole multiples of it, and an allowance of 0.3 LDU for a ball joint.
- STP-5: 16 directions, direction 0 toward the socket's `up`, the others every 22.5 degrees by the right-hand rule about its `out`; whole degrees; 180 where the halves never meet.
- STP-5a: each tilt is worked out twice, the second time with the ball first turned a quarter about its `out`, and the larger is kept.
- STP-5b: a tilt under 20 degrees is worked out again at 0.4 LDU; when one gains more than 10, the joint is `catches`.
- STP-6: `blocked` when every tilt is under 5 degrees.
- VER-1: `14417` in `14418` tilts 99 degrees in directions 0 and 8 and 39 in 4 and 12, each give or take 3.
- VER-6: at most 60 minutes for the whole step, hinges included, on GitHub's standard runner, with 4 threads and 16 GB.
- FIL-4: no format change. FIL-5: `joints/` is under CC BY-SA 4.0.
- No machine, person's computer or other project's repository or work item is named in anything committed.

## Decisions

Each is the session's call.

- **`out` is the middle of the one patch of the sphere 1 LDU beyond the ball where the part is solid,** for a ball's stem, or where it is open, for a socket. The part is filled in at 4 cubes to the LDU for this, which takes the connections command 12 seconds in all. A second patch over a tenth of the first's size is a second stem, and the ball gets no `out`; for a socket it takes half, since some have a smaller hole at the back. An `out` within 3 degrees of one of the part's axes is set to it.
- **37 of the 286 free ball points get no `out`,** such as a ball in the middle of an axle, or a socket open at both ends. They are in a third of the joints, 1488, since each pairs with many parts. Those say `no-direction`, and a reader lets them turn freely. An `out` by hand can be added to any of them later.
- **No shortcut.** Looking every 4 degrees first was tried on all 4432 joints. It gave a tilt 2 to 4 degrees too large in 6 of them, where STP-2 allows 1. Instead the test of whether two halves meet passes over groups of cubes that cannot, and rounds without a slow library call. That does under half the work for the same answer, and the hinges gain too, so every degree is tried and STP-2's fixed list is not needed.
- **`by-hand/stops.json` gains three lists:** `ball_checks`, `ball_corrections` and `outs`. The last corrects a point, not a joint, and is put in by the connections command, so every joint of the point is worked out from it. The last two start empty. An `out` set by hand is marked `out_by_hand` in the connection file (FIX-2).
- **`sources.json` gains two lines, made by the command and not printed here.** Task 3 gives the SHA-256 the file must have, and records it as an amendment with that reason, as the plans before did.
- **A joint whose halves each have a reason gives the first that applies:** no `out` in either half, then the ball's reason, then the socket's.
- **The file lists balls under their own key, `balls`,** beside `hinges`, each with `points`, `tilts` (16 numbers or the reason) and `by_hand`. A release from before has no such key and reads as having none, so all of them count as added.
- **A joint "changed by more than 5 degrees" (VER-3) when any of its 16 tilts did,** or its tilts came or went.
- **The run report lists each `uneven` joint with the most its two tilts differ by, and each `small` one with its least tilt.** There are 715 and 718 of them: a part that is longer one way than another meets the socket's part sooner once it is turned a quarter, and many sockets sit in the middle of a wide plate. Neither is a fault, and both lists are there to look through for a correction.
- **The page's 20 random joints are picked from hinges and balls together,** and every joint of the four known pairs is drawn beside them. A ball has a button for each direction in which it stops. It is drawn without the quarter turn of STP-5a, so where the larger tilt came from that turn, the halves can show slightly inside each other.
- **A way of a hinge with no known stop is now labeled with its reason,** such as "same, blocked (drawn at 0°)". The button used to read "same, 0°", as if 0 were a stop. It is a small change to what plan 2 built.

## Review focus

- **An `out` that points the wrong way on a real part.** Every tilt of its joints is then wrong, and looks right in the file. The tests hold it for small shapes, and VER-1 for one real pair; no test can for the other parts. The owner looks at the ball joints on the review page: Task 6.
- **The directions run the wrong way round, or start elsewhere.** Then every reader mirrors the tilts. Pinned by `tilts_the_ball_toward_the_sockets_up_then_round_its_out_by_the_right_hand_rule` (Task 2), with the readme's words pinned in Task 4.
- **The faster way of telling whether halves meet passes over a cube that does.** A stop would then be too far, for hinges too. `tests/joints.rs` and `tests/balls.rs` pin small shapes, and the scratch build's hinges and tilts were compared, joint by joint, with those of the code before it: all the same.
- **A ball point whose values do not read.** It makes no joint, and does not fail the build. Pinned by `pairs_a_ball_with_a_socket_of_its_size_and_group` (Task 1).
- **A release before that has hinges and no balls.** Pinned by `reads_a_release_from_before_ball_joints_as_having_none` (Task 4).
- **The runner is slower, or has less memory to spare, than the trial.** Measured at the end of Task 3.

### Task 1: Say which way each ball and socket points, and find the pairs that make a ball joint

**Implements:** JNT-2, JNT-3, JNT-4, JNT-5, VER-2

**Test:** `cargo test --locked --test ball_points --test balls --test compare`

**Files:**
- Create: `src/connections/direction.rs`, `src/joints/ball.rs`
- Modify: `README.md`, `src/connections.rs`, `src/connections/convert.rs`, `src/joints.rs`, `src/joints/half.rs`, `src/joints/pairs.rs`, `src/joints/row.rs`
- Test: `tests/ball_points.rs`, `tests/balls.rs`, `tests/compare.rs`

**Interfaces:**
- Consumes: `connections::convert::Written`, a point as its file holds it; `grids::fill::flooded`, a part filled in.
- Produces: `out` and `up` on `Written` and in a part's connection file; `joints::ball::BallPoint` (`read`, `mates`, `meets`, `axes`); `joints::pairs::{BallPair, ball_pairs}`.

- [ ] **Step 1: Write the failing tests: the rules of JNT-2 with pairs that must not match, JNT-4, JNT-5, and the way small balls and sockets point, through the connections command**

```rust path=tests/ball_points.rs
//! JNT-2, JNT-4 and JNT-5: which ball points of two parts make a ball joint.

use std::collections::BTreeMap;

use brick_part_data::joints::ball::BallPoint;
use brick_part_data::joints::pairs::{BallPair, ball_pairs};
use serde_json::{Value, json};

/// A `gen` point at `height` along y with `values` besides those of a free ball of radius 8; a value of
/// `null` leaves one out.
fn point(height: f64, values: &Value) -> Value {
    let mut all = json!({ "gender": "M", "bounding": "sph 8", "placement": "free" });
    for (name, value) in values.as_object().unwrap() {
        all[name] = value.clone();
    }
    all.as_object_mut().unwrap().retain(|_, value| !value.is_null());
    json!({ "type": "gen", "position": [0.0, height, 0.0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
            "values": all })
}

fn read(points: &[Value]) -> Vec<BallPoint> {
    let read = |(at, point): (usize, &Value)| BallPoint::read(at, &serde_json::from_value(point.clone()).unwrap());
    points.iter().enumerate().filter_map(read).collect()
}

/// The joints `parts` make, each as the ball's part and point and the socket's.
fn found(parts: &[(&str, &[Value])]) -> Vec<(String, usize, String, usize)> {
    let parts: BTreeMap<String, Vec<BallPoint>> = parts
        .iter()
        .map(|(name, points)| ((*name).to_owned(), read(points)))
        .collect();
    ball_pairs(&parts)
        .into_iter()
        .map(|BallPair { ball, socket }| (ball.0, ball.1, socket.0, socket.1))
        .collect()
}

#[test]
fn pairs_a_ball_with_a_socket_of_its_size_and_group() {
    let ball = |values: Value| point(0.0, &values);
    for (first, second, pairs) in [
        (json!({}), json!({ "gender": "F" }), true),
        (
            json!({ "gender": null }),
            json!({ "gender": "f", "bounding": "SPH 8.0" }),
            true,
        ),
        (
            json!({ "group": "arm" }),
            json!({ "gender": "F", "group": "ARM" }),
            true,
        ),
        (json!({}), json!({}), false),
        (json!({}), json!({ "gender": "F", "bounding": "sph 8.5" }), false),
        (json!({}), json!({ "gender": "F", "bounding": "box 8 8 8" }), false),
        (json!({}), json!({ "gender": "F", "bounding": "sph" }), false),
        (json!({}), json!({ "gender": "F", "bounding": "sph wide" }), false),
        (json!({}), json!({ "gender": "N" }), false),
        (json!({}), json!({ "gender": "F", "group": "arm" }), false),
        (json!({}), json!({ "gender": "F", "placement": null }), false),
        (json!({ "placement": "fixed" }), json!({ "gender": "F" }), false),
    ] {
        let expected: &[_] = if pairs {
            &[("a".to_owned(), 0, "b".to_owned(), 0)]
        } else {
            &[]
        };
        let is = found(&[("a", &[ball(first.clone())]), ("b", &[ball(second.clone())])]);
        assert_eq!(is, expected, "{first} {second}");
    }
}

#[test]
fn counts_a_ball_held_twice_as_one() {
    let ball = |height: f64| point(height, &json!({}));
    let socket = point(0.0, &json!({ "gender": "F" }));
    let joints = found(&[("a", &[ball(0.0), ball(0.9), ball(5.0)]), ("b", &[socket])]);
    let balls: Vec<usize> = joints.iter().map(|joint| joint.1).collect();
    assert_eq!(balls, [0, 2]);
}

#[test]
fn leaves_out_a_ball_already_in_a_socket_of_its_part() {
    let ball = |height: f64| point(height, &json!({}));
    let socket = |height: f64| point(height, &json!({ "gender": "F" }));
    assert_eq!(
        found(&[
            ("joined", &[ball(0.0), socket(0.9), ball(30.0)]),
            ("open", &[socket(0.0)])
        ]),
        [("joined".to_owned(), 2, "open".to_owned(), 0)]
    );
}

#[test]
fn pairs_a_part_with_another_of_its_own_kind() {
    let both = [point(0.0, &json!({})), point(30.0, &json!({ "gender": "F" }))];
    assert_eq!(found(&[("a", &both)]), [("a".to_owned(), 0, "a".to_owned(), 1)]);
}
```

```rust path=tests/balls.rs
//! JNT-3 from the command line: the connections command gives each ball point the way it points out of its part.

use std::f64::consts::PI;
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

/// A part: its name, what is drawn after its header, and its ball point's values.
type Part<'a> = (&'a str, String, &'a str);

const BALL: &str = "[gender=M] [bounding=sph 8] [placement=free]";
const SOCKET: &str = "[gender=F] [bounding=sph 8] [placement=free]";
/// A stem along z, 4 LDU thick, from inside the ball.
const STEM: Cuboid = [[-2.0, -2.0, 6.0], [2.0, 2.0, 20.0]];

/// One LDraw quad.
fn quad(text: &mut String, corners: [[f64; 3]; 4]) {
    write!(text, "4 16").unwrap();
    for corner in corners {
        write!(text, " {} {} {}", corner[0], corner[1], corner[2]).unwrap();
    }
    text.push('\n');
}

/// The faces of `cuboids` as LDraw quads.
fn boxes(cuboids: &[Cuboid]) -> String {
    let mut text = String::new();
    for [[x0, y0, z0], [x1, y1, z1]] in cuboids.iter().copied() {
        quad(&mut text, [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]);
        quad(&mut text, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]);
        quad(&mut text, [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]]);
        quad(&mut text, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]);
        quad(&mut text, [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]]);
        quad(&mut text, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]);
    }
    text
}

/// A ball of radius 8 at the origin, as LDraw quads, and `stems`.
fn ball(stems: &[Cuboid]) -> String {
    let at = |ring: u32, side: u32| {
        let (around, down) = (f64::from(side) * PI / 12.0, f64::from(ring) * PI / 12.0);
        [
            8.0 * down.sin() * around.cos(),
            8.0 * down.cos(),
            8.0 * down.sin() * around.sin(),
        ]
    };
    let mut text = boxes(stems);
    for ring in 0..12 {
        for side in 0..24 {
            let corners = [(ring, side), (ring, side + 1), (ring + 1, side + 1), (ring + 1, side)];
            quad(&mut text, corners.map(|(ring, side)| at(ring, side)));
        }
    }
    text
}

/// A socket that opens along x: a back and four walls, `inner` LDU from its middle, with `more` beside them.
/// The wall at the highest y reaches out to x 14, that at the highest z to 9, and the other two to 4.
fn socket(inner: f64, more: &[Cuboid]) -> String {
    let outer = inner + 3.0;
    let walls = [
        [[-outer, -outer, -outer], [-inner, outer, outer]],
        [[-outer, -outer, -outer], [4.0, -inner, outer]],
        [[-outer, inner, -outer], [14.0, outer, outer]],
        [[-outer, -outer, -outer], [4.0, outer, -inner]],
        [[-outer, -outer, inner], [9.0, outer, outer]],
    ];
    boxes(&walls) + &boxes(more)
}

/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then gathers their connection
/// points.
fn build(dir: &Path, parts: &[Part]) {
    for (name, drawn, point) in parts {
        let text = format!(
            "0 {name}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n{drawn}"
        );
        let shadow = if point.is_empty() {
            String::new()
        } else {
            format!("0 !LDCAD SNAP_GEN {point}\n")
        };
        write_files(
            dir,
            &[
                (&format!("ldraw/parts/{name}.dat"), &text),
                (&format!("shadow/parts/{name}.dat"), &shadow),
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
    succeeds(&command(dir, "4", &["shapes", "--ldraw", "ldraw", "--out", "out"]));
    succeeds(&connections(dir));
}

fn connections(dir: &Path) -> Output {
    let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
    let sources = ["--ldraw", "ldraw", "--shadow", "shadow", "--pins", pins];
    command(dir, "4", &[&["connections"], &sources[..], &["--out", "out"]].concat())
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

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The one point of `part`.
fn point(dir: &Path, part: &str) -> Value {
    read(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
}

#[test]
fn says_which_way_each_ball_point_points_out_of_its_part() {
    let dir = tempfile::tempdir().unwrap();
    let down: Cuboid = [[-2.0, 6.0, -2.0], [2.0, 20.0, 2.0]];
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    // `ball`, its stem turned 30 degrees from z toward y.
    let slanted = "1 16 0 0 0 1 0 0 0 0.866025 0.5 0 -0.5 0.866025 ball.dat\n";
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("down", ball(&[down]), BALL),
            ("slanted", slanted.to_owned(), ""),
            ("axle", ball(&[STEM, back]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
            ("fixed", ball(&[STEM]), "[gender=M] [bounding=sph 8]"),
        ],
    );
    let ways = |part: &str| {
        let point = point(dir.path(), part);
        (point["out"].clone(), point["up"].clone())
    };
    assert_eq!(ways("ball"), (json!([0.0, 0.0, 1.0]), json!([0.0, -1.0, 0.0])));
    assert_eq!(ways("socket"), (json!([1.0, 0.0, 0.0]), json!([0.0, -1.0, 0.0])));
    assert_eq!(
        ways("down"),
        (json!([0.0, 1.0, 0.0]), json!([0.0, 0.0, 1.0])),
        "up is the part's z"
    );
    assert_eq!(ways("axle"), (Value::Null, Value::Null), "two stems");
    assert_eq!(ways("fixed"), (Value::Null, Value::Null), "not marked free");
    let (out, up) = ways("slanted");
    for (is, expected) in [(&out, [0.0, 0.5, 0.866]), (&up, [0.0, -0.866, 0.5])] {
        for (axis, expected) in expected.into_iter().enumerate() {
            let is = is[axis].as_f64().unwrap();
            assert!((is - expected).abs() < 0.02, "{is}, not {expected}: {out} {up}");
        }
    }
}
```

```rust edit path=tests/compare.rs
<<<<<<< find
        added: false,
=======
        added: false,
        out: None,
        up: None,
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test ball_points --test balls --test compare`
Expected: FAIL: the crate has no `joints::ball`, and `Written` has no `out`.

- [ ] **Step 3: Read ball points, pair them, and work out `out` and `up` from the part's shape**

```markdown edit path=README.md
<<<<<<< find
stale, lost or no longer needed (see `by-hand/README.md`).
=======
stale, lost or no longer needed (see `by-hand/README.md`). A ball, or a socket for one, that turns freely also
gets the way its stem leaves it, or it opens, as `out`, worked out from the part's shape.
>>>>>>> replace
```

```rust edit path=src/connections.rs
<<<<<<< find
//! the part references, and those placed by hand where it has none, checked against its shape and
//! written apart from the shapes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-2).
=======
//! the part references, and those placed by hand where it has none, checked against its shape, each ball
//! point with the way it points out of the part, and written apart from the shapes (OUT-4, OUT-7, OUT-2a,
//! CHK-4, CHK-4a, PNT-2, JNT-3).
>>>>>>> replace
<<<<<<< find
pub mod convert;
=======
pub mod convert;
mod direction;
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
use crate::connections::check::{OffPart, off_part};
=======
use crate::connections::check::{OffPart, off_part};
use crate::connections::direction::point_out;
>>>>>>> replace
<<<<<<< find
    pub added: bool,
=======
    pub added: bool,
    /// For a ball or a socket that turns freely, the way the ball's stem leaves it or the socket opens, of
    /// length 1, in the part's coordinates; none when its shape gives no single way (JNT-3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<[f64; 3]>,
    /// With `out`, the part's up made square to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<[f64; 3]>,
>>>>>>> replace
<<<<<<< find
            orientation: point.orientation.map(|value| round(value, 1e6)),
            values: point.values.clone(),
            added: point.added,
=======
            orientation: point.orientation.map(round_direction),
            values: point.values.clone(),
            added: point.added,
            out: None,
            up: None,
>>>>>>> replace
<<<<<<< find
    }
}
=======
    }
}

/// An entry of a direction, rounded as the files hold it.
pub(crate) fn round_direction(value: f64) -> f64 {
    round(value, 1e6)
}
>>>>>>> replace
<<<<<<< find
        let points = unique(&gathered);
=======
        let mut points = unique(&gathered);
>>>>>>> replace
<<<<<<< find
        let triangles = resolver.resolve(key)?;
=======
        let triangles = resolver.resolve(key)?;
        point_out(&mut points, &triangles.triangles);
>>>>>>> replace
```

```rust path=src/connections/direction.rs
//! Which way a ball's stem leaves it or a socket opens, worked out from the part's shape round the ball
//! point, and the part's up made square to that (JNT-3). A ball point's own orientation gives neither.

use std::collections::{BTreeMap, BTreeSet};

use crate::connections::convert::{Written, round_direction};
use crate::grids::fill::{Filled, Flooded, flooded};
use crate::joints::ball::BallPoint;
use crate::joints::half::{cube, each, to_f64};
use crate::joints::row::{along, dot, unit};
use crate::ldraw::file::Point;
use crate::ldraw::resolve::Triangle;

/// How many cubes there are to the LDU of the solid the shape round a ball is looked at on.
const PER_LDU: u32 = 4;
/// The most cubes a part's bounding box may hold to be looked at.
const CUBE_LIMIT: u64 = 500_000_000;
/// How far beyond the ball's radius the shape is looked at, in LDU: a ball as drawn ends inside that, and
/// the walls of a socket reach past it.
const BEYOND: f64 = 1.0;
/// How far from that radius a cube's center may be, in cubes, to count as at it: half a cube's diagonal,
/// so the cubes leave no hole between them.
const SHELL: f64 = 0.87;
/// The most the second largest patch may hold of what the largest does, when the patches are where a ball's
/// part is solid: more is a second stem.
const STEM_SHARE: f64 = 0.1;
/// The same when they are where a socket is open. A socket can have a smaller hole at its back.
const OPENING_SHARE: f64 = 0.5;
/// The shortest the mean of a patch's directions may be, each of length 1, and still point one way.
const ONE_WAY: f64 = 0.03;
/// How near one of the part's axes a direction is set to it, in degrees.
const AXIS_WITHIN: f64 = 3.0;
/// How near up or down, in degrees, a direction leaves no up of its own (JNT-3).
const UPRIGHT_WITHIN: f64 = 5.0;
/// LDraw's up.
const UP: Point = [0.0, -1.0, 0.0];

/// Gives each ball or socket among `points`, those of the part `triangles` draws, its `out` and `up` (JNT-3).
pub(crate) fn point_out(points: &mut [Written], triangles: &[Triangle]) {
    let balls: Vec<BallPoint> = points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| BallPoint::read(at, point))
        .collect();
    if balls.is_empty() {
        return;
    }
    for (ball, drawn) in balls.iter().zip(outs(triangles, &balls)) {
        let point = &mut points[ball.point];
        if let Some(out) = drawn {
            point.out = Some(out.map(round_direction));
            point.up = Some(up(&out).map(round_direction));
        }
    }
}

/// The way each of `balls` points out of the part `triangles` draws, in their order; none where the shape
/// gives no single way, or cannot be filled in.
fn outs(triangles: &[Triangle], balls: &[BallPoint]) -> Vec<Option<Point>> {
    match flooded(triangles, PER_LDU, CUBE_LIMIT) {
        Ok(Flooded::Filled(filled)) => balls.iter().map(|ball| out(&filled, ball)).collect(),
        _ => vec![None; balls.len()],
    }
}

/// The way the stem of `ball` leaves it, or the socket opens: the middle of the one patch of the sphere just
/// beyond the ball where `filled`, its part, is solid, or where it is open.
fn out(filled: &Filled, ball: &BallPoint) -> Option<Point> {
    let center = ball.position.map(|value| value * f64::from(PER_LDU));
    let reach = (ball.radius + BEYOND) * f64::from(PER_LDU);
    let mut left = BTreeMap::new();
    let low = center.map(|value| cube(value - reach) - 1);
    let high = center.map(|value| cube(value + reach) + 1);
    each(low, high, |at| {
        let way = along(&at.map(to_f64), &center, -1.0);
        let far = dot(&way, &way).sqrt();
        if (far - reach).abs() <= SHELL && filled.solid(at) == ball.is_ball {
            left.insert(at, way.map(|value| value / far));
        }
    });
    let mut patches = patches(left);
    patches.sort_by_key(|patch| std::cmp::Reverse(patch.len()));
    let count = |at: usize| {
        patches.get(at).map_or(0.0, |patch: &Vec<Point>| {
            to_f64(i64::try_from(patch.len()).expect("a patch has few cubes"))
        })
    };
    let share = if ball.is_ball { STEM_SHARE } else { OPENING_SHARE };
    if count(0) == 0.0 || count(1) > share * count(0) {
        return None;
    }
    let sum = patches[0].iter().fold([0.0; 3], |sum, way| along(&sum, way, 1.0));
    let mean = sum.map(|value| value / count(0));
    if dot(&mean, &mean).sqrt() < ONE_WAY {
        return None;
    }
    let way = unit(mean)?;
    let on_axis = |value: f64| value.abs() >= AXIS_WITHIN.to_radians().cos();
    Some(if way.iter().any(|value| on_axis(*value)) {
        way.map(|value| if on_axis(value) { value.signum() } else { 0.0 })
    } else {
        way
    })
}

/// The cubes `left` holds, as patches whose cubes touch, by face, edge or corner.
fn patches(mut left: BTreeMap<[i64; 3], Point>) -> Vec<Vec<Point>> {
    let mut patches = Vec::new();
    while let Some((start, way)) = left.pop_first() {
        let mut patch = vec![way];
        let mut open = BTreeSet::from([start]);
        while let Some(at) = open.pop_first() {
            each(at.map(|value| value - 1), at.map(|value| value + 1), |beside| {
                if let Some(way) = left.remove(&beside) {
                    patch.push(way);
                    open.insert(beside);
                }
            });
        }
        patches.push(patch);
    }
    patches
}

/// The part's up made square to `out`, or its z when `out` is nearly up or down (JNT-3).
fn up(out: &Point) -> Point {
    let upright = dot(out, &UP).abs() >= UPRIGHT_WITHIN.to_radians().cos();
    let up = if upright { [0.0, 0.0, 1.0] } else { UP };
    unit(along(&up, out, -dot(&up, out))).expect("up is never along out: z is taken when it is")
}
```

```rust edit path=src/joints.rs
<<<<<<< find
//! Joints: which finger points of two parts make a hinge, and where the hinge stops, worked out by
//! turning one part about the hinge's line until the two meet (JNT-1, JNT-4, JNT-5, STP-1 to STP-4, STP-6
//! to STP-8), and what is set by hand about them (FIX-1 to FIX-4).

=======
//! Joints: which finger points of two parts make a hinge and which ball points a ball joint, and where a
//! hinge stops, worked out by turning one part about the hinge's line until the two meet (JNT-1, JNT-2, JNT-4,
//! JNT-5, STP-1 to STP-4, STP-6 to STP-8), and what is set by hand about them (FIX-1 to FIX-4).

pub mod ball;
>>>>>>> replace
```

```rust path=src/joints/ball.rs
//! Ball points, read from a part's connection points: what one must share with another to pair with it
//! (JNT-2, JNT-4, JNT-5), and the directions its joint's tilts are measured from (JNT-3).

use crate::connections::convert::Written;
use crate::joints::row::{SAME_LENGTH, SAME_PLACE, cross, distance};
use crate::ldraw::file::Point;

/// The type of a ball or a socket's connection point.
pub(crate) const BALL: &str = "gen";
/// A ball or a socket that turns freely, as one connection point of a part gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct BallPoint {
    /// The point's place in the part's connection file, from 0.
    pub point: usize,
    /// The ball's center, in the part's coordinates.
    pub position: Point,
    /// The ball's radius, in LDU.
    pub radius: f64,
    /// Whether it is a ball, not a socket.
    pub is_ball: bool,
    /// Its `out`, its `up`, and the direction square to both, `out` turned onto `up` by the right-hand rule;
    /// none when its shape gives no `out`.
    pub axes: Option<[Point; 3]>,
    group: Option<String>,
}

impl BallPoint {
    /// The ball or socket the point at `point` in a part's connection file gives. `None` when it is
    /// neither, or is not marked to turn freely.
    #[must_use]
    pub fn read(point: usize, written: &Written) -> Option<Self> {
        let value = |name: &str| written.values.get(name).map(|value| value.to_ascii_lowercase());
        if written.kind != BALL || value("placement")? != "free" {
            return None;
        }
        let bounding = value("bounding")?;
        let radius = match bounding.split_whitespace().collect::<Vec<_>>()[..] {
            ["sph", radius] => radius.parse().ok().filter(|radius| *radius > 0.0)?,
            _ => return None,
        };
        let is_ball = match value("gender").as_deref() {
            // LDCad's documentation gives `M` as the default.
            None | Some("m") => true,
            Some("f") => false,
            Some(_) => return None,
        };
        Some(Self {
            point,
            position: written.position,
            radius,
            is_ball,
            axes: written.out.zip(written.up).map(|(out, up)| [out, up, cross(&out, &up)]),
            group: value("group"),
        })
    }

    /// Whether the two points have the same size, and the same group or both none.
    #[must_use]
    pub fn mates(&self, other: &Self) -> bool {
        self.group == other.group && (self.radius - other.radius).abs() <= SAME_LENGTH
    }

    /// Whether the two points, of one part, are at one place (JNT-4, JNT-5).
    #[must_use]
    pub fn meets(&self, other: &Self) -> bool {
        distance(&self.position, &other.position) <= SAME_PLACE
    }
}
```

```rust edit path=src/joints/half.rs
<<<<<<< find
fn each(low: [i64; 3], high: [i64; 3], mut f: impl FnMut([i64; 3])) {
=======
pub(crate) fn each(low: [i64; 3], high: [i64; 3], mut f: impl FnMut([i64; 3])) {
>>>>>>> replace
```

```rust edit path=src/joints/pairs.rs
<<<<<<< find
//! Which finger points of two parts make a hinge joint (JNT-1, JNT-4, JNT-5).
=======
//! Which finger points of two parts make a hinge joint, and which ball points a ball joint (JNT-1, JNT-2,
//! JNT-4, JNT-5).
>>>>>>> replace
<<<<<<< find

use crate::joints::row::{Row, SAME_PLACE, distance};
=======

use crate::joints::ball::BallPoint;
use crate::joints::row::{Row, SAME_PLACE, distance};
>>>>>>> replace
<<<<<<< find
    found
}
=======
    found
}

/// A ball joint two parts can make: the points that pair, by part and by the point's place in that part's
/// list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BallPair {
    /// The half with the ball.
    pub ball: (String, usize),
    /// The half with the socket.
    pub socket: (String, usize),
}

/// Every ball joint two of `parts` can make, sorted (JNT-2); each part is given with its ball points. A part
/// can join another of its own kind.
#[must_use]
pub fn ball_pairs(parts: &BTreeMap<String, Vec<BallPoint>>) -> Vec<BallPair> {
    let mut open: Vec<(&String, usize, &BallPoint)> = Vec::new();
    for (part, points) in parts {
        for (at, point) in points.iter().enumerate() {
            // One that repeats a point before it counts as that point (JNT-5), and one whose other half is
            // there already is joined (JNT-4).
            let same = |other: &BallPoint| point.mates(other) && point.meets(other);
            let repeats = points[..at]
                .iter()
                .any(|other| other.is_ball == point.is_ball && same(other));
            let joined = points.iter().any(|other| other.is_ball != point.is_ball && same(other));
            if !repeats && !joined {
                open.push((part, at, point));
            }
        }
    }
    let mut found = Vec::new();
    for (ball_part, ball_at, ball) in open.iter().filter(|(_, _, point)| point.is_ball) {
        for (socket_part, socket_at, socket) in open.iter().filter(|(_, _, point)| !point.is_ball) {
            if ball.mates(socket) {
                found.push(BallPair {
                    ball: ((*ball_part).clone(), *ball_at),
                    socket: ((*socket_part).clone(), *socket_at),
                });
            }
        }
    }
    found.sort();
    found
}
>>>>>>> replace
```

```rust edit path=src/joints/row.rs
<<<<<<< find
const SAME_LENGTH: f64 = 1e-6;
=======
pub(crate) const SAME_LENGTH: f64 = 1e-6;
>>>>>>> replace
<<<<<<< find
fn unit(vector: Point) -> Option<Point> {
=======
pub(crate) fn unit(vector: Point) -> Option<Point> {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test ball_points --test balls --test compare`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add README.md src/connections.rs src/connections/convert.rs src/connections/direction.rs src/joints.rs src/joints/ball.rs src/joints/half.rs src/joints/pairs.rs src/joints/row.rs tests/ball_points.rs tests/balls.rs tests/compare.rs
git commit -m "feat(connections): say which way each ball and socket points"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Work out how far every ball tilts in its socket

**Implements:** STP-1, STP-2, STP-5, STP-5a, STP-5b, STP-6, VER-2, VER-5, VER-6

**Test:** `cargo test --locked --test ball_points --test balls --test joints --test joints_report --test run_report`

**Files:**
- Create: `src/joints/meet.rs`, `src/joints/tilts.rs`
- Modify: `.cspell/brick-part-data.txt`, `README.md`, `src/joints.rs`, `src/joints/ball.rs`, `src/joints/convert.rs`, `src/joints/half.rs`, `src/joints/hinge.rs`, `src/joints/row.rs`, `src/main.rs`
- Test: `tests/ball_points.rs`, `tests/balls.rs`, `tests/joints.rs`, `tests/joints_report.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: `BallPoint` and `ball_pairs` (Task 1); `joints::half::Half`; `joints::convert::{Reason, Counts}`.
- Produces: `joints::ball::{place, tilts, Tilts, DIRECTIONS, FREE}`; `joints::tilts::{Ball, Limit, SMALL, balls, work_out, count}`; `balls` in `joints::convert::Joints` and in `joints.json` of a build; `Reason::NoDirection`; inside the crate, `joints::meet::{placed, Halves}` and `joints::convert::{points, fill_in}`, which hinges and balls share.

- [ ] **Step 1: Write the failing tests: where a tilted socket goes, how far small balls tilt in small sockets, and each reason for not knowing**

```rust edit path=tests/ball_points.rs
<<<<<<< find
//! JNT-2, JNT-4 and JNT-5: which ball points of two parts make a ball joint.
=======
//! JNT-2, JNT-4, JNT-5 and STP-5: which ball points of two parts make a ball joint, and where the socket's
//! part lies once the ball is tilted.
>>>>>>> replace
<<<<<<< find
use brick_part_data::joints::ball::BallPoint;
=======
use brick_part_data::grids::overlap::Placement;
use brick_part_data::joints::ball::{BallPoint, place};
>>>>>>> replace
<<<<<<< find
    assert_eq!(found(&[("a", &both)]), [("a".to_owned(), 0, "a".to_owned(), 1)]);
}
=======
    assert_eq!(found(&[("a", &both)]), [("a".to_owned(), 0, "a".to_owned(), 1)]);
}

/// Asserts that `placement` takes `from`, in the socket's part, to `to`, in the ball's.
fn assert_goes(placement: &Placement, from: [f64; 3], to: [f64; 3]) {
    for row in 0..3 {
        let turned: f64 = (0..3).map(|axis| placement.rotation[3 * row + axis] * from[axis]).sum();
        let is = turned + placement.position[row];
        assert!(
            (is - to[row]).abs() < 1e-9,
            "{from:?} goes to {is} on axis {row}, not {to:?}"
        );
    }
}

#[test]
fn tilts_the_ball_toward_the_sockets_up_then_round_its_out_by_the_right_hand_rule() {
    // The ball's stem runs along its part's z, and the socket opens along its part's x.
    let with = |mut point: Value, out: Value| {
        point["out"] = out;
        point["up"] = json!([0, -1, 0]);
        read(&[point]).remove(0)
    };
    let ball = with(point(4.0, &json!({})), json!([0, 0, 1]));
    let socket = with(point(10.0, &json!({ "gender": "F" })), json!([1, 0, 0]));
    let at = |quarter, direction, angle| place(&ball, &socket, quarter, direction, angle).unwrap();
    // Not tilted: the centers at one place, the two `out`s the same way, and the two `up`s.
    let start = at(false, 0, 0);
    assert_goes(&start, [0.0, 10.0, 0.0], [0.0, 4.0, 0.0]);
    assert_goes(&start, [1.0, 10.0, 0.0], [0.0, 4.0, 1.0]);
    assert_goes(&start, [0.0, 9.0, 0.0], [0.0, 3.0, 0.0]);
    // Tilted a right angle, the stem points where the direction says: direction 0 is the socket's up, and 4
    // is its -z, a quarter turn on about its x. What points there in the socket's part is along the stem.
    assert_goes(&at(false, 0, 90), [0.0, 9.0, 0.0], [0.0, 4.0, 1.0]);
    assert_goes(&at(false, 4, 90), [0.0, 10.0, -1.0], [0.0, 4.0, 1.0]);
    assert_goes(&at(false, 8, 90), [0.0, 11.0, 0.0], [0.0, 4.0, 1.0]);
    // The ball first turned a quarter about its stem points the same way.
    assert_goes(&at(true, 4, 90), [0.0, 10.0, -1.0], [0.0, 4.0, 1.0]);
    assert_goes(&at(true, 0, 0), [1.0, 10.0, 0.0], [0.0, 4.0, 1.0]);
    let up = at(true, 0, 0).rotation;
    assert!(up[4].abs() < 1e-9, "a quarter turn takes up to a side: {up:?}");
}

#[test]
fn places_nothing_by_a_point_with_no_out() {
    let points = read(&[point(0.0, &json!({})), point(0.0, &json!({ "gender": "F" }))]);
    assert_eq!(place(&points[0], &points[1], false, 0, 0), None);
}
>>>>>>> replace
```

```rust edit path=tests/balls.rs
<<<<<<< find
//! JNT-3 from the command line: the connections command gives each ball point the way it points out of its part.
=======
//! JNT-3, STP-1, STP-2, STP-5 to STP-6 and VER-5 from the command line: the connections command gives each ball
//! point the way it points out of its part, and the joints command works out how far small balls tilt in small
//! sockets, and says why when it cannot.
>>>>>>> replace
<<<<<<< find
/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then gathers their connection
/// points.
=======
/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then builds them with every command
/// the joints command needs.
>>>>>>> replace
<<<<<<< find
            ("by-hand/sources.json", "{}"),
=======
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
>>>>>>> replace
<<<<<<< find
    succeeds(&connections(dir));
=======
    succeeds(&connections(dir));
    succeeds(&command(dir, "4", &["grids", "--ldraw", "ldraw", "--out", "out"]));
>>>>>>> replace
<<<<<<< find
    command(dir, "4", &[&["connections"], &sources[..], &["--out", "out"]].concat())
=======
    command(dir, "4", &[&["connections"], &sources[..], &["--out", "out"]].concat())
}

fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
>>>>>>> replace
<<<<<<< find
    read(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
=======
    read(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
}

/// The joint of the ball of `ball` in the socket of `socket`.
fn joint(dir: &Path, ball: &str, socket: &str) -> Value {
    let list = read(&dir.join("out/joints.json"));
    let mut joints = list["balls"].as_array().unwrap().iter();
    joints
        .find(|joint| joint["parts"] == json!([ball, socket]))
        .unwrap()
        .clone()
}

/// Asserts that the tilts of `joint` in directions 0, 4, 8 and 12 are `expected`, give or take 2.
fn assert_tilts(joint: &Value, expected: [i64; 4]) {
    for (direction, tilt) in [0, 4, 8, 12].into_iter().zip(expected) {
        let is = joint["tilts"][direction].as_i64().unwrap();
        assert!(
            (is - tilt).abs() <= 2,
            "{is}, not {tilt}, in direction {direction}: {joint}"
        );
    }
>>>>>>> replace
<<<<<<< find
        }
    }
}
=======
        }
    }
}

#[test]
fn works_out_how_far_a_ball_tilts_in_each_direction() {
    let dir = tempfile::tempdir().unwrap();
    // Wide along one side of the ball and thin along the other.
    let flat: Cuboid = [[-6.0, -1.0, 6.0], [6.0, 1.0, 20.0]];
    // Too thin to go into anything by more than the allowance.
    let wire: Cuboid = [[-0.25, -0.25, 6.0], [0.25, 0.25, 20.0]];
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("flat", ball(&[flat]), BALL),
            ("wire", ball(&[wire]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let of = |ball: &str, socket: &str| joint(dir.path(), ball, socket);
    // Up and the part's -z, where the walls are short, then down and z, where they are long.
    assert_tilts(&of("ball", "socket"), [56, 57, 26, 38]);
    assert_eq!(of("ball", "socket")["points"], json!([0, 0]));
    // The flat stem's thin side goes further, whichever way the ball was turned to find it.
    assert_tilts(&of("flat", "socket"), [62, 62, 29, 41]);
    assert!(of("flat", "socket")["uneven"].as_i64().unwrap() > 10);
    assert_eq!(
        of("wire", "socket")["tilts"],
        json!(vec![180; 16]),
        "it never meets the socket"
    );
}

#[test]
fn gives_the_same_list_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
            ("post", socket(8.2, &[[[15.0, 5.0, 0.0], [17.0, 7.0, 6.0]]]), SOCKET),
        ],
    );
    let lists = ["1", "4"].map(|threads| {
        succeeds(&joints(dir.path(), threads));
        read(&dir.path().join("out/joints.json"))["balls"].clone()
    });
    assert_eq!(lists[0].as_array().unwrap().len(), 2);
    assert_eq!(lists[0], lists[1]);
}

#[test]
fn says_why_a_balls_tilts_are_not_known() {
    let dir = tempfile::tempdir().unwrap();
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    // In the way of the stem's side as it goes down, by more than 0.3 LDU of each, but not by 0.4.
    let bump: Cuboid = [[15.0, 5.0, 1.15], [17.0, 7.0, 6.0]];
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("axle", ball(&[STEM, back]), BALL),
            ("tight", socket(7.0, &[]), SOCKET),
            ("catching", socket(8.2, &[bump]), SOCKET),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let of = |ball: &str, socket: &str| joint(dir.path(), ball, socket)["tilts"].clone();
    assert_eq!(of("axle", "catching"), "no-direction");
    assert_eq!(of("ball", "tight"), "blocked");
    assert_eq!(of("ball", "catching"), "catches");
}
>>>>>>> replace
```

```rust edit path=tests/joints.rs
<<<<<<< find
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("2 hinge joints in "));
=======
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("2 hinge joints, by way: "));
>>>>>>> replace
```

```rust edit path=tests/joints_report.rs
<<<<<<< find
        hinges,
=======
        hinges,
        balls: Vec::new(),
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
    ], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
=======
    ], "balls": [], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test ball_points --test balls --test joints --test joints_report --test run_report`
Expected: FAIL: the crate has no `joints::ball::place`, and `Joints` has no `balls`.

- [ ] **Step 3: Tilt each ball in its socket until the halves meet, with the hinges' way of telling whether they do, made faster**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
connhole
=======
connhole
copysign
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
about the hinge's line, a degree at a time, to find the angles at which the two do not meet. All parts take
about 15 minutes on four threads and 5 GB of memory. `<folder>/joints.json` lists every hinge with its free
ranges or why they are not known. The command checks the pairs whose stops are known and puts in the
corrections, both from `by-hand/stops.json` (see `by-hand/README.md`), and fails, once the list is written,
when a known pair stops elsewhere though its LDraw files have not changed.
=======
about the hinge's line, a degree at a time, to find the angles at which the two do not meet. It finds every ball
and socket that make a ball joint too, and tilts the ball in 16 directions until the two meet. All parts take
about 20 minutes on four threads and 5 GB of memory. `<folder>/joints.json` lists every hinge with its free
ranges and every ball joint with its tilts, or why they are not known. The command checks the pairs whose
stops are known and puts in the corrections, both from `by-hand/stops.json` (see `by-hand/README.md`), and
fails, once the list is written, when a known pair stops elsewhere though its LDraw files have not changed.
>>>>>>> replace
```

```rust edit path=src/joints.rs
<<<<<<< find
//! Joints: which finger points of two parts make a hinge and which ball points a ball joint, and where a
//! hinge stops, worked out by turning one part about the hinge's line until the two meet (JNT-1, JNT-2, JNT-4,
//! JNT-5, STP-1 to STP-4, STP-6 to STP-8), and what is set by hand about them (FIX-1 to FIX-4).
=======
//! Joints: which finger points of two parts make a hinge and which ball points a ball joint, and where each
//! stops, worked out by turning one part about the hinge's line, or tilting it about the ball's center, until
//! the two meet (JNT-1, JNT-2, JNT-4, JNT-5, STP-1 to STP-8), and what is set by hand about them (FIX-1 to
//! FIX-4).
>>>>>>> replace
<<<<<<< find
pub mod pairs;
pub mod row;
=======
mod meet;
pub mod pairs;
pub mod row;
pub mod tilts;
>>>>>>> replace
```

```rust edit path=src/joints/ball.rs
<<<<<<< find
use crate::joints::row::{SAME_LENGTH, SAME_PLACE, cross, distance};
=======
use crate::grids::overlap::Placement;
use crate::joints::half::{Half, NEAR};
use crate::joints::meet::{Halves, placed};
use crate::joints::row::{SAME_LENGTH, SAME_PLACE, along, cross, distance, dot};
>>>>>>> replace
<<<<<<< find
pub(crate) const BALL: &str = "gen";
=======
pub(crate) const BALL: &str = "gen";
/// How many directions round its socket a ball's tilt is worked out in (STP-5).
pub const DIRECTIONS: usize = 16;
/// The most a tilt can be, in degrees: the ball never meets its socket that way.
pub const FREE: i32 = 180;
/// How far a ball can tilt in each direction, in whole degrees.
pub type Tilts = [i32; DIRECTIONS];

>>>>>>> replace
<<<<<<< find

    /// Whether the two points, of one part, are at one place (JNT-4, JNT-5).
=======

    /// Whether `place` is within `NEAR` of the center (STP-6).
    pub(crate) fn is_near(&self, place: &Point) -> bool {
        distance(&self.position, place) <= NEAR
    }

    /// Whether the two points, of one part, are at one place (JNT-4, JNT-5).
>>>>>>> replace
<<<<<<< find
    }
}
=======
    }
}

/// Where the socket is, in the ball's part's coordinates, with the ball tilted by `angle` degrees in
/// `direction` from the start, where the two points' `out` and `up` are the same way; with `quarter`, the
/// ball is first turned a quarter about its `out` (STP-5, STP-5a). `None` when either point has no `out`.
#[must_use]
pub fn place(ball: &BallPoint, socket: &BallPoint, quarter: bool, direction: usize, angle: i32) -> Option<Placement> {
    let [out, up, side] = &socket.axes?;
    let part = u32::try_from(direction).map_or(0.0, f64::from) / 16.0;
    let (sin, cos) = (std::f64::consts::TAU * part).sin_cos();
    let toward = along(&up.map(|value| value * cos), side, sin);
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    // Turns what is along `out` toward `toward`, and leaves what is square to both.
    let tilt = |way: &Point| {
        let (ahead, aside) = (dot(way, out), dot(way, &toward));
        let turned = along(way, out, ahead * (cos - 1.0) - aside * sin);
        along(&turned, &toward, aside * (cos - 1.0) + ahead * sin)
    };
    let axes = if quarter {
        [*out, *side, up.map(|value| -value)]
    } else {
        [*out, *up, *side]
    };
    Some(placed(
        (&ball.axes?, &ball.position),
        (&axes.map(|way| tilt(&way)), &socket.position),
    ))
}

/// How far the ball can tilt in each direction before the two halves meet, trying every degree (STP-2). `place`
/// says where the socket is in the ball's part's coordinates for a direction and an angle.
#[must_use]
pub fn tilts(ball: &Half, socket: &Half, place: impl Fn(usize, i32) -> Placement) -> Tilts {
    let mut halves = Halves::new(ball, socket);
    std::array::from_fn(|direction| {
        let free = (0..=FREE).take_while(|angle| !halves.meet(&place(direction, *angle)));
        free.last().unwrap_or(0)
    })
}
>>>>>>> replace
```

```rust edit path=src/joints/convert.rs
<<<<<<< find
//! Working out every hinge joint of a build: which parts make one, the stops of each, and the list the
//! package command and the checks read them from (STP-1, STP-6, STP-8).
=======
//! Working out every hinge joint of a build: which parts make one and the stops of each; what working out a
//! ball joint shares with that; and the list the package command and the checks read both kinds from
//! (STP-1, STP-6, STP-8).
>>>>>>> replace
<<<<<<< find
use crate::grids::fill::{Flooded, Grid, flooded};
=======
use crate::grids::fill::{Filled, Flooded, Grid, flooded};
>>>>>>> replace
<<<<<<< find
use crate::joints::row::Row;
=======
use crate::joints::row::Row;
use crate::joints::tilts::Ball;
>>>>>>> replace
<<<<<<< find
pub enum Reason {
=======
pub enum Reason {
    /// A ball point has no `out`, so there is no way to say how its halves go together.
    NoDirection,
>>>>>>> replace
<<<<<<< find
    /// The drawn teeth of a locking hinge hold it at one click.
=======
    /// The drawn teeth of a locking hinge hold it at one click, or a ball catches on its drawn socket.
>>>>>>> replace
<<<<<<< find
        match self {
            Self::NoSolid => "no-solid",
=======
        match self {
            Self::NoDirection => "no-direction",
            Self::NoSolid => "no-solid",
>>>>>>> replace
<<<<<<< find
/// Every hinge joint of a build, as its list holds them.
=======
/// Every joint of a build, as its list holds them.
>>>>>>> replace
<<<<<<< find
    pub hinges: Vec<Hinge>,
=======
    pub hinges: Vec<Hinge>,
    /// The ball joints, sorted by their parts and their points.
    pub balls: Vec<Ball>,
>>>>>>> replace
<<<<<<< find
/// One row of a part, as the other half meets it.
=======
/// The rows of one part, each as the other half meets it.
>>>>>>> replace
<<<<<<< find
pub fn rows(build: &Path) -> Result<BTreeMap<String, Vec<Row>>> {
=======
pub fn rows(build: &Path) -> Result<BTreeMap<String, Vec<Row>>> {
    points(build, Row::read)
}

/// What `take` makes of the points of each part of the build in `build` that has a shape, given each one's
/// place in its connection file. A part it makes nothing of is left out.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub(crate) fn points<P>(build: &Path, take: impl Fn(usize, &Written) -> Option<P>) -> Result<BTreeMap<String, Vec<P>>> {
>>>>>>> replace
<<<<<<< find
        let rows: Vec<Row> = read::<PointsFile>(&build.join(&file.file))?
=======
        let taken: Vec<P> = read::<PointsFile>(&build.join(&file.file))?
>>>>>>> replace
<<<<<<< find
            .filter_map(|(at, point)| Row::read(at, point))
            .collect();
        if !rows.is_empty() {
            found.insert(part.name, rows);
=======
            .filter_map(|(at, point)| take(at, point))
            .collect();
        if !taken.is_empty() {
            found.insert(part.name, taken);
>>>>>>> replace
<<<<<<< find
    let pairs = pairs(&rows);
=======
    let pairs = pairs(&rows);
    let used = pairs
        .iter()
        .flat_map(|pair| [pair.first.0.as_str(), pair.second.0.as_str()])
        .collect();
    let halves = fill_in(library, build, &used, |part, filled, grid| {
        let mut made: Vec<(f64, Arc<Half>)> = Vec::new();
        let mut halves = Halves::new();
        for row in &rows[part] {
            if hollow(filled, grid, |place| row.is_near(place)) {
                halves.push(Err(Reason::NoSolid));
                continue;
            }
            let allowance = row.allowance();
            let known = made.iter().position(|(other, _)| other.total_cmp(&allowance).is_eq());
            let known = known.unwrap_or_else(|| {
                made.push((allowance, Arc::new(Half::new(filled, allowance))));
                made.len() - 1
            });
            halves.push(Ok(Arc::clone(&made[known].1)));
        }
        halves
    })?;
    Ok(pairs.par_iter().map(|pair| stops(pair, &rows, &halves)).collect())
}

/// Fills in each of the parts `used` names, of the build in `build`, and gives what `make` makes of it: from
/// its name, the part filled in, and its solid grid. A part has the reason instead when it has no grid to
/// trust, or is too big (STP-6).
///
/// # Errors
///
/// Fails when a grid or their list cannot be read, or a part no longer resolves.
pub(crate) fn fill_in<'a, T: Send>(
    library: &Library,
    build: &Path,
    used: &BTreeSet<&'a str>,
    make: impl Fn(&str, &Filled, &Grid) -> T + Sync,
) -> Result<BTreeMap<&'a str, Result<T, Reason>>> {
>>>>>>> replace
<<<<<<< find
    let used: BTreeSet<&str> = pairs
        .iter()
        .flat_map(|pair| [pair.first.0.as_str(), pair.second.0.as_str()])
        .collect();
    let fill_in = |part: &str, limit: u64| -> Result<Option<Halves>> {
        let rows = &rows[part];
        let Some(grid) = grids.get(part).filter(|grid| !grid.suspect) else {
            return Ok(Some(vec![Err(Reason::NoSolid); rows.len()]));
=======
    let within = |part: &str, limit: u64| -> Result<Result<T, Reason>> {
        let Some(grid) = grids.get(part).filter(|grid| !grid.suspect) else {
            return Ok(Err(Reason::NoSolid));
>>>>>>> replace
<<<<<<< find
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
=======
        Ok(match flooded(&part_shape.triangles, PER_LDU, limit)? {
            Flooded::Filled(filled) => Ok(make(part, &filled, &grid)),
            Flooded::TooBig(_) => Err(Reason::Skipped),
        })
    };
    let mut parts: BTreeMap<&str, Result<T, Reason>> = used
        .par_iter()
        .map(|part| Ok((*part, within(part, TOGETHER_LIMIT)?)))
        .collect::<Result<_>>()?;
    for (part, made) in parts
        .iter_mut()
        .filter(|(_, made)| matches!(made, Err(Reason::Skipped)))
    {
        *made = within(part, CUBE_LIMIT)?;
    }
    Ok(parts)
}

fn stops(pair: &Pair, rows: &BTreeMap<String, Vec<Row>>, halves: &BTreeMap<&str, Result<Halves, Reason>>) -> Hinge {
>>>>>>> replace
<<<<<<< find
        Some(halves) => halves[*at].as_ref().map_err(|reason| *reason),
        None => Err(Reason::Skipped),
=======
        Ok(halves) => halves[*at].as_ref().map_err(|reason| *reason),
        Err(reason) => Err(*reason),
>>>>>>> replace
```

```rust edit path=src/joints/half.rs
<<<<<<< find
//! for the other half to reach, and the cubes deeper in it than the allowance (STP-2).
=======
//! for the other half to reach, and the cubes deeper in it than the allowance (STP-2).

use std::collections::BTreeMap;
>>>>>>> replace
<<<<<<< find
use crate::joints::row::{Row, along, dot};
=======
use crate::joints::row::dot;
>>>>>>> replace
<<<<<<< find
const NEAR: f64 = 10.0;

/// How far `place` is along the line through `middle`, and out from it.
fn from_line(place: &Point, middle: &Point, line: &Point) -> (f64, f64) {
    let apart = along(place, middle, -1.0);
    let far = dot(&apart, line);
    (far, (dot(&apart, &apart) - far * far).max(0.0).sqrt())
}
=======
pub(crate) const NEAR: f64 = 10.0;
>>>>>>> replace
<<<<<<< find
const BLOCK: usize = 8;
=======
const BLOCK: usize = 8;
/// How many cubes there are along each side of a group of blocks.
const GROUP: usize = 64;
/// How many cubes there are along each side of a cell of a block.
const CELL: usize = 2;
>>>>>>> replace
<<<<<<< find
    /// Whether each place, or one beside it, has a deep cube.
    near: Vec<bool>,
    /// The lowest cube of each block with outer cubes, and which of its cubes those are.
    outer: Vec<([i64; 3], Block)>,
=======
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
>>>>>>> replace
<<<<<<< find
            near: vec![false; size.iter().product()],
            outer: Vec::new(),
        };
=======
            near: [GROUP, BLOCK, CELL].map(|width| Near::new(deep.low, size.map(|size| size * BLOCK), width)),
            outer: Vec::new(),
        };
        let mut outer: BTreeMap<[i64; 3], Vec<OuterBlock>> = BTreeMap::new();
>>>>>>> replace
<<<<<<< find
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
=======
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
>>>>>>> replace
<<<<<<< find
        half.outer.shrink_to_fit();
=======
        half.outer = outer.into_iter().collect();
>>>>>>> replace
<<<<<<< find
    }

    /// Whether there may be a deep cube within a block's length of `at`.
    #[must_use]
    pub fn is_near(&self, at: [i64; 3]) -> bool {
        self.place(at).is_some_and(|(place, _)| self.near[place])
=======
>>>>>>> replace
<<<<<<< find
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
=======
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
>>>>>>> replace
<<<<<<< find
        })
    }
}
=======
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
>>>>>>> replace
<<<<<<< find
/// Whether more than a tenth of the cubes of `grid`, the part's solid grid, within `NEAR` of the line
/// of `row` along the row are not solid in `filled`: the drawn shape has a gap there, and filled in
/// hollow (STP-6).
pub(crate) fn hollow(filled: &Filled, grid: &Grid, row: &Row) -> bool {
    let (mut near, mut missing) = (0_u64, 0_u64);
    for cube in grid.cubes() {
        let (along, out) = from_line(&cube.map(f64::from), &row.middle, &row.axes[1]);
        let past = (along.abs() - row.length() / 2.0).max(0.0);
        if past * past + out * out <= NEAR * NEAR {
=======
/// Whether more than a tenth of the cubes of `grid`, the part's solid grid, that `is_near` says are near the
/// joint are not solid in `filled`: the drawn shape has a gap there, and filled in hollow (STP-6).
pub(crate) fn hollow(filled: &Filled, grid: &Grid, is_near: impl Fn(&Point) -> bool) -> bool {
    let (mut near, mut missing) = (0_u64, 0_u64);
    for cube in grid.cubes() {
        if is_near(&cube.map(f64::from)) {
>>>>>>> replace
<<<<<<< find
    value.round() as i64
=======
    // `round` is a slow call where the processor is only known to be an x86-64, and this is the innermost step.
    (value + 0.5_f64.copysign(value)) as i64
>>>>>>> replace
```

```rust edit path=src/joints/hinge.rs
<<<<<<< find
use crate::joints::half::{Half, PER_LDU, cube, to_f64};
use crate::joints::row::{Row, along, cross};
=======
use crate::joints::half::Half;
use crate::joints::meet::{Halves, placed};
use crate::joints::row::{Row, cross};
>>>>>>> replace
<<<<<<< find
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
=======
    placed((&turned, &first.1), (&second.0.axes, &second.1))
>>>>>>> replace
<<<<<<< find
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
=======
    let mut halves = Halves::new(first, second);
    let mut free = [false; 360];
    for (angle, free) in (-TURN / 2..).zip(&mut free) {
        *free = !halves.meet(&place(angle));
>>>>>>> replace
```

```rust path=src/joints/meet.rs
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
```

```rust edit path=src/joints/row.rs
<<<<<<< find
use crate::connections::convert::Written;
=======
use crate::connections::convert::Written;
use crate::joints::half::NEAR;
>>>>>>> replace
<<<<<<< find

    /// Whether the two rows have the same group and radius, or both lack one.
=======

    /// Whether `place` is within `NEAR` of the row's line, along the row (STP-6).
    pub(crate) fn is_near(&self, place: &Point) -> bool {
        let apart = along(place, &self.middle, -1.0);
        let far = dot(&apart, &self.axes[1]);
        let out = (dot(&apart, &apart) - far * far).max(0.0);
        let past = (far.abs() - self.length() / 2.0).max(0.0);
        past * past + out <= NEAR * NEAR
    }

    /// Whether the two rows have the same group and radius, or both lack one.
>>>>>>> replace
```

```rust path=src/joints/tilts.rs
//! Working out every ball joint of a build: which parts make one, and how far its ball can tilt in its
//! socket (STP-1, STP-5, STP-5a, STP-5b, STP-6).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::joints::ball::{BallPoint, DIRECTIONS, FREE, Tilts, place, tilts};
use crate::joints::convert::{Counts, Reason, fill_in, points};
use crate::joints::half::{Half, hollow};
use crate::joints::pairs::{BallPair, ball_pairs};
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;

/// How deep the halves of a ball joint may go into each other and not count as meeting, in LDU. The owner's
/// decision (STP-2).
const ALLOWANCE: f64 = 0.3;
/// The allowance a small tilt is worked out again at, to tell a tight stop from a ball that catches (STP-5b).
const LOOSER: f64 = 0.4;
/// The tilt, in degrees, under which a tilt is small (STP-5b).
pub const SMALL: i32 = 20;
/// The most degrees a small tilt may gain at the looser allowance and still be a stop (STP-5b).
const CATCHES: i32 = 10;
/// The tilt, in degrees, that one of the 16 must reach for the ball not to be blocked (STP-6).
const BLOCKED: i32 = 5;

/// What is known of how far a ball tilts in its socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Limit {
    /// How far it tilts in each direction, in degrees.
    Tilts(Tilts),
    /// Why that is not worked out.
    Unknown(Reason),
}

impl Limit {
    /// What is known, in words: the tilts, or the reason there are none.
    #[must_use]
    pub fn in_words(&self) -> String {
        match self {
            Self::Tilts(tilts) => {
                let tilts: Vec<String> = tilts.iter().map(ToString::to_string).collect();
                tilts.join(", ")
            }
            Self::Unknown(reason) => format!("no known tilt (`{}`)", reason.name()),
        }
    }

    /// What a count of joints files it under: `stops`, `free` when the ball never meets its socket, or the
    /// reason it is not worked out.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Tilts(tilts) if *tilts == [FREE; DIRECTIONS] => "free",
            Self::Tilts(_) => "stops",
            Self::Unknown(reason) => reason.name(),
        }
    }
}

/// A ball joint and how far its ball tilts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ball {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// Where those points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// How far the ball tilts.
    pub tilts: Limit,
    /// The most degrees a tilt differs by when the ball is first turned a quarter about its stem (STP-5a); 0
    /// when the tilts are not worked out.
    pub uneven: i32,
    /// Whether its tilts were set by hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
}

/// A part with ball points, as the other half meets it, at the allowance and at the looser one.
struct Solid {
    at: Half,
    looser: Half,
    /// Whether each of the part's ball points has no solid to trust round it.
    hollow: Vec<bool>,
}

/// The ball points of each part of the build in `build` that has a shape.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub fn balls(build: &Path) -> Result<BTreeMap<String, Vec<BallPoint>>> {
    points(build, BallPoint::read)
}

/// Works out every ball joint two of `balls`, the ball points of the build in `build`, make, sorted by its
/// parts and its points. The parts are in `library`.
///
/// # Errors
///
/// Fails when a file the other commands wrote cannot be read, or a part no longer resolves.
pub fn work_out(library: &Library, build: &Path, balls: &BTreeMap<String, Vec<BallPoint>>) -> Result<Vec<Ball>> {
    let pairs = ball_pairs(balls);
    let used = pairs
        .iter()
        .filter(|pair| {
            [&pair.ball, &pair.socket]
                .iter()
                .all(|(part, at)| balls[part][*at].axes.is_some())
        })
        .flat_map(|pair| [pair.ball.0.as_str(), pair.socket.0.as_str()])
        .collect();
    let solids = fill_in(library, build, &used, |part, filled, grid| Solid {
        at: Half::new(filled, ALLOWANCE),
        looser: Half::new(filled, LOOSER),
        hollow: balls[part]
            .iter()
            .map(|ball| hollow(filled, grid, |place| ball.is_near(place)))
            .collect(),
    })?;
    Ok(pairs.par_iter().map(|pair| joint(pair, balls, &solids)).collect())
}

fn joint(
    pair: &BallPair,
    balls: &BTreeMap<String, Vec<BallPoint>>,
    solids: &BTreeMap<&str, Result<Solid, Reason>>,
) -> Ball {
    let [ball, socket] = [&pair.ball, &pair.socket].map(|(part, at)| &balls[part][*at]);
    let solid = |(part, at): &(String, usize)| match &solids[part.as_str()] {
        Ok(solid) if solid.hollow[*at] => Err(Reason::NoSolid),
        Ok(solid) => Ok(solid),
        Err(reason) => Err(*reason),
    };
    let work_out = || -> Result<(Tilts, i32), Reason> {
        if ball.axes.is_none() || socket.axes.is_none() {
            return Err(Reason::NoDirection);
        }
        let (first, second) = (solid(&pair.ball)?, solid(&pair.socket)?);
        let turned = |halves: [&Half; 2]| {
            [false, true].map(|quarter| {
                tilts(halves[0], halves[1], |direction, angle| {
                    place(ball, socket, quarter, direction, angle).expect("both points have an `out`")
                })
            })
        };
        let larger = |[start, quarter]: [Tilts; 2]| std::array::from_fn(|at| start[at].max(quarter[at]));
        let both = turned([&first.at, &second.at]);
        let uneven = both[0].iter().zip(&both[1]).map(|(a, b)| (a - b).abs()).max();
        let tilts: Tilts = larger(both);
        if tilts.iter().all(|tilt| *tilt < BLOCKED) {
            return Err(Reason::Blocked);
        }
        if tilts.iter().any(|tilt| *tilt < SMALL) {
            let looser: Tilts = larger(turned([&first.looser, &second.looser]));
            let mut gains = tilts.iter().zip(&looser);
            if gains.any(|(tilt, looser)| *tilt < SMALL && looser - tilt > CATCHES) {
                return Err(Reason::Catches);
            }
        }
        Ok((tilts, uneven.unwrap_or(0)))
    };
    let (tilts, uneven) = match work_out() {
        Ok((tilts, uneven)) => (Limit::Tilts(tilts), uneven),
        Err(reason) => (Limit::Unknown(reason), 0),
    };
    Ball {
        parts: [pair.ball.0.clone(), pair.socket.0.clone()],
        points: [ball.point, socket.point],
        positions: [ball.position, socket.position],
        tilts,
        uneven,
        by_hand: false,
    }
}

/// Counts `balls`, by what is known of their tilts. A ball joint goes together one way.
#[must_use]
pub fn count(balls: &[Ball]) -> Counts {
    let mut counts = Counts {
        joints: balls.len(),
        ..Counts::default()
    };
    for ball in balls {
        *counts.ways.entry(ball.tilts.kind().to_owned()).or_default() += 1;
    }
    counts
}
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::joints::{by_hand as stops_by_hand, convert as joints_convert};
=======
use brick_part_data::joints::{by_hand as stops_by_hand, convert as joints_convert, tilts};
>>>>>>> replace
<<<<<<< find
    /// Work out every hinge joint two converted parts can make and where it stops, check the pairs whose
    /// stops are known, put in what is corrected by hand, and list them. Fails, once the list is written,
    /// when a pair whose files have not changed does not stop where it should.
=======
    /// Work out every hinge joint and ball joint two converted parts can make and where it stops, check the
    /// pairs whose stops are known, put in what is corrected by hand, and list them. Fails, once the list is
    /// written, when a pair whose files have not changed does not stop where it should.
>>>>>>> replace
<<<<<<< find
    let mut hinges = joints_convert::work_out(&library, build)?;
=======
    let mut hinges = joints_convert::work_out(&library, build)?;
    let balls = tilts::work_out(&library, build, &tilts::balls(build)?)?;
>>>>>>> replace
<<<<<<< find
        hinges,
=======
        hinges,
        balls,
>>>>>>> replace
<<<<<<< find
    let counts = joints_convert::count(&joints.hinges);
    let ways: Vec<String> = counts
        .ways
        .iter()
        .map(|(kind, count)| format!("{count} {kind}"))
        .collect();
    println!(
        "{} hinge joints in {:.0} s; by way: {}; {} corrected by hand",
        counts.joints,
        joints.seconds,
        ways.join(", "),
        joints.by_hand.corrected.len()
=======
    let (hinges, balls) = (joints_convert::count(&joints.hinges), tilts::count(&joints.balls));
    let kinds = |counts: &joints_convert::Counts| {
        let kinds: Vec<String> = counts
            .ways
            .iter()
            .map(|(kind, count)| format!("{count} {kind}"))
            .collect();
        kinds.join(", ")
    };
    println!(
        "{} hinge joints, by way: {}; {} ball joints: {}; {} corrected by hand; worked out in {:.0} s",
        hinges.joints,
        kinds(&hinges),
        balls.joints,
        kinds(&balls),
        joints.by_hand.corrected.len(),
        joints.seconds
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test ball_points --test balls --test joints --test joints_report --test run_report`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add .cspell/brick-part-data.txt README.md src/joints.rs src/joints/ball.rs src/joints/convert.rs src/joints/half.rs src/joints/hinge.rs src/joints/meet.rs src/joints/row.rs src/joints/tilts.rs src/main.rs tests/ball_points.rs tests/balls.rs tests/joints.rs tests/joints_report.rs tests/run_report.rs
git commit -m "feat(joints): work out how far every ball tilts in its socket"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Check the known ball joint and correct others by hand

**Implements:** FIX-1, FIX-2, FIX-3, FIX-4, VER-1, VER-2, VER-6

**Test:** `cargo test --locked --test joints_by_hand --test balls --test connections --test compare --test joints_report`

**Files:**
- Modify: `by-hand/README.md`, `by-hand/sources.json`, `by-hand/stops.json`, `src/connections/convert.rs`, `src/connections/direction.rs`, `src/joints/ball.rs`, `src/joints/by_hand.rs`, `src/main.rs`
- Test: `tests/balls.rs`, `tests/compare.rs`, `tests/connections.rs`, `tests/joints_by_hand.rs`, `tests/joints_report.rs`

**Interfaces:**
- Consumes: `Ball`, `Limit`, `work_out` (Task 2); `BallPoint` and `point_out` (Task 1); `by-hand record`.
- Produces: `joints::by_hand::{BallCheck, BallCorrection, Out}` and their lists in `ByHand`; `settle` takes the balls and their points; `Outcome::way` is an `Option`; `out_by_hand` on `Written` and `BallPoint`; `connections::convert::convert` takes the corrected `outs`.

- [ ] **Step 1: Write the failing tests: a correction of each kind applied, stale, lost and mistaken, a known ball that is wrong, and the committed file**

```rust edit path=tests/balls.rs
<<<<<<< find
//! JNT-3, STP-1, STP-2, STP-5 to STP-6 and VER-5 from the command line: the connections command gives each ball
//! point the way it points out of its part, and the joints command works out how far small balls tilt in small
//! sockets, and says why when it cannot.
=======
//! JNT-3, STP-1, STP-2, STP-5 to STP-6, VER-1, VER-5 and FIX-1 from the command line: the connections
//! command gives each ball point the way it points out of its part, and the joints command works out how far
//! small balls tilt in small sockets, says why when it cannot, and puts corrections in.
>>>>>>> replace
<<<<<<< find
    assert_eq!(of("ball", "catching"), "catches");
}
=======
    assert_eq!(of("ball", "catching"), "catches");
}

#[test]
fn corrects_an_out_and_tilts_by_hand_and_fails_when_a_known_ball_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    build(
        dir.path(),
        &[
            ("axle", ball(&[STEM, back]), BALL),
            ("ball", ball(&[STEM]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
        ],
    );
    let place = |part: &str, height: f64| json!({ "part": part, "type": "gen", "position": [0.0, height, 0.0] });
    let by_hand = |most: i32, height: f64| {
        json!({
            "checks": [],
            "corrections": [],
            "ball_checks": [ { "parts": ["ball", "socket"], "tilts": { "8": [20, most] } } ],
            "ball_corrections": [ { "halves": [place("ball", 0.0), place("socket", 0.0)], "tilts": vec![10; 16],
                                    "why": "A test." } ],
            "outs": [ { "point": place("axle", height), "out": [0, 0, -2], "why": "A test." } ],
        })
        .to_string()
    };
    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(30, 0.0))]);
    succeeds(&command(dir.path(), "4", &["by-hand", "record", "--ldraw", "ldraw"]));
    succeeds(&connections(dir.path()));
    let corrected = point(dir.path(), "axle");
    assert_eq!(
        (&corrected["out"], &corrected["up"], &corrected["out_by_hand"]),
        (&json!([0.0, 0.0, -1.0]), &json!([0.0, -1.0, 0.0]), &json!(true))
    );
    // The check looks at what was worked out, before the correction.
    succeeds(&joints(dir.path(), "4"));
    let set = joint(dir.path(), "ball", "socket");
    assert_eq!((&set["tilts"], &set["by_hand"]), (&json!(vec![10; 16]), &json!(true)));
    assert_ne!(joint(dir.path(), "axle", "socket")["tilts"], "no-direction");
    let report = read(&dir.path().join("out/joints.json"))["by_hand"].clone();
    assert_eq!(report["corrected"].as_array().unwrap().len(), 2);

    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(21, 0.0))]);
    let wrong = joints(dir.path(), "4");
    assert!(!wrong.status.success());
    let stderr = String::from_utf8_lossy(&wrong.stderr);
    assert!(stderr.contains("ball with socket: tilts "), "{stderr}");
    assert!(
        stderr.contains("a pair whose stops are known does not stop there"),
        "{stderr}"
    );

    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(30, 5.0))]);
    let mistaken = joints(dir.path(), "4");
    let stderr = String::from_utf8_lossy(&mistaken.stderr);
    assert!(!mistaken.status.success());
    assert!(
        stderr.contains("the `out` of axle at [0.0, 5.0, 0.0] is corrected by hand, but is no joint or ball point"),
        "{stderr}"
    );
}
>>>>>>> replace
```

```rust edit path=tests/compare.rs
<<<<<<< find
        up: None,
=======
        up: None,
        out_by_hand: false,
>>>>>>> replace
```

```rust edit path=tests/connections.rs
<<<<<<< find
            ("by-hand/sources.json", "{}"),
=======
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
>>>>>>> replace
```

```rust edit path=tests/joints_by_hand.rs
<<<<<<< find
use brick_part_data::connections::by_hand::{Sources, parts, read_sources};
=======
use brick_part_data::connections::by_hand::{Sources, parts, read_sources};
use brick_part_data::joints::ball::{BallPoint, DIRECTIONS};
>>>>>>> replace
<<<<<<< find
use brick_part_data::joints::hinge::Way;
=======
use brick_part_data::joints::hinge::Way;
use brick_part_data::joints::tilts::{Ball, Limit};
>>>>>>> replace
<<<<<<< find

/// A correction of the hinge at `height`, `same`, to `stops`.
=======

/// A ball of `finger` in a socket of `row` at `height`, which tilts 40 degrees each way.
fn ball(height: f64) -> Ball {
    Ball {
        parts: ["finger".to_owned(), "row".to_owned()],
        points: [0, 3],
        positions: [[0.0, 0.0, 0.0], [0.0, height, 0.0]],
        tilts: Limit::Tilts([40; DIRECTIONS]),
        uneven: 0,
        by_hand: false,
    }
}

/// A point of `part` at `height`, of a ball or a socket.
fn place(part: &str, height: f64) -> Value {
    json!({ "part": part, "type": "gen", "position": [0.0, height, 0.0] })
}

/// A correction of the hinge at `height`, `same`, to `stops`.
>>>>>>> replace
<<<<<<< find
fn settled(by_hand: &ByHand, changed: bool, hinges: &mut [Hinge]) -> anyhow::Result<Report> {
=======
fn settled(by_hand: &ByHand, changed: bool, hinges: &mut [Hinge]) -> anyhow::Result<Report> {
    settled_with_balls(by_hand, changed, hinges, &mut [])
}

/// The same with `balls` too, and a ball point of `finger` whose `out` was set by hand.
fn settled_with_balls(
    by_hand: &ByHand,
    changed: bool,
    hinges: &mut [Hinge],
    balls: &mut [Ball],
) -> anyhow::Result<Report> {
>>>>>>> replace
<<<<<<< find
    settle(by_hand, &sources, &Library::open(dir.path()).unwrap(), hinges)
=======
    let point = json!({ "type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
                        "values": { "bounding": "sph 8", "placement": "free" },
                        "out": [1, 0, 0], "up": [0, -1, 0], "out_by_hand": true });
    let point = BallPoint::read(0, &serde_json::from_value(point).unwrap()).unwrap();
    let points = BTreeMap::from([("finger".to_owned(), vec![point])]);
    let library = Library::open(dir.path()).unwrap();
    settle(by_hand, &sources, &library, hinges, balls, &points)
>>>>>>> replace
<<<<<<< find
    );
    let sources = read_sources(&folder).unwrap();
=======
    );
    let balls: Vec<&[String; 2]> = committed.ball_checks.iter().map(|check| &check.parts).collect();
    assert_eq!(balls, [&["14417", "14418"]]);
    let sources = read_sources(&folder).unwrap();
>>>>>>> replace
<<<<<<< find
    assert!(error.contains("is no joint, and none of its files changed"), "{error}");
=======
    assert!(
        error.contains("is no joint or ball point, and none of its files changed"),
        "{error}"
    );
>>>>>>> replace
<<<<<<< find
        assert_eq!(read(dir.path()).is_ok(), good, "{stops}");
    }
}
=======
        assert_eq!(read(dir.path()).is_ok(), good, "{stops}");
    }
}

#[test]
fn replaces_the_tilts_of_the_one_ball_joint_a_correction_names() {
    let set = |height: f64, tilts: &Value| -> ByHand {
        let halves = [place("finger", 0.0), place("row", height)];
        serde_json::from_value(json!({ "checks": [], "corrections": [],
            "ball_corrections": [ { "halves": halves, "tilts": tilts, "why": "A test." } ] }))
        .unwrap()
    };
    let mut balls = [ball(9.0), ball(20.0)];
    let tilts = json!(vec![25; DIRECTIONS]);
    let report = settled_with_balls(&set(9.5, &tilts), true, &mut [], &mut balls).unwrap();
    assert_eq!(balls[0].tilts, Limit::Tilts([25; DIRECTIONS]));
    assert!(balls[0].by_hand);
    assert_eq!(balls[1], ball(20.0));
    assert_eq!(report.stale.values().collect::<Vec<_>>(), [&["row.dat"]]);
    settled_with_balls(&set(20.0, &json!("by-hand")), false, &mut [], &mut balls).unwrap();
    assert_eq!(balls[1].tilts, Limit::Unknown(Reason::ByHand));
    let lost = settled_with_balls(&set(30.0, &tilts), true, &mut [], &mut balls).unwrap();
    assert_eq!((lost.corrected.len(), lost.lost.len()), (0, 1));
    assert!(settled_with_balls(&set(30.0, &tilts), false, &mut [], &mut balls).is_err());
}

#[test]
fn lists_an_out_set_by_hand_and_fails_on_one_that_names_no_ball_point() {
    let set = |part: &str, height: f64| -> ByHand {
        serde_json::from_value(json!({ "checks": [], "corrections": [],
            "outs": [ { "point": place(part, height), "out": [1, 0, 0], "why": "A test." } ] }))
        .unwrap()
    };
    let report = settled(&set("finger", 0.5), false, &mut []).unwrap();
    assert_eq!(report.corrected, ["the `out` of finger at [0.0, 0.5, 0.0]"]);
    assert!(settled(&set("finger", 5.0), false, &mut []).is_err());
    let lost = settled(&set("row", 0.0), true, &mut []).unwrap();
    assert_eq!(lost.lost.values().collect::<Vec<_>>(), [&["row.dat"]]);
}

#[test]
fn finds_a_known_ball_wrong_when_a_joint_of_it_tilts_otherwise() {
    let check = |tilts: Value| -> ByHand {
        serde_json::from_value(json!({ "checks": [], "corrections": [],
            "ball_checks": [ { "parts": ["finger", "row"], "tilts": tilts } ] }))
        .unwrap()
    };
    let of = |tilts: Value, changed: bool, balls: &mut [Ball]| {
        settled_with_balls(&check(tilts), changed, &mut [], balls).unwrap()
    };
    let right = of(json!({ "0": [38, 42], "12": [40, 40] }), false, &mut [ball(9.0)]);
    assert_eq!((right.checks[0].problem.as_deref(), right.fails()), (None, false));
    let wrong = || json!({ "0": [38, 42], "12": [41, 50] });
    assert!(of(wrong(), false, &mut [ball(9.0)]).fails());
    assert!(!of(wrong(), true, &mut [ball(9.0)]).fails());
    let none = of(wrong(), false, &mut []);
    assert_eq!(none.checks[0].problem.as_deref(), Some("they make no joint"));
    let mut blocked = ball(9.0);
    blocked.tilts = Limit::Unknown(Reason::Blocked);
    assert!(of(wrong(), false, &mut [blocked]).fails());
}

#[test]
fn refuses_tilts_an_out_or_a_direction_that_cannot_be() {
    let dir = tempfile::tempdir().unwrap();
    let halves = [place("finger", 0.0), place("row", 0.0)];
    let tilts = |tilts: Value| json!({ "ball_corrections": [ { "halves": halves, "tilts": tilts, "why": "" } ] });
    let out = |out: Value| json!({ "outs": [ { "point": place("finger", 0.0), "out": out, "why": "" } ] });
    let check = |tilts: Value| json!({ "ball_checks": [ { "parts": ["finger", "row"], "tilts": tilts } ] });
    for (set, good) in [
        (tilts(json!(vec![180; 16])), true),
        (tilts(json!("by-hand")), true),
        (tilts(json!("blocked")), false),
        (tilts(json!(vec![181; 16])), false),
        (tilts(json!(vec![-1; 16])), false),
        (tilts(json!(vec![90; 15])), false),
        (out(json!([0, 0, 5])), true),
        (out(json!([0, 0, 0])), false),
        (check(json!({ "15": [0, 1] })), true),
        (check(json!({ "16": [0, 1] })), false),
    ] {
        let mut file = set.clone();
        file["checks"] = json!([]);
        file["corrections"] = json!([]);
        fs::write(dir.path().join(STOPS_FILE), file.to_string()).unwrap();
        assert_eq!(read(dir.path()).is_ok(), good, "{set}");
    }
}
>>>>>>> replace
```

```rust edit path=tests/joints_report.rs
<<<<<<< find
                way: Way::Same,
=======
                way: Some(Way::Same),
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test joints_by_hand --test balls --test connections --test compare --test joints_report`
Expected: FAIL: the crate has no `joints::by_hand::BallCheck`, and `settle` takes four arguments.

- [ ] **Step 3: Check the ball joints, and put in the corrections of tilts and of `out`**

````markdown edit path=by-hand/README.md
<<<<<<< find
- `stops.json` holds two lists about hinges. `checks` names pairs whose stops are known, with the lowest and
  the highest angle their one free range may start and end at: a build fails when one stops elsewhere.
  `corrections` replaces what a build works out for one hinge, one way of going together.
=======
- `stops.json` holds what is known about joints. `checks` names pairs of hinge halves whose stops are known, with
  the lowest and the highest angle their one free range may start and end at: a build fails when one stops
  elsewhere. `corrections` replaces what a build works out for one hinge, one way of going together.
  `ball_checks` and `ball_corrections` are the same for ball joints, and `outs` corrects the way a ball's stem
  leaves it, or a socket opens.
>>>>>>> replace
<<<<<<< find

## Upkeep
=======

## Correcting a ball joint

An entry of `ball_corrections` names the ball's point, then the socket's, in the same way. `tilts` gives how
far the ball tilts in each of the 16 directions, from 0 to 180 degrees, or `"by-hand"`. An entry of
`ball_checks` gives the least and the most a ball may tilt, by direction.

```json
{
  "halves": [
    { "part": "14417", "type": "gen", "position": [0, 4, -20] },
    { "part": "14418", "type": "gen", "position": [30, 4, 0] }
  ],
  "tilts": "by-hand",
  "why": "The drawn socket is too tight."
}
```

When a joint is wrong because a point's `out` is, or is not worked out because a point has none, correct
that instead: an entry of `outs` has the `point`, its `out` in the part's coordinates, of any length, and `why`.
Every joint of the point is then worked out from it.

```json
{
  "point": { "part": "32474", "type": "gen", "position": [0, 0, 0] },
  "out": [0, 0, 1],
  "why": "Its other stem is never in a socket."
}
```

## Upkeep
>>>>>>> replace
<<<<<<< find
Corrections and checks of hinges follow the same rule. A stale correction still applies, and a lost one is left
out: the build and its run report list both. A correction that names no hinge, though none of its parts' files
changed, fails the build. A stale check that comes out wrong is reported, and does not fail it.
=======
Corrections and checks of joints follow the same rule. A stale correction still applies, and a lost one is left
out: the build and its run report list both. A correction that names no joint or ball point, though none of its
parts' files changed, fails the build. A stale check that comes out wrong is reported, and does not fail it.
>>>>>>> replace
````

```json edit path=by-hand/stops.json
<<<<<<< find
  "corrections": []
=======
  "corrections": [],
  "ball_checks": [
    { "parts": ["14417", "14418"], "tilts": { "0": [96, 102], "4": [36, 42], "8": [96, 102], "12": [36, 42] } }
  ],
  "ball_corrections": [],
  "outs": []
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
use crate::connections::inherit::{Connection, Inheritance};
=======
use crate::connections::inherit::{Connection, Inheritance};
use crate::joints::by_hand::Out;
>>>>>>> replace
<<<<<<< find
    pub up: Option<[f64; 3]>,
=======
    pub up: Option<[f64; 3]>,
    /// Whether `out` was set by hand (FIX-2); left out when it was not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub out_by_hand: bool,
>>>>>>> replace
<<<<<<< find
            up: None,
=======
            up: None,
            out_by_hand: false,
>>>>>>> replace
<<<<<<< find
/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to
/// the connections folder in `out`. `added` holds the points placed by hand, by the key of the file each
/// belongs to. `covers` is the last LDraw update the Shadow Library covers, as (year, number). A
/// part with no points is kept with the reason (RUN-2).
=======
/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to the
/// connections folder in `out`. `added` holds the points placed by hand, by the key of the file each belongs
/// to, and `outs` the ball points whose `out` is corrected by hand. `covers` is the last LDraw update the
/// Shadow Library covers, as (year, number). A part with no points is kept with the reason (RUN-2).
>>>>>>> replace
<<<<<<< find
    added: BTreeMap<String, Vec<Connection>>,
=======
    added: BTreeMap<String, Vec<Connection>>,
    outs: &[Out],
>>>>>>> replace
<<<<<<< find
        .map(|key| convert_part(library, &inheritance, &resolver, key, covers, out))
=======
        .map(|key| convert_part(library, &inheritance, &resolver, outs, key, covers, out))
>>>>>>> replace
<<<<<<< find
    resolver: &Resolver,
=======
    resolver: &Resolver,
    outs: &[Out],
>>>>>>> replace
<<<<<<< find
        point_out(&mut points, &triangles.triangles);
=======
        point_out(&mut points, &part.name, &triangles.triangles, outs);
>>>>>>> replace
```

```rust edit path=src/connections/direction.rs
<<<<<<< find
use crate::joints::ball::BallPoint;
=======
use crate::joints::ball::{BALL, BallPoint};
use crate::joints::by_hand::Out;
>>>>>>> replace
<<<<<<< find
/// Gives each ball or socket among `points`, those of the part `triangles` draws, its `out` and `up` (JNT-3).
pub(crate) fn point_out(points: &mut [Written], triangles: &[Triangle]) {
=======
/// Gives each ball or socket among `points`, those of `part`, which `triangles` draws, its `out` and `up`: as
/// `set` corrects it, or as the part's shape has it (JNT-3, FIX-1).
pub(crate) fn point_out(points: &mut [Written], part: &str, triangles: &[Triangle], set: &[Out]) {
>>>>>>> replace
<<<<<<< find
        let point = &mut points[ball.point];
        if let Some(out) = drawn {
            point.out = Some(out.map(round_direction));
            point.up = Some(up(&out).map(round_direction));
=======
        let by_hand = set.iter().find(|set| set.point.names(part, BALL, &ball.position));
        let by_hand = by_hand.and_then(|set| unit(set.out));
        let point = &mut points[ball.point];
        if let Some(out) = by_hand.or(drawn) {
            point.out = Some(out.map(round_direction));
            point.up = Some(up(&out).map(round_direction));
            point.out_by_hand = by_hand.is_some();
>>>>>>> replace
```

```rust edit path=src/joints/ball.rs
<<<<<<< find
    pub axes: Option<[Point; 3]>,
=======
    pub axes: Option<[Point; 3]>,
    /// Whether its `out` was set by hand.
    pub out_by_hand: bool,
>>>>>>> replace
<<<<<<< find
            axes: written.out.zip(written.up).map(|(out, up)| [out, up, cross(&out, &up)]),
=======
            axes: written.out.zip(written.up).map(|(out, up)| [out, up, cross(&out, &up)]),
            out_by_hand: written.out_by_hand,
>>>>>>> replace
```

```rust edit path=src/joints/by_hand.rs
<<<<<<< find
use crate::joints::convert::{Hinge, Reason, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance};
=======
use crate::joints::ball::{BALL, BallPoint, DIRECTIONS, FREE};
use crate::joints::convert::{Hinge, Reason, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance, unit};
use crate::joints::tilts::{Ball, Limit};
>>>>>>> replace
<<<<<<< find
    pub corrections: Vec<Correction>,
=======
    pub corrections: Vec<Correction>,
    /// The pairs whose balls' tilts are known.
    #[serde(default)]
    pub ball_checks: Vec<BallCheck>,
    /// The corrections of ball joints.
    #[serde(default)]
    pub ball_corrections: Vec<BallCorrection>,
    /// The ball points whose `out` is corrected, which the connections command puts in.
    #[serde(default)]
    pub outs: Vec<Out>,
>>>>>>> replace
<<<<<<< find

/// A connection point, named by what does not move when a part's list of points changes.
=======

/// A pair whose ball's tilts are known: every joint of its two parts has them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallCheck {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// The least and the most it may tilt, by direction.
    pub tilts: BTreeMap<usize, [i32; 2]>,
}

/// A correction of one ball joint.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallCorrection {
    /// The two halves, the ball first.
    pub halves: [Place; 2],
    /// The tilts, or `by-hand` when what is worked out is not to be trusted.
    pub tilts: Limit,
    /// Why it is corrected.
    pub why: String,
}

/// A correction of the way a ball's stem leaves it, or a socket opens.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Out {
    /// The ball point.
    pub point: Place,
    /// The way, in the part's coordinates, of any length.
    pub out: Point,
    /// Why it is corrected.
    pub why: String,
}

/// A connection point, named by what does not move when a part's list of points changes.
>>>>>>> replace
<<<<<<< find
    /// The joints corrected.
=======
    /// The joints and the ball points corrected.
>>>>>>> replace
<<<<<<< find
    /// The corrections left out, since the build has no such joint and its parts' files have changed,
=======
    /// The corrections left out, since the build has no such joint or point and its parts' files have changed,
>>>>>>> replace
<<<<<<< find
    pub parts: [String; 2],
    /// How they go together.
    pub way: Way,
    /// The parts' files that have changed since the check was made.
=======
    pub parts: [String; 2],
    /// How they go together; none for a ball joint, which goes together one way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub way: Option<Way>,
    /// The parts' files that have changed since the check was made.
>>>>>>> replace
<<<<<<< find
            .any(|check| check.problem.is_some() && check.stale.is_empty())
    }
}
=======
            .any(|check| check.problem.is_some() && check.stale.is_empty())
    }

    /// Files the correction `label`, whose parts' files `changes` names have changed and which names `found`
    /// joints or points of the build, under what became of it (FIX-3, FIX-4).
    fn file(&mut self, label: String, changes: Vec<String>, found: usize) -> Result<()> {
        match found {
            0 if changes.is_empty() => bail!(
                "{label} is corrected by hand, but is no joint or ball point, and none of its files changed: \
                 the entry is wrong"
            ),
            0 => {
                self.lost.insert(label, changes);
            }
            1 => {
                if !changes.is_empty() {
                    self.stale.insert(label.clone(), changes);
                }
                self.corrected.push(label);
            }
            _ => bail!("{label} is corrected by hand, but is more than one joint"),
        }
        Ok(())
    }
}
>>>>>>> replace
<<<<<<< find
        let corrected = self.corrections.iter().flat_map(|correction| &correction.halves);
        checked.chain(corrected.map(|half| &half.part)).cloned().collect()
=======
        let balls_checked = self.ball_checks.iter().flat_map(|check| &check.parts);
        let corrected = self.corrections.iter().flat_map(|correction| &correction.halves);
        let balls_corrected = self.ball_corrections.iter().flat_map(|correction| &correction.halves);
        let outs = self.outs.iter().map(|out| &out.point);
        let places = corrected.chain(balls_corrected).chain(outs).map(|place| &place.part);
        checked.chain(balls_checked).chain(places).cloned().collect()
>>>>>>> replace
<<<<<<< find
        format!(
            "{} at {:?} with {} at {:?}{gap}, {}",
            first.part,
            first.position,
            second.part,
            second.position,
            self.way.name()
        )
=======
        format!("{} with {}{gap}, {}", first.label(), second.label(), self.way.name())
>>>>>>> replace
<<<<<<< find
            && halves.all(|((half, part), position)| {
                half.kind == "fgr" && half.part == *part && distance(&half.position, position) <= SAME_PLACE
            })
=======
            && halves.all(|((half, part), position)| half.names(part, "fgr", position))
    }
}

impl BallCorrection {
    /// The joint it corrects, in words.
    #[must_use]
    pub fn label(&self) -> String {
        let [ball, socket] = &self.halves;
        format!("{} with {}", ball.label(), socket.label())
    }

    fn corrects(&self, joint: &Ball) -> bool {
        let mut halves = self.halves.iter().zip(&joint.parts).zip(&joint.positions);
        halves.all(|((half, part), position)| half.names(part, BALL, position))
    }
}

impl Out {
    /// The ball point it corrects, in words.
    #[must_use]
    pub fn label(&self) -> String {
        format!("the `out` of {}", self.point.label())
    }
}

impl Place {
    fn label(&self) -> String {
        format!("{} at {:?}", self.part, self.position)
    }

    /// Whether it names the point of type `kind` at `position` in `part`, give or take what a point can move
    /// by when its part's file changes.
    pub(crate) fn names(&self, part: &str, kind: &str, position: &Point) -> bool {
        self.kind == kind && self.part == part && distance(&self.position, position) <= SAME_PLACE
>>>>>>> replace
<<<<<<< find
/// release holds them nor `by-hand`.
=======
/// release holds them nor `by-hand`, tilts that are neither 16 from 0 to 180 nor `by-hand`, or an `out` that
/// points no way; or when a check names a direction there is not.
>>>>>>> replace
<<<<<<< find
                correction.label()
=======
                correction.label()
            );
        }
    }
    for correction in &by_hand.ball_corrections {
        let good = match &correction.tilts {
            Limit::Tilts(tilts) => tilts.iter().all(|tilt| (0..=FREE).contains(tilt)),
            Limit::Unknown(reason) => *reason == Reason::ByHand,
        };
        if !good {
            bail!(
                "{}: the tilts of {} are neither from 0 to {FREE} nor `by-hand`",
                path.display(),
                correction.label()
            );
        }
    }
    if let Some(out) = by_hand.outs.iter().find(|out| unit(out.out).is_none()) {
        bail!("{}: {} points no way", path.display(), out.label());
    }
    for check in &by_hand.ball_checks {
        if let Some(direction) = check.tilts.keys().find(|direction| **direction >= DIRECTIONS) {
            bail!(
                "{}: {} with {} is checked in direction {direction}, but there are {DIRECTIONS}, from 0",
                path.display(),
                check.parts[0],
                check.parts[1]
>>>>>>> replace
<<<<<<< find
/// Checks `hinges`, as the build worked them out, against the pairs whose stops are known, then puts the
/// corrections in. `sources` gives the files each part was made from when they were set.
=======
/// Checks `hinges` and `balls`, as the build worked them out, against the pairs whose stops are known, then
/// puts the corrections in. `sources` gives the files each part was made from when they were set, and `points`
/// the build's ball points, whose corrected `out`s are in already.
>>>>>>> replace
<<<<<<< find
/// Fails when a part has no files in `sources`, when a correction names no joint though its parts'
/// files are unchanged, or more than one, or when a file cannot be read.
pub fn settle(by_hand: &ByHand, sources: &Sources, library: &Library, hinges: &mut [Hinge]) -> Result<Report> {
    let changes = |parts: [&String; 2]| -> Result<Vec<String>> {
        let mut files = BTreeMap::new();
        for part in parts {
            let Some(own) = sources.get(part) else {
=======
/// Fails when a part has no files in `sources`, when a correction names no joint or point though its parts'
/// files are unchanged, or more than one joint, or when a file cannot be read.
pub fn settle(
    by_hand: &ByHand,
    sources: &Sources,
    library: &Library,
    hinges: &mut [Hinge],
    balls: &mut [Ball],
    points: &BTreeMap<String, Vec<BallPoint>>,
) -> Result<Report> {
    let changes = |parts: &[&String]| -> Result<Vec<String>> {
        let mut files = BTreeMap::new();
        for part in parts {
            let Some(own) = sources.get(*part) else {
>>>>>>> replace
<<<<<<< find
            way: check.way,
            stale: changes([first, second])?,
=======
            way: Some(check.way),
            stale: changes(&[first, second])?,
>>>>>>> replace
<<<<<<< find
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
=======
    for check in &by_hand.ball_checks {
        let [ball, socket] = &check.parts;
        report.checks.push(Outcome {
            parts: check.parts.clone(),
            way: None,
            stale: changes(&[ball, socket])?,
            problem: ball_problem(check, balls),
        });
    }
    for correction in &by_hand.corrections {
        let [first, second] = &correction.halves;
        let mut found: Vec<&mut Hinge> = hinges.iter_mut().filter(|hinge| correction.corrects(hinge)).collect();
        report.file(correction.label(), changes(&[&first.part, &second.part])?, found.len())?;
        for hinge in &mut found {
            hinge.correct(correction.way, correction.stops.clone());
        }
    }
    for correction in &by_hand.ball_corrections {
        let [ball, socket] = &correction.halves;
        let mut found: Vec<&mut Ball> = balls.iter_mut().filter(|joint| correction.corrects(joint)).collect();
        report.file(correction.label(), changes(&[&ball.part, &socket.part])?, found.len())?;
        for joint in &mut found {
            joint.tilts = correction.tilts.clone();
            joint.by_hand = true;
        }
    }
    for out in &by_hand.outs {
        let point = &out.point;
        let mut own = points.get(&point.part).into_iter().flatten();
        // A part can hold one ball point twice: both are corrected.
        let found = own.any(|ball| ball.out_by_hand && point.names(&point.part, BALL, &ball.position));
        report.file(out.label(), changes(&[&point.part])?, usize::from(found))?;
>>>>>>> replace
<<<<<<< find
        })
    })
}
=======
        })
    })
}

/// What is wrong with the joints of the pair `check` names, if anything.
fn ball_problem(check: &BallCheck, balls: &[Ball]) -> Option<String> {
    let mut joints = balls.iter().filter(|joint| joint.parts == check.parts).peekable();
    if joints.peek().is_none() {
        return Some("they make no joint".to_owned());
    }
    joints.find_map(|joint| {
        let holds = matches!(&joint.tilts, Limit::Tilts(tilts)
        if check.tilts.iter().all(|(direction, [low, high])| {
            tilts.get(*direction).is_some_and(|tilt| (low..=high).contains(&tilt))
        }));
        (!holds).then(|| format!("tilts {}, not {:?}", joint.tilts.in_words(), check.tilts))
    })
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
        /// The folder of what is set by hand, which holds points the Shadow Library lacks.
=======
        /// The folder of what is set by hand, which holds points the Shadow Library lacks and corrects the
        /// way a ball point points out.
>>>>>>> replace
<<<<<<< find
/// Why the build fails when a hinge whose stops are known comes out wrong (VER-1, VER-7).
=======
/// Why the build fails when a joint whose stops are known comes out wrong (VER-1, VER-7).
>>>>>>> replace
<<<<<<< find
    let balls = tilts::work_out(&library, build, &tilts::balls(build)?)?;
    let report = stops_by_hand::settle(&set, &by_hand::read_sources(by_hand)?, &library, &mut hinges)?;
=======
    let points = tilts::balls(build)?;
    let mut balls = tilts::work_out(&library, build, &points)?;
    let sources = by_hand::read_sources(by_hand)?;
    let report = stops_by_hand::settle(&set, &sources, &library, &mut hinges, &mut balls, &points)?;
>>>>>>> replace
<<<<<<< find
            eprintln!("{first} with {second}, {}: {problem}", check.way.name());
=======
            let way = check.way.map_or_else(String::new, |way| format!(", {}", way.name()));
            eprintln!("{first} with {second}{way}: {problem}");
>>>>>>> replace
<<<<<<< find
    let parts = connections_convert::convert(&library, &shadow, settled.points, &keys, covers, out)?;
=======
    let outs = stops_by_hand::read(by_hand)?.outs;
    let parts = connections_convert::convert(&library, &shadow, settled.points, &outs, &keys, covers, out)?;
>>>>>>> replace
```

- [ ] **Step 4: Keep the checksums of the files the checked parts are made from**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --dir <scratch>
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw --part 14417 --part 14418
sha256sum by-hand/sources.json
```
Expected: the archive's SHA-256 is `5aa29ab0e89f8956922eb3ccee8bdc98b99c1b51f2766ca3419315b9ad210241`, as `sources/pins.json` has it; the command prints `kept the files of 2 parts`; and the file's SHA-256 is `d2d23c3a10b11ed645e4d045a0de98338d5c91bcf9e5606749cc083ab22ae779`. Record the file as an amendment: "written by the command this task names, with the SHA-256 the plan gives".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joints_by_hand --test balls --test connections --test compare --test joints_report`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add by-hand/README.md by-hand/sources.json by-hand/stops.json src/connections/convert.rs src/connections/direction.rs src/joints/ball.rs src/joints/by_hand.rs src/main.rs tests/balls.rs tests/compare.rs tests/connections.rs tests/joints_by_hand.rs tests/joints_report.rs
git commit -m "feat(joints): check the known ball joints and correct others by hand"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

- [ ] **Step 7: Measure the step on GitHub's runner, before Task 4**

VER-6 asks for this before anything is built on the step. The release workflow runs only from `main`, so a throwaway branch, `measure/ball-stops`, carries this branch's commit and one more file. It starts one run, which only reads the repository and makes no release, and the branch is deleted after. The owner's approval of this plan covers pushing it, its one run, and deleting it; nothing else is pushed for the measurement.

Write this to `<scratch>/measure.yml`:

```yaml
name: Measure the joints step
on:
  push:
    branches: [measure/ball-stops]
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
git push origin "$commit:refs/heads/measure/ball-stops"
gh run list --workflow measure.yml --limit 1
gh run watch <the run's id> --exit-status
gh run view <the run's id> --log | grep -E "worked out in|peak_memory_bytes|\"seconds\""
git push origin --delete measure/ball-stops
```
Expected: the run passes; its log has a line that starts `5116 hinge joints, by way:`, has `4432 ball joints:` and ends `worked out in <n> s`, with `<n>` at most 3600, and `peak_memory_bytes` is well under the runner's 16 GB. Record both figures with `work_ruling`. If the step takes longer than 60 minutes, or the run ends for lack of memory, stop before Task 4 and tell the owner, who decides what to leave out (VER-6).

### Task 4: Put the ball joints in a release

**Implements:** FIL-1, FIL-1a, FIL-2, FIL-3, FIL-4, FIL-5, FIL-6, FIX-2, VER-3

**Test:** `cargo test --locked --test package_joints --test package --test credits`

**Files:**
- Modify: `README.md`, `src/checks/joints.rs`, `src/main.rs`, `src/package/credits.rs`, `src/package/joints.rs`
- Test: `tests/credits.rs`, `tests/package.rs`, `tests/package_joints.rs`

**Interfaces:**
- Consumes: `Ball` and `Limit` (Task 2), read by `read_list`.
- Produces: `balls` in `joints/joints.json`; `package::joints::{BallEntry, MovedStops, MovedBall}`; `build`, `read` and `compare` take and give both kinds; `moved-stops.json` is an object with `hinges` and `balls`.

- [ ] **Step 1: Write the failing tests: the file with balls in it, a release from before them, the counts, the stops that moved, and the readme's words**

```rust edit path=tests/credits.rs
<<<<<<< find
        "A reader still pairs\npoints of every other type itself",
=======
        "## Balls and how far they tilt\n",
        "A reader still pairs points of every\nother type itself, balls that are not `free` included.",
        "every part that has such a point as having changed connection points, but no point moved.",
        "Direction 0 tilts the ball's `out` toward the socket's `up`, and the others follow every 22.5 degrees,\nby the right-hand rule about the socket's `out`.",
        "take the tilt by straight\ninterpolation",
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
             0 hinge joints; no release before to compare them with\n\
=======
             0 hinge joints and 0 ball joints; no release before to compare them with\n\
>>>>>>> replace
<<<<<<< find
    assert_eq!(json(&dir.path().join("next/moved-stops.json")), json!([]));
=======
    assert_eq!(
        json(&dir.path().join("next/moved-stops.json")),
        json!({ "hinges": [], "balls": [] })
    );
>>>>>>> replace
```

```rust edit path=tests/package_joints.rs
<<<<<<< find
use brick_part_data::package::joints::{Counts, build, compare, read, write};
=======
use brick_part_data::joints::tilts::{Ball, Limit};
use brick_part_data::package::joints as package_joints;
use brick_part_data::package::joints::{Counts, Difference, MovedStops, build, read, write};
>>>>>>> replace
<<<<<<< find

fn free(start: i32, end: i32) -> Stops {
=======

fn ball(socket: &str, tilts: Limit) -> Ball {
    Ball {
        parts: ["ball".to_owned(), socket.to_owned()],
        points: [0, 1],
        positions: [[0.0, 0.0, 0.0], [0.0, 9.0, 0.0]],
        tilts,
        uneven: 0,
        by_hand: false,
    }
}

/// How `now` differs from `previous`, with no ball joints in either.
fn compare(previous: &[Hinge], now: &[Hinge]) -> Difference {
    package_joints::compare(&(previous.to_vec(), Vec::new()), now, &[])
}

fn free(start: i32, end: i32) -> Stops {
>>>>>>> replace
<<<<<<< find
    ];
    let dir = tempfile::tempdir().unwrap();
=======
    ];
    let balls = [
        ball("cup", Limit::Tilts([40; 16])),
        Ball {
            by_hand: true,
            ..ball("cup", Limit::Unknown(Reason::ByHand))
        },
    ];
    let dir = tempfile::tempdir().unwrap();
>>>>>>> replace
<<<<<<< find
            ("connections/row.json", &row),
=======
            ("connections/row.json", &row),
            ("connections/ball.json", &row),
            ("connections/cup.json", &row),
>>>>>>> replace
<<<<<<< find
    write(&build(&hinges, Version::parse("2.0.1").unwrap()), dir.path()).unwrap();
=======
    write(&build(&hinges, &balls, Version::parse("2.0.1").unwrap()), dir.path()).unwrap();
>>>>>>> replace
<<<<<<< find
            "row": [ { "points": [0, 1], "same": "catches" } ] } } })
    );
    assert_eq!(read(dir.path()).unwrap().unwrap(), hinges);
=======
            "row": [ { "points": [0, 1], "same": "catches" } ] } },
            "balls": { "ball": { "cup": [ { "points": [0, 1], "tilts": vec![40; 16] },
                                          { "points": [0, 1], "tilts": "by-hand", "by_hand": true } ] } } })
    );
    assert_eq!(read(dir.path()).unwrap().unwrap(), (hinges.to_vec(), balls.to_vec()));
>>>>>>> replace
<<<<<<< find
        let found = compare(&[hinge("a", before.clone())], &[hinge("a", now.clone())]).moved;
=======
        let found = compare(&[hinge("a", before.clone())], &[hinge("a", now.clone())])
            .moved
            .hinges;
>>>>>>> replace
<<<<<<< find
        }
    }
}
=======
        }
    }
}

#[test]
fn reads_a_release_from_before_ball_joints_as_having_none() {
    let dir = tempfile::tempdir().unwrap();
    let file = json!({ "format_version": 2, "version": "2.0.1", "hinges": {} });
    write_files(dir.path(), &[("joints/joints.json", &file.to_string())]);
    assert_eq!(read(dir.path()).unwrap(), Some((Vec::new(), Vec::new())));
}

#[test]
fn counts_the_balls_with_the_hinges_and_lists_the_tilts_that_moved_by_more_than_5_degrees() {
    let tilts = |first: i32| {
        let mut tilts = [40; 16];
        tilts[0] = first;
        Limit::Tilts(tilts)
    };
    let blocked = || Limit::Unknown(Reason::Blocked);
    let previous = (
        vec![hinge("a", free(0, 90))],
        vec![ball("a", tilts(40)), ball("b", tilts(40)), ball("gone", blocked())],
    );
    let now = [ball("a", tilts(40)), ball("b", tilts(45)), ball("new", blocked())];
    let difference = package_joints::compare(&previous, &[], &now);
    let expected = Counts {
        added: 1,
        removed: 2,
        changed: 1,
    };
    assert_eq!(difference.counts, expected);
    assert_eq!(difference.moved, MovedStops::default());
    for (before, now, moved) in [
        (tilts(40), tilts(46), true),
        (tilts(40), blocked(), true),
        (blocked(), tilts(40), true),
        (blocked(), Limit::Unknown(Reason::Catches), false),
    ] {
        let difference = package_joints::compare(&(Vec::new(), vec![ball("a", before)]), &[], &[ball("a", now)]);
        assert_eq!(difference.moved.balls.len(), usize::from(moved), "{difference:?}");
    }
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test package_joints --test package --test credits`
Expected: FAIL: the crate has no `package::joints::MovedStops`, and `build` takes two arguments.

- [ ] **Step 3: Publish the tilts, compare them with the release before, and say in the readme what they mean**

```markdown edit path=README.md
<<<<<<< find
each part's shape, its connection points, its solid form, and where a hinge of two parts stops.
=======
each part's shape, its connection points, its solid form, and where a hinge or a ball joint of two
parts stops.
>>>>>>> replace
<<<<<<< find
solid grid for telling when parts overlap, works out which parts make a hinge and the angles at which it
stops, writes the tables that lead renamed parts and
=======
solid grid for telling when parts overlap, works out which parts make a hinge or a ball joint and the
angles at which it stops, writes the tables that lead renamed parts and
>>>>>>> replace
```

```rust edit path=src/checks/joints.rs
<<<<<<< find
use crate::package::joints::{JOINTS_FILE, MOVED_FILE, Moved};
=======
use crate::package::joints::{JOINTS_FILE, MOVED_FILE, MovedStops};
>>>>>>> replace
<<<<<<< find
    pub moved: Option<Vec<Moved>>,
=======
    pub moved: Option<MovedStops>,
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    let joints = joints_convert::read_list(build)?.hinges;
=======
    let joints = joints_convert::read_list(build)?;
>>>>>>> replace
<<<<<<< find
    let difference = before.flatten().map(|before| package_joints::compare(&before, &joints));
    let mut changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
    changes.joints = difference.as_ref().map(|difference| difference.counts);
    package_joints::write(&package_joints::build(&joints, version), build)?;
    package_joints::write_moved(difference.map(|difference| difference.moved).as_deref(), build)?;
=======
    let difference = before
        .flatten()
        .map(|before| package_joints::compare(&before, &joints.hinges, &joints.balls));
    let mut changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
    changes.joints = difference.as_ref().map(|difference| difference.counts);
    package_joints::write(&package_joints::build(&joints.hinges, &joints.balls, version), build)?;
    package_joints::write_moved(difference.map(|difference| difference.moved).as_ref(), build)?;
>>>>>>> replace
<<<<<<< find
            "{} hinge joints: {} added, {} removed, {} changed",
            joints.len(),
=======
            "{} hinge joints and {} ball joints: {} added, {} removed, {} changed",
            joints.hinges.len(),
            joints.balls.len(),
>>>>>>> replace
<<<<<<< find
        None => println!("{} hinge joints; no release before to compare them with", joints.len()),
=======
        None => println!(
            "{} hinge joints and {} ball joints; no release before to compare them with",
            joints.hinges.len(),
            joints.balls.len()
        ),
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
`joints/joints.json` holds `format_version`, `version` and `hinges`, which lists every hinge joint a point
of one part makes with a point of another, or of another copy of the same part, under the first half's
=======
`joints/joints.json` holds `format_version`, `version`, `hinges` and `balls`. `hinges` lists every hinge joint
a point of one part makes with a point of another, or of another copy of the same part, under the first half's
>>>>>>> replace
<<<<<<< find
listed, and of two points of a part that are alike and in one place, only the first is. A reader still pairs
points of every other type itself, balls and their sockets included.
=======
listed, and of two points of a part that are alike and in one place, only the first is.
>>>>>>> replace
<<<<<<< find
/// The readme: what is where in the release, which license covers each file and folder, how a reader
/// treats the format version and what it does not know, how a reader opening a design goes through
/// the lookup, what a hinge's entry holds, and what a suspect grid is, with the threshold this release used
=======
/// The readme's part on balls: which ball points make a joint, what its entry holds and how a reader applies its
/// tilts (FIL-6).
const BALLS: &str = "\
## Balls and how far they tilt

`balls` in `joints/joints.json` lists every ball joint in the same way, under the ball's part name, then the
socket's. A connection point of type `gen` whose `bounding` is `sph` and a radius is a ball when its `gender`
is `M`, and a socket when it is `F`. A ball and a socket make a ball joint when they have the same `group`, or
neither has one, the same `bounding`, and both a `placement` of `free`. A reader still pairs points of every
other type itself, balls that are not `free` included.

Such a point has two directions, each of length 1, in the part's coordinates, in its part's file in
`connections/`. `out` is the way the ball's stem leaves it, or the socket opens. `up` is the part's own up,
which is -y, made square to `out`; when `out` is within 5 degrees of up or down, it is the part's z made
square to it. They were worked out from the part's shape, unless `out_by_hand` is `true`. A point has neither
when its shape gives no single way, such as a ball in the middle of an axle. The first release with them lists
every part that has such a point as having changed connection points, but no point moved.

Each joint has:

- `points`: the ball's point, then the socket's, by its place in `points` in its part's file, from 0.
- `tilts`: how far the ball can tilt, in whole degrees, in 16 directions.
- `by_hand`: `true` when the tilts were set by hand.

Put the two points at one place, their `out` the same way and their `up` the same way: there the ball is not
tilted. Direction 0 tilts the ball's `out` toward the socket's `up`, and the others follow every 22.5 degrees,
by the right-hand rule about the socket's `out`. Between two directions, take the tilt by straight
interpolation, so that the 16 make one closed curve round the socket's `out`. A tilt of 180 means that the
ball never meets its socket that way, and 180 in all 16 that it turns freely. Turning the ball about its own
stem has no stop, and does not change its tilts.

In place of the tilts there can be a reason why they are not known, as for a hinge: `no-direction` (a point
has no `out`), `no-solid`, `blocked` (the ball, as drawn, can hardly tilt any way), `catches` (it catches on
its drawn socket), `skipped` or `by-hand`. What is said above of a hinge with a reason, or outside its free
ranges, and of what the stops cover and come from, holds for a ball too.";

/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, and what a suspect grid is, with the threshold this release used
>>>>>>> replace
<<<<<<< find
  every other point is the Shadow Library's.
=======
  every other point is the Shadow Library's. `out` and `up` say which way a ball or a socket points (see
  below).
>>>>>>> replace
<<<<<<< find
- `joints/joints.json`: every hinge two parts can make, with the angles at which it stops (see below).
=======
- `joints/joints.json`: every hinge two parts can make, with the angles at which it stops, and every ball
  joint, with how far the ball tilts (see below).
>>>>>>> replace
<<<<<<< find
  the hinges added, removed and changed, and is `null` when the release before had no `joints/joints.json`.
=======
  the hinges and the balls added, removed and changed, and is `null` when the release before had no
  `joints/joints.json`.
>>>>>>> replace
<<<<<<< find
{HINGES}
=======
{HINGES}

{BALLS}
>>>>>>> replace
```

```rust edit path=src/package/joints.rs
<<<<<<< find
//! The joints of a release: every hinge joint two parts can make with where it stops, in one file in a
//! folder of its own, and how they differ from those of the release before (FIL-1, FIL-1a, VER-3).
=======
//! The joints of a release: every hinge joint and ball joint two parts can make with where it stops, in one
//! file in a folder of its own, and how they differ from those of the release before (FIL-1, FIL-1a, VER-3).
>>>>>>> replace
<<<<<<< find
use crate::joints::row::{SAME_PLACE, distance};
=======
use crate::joints::row::{SAME_PLACE, distance};
use crate::joints::tilts::{Ball, Limit};
>>>>>>> replace
<<<<<<< find
    pub hinges: BTreeMap<String, BTreeMap<String, Vec<Entry>>>,
=======
    pub hinges: BTreeMap<String, BTreeMap<String, Vec<Entry>>>,
    /// The ball joints, by the ball's part, then the socket's. Releases from before ball joints have none.
    #[serde(default)]
    pub balls: BTreeMap<String, BTreeMap<String, Vec<BallEntry>>>,
>>>>>>> replace
<<<<<<< find

/// How the joints differ from those of the release before.
=======

/// A ball joint of two parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallEntry {
    /// Each half's point, by its place in its part's connection file, from 0, the ball's first.
    pub points: [usize; 2],
    /// How far the ball tilts in each direction, or why that is not known.
    pub tilts: Limit,
    /// Whether its tilts were set by hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
}

/// How the joints differ from those of the release before.
>>>>>>> replace
<<<<<<< find
    pub moved: Vec<Moved>,
=======
    pub moved: MovedStops,
}

/// The joints whose stops moved since the release before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MovedStops {
    /// The hinge joints.
    pub hinges: Vec<Moved>,
    /// The ball joints.
    pub balls: Vec<MovedBall>,
>>>>>>> replace
<<<<<<< find
/// The joints file of release `version`, of `hinges`.
#[must_use]
pub fn build(hinges: &[Hinge], version: Version) -> Joints {
=======
/// A ball joint with a tilt that moved by more than `MOVED` degrees, or whose tilts came or went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MovedBall {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Where its two points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// What the release before gave.
    pub previous: Limit,
    /// What this one gives.
    pub now: Limit,
}

/// A joint, as two releases' joints are compared by.
trait Joint {
    /// The two parts' names, and the gap when it has one.
    fn key(&self) -> (&[String; 2], Option<usize>);
    /// Where its two points are, each in its part's coordinates.
    fn positions(&self) -> &[Point; 2];
}

impl Joint for Hinge {
    fn key(&self) -> (&[String; 2], Option<usize>) {
        (&self.parts, self.gap)
    }

    fn positions(&self) -> &[Point; 2] {
        &self.positions
    }
}

impl Joint for Ball {
    fn key(&self) -> (&[String; 2], Option<usize>) {
        (&self.parts, None)
    }

    fn positions(&self) -> &[Point; 2] {
        &self.positions
    }
}

/// The joints file of release `version`, of `hinges` and `balls`.
#[must_use]
pub fn build(hinges: &[Hinge], balls: &[Ball], version: Version) -> Joints {
>>>>>>> replace
<<<<<<< find
    }
    Joints {
=======
    }
    let mut balls_by_part: BTreeMap<String, BTreeMap<String, Vec<BallEntry>>> = BTreeMap::new();
    for ball in balls {
        let [first, second] = ball.parts.clone();
        let of_first = balls_by_part.entry(first).or_default();
        of_first.entry(second).or_default().push(BallEntry {
            points: ball.points,
            tilts: ball.tilts.clone(),
            by_hand: ball.by_hand,
        });
    }
    Joints {
>>>>>>> replace
<<<<<<< find
        hinges: by_part,
=======
        hinges: by_part,
        balls: balls_by_part,
>>>>>>> replace
<<<<<<< find
/// The hinge joints of the release whose files are in `release`, each point where its connection file
/// puts it; none when the release is from before it had a joints file.
=======
/// The hinge joints and the ball joints of the release whose files are in `release`, each point where its
/// connection file puts it; none when the release is from before it had a joints file.
>>>>>>> replace
<<<<<<< find
pub fn read(release: &Path) -> Result<Option<Vec<Hinge>>> {
=======
pub fn read(release: &Path) -> Result<Option<(Vec<Hinge>, Vec<Ball>)>> {
>>>>>>> replace
<<<<<<< find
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
=======
    let mut balls = Vec::new();
    for (first, seconds) in joints.balls {
        for (second, entries) in seconds {
            for entry in entries {
                balls.push(Ball {
                    positions: [position(&first, entry.points[0])?, position(&second, entry.points[1])?],
                    parts: [first.clone(), second.clone()],
                    points: entry.points,
                    tilts: entry.tilts,
                    uneven: 0,
                    by_hand: entry.by_hand,
>>>>>>> replace
<<<<<<< find
    difference.counts.removed = previous.len() - kept;
    difference
=======
    Ok(Some((hinges, balls)))
}

/// Compares the joints of this release, `hinges` and `balls`, with those of the one before, `previous`. A joint
/// is the same one in both when its parts' names and its gap are the same, and each of its points is where it
/// was, give or take 1 LDU (FIL-1a).
#[must_use]
pub fn compare(previous: &(Vec<Hinge>, Vec<Ball>), hinges: &[Hinge], balls: &[Ball]) -> Difference {
    let mut difference = Difference::default();
    for (was, is) in in_both(&previous.0, hinges, &mut difference.counts) {
        let both = [Way::Same, Way::Opposite].map(|way| (way, was.stops(way), is.stops(way)));
        difference.counts.changed += usize::from(both.iter().any(|(_, was, is)| was != is));
        for (way, previous, now) in both {
            if moved(previous, now) {
                difference.moved.hinges.push(Moved {
                    parts: is.parts.clone(),
                    positions: is.positions,
                    gap: is.gap,
                    way,
                    previous: previous.cloned(),
                    now: now.cloned(),
                });
            }
        }
    }
    for (was, is) in in_both(&previous.1, balls, &mut difference.counts) {
        difference.counts.changed += usize::from(was.tilts != is.tilts);
        if ball_moved(&was.tilts, &is.tilts) {
            difference.moved.balls.push(MovedBall {
                parts: is.parts.clone(),
                positions: is.positions,
                previous: was.tilts.clone(),
                now: is.tilts.clone(),
            });
        }
    }
    difference
}

/// Each joint of `now` that `previous` has too, with what it was there, in the order of `now`. Counts those
/// added and removed in `counts`.
fn in_both<'a, J: Joint>(previous: &'a [J], now: &'a [J], counts: &mut Counts) -> Vec<(&'a J, &'a J)> {
    let mut before: HashMap<(&[String; 2], Option<usize>), Vec<&J>> = HashMap::new();
    for joint in previous {
        before.entry(joint.key()).or_default().push(joint);
    }
    let mut both = Vec::new();
    for joint in now {
        let same_place = |was: &&J| {
            let mut places = was.positions().iter().zip(joint.positions());
            places.all(|(was, is)| distance(was, is) <= SAME_PLACE)
        };
        let candidates = before.get_mut(&joint.key());
        match candidates.and_then(|was| was.iter().position(same_place).map(|at| was.remove(at))) {
            Some(was) => both.push((was, joint)),
            None => counts.added += 1,
        }
    }
    counts.removed += previous.len() - both.len();
    both
}

/// Whether a tilt moved by more than `MOVED` degrees, or the tilts came or went.
fn ball_moved(was: &Limit, is: &Limit) -> bool {
    match (was, is) {
        (Limit::Tilts(was), Limit::Tilts(is)) => was.iter().zip(is).any(|(was, is)| (was - is).abs() > MOVED),
        (Limit::Unknown(_), Limit::Unknown(_)) => false,
        _ => true,
    }
>>>>>>> replace
<<<<<<< find
pub fn write_moved(moved: Option<&[Moved]>, out: &Path) -> Result<()> {
=======
pub fn write_moved(moved: Option<&MovedStops>, out: &Path) -> Result<()> {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test package_joints --test package --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add README.md src/checks/joints.rs src/main.rs src/package/credits.rs src/package/joints.rs tests/credits.rs tests/package.rs tests/package_joints.rs
git commit -m "feat(package): put the ball joints in a release"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 5: Report the ball joints and draw some at their stops

**Implements:** VER-3, VER-4

**Test:** `cargo test --locked --test joints_report --test run_report`

**Files:**
- Modify: `CONTRIBUTING.md`, `README.md`, `src/checks/joints.rs`
- Test: `tests/joints_report.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: `tilts::{count, balls, Ball, Limit}` (Task 2); `ball::place` (Task 2); `MovedStops` (Task 4).
- Produces: `balls`, `uneven` and `small` in the run report's `joints`; `checks::joints::{Listed, Joint, draw_ball}`; `pick` gives joints of either kind. The page and its data keep their form.

- [ ] **Step 1: Write the failing tests: the counts, the two lists, the pick from both kinds, and a ball's poses**

```rust edit path=tests/joints_report.rs
<<<<<<< find
use brick_part_data::checks::joints::{JOINTS, KNOWN, RANDOM, draw, pick};
=======
use brick_part_data::checks::joints::{JOINTS, KNOWN, RANDOM, draw, draw_ball, pick};
use brick_part_data::joints::ball::BallPoint;
>>>>>>> replace
<<<<<<< find
use brick_part_data::joints::row::Row;
=======
use brick_part_data::joints::row::Row;
use brick_part_data::joints::tilts::{self, Ball, Limit};
>>>>>>> replace
<<<<<<< find
        by_hand: Vec::new(),
=======
        by_hand: Vec::new(),
    }
}

fn ball(socket: &str, tilts: Limit) -> Ball {
    Ball {
        parts: ["ball".to_owned(), socket.to_owned()],
        points: [0, 0],
        positions: [[0.0; 3]; 2],
        tilts,
        uneven: 0,
        by_hand: false,
>>>>>>> replace
<<<<<<< find
fn picks_the_known_pairs_and_20_others_with_a_stop_by_the_version() {
    let mut hinges: Vec<Hinge> = (0..50)
        .map(|at| hinge(&format!("part{at:02}"), stops(), None))
        .collect();
=======
fn counts_ball_joints_by_what_is_known_of_their_tilts() {
    let mut one_way = [180; 16];
    one_way[3] = 40;
    let counts = tilts::count(&[
        ball("a", Limit::Tilts([180; 16])),
        ball("b", Limit::Tilts(one_way)),
        ball("c", Limit::Unknown(Reason::NoDirection)),
    ]);
    assert_eq!(counts.joints, 3);
    let expected = [("free", 1), ("stops", 1), ("no-direction", 1)];
    assert_eq!(
        counts.ways,
        expected.map(|(kind, joints)| (kind.to_owned(), joints)).into()
    );
}

#[test]
fn picks_the_known_pairs_and_20_others_with_a_stop_by_the_version() {
    let mut hinges: Vec<Hinge> = (0..25)
        .map(|at| hinge(&format!("part{at:02}"), stops(), None))
        .collect();
    let mut balls: Vec<Ball> = (0..25)
        .map(|at| ball(&format!("socket{at:02}"), Limit::Tilts([40; 16])))
        .collect();
    balls.push(ball("blocked", Limit::Unknown(Reason::Blocked)));
    balls.push(ball("known", Limit::Tilts([40; 16])));
>>>>>>> replace
<<<<<<< find
        balls: Vec::new(),
        by_hand: Report {
            checks: vec![Outcome {
                parts: ["finger".to_owned(), "known".to_owned()],
                way: Some(Way::Same),
                stale: Vec::new(),
                problem: None,
            }],
=======
        balls,
        by_hand: Report {
            checks: [("finger", Some(Way::Same)), ("ball", None)]
                .map(|(first, way)| Outcome {
                    parts: [first.to_owned(), "known".to_owned()],
                    way,
                    stale: Vec::new(),
                    problem: None,
                })
                .into(),
>>>>>>> replace
<<<<<<< find
            .map(|(hinge, why)| (hinge.parts[1].clone(), why))
=======
            .map(|(joint, why)| (joint.parts()[1].clone(), why))
>>>>>>> replace
<<<<<<< find
    assert_eq!(first[0], ("known".to_owned(), KNOWN));
    assert_eq!(first.len(), 1 + JOINTS);
    assert!(first[1..].iter().all(|(part, why)| *why == RANDOM && part != "blocked"));
=======
    assert_eq!(first[..2], [("known".to_owned(), KNOWN), ("known".to_owned(), KNOWN)]);
    assert_eq!(first.len(), 2 + JOINTS);
    assert!(first[2..].iter().all(|(part, why)| *why == RANDOM && part != "blocked"));
    for kind in ["part", "socket"] {
        assert!(first.iter().any(|(part, _)| part.starts_with(kind)), "{kind}");
    }
>>>>>>> replace
<<<<<<< find
        ["same, -90°", "same, 0°", "same, 150°", "same, 200°", "opposite, 0°"]
=======
        [
            "same, -90°",
            "same, 0°",
            "same, 150°",
            "same, 200°",
            "opposite, blocked (drawn at 0°)"
        ]
>>>>>>> replace
<<<<<<< find
    assert_eq!(drawn.poses[1].rotation, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}
=======
    assert_eq!(drawn.poses[1].rotation, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn draws_a_ball_joint_at_each_tilt_that_is_a_stop() {
    let point = |gender: &str, height: f64, out: serde_json::Value| {
        let point = json!({ "type": "gen", "position": [0.0, height, 0.0],
                            "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
                            "values": { "gender": gender, "bounding": "sph 8", "placement": "free" },
                            "out": out, "up": [0, -1, 0] });
        vec![BallPoint::read(0, &serde_json::from_value(point).unwrap()).unwrap()]
    };
    let points: BTreeMap<String, Vec<BallPoint>> = [
        ("ball".to_owned(), point("M", 0.0, json!([1, 0, 0]))),
        ("socket".to_owned(), point("F", 9.0, json!([1, 0, 0]))),
        ("axle".to_owned(), point("F", 9.0, serde_json::Value::Null)),
    ]
    .into();
    let labels = |joint: &Ball| -> Vec<String> {
        let drawn = draw_ball(joint, RANDOM, &points);
        drawn.poses.into_iter().map(|pose| pose.label).collect()
    };
    let mut tilts = [180; 16];
    (tilts[0], tilts[4]) = (90, 40);
    let stopped = ball("socket", Limit::Tilts(tilts));
    assert_eq!(labels(&stopped), ["direction 0, 90°", "direction 4, 40°"]);
    let drawn = draw_ball(&stopped, RANDOM, &points);
    assert!(
        drawn.about.ends_with(
            "Tilts from direction 0 on: 90, 180, 180, 180, 40, 180, 180, 180, 180, 180, 180, 180, 180, 180, 180, 180."
        ),
        "{}",
        drawn.about
    );
    // The socket's center stays at the ball's, and its -y, its up, goes where the ball's stem points.
    let turn = drawn.poses[0].rotation;
    assert!((turn[1] + 1.0).abs() < 1e-9 && turn[4].abs() < 1e-9, "{turn:?}");
    assert!(
        (drawn.poses[0].position[0] - 9.0).abs() < 1e-9,
        "{:?}",
        drawn.poses[0].position
    );
    for (tilts, label) in [
        (Limit::Unknown(Reason::Catches), "catches (drawn at the start)"),
        (Limit::Tilts([180; 16]), "turns freely (drawn at the start)"),
    ] {
        assert_eq!(labels(&ball("socket", tilts)), [label]);
    }
    let no_direction = ball("axle", Limit::Unknown(Reason::NoDirection));
    assert_eq!(draw_ball(&no_direction, RANDOM, &points).poses, []);
}
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
    ] });
    let joints = json!({ "hinges": [
=======
    ] });
    let ball = |tilt: i32, uneven: i32, by_hand: bool| {
        json!({ "parts": ["3001", "3002"], "points": [tilt, uneven], "positions": [[0, 0, 0], [0, 0, 0]],
                "tilts": vec![tilt; 16], "uneven": uneven, "by_hand": by_hand })
    };
    let joints = json!({ "hinges": [
>>>>>>> replace
<<<<<<< find
    ], "balls": [], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
=======
    ], "balls": [ ball(40, 11, false), ball(40, 10, false), ball(19, 0, false), ball(19, 11, true) ], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
>>>>>>> replace
<<<<<<< find
    );
    assert_eq!(joints["by_hand"]["stale"], json!({ "a joint": ["stud.dat"] }));
=======
    );
    assert_eq!(joints["balls"], json!({ "joints": 4, "ways": { "stops": 4 } }));
    let listed = |tilt: i32, uneven: i32, degrees: i32| json!([ { "parts": ["3001", "3002"], "points": [tilt, uneven], "degrees": degrees } ]);
    assert_eq!(joints["uneven"], listed(40, 11, 11));
    assert_eq!(joints["small"], listed(19, 0, 19));
    assert_eq!(joints["by_hand"]["stale"], json!({ "a joint": ["stud.dat"] }));
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test joints_report --test run_report`
Expected: FAIL: the crate has no `checks::joints::draw_ball`, and `pick` gives hinges only.

- [ ] **Step 3: Count and list the ball joints, and draw them beside the hinges**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
   lists, the archive with the SHA-256 the page gives, then look over the parts, and the hinges at their
   stops: the two halves touch at each, and do not go into each other.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   hinges whose stops moved, and the run's peak memory.
=======
   lists, the archive with the SHA-256 the page gives, then look over the parts, and the joints at their
   stops: the two halves touch at each, and do not go into each other. A ball can show slightly inside its
   socket where its tilt is that of the ball turned a quarter about its stem.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   joints whose stops moved, the ball joints under `uneven` and `small`, and the run's peak memory.
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
connection points and their solid grids, and a sample of the hinges at their stops, and lists the files
=======
connection points and their solid grids, and a sample of the joints at their stops, and lists the files
>>>>>>> replace
<<<<<<< find
plain part. It counts the hinges that have stops, never stop, or are not worked out, by reason, and gives
the size of `joints.json`, how long the step took, and the joints whose stops moved. The page's sample
takes some of each of these. It fails, once all is written, when a part differs from a reference that is
not stale, a placement is wrong, the share of overlapping pairs is above the limit, the lookup's check
fails, a hinge whose stops are known stops elsewhere, or `3660`, a common old part that once led nowhere,
does not end at an exact shape.
=======
plain part. It counts the hinges and the ball joints that have stops, never stop, or are not worked out, by
reason, and gives the size of `joints.json`, how long the step took, the joints whose stops moved, the
ball joints whose tilts change by more than 10 degrees with a turn about the stem, and those that tilt
under 20 degrees some way. The page's sample takes some of each of these. It fails, once all is written,
when a part differs from a reference that is not stale, a placement is wrong, the share of overlapping
pairs is above the limit, the lookup's check fails, a joint whose stops are known stops elsewhere, or
`3660`, a common old part that once led nowhere, does not end at an exact shape.
>>>>>>> replace
```

```rust edit path=src/checks/joints.rs
<<<<<<< find
use crate::grids::overlap::Placement;
=======
use crate::grids::overlap::Placement;
use crate::joints::ball::{BallPoint, FREE, place};
>>>>>>> replace
<<<<<<< find
use crate::joints::row::Row;
=======
use crate::joints::row::Row;
use crate::joints::tilts::{self, Ball, Limit, SMALL, balls};
>>>>>>> replace
<<<<<<< find

/// The joints in the run report (VER-3).
=======

/// How far the two tilts of STP-5a may differ in a direction, in degrees, and the joint not be listed (VER-3).
const UNEVEN: i32 = 10;

/// The joints in the run report (VER-3).
>>>>>>> replace
<<<<<<< find
    pub hinges: Counts,
=======
    pub hinges: Counts,
    /// The ball joints.
    pub balls: Counts,
    /// The ball joints a tilt of which differs by more than 10 degrees when the ball is first turned a quarter
    /// about its stem, with the most one differs by, but for those set by hand.
    pub uneven: Vec<Listed>,
    /// The ball joints with a tilt under 20 degrees that do not count as catching, with the least tilt, but for
    /// those set by hand.
    pub small: Vec<Listed>,
>>>>>>> replace
<<<<<<< find

/// A joint on the review page.
=======

/// A ball joint listed for what one of its tilts is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// What it is listed for, in degrees.
    pub degrees: i32,
}

/// A joint on the review page.
>>>>>>> replace
<<<<<<< find
    /// What it is, in words: its points, its gap and its stops.
=======
    /// What it is, in words: its points, its gap and its stops or tilts.
>>>>>>> replace
<<<<<<< find
/// A joint with its second half turned to an angle.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pose {
    /// The way and the angle, in words.
=======
/// A joint with its second half turned.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pose {
    /// How it is turned, in words.
>>>>>>> replace
<<<<<<< find
    Ok(JointsReport {
        hinges: count(&joints.hinges),
=======
    let listed = |degrees: &dyn Fn(&Ball) -> Option<i32>| -> Vec<Listed> {
        let worked_out = joints.balls.iter().filter(|ball| !ball.by_hand);
        let listed = worked_out.filter_map(|ball| {
            Some(Listed {
                parts: ball.parts.clone(),
                points: ball.points,
                degrees: degrees(ball)?,
            })
        });
        listed.collect()
    };
    let least = |ball: &Ball| match &ball.tilts {
        Limit::Tilts(tilts) => tilts.iter().min().copied(),
        Limit::Unknown(_) => None,
    };
    Ok(JointsReport {
        hinges: count(&joints.hinges),
        balls: tilts::count(&joints.balls),
        uneven: listed(&|ball| Some(ball.uneven).filter(|uneven| *uneven > UNEVEN)),
        small: listed(&|ball| least(ball).filter(|least| *least < SMALL)),
>>>>>>> replace
<<<<<<< find
    let rows = rows(build)?;
    Ok(pick(&read_list(build)?, version)
        .into_iter()
        .map(|(hinge, why)| draw(hinge, why, &rows))
        .collect())
=======
    let (rows, balls) = (rows(build)?, balls(build)?);
    Ok(pick(&read_list(build)?, version)
        .into_iter()
        .map(|(joint, why)| match joint {
            Joint::Hinge(hinge) => draw(hinge, why, &rows),
            Joint::Ball(ball) => draw_ball(ball, why, &balls),
        })
        .collect())
}

/// A joint of either kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Joint<'a> {
    /// A hinge joint.
    Hinge(&'a Hinge),
    /// A ball joint.
    Ball(&'a Ball),
}

impl<'a> Joint<'a> {
    /// The two parts' names, the first half's first.
    #[must_use]
    pub fn parts(self) -> &'a [String; 2] {
        match self {
            Self::Hinge(hinge) => &hinge.parts,
            Self::Ball(ball) => &ball.parts,
        }
    }

    /// What tells it from every other joint, and sorts it: its parts, its points and its gap.
    fn place(self) -> (&'a [String; 2], [usize; 2], Option<usize>) {
        match self {
            Self::Hinge(hinge) => (&hinge.parts, hinge.points, hinge.gap),
            Self::Ball(ball) => (&ball.parts, ball.points, None),
        }
    }

    fn has_stops(self) -> bool {
        match self {
            Self::Hinge(hinge) => hinge.ways().any(|(_, stops)| stops.kind() == "stops"),
            Self::Ball(ball) => ball.tilts.kind() == "stops",
        }
    }
>>>>>>> replace
<<<<<<< find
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
=======
pub fn pick<'a>(joints: &'a Joints, version: &str) -> Vec<(Joint<'a>, &'static str)> {
    let all = || {
        let hinges = joints.hinges.iter().map(Joint::Hinge);
        hinges.chain(joints.balls.iter().map(Joint::Ball))
    };
    let known = |joint: &Joint| joints.by_hand.checks.iter().any(|check| check.parts == *joint.parts());
    let others: BTreeMap<String, Joint> = all()
        .filter(|joint| !known(joint) && joint.has_stops())
        .map(|joint| {
            let (parts, points, gap) = joint.place();
            (format!("{parts:?} {points:?} {gap:?}"), joint)
        })
        .collect();
    let names: Vec<String> = others.keys().cloned().collect();
    let mut picked: Vec<Joint> = at_random(version, RANDOM, &names, JOINTS)
>>>>>>> replace
<<<<<<< find
    picked.sort_by(|a, b| (&a.parts, a.points, a.gap).cmp(&(&b.parts, b.points, b.gap)));
    let known = joints.hinges.iter().filter(|hinge| known(hinge));
    known
        .map(|hinge| (hinge, KNOWN))
        .chain(picked.into_iter().map(|hinge| (hinge, RANDOM)))
        .collect()
=======
    picked.sort_by_key(|joint| joint.place());
    all()
        .filter(known)
        .map(|joint| (joint, KNOWN))
        .chain(picked.into_iter().map(|joint| (joint, RANDOM)))
        .collect()
}

/// The label of a pose of a joint with no stop `at` some place, with what is known of it.
fn unstopped(kind: &str, at: &str) -> String {
    let known = if kind == "free" { "turns freely" } else { kind };
    format!("{known} (drawn at {at})")
>>>>>>> replace
<<<<<<< find
            let angles: Vec<i32> = match stops {
                Stops::Free(ranges) if stops.kind() == "stops" => ranges.iter().flatten().copied().collect(),
                _ => vec![0],
            };
            poses.extend(angles.into_iter().map(|angle| {
=======
            let angles: Vec<(i32, String)> = match stops {
                Stops::Free(ranges) if stops.kind() == "stops" => {
                    let ends = ranges.iter().flatten();
                    ends.map(|angle| (*angle, format!("{angle}°"))).collect()
                }
                _ => vec![(0, unstopped(stops.kind(), "0°"))],
            };
            poses.extend(angles.into_iter().map(|(angle, label)| {
>>>>>>> replace
<<<<<<< find
                    label: format!("{}, {angle}°", way.name()),
=======
                    label: format!("{}, {label}", way.name()),
>>>>>>> replace
<<<<<<< find
        poses,
    }
}
=======
        poses,
    }
}

/// `joint` at each of its 16 tilts that is a stop, or at the start when it has none. `balls` gives its parts'
/// ball points; a joint whose points they lack, or a point of which has no `out`, has no poses.
#[must_use]
pub fn draw_ball(joint: &Ball, why: &str, balls: &BTreeMap<String, Vec<BallPoint>>) -> Drawn {
    let point = |half: usize| {
        let points = balls.get(&joint.parts[half]).into_iter().flatten();
        points.into_iter().find(|ball| ball.point == joint.points[half])
    };
    let tilts: Vec<(usize, i32, String)> = match &joint.tilts {
        Limit::Tilts(tilts) if joint.tilts.kind() == "stops" => {
            let stops = tilts.iter().enumerate().filter(|(_, tilt)| **tilt < FREE);
            stops
                .map(|(direction, tilt)| (direction, *tilt, format!("direction {direction}, {tilt}°")))
                .collect()
        }
        _ => vec![(0, 0, unstopped(joint.tilts.kind(), "the start"))],
    };
    let pose = |(direction, tilt, label)| {
        let Placement { position, rotation } = place(point(0)?, point(1)?, false, direction, tilt)?;
        Some(Pose {
            label,
            position,
            rotation,
        })
    };
    Drawn {
        parts: joint.parts.clone(),
        about: format!(
            "Points {} and {}, a ball in its socket. Tilts from direction 0 on: {}.",
            joint.points[0],
            joint.points[1],
            joint.tilts.in_words()
        ),
        why: why.to_owned(),
        poses: tilts.into_iter().filter_map(pose).collect(),
    }
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test joints_report --test run_report`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add CONTRIBUTING.md README.md src/checks/joints.rs tests/joints_report.rs tests/run_report.rs
git commit -m "feat(checks): report the ball joints and draw some at their stops"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 6: A release built from the pinned sources says how far its balls tilt, and they look right there

**Implements:** STP-5, FIL-1, FIL-1a, FIL-5, FIL-6, VER-1, VER-3, VER-4, VER-5, VER-6

**Check:** Build release 2.0.1 from the kept sources of the current pins, with release 2.0.0 as the one before. The build passes. It prints `5116 hinge joints and 4432 ball joints; no release before to compare them with`, and says that 229 parts changed since 2.0.0, with `connections` as their only changed output: plan 1's, and each part whose ball points now have `out` and `up`, with no point moved. In the archive, `connections/14417.json` gives its ball point `out` [0, 0, 1] and `connections/14418.json` its socket [1, 0, 0]. `joints/joints.json` gives `14417` with `14418`, under `balls`, 99 degrees in directions 0 and 8 and 39 in 4 and 12, each give or take 3; and the hinges are those plan 2's build gave, every stop the same. The readme says which ball points pair, what `out` and `up` mean, and how to apply the 16 tilts. The run report counts 2415 ball joints with stops, 29 that turn freely, 1488 `no-direction`, 421 `blocked`, 74 `no-solid` and 5 `catches`, lists 715 under `uneven` and 718 under `small`, and gives the file's size and the step's time. A second build with another number of threads gives the same `joints/joints.json`, byte for byte. Then open `review.html`: after the parts are the joints of the four known pairs, then 20 picked at random, 5 of them ball joints in the scratch build. The owner presses each button of the ball joints, and looks at whether the ball leans the way its direction says, and whether the gray and the blue half touch there. Above all at `14417` with `14418`: far up and down, and little from side to side. A half that shows slightly inside the other is expected where the tilt came from the quarter turn (STP-5a). A stop that is plainly wrong is a defect to fix, or a correction to add, before validation.

**Interfaces:**
- Consumes: the `build` command (Tasks 1 to 5) on the pinned sources, and release 2.0.0's files.
- Produces: nothing; the owner's check.
