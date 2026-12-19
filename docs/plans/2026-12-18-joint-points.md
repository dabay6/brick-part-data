# The connection points joints are missing: implementation plan

<!-- cspell:words genderofs towball -->

**Goal:** Give 59 parts the finger and ball points they lack, so that the stops worked out in the next two plans cover their joints: keep the finger points a mirrored reference loses today, and add, from a committed file, the 56 points the Shadow Library does not have.

**Architecture:** `connections::inherit` keeps a mirrored finger point and drops the ones that repeat another. A new module, `connections::by_hand`, reads the committed points, sets them against the build's own libraries (which are still needed, stale or lost), and hands the ones to add to the same inheritance, so an assembly gets them from its parts like any other point. The `connections` and `build` commands take the folder, and the run report, the review sample and the release's readme say what was added.

**Spec:** docs/specs/2026-12-18-joint-stops-design.md

**Implements:** PNT-1, PNT-1a, PNT-2, PNT-2a, PNT-3, PNT-4, FIL-4

This is the first of three stacked plans for the spec, each its own pull request: this one, the missing points; then hinge joints, with the file, the corrections and the checks; then ball joints. It also carries the parts of VER-2, VER-3, VER-4, FIL-5 and FIL-6 that are about these points; the later plans declare those IDs, since they finish them.

All of this code was written and run in a scratch copy of the branch first. Each task's state passed the formatter, clippy, the whole test suite and the spelling check, and a whole release was built from the pinned sources against release 2.0.0: exactly 59 parts changed, all in their connection points only, 29 by Task 1 and 30 by Task 3's file, and no part lost a point.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. No new dependency.
- American spelling in everything written.
- PNT-1: a finger (`fgr`) point that gives no `mirror` value passes a mirrored reference with its x direction flipped back; `mirror` `none` is still dropped; scaled references are as before.
- PNT-1a: such a point is left out when the part has another finger point within 2 LDU whose y direction lies along the same line. `15680`, `15875`, `2698c01`, `92250` and `92818` must not change.
- PNT-2: fingers for `44568`, `50337`, `51482`, `53923`, `65132`, `65133`, `95120`; balls for `100943`, `2578a`, `30395`, `32476`, `3779`, `41668`, `47297`, `47972`, `50922`, `51482`, `60176`, `61053`, `61054`, `62386`, `67695`, `67696`, `90605`, `90607`, `90608`, `90613`, `90615`, `90616`, `90634`, `93571`.
- PNT-3: an added point has `added: true` in the connection file and `mirror` `cor`, and belongs to the part as its own Shadow Library file's points do.
- PNT-4: the Shadow Library's own point of a kind wins over the entry's; a changed source file makes the entry stale, not wrong; an entry for a part not converted fails the build only when none of its recorded files changed.
- FIL-4: no format change. The next release is a PATCH of format 2 when only the converter changed.
- FIL-5: the hand-written files are offered under CC BY-SA 4.0.
- No machine, person's computer or other project's repository or work item is named in anything committed.

## Decisions

Each is the session's call.

- **The folder is `by-hand/`, with two files.** `points.json` is written by people: parts, notes, points, and the parts looked at and given none. `sources.json` is written only by a command: one line a part, with the SHA-256 of each of the 20 to 90 LDraw files it is made from. Apart, the file people read stays readable, and a change to a part's record is one line. The next plan's corrections can go in the same folder.
- **A new command, `by-hand record`, writes the checksums.** PNT-4 lists an entry as stale when a file changes; without a command, clearing that would mean working out up to 90 checksums by hand. It is to `by-hand/` what `references remake` is to `references/`.
- **`sources.json` is not printed in this plan.** It is 100 KB of checksums. Task 3 makes it with the command from the pinned LDraw library, and gives the SHA-256 the file must have. It is recorded as an amendment with that reason.
- **Only the LDraw files are recorded, not the Shadow Library's.** What matters there is whether it now gives the part its own point, which PNT-4 handles by itself on every build.
- **Giving way is worked out before anything is added,** by gathering the part's points without the entries. So an entry never gives way to another entry's point that the part inherits.
- **A mirrored finger point stays marked through assemblies,** and gives way there too. PNT-1a names `2698c01`, an assembly whose repeated point was mirrored inside one of its parts, so marking it only within that part would not be enough.
- **An entry is any `fgr` point, or a `gen` point bounded by a sphere,** which is how JNT-1 and JNT-2 will read them. Any other point in the file is refused.
- **"The first time" in VER-4 means the part's connection points changed since the release before,** or the part is new, or there is no release before. So every one of the 30 parts is in the next release's sample, and one comes back when its points change again.
- **`references remake` does not add the points.** None of its three connection-point references is of a part with an entry.
- **`19086` gets no entry.** Its three "fingers" are beams with pin holes.
- **The added balls of the larger size are listed as off their part (CHK-4).** The check asks for a surface within 8 LDU, and the middle of a ball of radius 12.7 has none. 18 more parts are listed for it, as the Shadow Library's own balls already are. It fails nothing, and the check is left as it is.

## Review focus

- **The hand-written points are in the right place.** No test can tell: the tests hold their form, not their fit. The owner looks at all 30 parts on the review page (Task 5, VER-4).
- **`2578a`, the brush holder.** Its drawn shape overlaps the ball it grips, so the ball joint plan may find it has no free tilt. Its point is still where the joint is.
- **A part whose Shadow Library file does not parse.** `settle` adds its points as if the library gave none, and the gathering after it then reports the part as failed with the reason, as before. No test runs both together.
- **`connections --part` names one part, and the entries are of others.** They must not be taken for parts the build does not convert. Pinned by `adds_the_points_placed_by_hand_and_lists_what_became_of_them` (Task 4).

### Task 1: Keep a mirrored finger point, and drop the ones that repeat another

**Implements:** PNT-1, PNT-1a

**Test:** `cargo test --locked --test inherit`

**Files:**
- Modify: `src/connections/inherit.rs`
- Test: `tests/inherit.rs`

**Interfaces:**
- Consumes: `Inheritance::points`, `through`.
- Produces: no new public name. `Connection` gains a private field, `mirrored_finger`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/inherit.rs
<<<<<<< find
#[test]
fn keeps_points_through_a_scaled_reference_only_as_their_scale_allows() {
=======
#[test]
fn keeps_a_mirrored_finger_point_that_gives_no_mirror_value() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_FGR [seq=4 8] [pos=4 0 0]\n\
             0 !LDCAD SNAP_FGR [seq=4 8] [pos=5 0 0] [mirror=none]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[-4.0, 0.0, 0.0]]);
    // Its x axis is flipped back, and its y axis, which its widths run along, stays.
    assert_eq!(points[0].orientation, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(points[0].values["seq"], "4 8");
}

#[test]
fn leaves_out_a_mirrored_finger_point_that_repeats_another() {
    let dir = tempfile::tempdir().unwrap();
    let mirrored = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let assembly = format!("0 Assembly\n1 16 0 0 0 {IDENTITY} plain.dat\n1 16 0 0 0 {IDENTITY} other.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/sub.dat", "0 Sub\n"),
            ("parts/other.dat", "0 Other\n"),
            ("parts/plain.dat", mirrored),
            ("parts/near.dat", mirrored),
            ("parts/far.dat", mirrored),
            ("parts/across.dat", mirrored),
            ("parts/assembly.dat", &assembly),
        ],
        &[
            ("parts/sub.dat", "0 !LDCAD SNAP_FGR [pos=10 0 0]\n"),
            // Upside down, so its y axis is along the same line the other way.
            (
                "parts/near.dat",
                "0 !LDCAD SNAP_FGR [pos=-10 2 0] [ori=1 0 0 0 -1 0 0 0 -1]\n",
            ),
            ("parts/far.dat", "0 !LDCAD SNAP_FGR [pos=-10 2.5 0]\n"),
            (
                "parts/across.dat",
                "0 !LDCAD SNAP_FGR [pos=-10 0 0] [ori=0 -1 0 1 0 0 0 0 1]\n",
            ),
            ("parts/other.dat", "0 !LDCAD SNAP_FGR [pos=-10 1 0]\n"),
        ],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    let of = |key: &str| positions(&inheritance.points(key).unwrap());
    assert_eq!(of("plain.dat"), [[-10.0, 0.0, 0.0]]);
    assert_eq!(of("near.dat"), [[-10.0, 2.0, 0.0]]);
    assert_eq!(of("far.dat"), [[-10.0, 0.0, 0.0], [-10.0, 2.5, 0.0]]);
    assert_eq!(of("across.dat"), [[-10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]]);
    // Mirrored inside one part, it still gives way to another part's in an assembly.
    assert_eq!(of("assembly.dat"), [[-10.0, 1.0, 0.0]]);
}

#[test]
fn keeps_points_through_a_scaled_reference_only_as_their_scale_allows() {
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test inherit`
Expected: FAIL: `keeps_a_mirrored_finger_point_that_gives_no_mirror_value` and `leaves_out_a_mirrored_finger_point_that_repeats_another`, since the mirrored points are dropped.

- [ ] **Step 3: Keep the points**

```rust edit path=src/connections/inherit.rs
<<<<<<< find
const SAME_LENGTH: f64 = 1e-6;
=======
const SAME_LENGTH: f64 = 1e-6;
/// How near another finger point, in LDU, a mirrored one repeats it (PNT-1a).
const REPEATS_WITHIN: f64 = 2.0;
/// How far the cosine between two axes may be from 1 and still count as along the same line: less than
/// a degree.
const SAME_LINE: f64 = 1e-4;
>>>>>>> replace
<<<<<<< find
    pub values: BTreeMap<String, String>,
=======
    pub values: BTreeMap<String, String>,
    /// Whether it is a finger point that gives no `mirror` value and came through a mirrored reference
    /// on its way (PNT-1), so that it gives way to another at its place (PNT-1a).
    mirrored_finger: bool,
>>>>>>> replace
<<<<<<< find
        }
        let out = Arc::new(out);
=======
        }
        drop_repeats(&mut out);
        let out = Arc::new(out);
>>>>>>> replace
<<<<<<< find
                    values: values.clone(),
=======
                    values: values.clone(),
                    mirrored_finger: false,
>>>>>>> replace
<<<<<<< find
/// `cyl` point that gives none, and `none` for any other. Through a reference that scales the point's
=======
/// `cyl` or `fgr` point that gives none, and `none` for any other. LDCad's documentation gives `none`
/// for `fgr` too, but a mirrored row of fingers is still a row of fingers (PNT-1). Through a
/// reference that scales the point's
>>>>>>> replace
<<<<<<< find
    if determinant(rotation) < 0.0 {
        let default = if point.kind == "cyl" { "cor" } else { "none" };
=======
    let mirrored = determinant(rotation) < 0.0;
    if mirrored {
        let default = if matches!(point.kind.as_str(), "cyl" | "fgr") {
            "cor"
        } else {
            "none"
        };
>>>>>>> replace
<<<<<<< find
        values: point.values.clone(),
    })
}
=======
        values: point.values.clone(),
        mirrored_finger: point.mirrored_finger
            || (mirrored && point.kind == "fgr" && !point.values.contains_key("mirror")),
    })
}

/// Leaves out each finger point kept by PNT-1 that repeats one the file has in another way: one within
/// `REPEATS_WITHIN` of it whose y axis runs along the same line (PNT-1a).
fn drop_repeats(points: &mut Vec<Connection>) {
    let others: Vec<(Point, Point)> = points
        .iter()
        .filter(|point| point.kind == "fgr" && !point.mirrored_finger)
        .map(|point| (point.position, y_axis(&point.orientation)))
        .collect();
    points.retain(|point| {
        !point.mirrored_finger
            || !others.iter().any(|(position, axis)| {
                let apart = [0, 1, 2].map(|at| position[at] - point.position[at]);
                dot(&apart, &apart).sqrt() <= REPEATS_WITHIN
                    && dot(axis, &y_axis(&point.orientation)).abs() >= 1.0 - SAME_LINE
            })
    });
}

/// The direction of a matrix's y axis, of length 1.
fn y_axis(matrix: &Matrix) -> Point {
    let length = lengths(matrix)[1];
    [matrix[1], matrix[4], matrix[7]].map(|value| value / length)
}

fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test inherit`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add src/connections/inherit.rs tests/inherit.rs
git commit -m "fix(connections): keep a hinge's fingers through a mirrored reference"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 2: Read points placed by hand, and settle them against a build's sources

**Implements:** PNT-2, PNT-3, PNT-4

**Test:** `cargo test --locked --test by_hand --test compare`

**Files:**
- Create: `src/connections/by_hand.rs`
- Modify: `src/connections.rs`, `src/connections/inherit.rs`, `src/connections/convert.rs`, `src/references/files.rs`, `src/main.rs`, `.cspell/brick-part-data.txt`
- Test: `tests/by_hand.rs`, `tests/compare.rs`

**Interfaces:**
- Consumes: `references::files::{changed, checksums, reached}`, `Inheritance` from Task 1.
- Produces: `by_hand::{JointKind, Points, Entry, Without, Sources, Report, Settled}`, `by_hand::{read_points, read_sources, settle, record}`, `Connection::by_hand(&Written)`, `Inheritance::with_added(BTreeMap<String, Vec<Connection>>)`, the field `added` on `Connection` and `Written`, and the command `by-hand record --ldraw <ldraw> [--by-hand <folder>] [--part <name>]...`.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/by_hand.rs
//! PNT-2 to PNT-4: points placed by hand join a part's own, give way by kind to the Shadow Library's,
//! and are listed when a file of the part changed or the part is no longer converted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::connections::by_hand::{
    JointKind, POINTS_FILE, Points, Report, SOURCES_FILE, Settled, read_points, read_sources, record, settle,
};
use brick_part_data::connections::convert::unique;
use brick_part_data::connections::inherit::Inheritance;
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn finger() -> Value {
    json!({ "type": "fgr", "position": [0.0, 2.0, 0.0], "orientation": IDENTITY,
            "values": { "genderofs": "M", "mirror": "cor", "seq": "8" } })
}

fn ball() -> Value {
    json!({ "type": "gen", "position": [0.0, 9.0, 0.0], "orientation": IDENTITY,
            "values": { "bounding": "sph 8", "gender": "M", "mirror": "cor" } })
}

/// In `dir`, an LDraw library of a hinge made from a sub-part and an assembly that holds the hinge
/// mirrored, a Shadow Library that gives the hinge `shadow`, and a folder that gives it a finger and a
/// ball by hand, with its files recorded.
fn sources(dir: &Path, shadow: &str) {
    let points = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), ball()] } ],
                         "without": [ { "part": "block", "kind": "finger", "why": "It has none." } ] });
    write_files(
        dir,
        &[
            (
                "ldraw/parts/hinge.dat",
                "0 Hinge\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 s/sub.dat\n",
            ),
            ("ldraw/parts/s/sub.dat", "0 ~Sub\n"),
            (
                "ldraw/parts/assembly.dat",
                "0 Assembly\n1 16 5 0 0 -1 0 0 0 1 0 0 0 1 hinge.dat\n",
            ),
            ("shadow/parts/hinge.dat", shadow),
            ("by-hand/points.json", &points.to_string()),
        ],
    );
    record(&ldraw(dir), &dir.join("by-hand"), &["hinge".to_owned()]).unwrap();
}

fn ldraw(dir: &Path) -> Library {
    Library::open(&dir.join("ldraw")).unwrap()
}

fn settled(dir: &Path, converted: &[&str]) -> anyhow::Result<Settled> {
    let folder = dir.join("by-hand");
    let converted: BTreeSet<String> = converted.iter().map(|key| (*key).to_owned()).collect();
    settle(
        &read_points(&folder)?,
        &read_sources(&folder)?,
        &ldraw(dir),
        &Library::open(&dir.join("shadow")).unwrap(),
        &converted,
    )
}

fn parts(files: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    files
        .iter()
        .map(|(part, files)| {
            (
                (*part).to_owned(),
                files.iter().map(|file| (*file).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn adds_the_points_to_the_part_and_to_what_uses_it() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 !LDCAD SNAP_CYL [pos=0 0 0]\n");
    let settled = settled(dir.path(), &["hinge.dat", "assembly.dat"]).unwrap();
    assert_eq!(
        settled.report,
        Report {
            given: vec!["hinge".to_owned()],
            ..Report::default()
        }
    );
    let (library, shadow) = (ldraw(dir.path()), Library::open(&dir.path().join("shadow")).unwrap());
    let inheritance = Inheritance::new(&library, &shadow).with_added(settled.points);
    let written = |key: &str| serde_json::to_value(unique(&inheritance.points(key).unwrap())).unwrap();
    let mut added = [finger(), ball()];
    for point in &mut added {
        point["added"] = true.into();
    }
    let hinge = written("hinge.dat");
    assert_eq!(hinge[0]["type"], "cyl");
    assert!(hinge[0].get("added").is_none(), "{hinge}");
    assert_eq!(hinge[1], added[0]);
    assert_eq!(hinge[2], added[1]);
    // Kept through the mirrored reference, and still marked.
    let assembly = written("assembly.dat");
    assert_eq!(assembly.as_array().unwrap().len(), 3);
    assert_eq!(assembly[2]["position"], json!([5.0, 9.0, 0.0]));
    assert_eq!(assembly[2]["added"], true);
}

#[test]
fn gives_way_by_kind_to_the_shadow_library() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 !LDCAD SNAP_FGR [pos=0 2.5 0] [seq=8]\n");
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(
        settled.report.unneeded,
        [("hinge".to_owned(), [JointKind::Finger].into())].into()
    );
    assert_eq!(settled.report.given, ["hinge"]);
    let added: Vec<&str> = settled.points["hinge.dat"]
        .iter()
        .map(|point| point.kind.as_str())
        .collect();
    assert_eq!(added, ["gen"]);
}

#[test]
fn adds_nothing_when_the_shadow_library_gives_every_kind() {
    let dir = tempfile::tempdir().unwrap();
    sources(
        dir.path(),
        "0 !LDCAD SNAP_FGR [seq=8]\n0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    );
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(
        settled.report.unneeded["hinge"],
        [JointKind::Finger, JointKind::Ball].into()
    );
    assert!(settled.report.given.is_empty() && settled.points.is_empty());
}

#[test]
fn still_adds_stale_points_and_lists_the_files_that_changed() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    write_files(dir.path(), &[("ldraw/parts/s/sub.dat", "0 ~Sub, moved\n")]);
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(settled.report.stale, parts(&[("hinge", &["s/sub.dat"])]));
    assert_eq!(settled.points["hinge.dat"].len(), 2);
}

#[test]
fn leaves_out_the_points_of_a_part_lost_to_a_changed_file() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    fs::remove_file(dir.path().join("ldraw/parts/hinge.dat")).unwrap();
    let settled = settled(dir.path(), &["assembly.dat"]).unwrap();
    assert_eq!(settled.report.lost, parts(&[("hinge", &["hinge.dat"])]));
    assert!(settled.report.given.is_empty() && settled.points.is_empty());
}

#[test]
fn fails_on_a_part_not_converted_whose_files_are_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    let error = format!("{:#}", settled(dir.path(), &["assembly.dat"]).unwrap_err());
    assert_eq!(
        error,
        "hinge has points by hand, but is not converted, and none of its files changed: the entry is wrong"
    );
}

#[test]
fn fails_on_a_part_whose_files_were_never_recorded() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    write_files(dir.path(), &[("by-hand/sources.json", "{}")]);
    let error = format!("{:#}", settled(dir.path(), &["hinge.dat"]).unwrap_err());
    assert_eq!(
        error,
        "hinge has points by hand, but sources.json lacks its files: run `by-hand record --part hinge`"
    );
}

#[test]
fn records_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    let folder = dir.path().join("by-hand");
    let mut sources = read_sources(&folder).unwrap();
    assert_eq!(sources["hinge"].keys().collect::<Vec<_>>(), ["hinge.dat", "s/sub.dat"]);
    sources.insert("other".to_owned(), BTreeMap::new());
    fs::write(folder.join(SOURCES_FILE), serde_json::to_string(&sources).unwrap()).unwrap();
    record(&ldraw(dir.path()), &folder, &["hinge".to_owned()]).unwrap();
    assert_eq!(read_sources(&folder).unwrap(), sources);
    let error = format!(
        "{:#}",
        record(&ldraw(dir.path()), &folder, &["other".to_owned()]).unwrap_err()
    );
    assert!(error.starts_with("other has no points in "), "{error}");
}

#[test]
fn refuses_a_part_named_twice_and_a_point_that_is_no_joint() {
    let dir = tempfile::tempdir().unwrap();
    let mut stud = ball();
    stud["values"] = json!({ "bounding": "box 8 8 8" });
    let entry = |points: &[Value]| json!({ "part": "hinge", "note": "Measured.", "points": points });
    for (parts, wrong) in [
        (vec![entry(&[finger()]), entry(&[ball()])], "names hinge twice"),
        (
            vec![entry(&[finger(), stud])],
            "point 1 of hinge is neither a finger nor a ball",
        ),
    ] {
        let text = json!({ "parts": parts, "without": [] }).to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        let error = format!("{:#}", read_points(dir.path()).unwrap_err());
        assert!(error.ends_with(wrong), "{error}");
    }
    let empty: Points = serde_json::from_value(json!({ "parts": [], "without": [] })).unwrap();
    assert_eq!(empty, Points::default());
}
```

`Written` gains a field, so the test that builds one by hand gives it:

```rust edit path=tests/compare.rs
<<<<<<< find
            .collect(),
=======
            .collect(),
        added: false,
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test by_hand --test compare`
Expected: FAIL: unresolved import `brick_part_data::connections::by_hand`, and `Written` has no field named `added`.

- [ ] **Step 3: Write the module**

```rust path=src/connections/by_hand.rs
//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, committed to
//! this repository, each part's with the SHA-256 of every LDraw file it is made from (PNT-2). The
//! Shadow Library's own points come first: an entry gives way to them, by kind (PNT-4).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::inherit::{Connection, Inheritance};
use crate::ldraw::library::Library;
use crate::references::files::{changed, checksums, reached};

/// The file, inside the folder of what is set by hand, that holds the points.
pub const POINTS_FILE: &str = "points.json";
/// The file beside it that keeps the SHA-256 of each part's LDraw files, as `by-hand record` writes it.
pub const SOURCES_FILE: &str = "sources.json";

/// A kind of joint a connection point is one half of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointKind {
    /// A hinge's fingers.
    Finger,
    /// A ball or its socket.
    Ball,
}

impl JointKind {
    /// The joint a point of type `kind` with `values` is half of, when it is half of one: a finger for
    /// `fgr`, and a ball for a `gen` point bounded by a sphere.
    #[must_use]
    pub fn of(kind: &str, values: &BTreeMap<String, String>) -> Option<Self> {
        let sphere = || {
            values
                .get("bounding")
                .is_some_and(|bounding| bounding.to_ascii_lowercase().starts_with("sph"))
        };
        match kind {
            "fgr" => Some(Self::Finger),
            "gen" if sphere() => Some(Self::Ball),
            _ => None,
        }
    }
}

/// The points placed by hand, and the parts looked at and given none.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Points {
    /// The parts given points.
    pub parts: Vec<Entry>,
    /// The parts that proved to have no such joint (PNT-2a).
    pub without: Vec<Without>,
}

/// One part's points.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The part's name, as the index gives it.
    pub part: String,
    /// How the points were placed.
    pub note: String,
    /// The points, as a connection file holds them.
    pub points: Vec<Written>,
}

/// A part that proved to have no joint of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Without {
    /// The part's name.
    pub part: String,
    /// The kind of joint it does not have.
    pub kind: JointKind,
    /// Why it has none.
    pub why: String,
}

/// The SHA-256 of every LDraw file each part is made from, by part, then by key.
pub type Sources = BTreeMap<String, BTreeMap<String, String>>;

/// What became of the points placed by hand in a build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// The parts given points by hand.
    pub given: Vec<String>,
    /// Of those, the ones whose files have changed since the points were placed, with those files.
    pub stale: BTreeMap<String, Vec<String>>,
    /// The parts no longer converted, whose points are left out, with their files that changed.
    pub lost: BTreeMap<String, Vec<String>>,
    /// The parts the Shadow Library now gives points of its own, with the kinds no longer needed.
    pub unneeded: BTreeMap<String, BTreeSet<JointKind>>,
}

/// The points a build adds, by the key of the part's file, and what became of the rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settled {
    /// The points to add to each file's own.
    pub points: BTreeMap<String, Vec<Connection>>,
    /// What became of each entry.
    pub report: Report,
}

/// Reads the points placed by hand in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read, names a part twice, or holds a point that is neither a finger
/// nor a ball.
pub fn read_points(folder: &Path) -> Result<Points> {
    let path = folder.join(POINTS_FILE);
    let points: Points = read_json(&path)?;
    let mut seen = BTreeSet::new();
    for entry in &points.parts {
        if !seen.insert(&entry.part) {
            bail!("{} names {} twice", path.display(), entry.part);
        }
        for (at, point) in entry.points.iter().enumerate() {
            if JointKind::of(&point.kind, &point.values).is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger nor a ball",
                    path.display(),
                    entry.part
                );
            }
        }
    }
    Ok(points)
}

/// Reads the SHA-256s kept in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold them.
pub fn read_sources(folder: &Path) -> Result<Sources> {
    read_json(&folder.join(SOURCES_FILE))
}

/// Says which of `points` a build that converts the files under the keys `converted` adds, and what
/// became of the others (PNT-4). `sources` gives the files each part was made from when its points were
/// placed.
///
/// # Errors
///
/// Fails when a part has no files in `sources`, when one is not converted though its files are
/// unchanged, or when a file cannot be read.
pub fn settle(
    points: &Points,
    sources: &Sources,
    library: &Library,
    shadow: &Library,
    converted: &BTreeSet<String>,
) -> Result<Settled> {
    let shadow_only = Inheritance::new(library, shadow);
    let mut settled = Settled::default();
    for entry in &points.parts {
        let part = &entry.part;
        let key = format!("{part}.dat");
        let Some(files) = sources.get(part) else {
            bail!("{part} has points by hand, but {SOURCES_FILE} lacks its files: run `by-hand record --part {part}`");
        };
        let changes = changed(files.iter().map(|(key, sha)| (key, Some(sha))), library, "")?;
        if !converted.contains(&key) {
            if changes.is_empty() {
                bail!(
                    "{part} has points by hand, but is not converted, and none of its files changed: the entry is wrong"
                );
            }
            settled.report.lost.insert(part.clone(), changes);
            continue;
        }
        // A part whose own points do not gather fails later, with the reason, whatever is added to it.
        let own: BTreeSet<JointKind> = shadow_only
            .points(&key)
            .iter()
            .flat_map(|points| points.iter())
            .filter_map(|point| JointKind::of(&point.kind, &point.values))
            .collect();
        let mut unneeded = BTreeSet::new();
        let mut added = Vec::new();
        for point in &entry.points {
            match JointKind::of(&point.kind, &point.values) {
                Some(kind) if own.contains(&kind) => {
                    unneeded.insert(kind);
                }
                _ => added.push(Connection::by_hand(point)),
            }
        }
        if !unneeded.is_empty() {
            settled.report.unneeded.insert(part.clone(), unneeded);
        }
        if added.is_empty() {
            continue;
        }
        settled.points.insert(key, added);
        settled.report.given.push(part.clone());
        if !changes.is_empty() {
            settled.report.stale.insert(part.clone(), changes);
        }
    }
    Ok(settled)
}

/// Keeps, in `folder`, the SHA-256 of every LDraw file each of `parts` is made from now, once their
/// points have been looked at. The other parts' stay as they are.
///
/// # Errors
///
/// Fails when a part has no points in `folder`, a file it is made from is missing or does not parse, or
/// a file cannot be read or written.
pub fn record(library: &Library, folder: &Path, parts: &[String]) -> Result<()> {
    let points = read_points(folder)?;
    let path = folder.join(SOURCES_FILE);
    let mut sources = if path.exists() {
        read_sources(folder)?
    } else {
        Sources::new()
    };
    for part in parts {
        if !points.parts.iter().any(|entry| entry.part == *part) {
            bail!("{part} has no points in {}", folder.join(POINTS_FILE).display());
        }
        let files = checksums(library, &reached(library, &format!("{part}.dat"))?)?;
        let files = files.into_iter().filter_map(|(key, sha)| Some((key, sha?))).collect();
        sources.insert(part.clone(), files);
    }
    // One part a line, so a change to one shows as one line.
    let lines: Vec<String> = sources
        .iter()
        .map(|(part, files)| {
            Ok(format!(
                "  {}: {}",
                serde_json::to_string(part)?,
                serde_json::to_string(files)?
            ))
        })
        .collect::<Result<_>>()?;
    fs::write(&path, format!("{{\n{}\n}}\n", lines.join(",\n"))).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

```rust edit path=src/connections.rs
<<<<<<< find
//! the part references, checked against its shape and written apart from the shapes (OUT-4, OUT-7,
//! OUT-2a, CHK-4, CHK-4a).

pub mod check;
=======
//! the part references, and those placed by hand where it has none, checked against its shape and
//! written apart from the shapes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-2).

pub mod by_hand;
pub mod check;
>>>>>>> replace
```

```rust edit path=src/references/files.rs
<<<<<<< find
fn changed<'a>(
=======
pub(crate) fn changed<'a>(
>>>>>>> replace
```

- [ ] **Step 4: Let the inheritance add points, and mark them in the file**

```rust edit path=src/connections/inherit.rs
<<<<<<< find

use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
=======

use crate::connections::convert::Written;
use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
>>>>>>> replace
<<<<<<< find
    pub values: BTreeMap<String, String>,
=======
    pub values: BTreeMap<String, String>,
    /// Whether it was placed by hand, where the Shadow Library has none (PNT-3).
    pub added: bool,
>>>>>>> replace
<<<<<<< find
    mirrored_finger: bool,
=======
    mirrored_finger: bool,
}

impl Connection {
    /// A point placed by hand, as its file holds it.
    #[must_use]
    pub fn by_hand(point: &Written) -> Self {
        Self {
            kind: point.kind.clone(),
            position: point.position,
            orientation: point.orientation,
            values: point.values.clone(),
            added: true,
            mirrored_finger: false,
        }
    }
>>>>>>> replace
<<<<<<< find
    shadow: &'a Library,
=======
    shadow: &'a Library,
    added: BTreeMap<String, Vec<Connection>>,
>>>>>>> replace
<<<<<<< find
            shadow,
            cache: RwLock::new(HashMap::new()),
        }
    }
=======
            shadow,
            added: BTreeMap::new(),
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Also gives each file under a key of `added` those points, after its own Shadow Library file's, so
    /// a file that references it inherits them too (PNT-3).
    #[must_use]
    pub fn with_added(mut self, added: BTreeMap<String, Vec<Connection>>) -> Self {
        self.added = added;
        self
    }
>>>>>>> replace
<<<<<<< find
        }
        drop_repeats(&mut out);
=======
        }
        out.extend(self.added.get(key).into_iter().flatten().cloned());
        drop_repeats(&mut out);
>>>>>>> replace
<<<<<<< find
                    values: values.clone(),
=======
                    values: values.clone(),
                    added: false,
>>>>>>> replace
<<<<<<< find
        values: point.values.clone(),
        mirrored_finger: point.mirrored_finger
=======
        values: point.values.clone(),
        added: point.added,
        mirrored_finger: point.mirrored_finger
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
    pub values: BTreeMap<String, String>,
=======
    pub values: BTreeMap<String, String>,
    /// Whether it was placed by hand, where the Shadow Library has none; left out when it was not
    /// (PNT-3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
>>>>>>> replace
<<<<<<< find
            values: point.values.clone(),
=======
            values: point.values.clone(),
            added: point.added,
>>>>>>> replace
```

- [ ] **Step 5: Add the command that keeps the checksums**

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::{overlap, prints, results, review};
=======
use brick_part_data::checks::{overlap, prints, results, review};
use brick_part_data::connections::by_hand;
>>>>>>> replace
<<<<<<< find
    References(ReferencesCommand),
=======
    References(ReferencesCommand),
    /// Keep up what is set by hand.
    #[command(subcommand)]
    ByHand(ByHandCommand),
>>>>>>> replace
<<<<<<< find
    out: PathBuf,
}
=======
    out: PathBuf,
}

#[derive(Subcommand)]
enum ByHandCommand {
    /// Keep the SHA-256 of every LDraw file a part is made from now, once its points have been looked
    /// at, so a later build can tell when one changes.
    Record {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder of what is set by hand.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// A part whose files to keep, by name, such as 44568; repeat for more. Every part given points
        /// when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}
>>>>>>> replace
<<<<<<< find
        Command::References(command) => references(command),
=======
        Command::References(command) => references(command),
        Command::ByHand(command) => by_hand_files(command),
>>>>>>> replace
<<<<<<< find

/// Why the build fails when the overlap check does (RUN-2).
=======

/// The committed folder of what is set by hand.
const BY_HAND: &str = "by-hand";
/// Why the build fails when the overlap check does (RUN-2).
>>>>>>> replace
<<<<<<< find
        report.outliers.len()
    );
    Ok(())
=======
        report.outliers.len()
    );
    Ok(())
}

fn by_hand_files(command: ByHandCommand) -> Result<()> {
    match command {
        ByHandCommand::Record { ldraw, by_hand, parts } => {
            let parts = if parts.is_empty() {
                by_hand::read_points(&by_hand)?
                    .parts
                    .into_iter()
                    .map(|entry| entry.part)
                    .collect()
            } else {
                parts
            };
            by_hand::record(&Library::open(&ldraw)?, &by_hand, &parts)?;
            println!("kept the files of {} parts", parts.len());
        }
    }
    Ok(())
>>>>>>> replace
```

`genderofs` is a value name of LDCad's, used in the tests and the points file:

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
flate
=======
flate
genderofs
>>>>>>> replace
```

- [ ] **Step 6: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test by_hand --test compare`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 7: Format, check and commit**

```sh
yak stack format && yak stack check
git add .cspell/brick-part-data.txt src/connections.rs src/connections/by_hand.rs src/connections/convert.rs \
  src/connections/inherit.rs src/main.rs src/references/files.rs tests/by_hand.rs tests/compare.rs
git commit -m "feat(connections): read points placed by hand"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 3: The points of the 30 parts

**Implements:** PNT-2, PNT-2a, PNT-3

**Test:** `cargo test --locked --test by_hand_points`

**Files:**
- Create: `by-hand/points.json`, `by-hand/README.md`, and, by command, `by-hand/sources.json`
- Modify: `cspell.json`
- Test: `tests/by_hand_points.rs`

**Interfaces:**
- Consumes: `by_hand::{read_points, read_sources, JointKind, Entry}` and the `by-hand record` command (Task 2).
- Produces: the folder `by-hand/`, which Task 4's commands read by default.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/by_hand_points.rs
//! PNT-2, PNT-2a and PNT-3: the committed points placed by hand cover the parts the spec lists, each
//! with a note, with values that pair with its mates and pass a mirrored reference, and with the files
//! it was made from.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use brick_part_data::connections::by_hand::{Entry, JointKind, read_points, read_sources};

const FINGERS: [&str; 7] = ["44568", "50337", "51482", "53923", "65132", "65133", "95120"];
const BALLS: [&str; 24] = [
    "100943", "2578a", "30395", "32476", "3779", "41668", "47297", "47972", "50922", "51482", "60176", "61053",
    "61054", "62386", "67695", "67696", "90605", "90607", "90608", "90613", "90615", "90616", "90634", "93571",
];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("by-hand")
}

fn with(parts: &[Entry], kind: JointKind) -> BTreeSet<&str> {
    parts
        .iter()
        .filter(|entry| {
            entry
                .points
                .iter()
                .any(|point| JointKind::of(&point.kind, &point.values) == Some(kind))
        })
        .map(|entry| entry.part.as_str())
        .collect()
}

#[test]
fn every_part_the_spec_lists_has_its_points() {
    let points = read_points(&folder()).unwrap();
    assert_eq!(with(&points.parts, JointKind::Finger), FINGERS.into());
    assert_eq!(with(&points.parts, JointKind::Ball), BALLS.into());
    assert_eq!(points.without.len(), 1);
    assert_eq!(points.without[0].part, "19086");
}

#[test]
fn every_point_has_the_values_its_mates_pair_by() {
    for entry in read_points(&folder()).unwrap().parts {
        assert!(!entry.note.is_empty(), "{}", entry.part);
        for point in &entry.points {
            let value = |name: &str| point.values.get(name).map(String::as_str);
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if point.kind == "fgr" {
                assert_eq!(value("group"), Some("lckHng"), "{}", entry.part);
                assert_eq!(value("genderofs"), Some("M"), "{}", entry.part);
                assert!(matches!(value("seq"), Some("8" | "4.5 8 4.5")), "{}", entry.part);
            } else {
                assert_eq!(value("placement"), Some("free"), "{}", entry.part);
                assert!(matches!(value("gender"), Some("M" | "F")), "{}", entry.part);
                let sizes = (value("bounding"), value("group"));
                assert!(
                    matches!(sizes, (Some("sph 8"), None) | (Some("sph 12.7"), Some("techBallJnt"))),
                    "{}: {sizes:?}",
                    entry.part
                );
            }
        }
    }
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
    let points = read_points(&folder()).unwrap();
    let sources = read_sources(&folder()).unwrap();
    let parts: BTreeSet<&str> = points.parts.iter().map(|entry| entry.part.as_str()).collect();
    assert_eq!(sources.keys().map(String::as_str).collect::<BTreeSet<_>>(), parts);
    for (part, files) in &sources {
        assert!(files.contains_key(&format!("{part}.dat")), "{part}");
        assert!(files.values().all(|sha| sha.len() == 64), "{part}");
    }
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test by_hand_points`
Expected: FAIL: reading `by-hand/points.json`: no such file.

- [ ] **Step 3: Write the points and what the folder is**

```json path=by-hand/points.json
{
  "parts": [
    {
      "part": "100943",
      "note": "Each at the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [0.0, -40.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 40.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "2578a",
      "note": "Midway between the two plates that grip the ball, on the line of their holes.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "F", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "30395",
      "note": "At the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "32476",
      "note": "At the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "3779",
      "note": "Where a ball of radius 8 touches the back rib, the floor and both walls.",
      "points": [
        {"type": "gen", "position": [20.0, -12.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "F", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "41668",
      "note": "Where a ball fits its socket best, at the origin as the Shadow Library places that of 32475.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "44568",
      "note": "On the fingers of clh6c.dat, as the Shadow Library places the one of 44567b.",
      "points": [
        {"type": "fgr", "position": [-20.0, 2.0, -20.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}},
        {"type": "fgr", "position": [20.0, 2.0, -20.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
    },
    {
      "part": "47297",
      "note": "Each at the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "47972",
      "note": "At the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [-30.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "50337",
      "note": "On the fingers of clh10.dat, as the Shadow Library places those of 54672; their widths measured.",
      "points": [
        {"type": "fgr", "position": [-20.0, 2.0, 30.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}},
        {"type": "fgr", "position": [20.0, 2.0, 30.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}}
      ]
    },
    {
      "part": "50922",
      "note": "At the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "51482",
      "note": "Both as the Shadow Library places those of 30396, the same hinge with 9 teeth instead of 7.",
      "points": [
        {"type": "fgr", "position": [0.0, 0.0, -20.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}},
        {"type": "gen", "position": [0.0, 0.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "F", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "53923",
      "note": "On the finger of clh15.dat, whose sides are 4 LDU from its middle.",
      "points": [
        {"type": "fgr", "position": [0.0, 0.0, -10.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
    },
    {
      "part": "60176",
      "note": "Where a ball fits its socket best, the same fit as the Shadow Library gives 32174.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "61053",
      "note": "Where a ball fits each socket best, the same fit as the Shadow Library gives 32174.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "61054",
      "note": "Where a ball fits each socket best, the same fit as the Shadow Library gives 32174.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "62386",
      "note": "Where a ball fits its socket best, at the origin as the Shadow Library places that of 32475.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "65132",
      "note": "On the fingers of clh7.dat, 4 LDU out from it as on clh10.dat; their widths measured.",
      "points": [
        {"type": "fgr", "position": [-50.0, -80.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}},
        {"type": "fgr", "position": [-50.0, -40.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}},
        {"type": "fgr", "position": [50.0, -80.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}},
        {"type": "fgr", "position": [50.0, -40.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "4.5 8 4.5"}}
      ]
    },
    {
      "part": "65133",
      "note": "On the fingers of clh6c.dat, as the Shadow Library places the one of 44567b.",
      "points": [
        {"type": "fgr", "position": [-20.0, 2.0, 50.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}},
        {"type": "fgr", "position": [20.0, 2.0, 50.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
    },
    {
      "part": "67695",
      "note": "Where a ball fits its socket best, the same fit as the Shadow Library gives 32174.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "67696",
      "note": "Where a ball fits its socket best, as the Shadow Library places that of 62712.",
      "points": [
        {"type": "gen", "position": [40.0, 10.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90605",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90607",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90608",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, -10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90613",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90615",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90616",
      "note": "The balls at the centers of the spheres its shape draws; the socket where a ball fits best, as the Shadow Library places that of 90617.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, -10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [0.0, 0.0, 50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "90634",
      "note": "Each at the center of the sphere its shape draws.",
      "points": [
        {"type": "gen", "position": [-30.0, 0.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [-30.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}},
        {"type": "gen", "position": [-30.0, 0.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "M", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "93571",
      "note": "Where a ball fits its socket best, the same fit as the Shadow Library gives 32174.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "95120",
      "note": "As the Shadow Library places those of 44822, whose fingers have the same sides.",
      "points": [
        {"type": "fgr", "position": [-20.0, -6.0, 0.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}},
        {"type": "fgr", "position": [20.0, -6.0, 0.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
    }
  ],
  "without": [
    {
      "part": "19086",
      "kind": "finger",
      "why": "Its three fingers are beams with pin holes, and none turns on another part's fingers."
    }
  ]
}
```

````markdown path=by-hand/README.md
# Set by hand

What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges
  and the ball points of ball joints. Each entry under `parts` names a part, says in `note` how its
  points were placed, and gives them as a connection-point file holds them. `without` lists the parts
  looked at and given none, with why.
- `sources.json` keeps the SHA-256 of every LDraw file each of those parts was made from when its
  points were last looked at. A command writes it; don't edit it.

A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. They give `mirror` as `cor`, so a part that uses this one
mirrored keeps them.

## Upkeep

The build's output and its run report say what became of the entries:

- **No longer needed:** the Shadow Library now gives the part its own point of that kind, and the build
  uses that one. Remove the entry's points of that kind.
- **Stale:** an LDraw file of the part has changed. The build still adds the points, and the part is on
  the review page. Look at it there, correct the points if they are off, then keep its files as they
  are now:

  ```sh
  brick-part-data by-hand record --ldraw <ldraw> --part 44568
  ```

- **Lost:** the part is no longer converted, and its files have changed or gone, as when LDraw renames
  it. The build leaves the points out. Give the entry the part's new name, or remove it.

An entry for a part that is not converted, though none of its files changed, is a mistake, and fails
the build. To add a part, write its entry, then run the command above for it.

## License

The files in this folder are under CC BY-SA 4.0, https://creativecommons.org/licenses/by-sa/4.0/, the
license of the LDCad Shadow Library, https://github.com/RolandMelkert/LDCadShadowLibrary, whose
points they add to.
````

The checksums are not words to spell:

```json edit path=cspell.json
<<<<<<< find
    "docs/specs/2026-12-14-part-data-converter-design.md",
=======
    "docs/specs/2026-12-14-part-data-converter-design.md",
    "by-hand/sources.json",
>>>>>>> replace
```

- [ ] **Step 4: Keep the checksums of the files the parts are made from**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --dir <scratch>
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw
sha256sum by-hand/sources.json
```
Expected: the archive's SHA-256 is `5aa29ab0e89f8956922eb3ccee8bdc98b99c1b51f2766ca3419315b9ad210241`, as `sources/pins.json` has it; the command prints `kept the files of 30 parts`; and the file's SHA-256 is `90fb001ee728cc239d3a2c6619fcdf8b3436b8ae25a2df9e0df18415cf4ab50b`. Record the file as an amendment: "written by the command this task names, with the SHA-256 the plan gives".

- [ ] **Step 5: Run the tests to see them pass**

Run: `cargo test --locked --test by_hand_points`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add by-hand cspell.json tests/by_hand_points.rs
git commit -m "feat(connections): place the points 30 hinge and ball parts lack"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 4: Add the points in a build, and report them

**Implements:** PNT-2, PNT-3, PNT-4, FIL-4

**Test:** `cargo test --locked --test connections --test run_report --test sample --test credits --test build --test package`

**Files:**
- Modify: `src/connections/convert.rs`, `src/main.rs`, `src/checks/report.rs`, `src/checks/sample.rs`, `src/package/credits.rs`, `README.md`
- Test: `tests/connections.rs`, `tests/run_report.rs`, `tests/sample.rs`, `tests/credits.rs`, `tests/build.rs`, `tests/package.rs`

**Interfaces:**
- Consumes: `by_hand::{read_points, read_sources, settle, Report}` and `Inheritance::with_added` (Task 2), `by-hand/` (Task 3).
- Produces: `--by-hand <folder>` on `connections` and `build`, `by-hand` by default; `by_hand` in `connections.json` and the run report; `Candidates::{by_hand, by_hand_stale}` and `why::{BY_HAND, BY_HAND_STALE}`. `connections::convert::convert` takes the added points, and `write_list` the report.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/connections.rs
<<<<<<< find
//! OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a and RUN-2: the connections command writes every part's points
=======
//! OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-4 and RUN-2: the connections command writes every part's points
>>>>>>> replace
<<<<<<< find
            ("shadow/parts/3007.dat", "0 !LDCAD SNAP_CYL [pos=0 0]\n"),
=======
            ("shadow/parts/3007.dat", "0 !LDCAD SNAP_CYL [pos=0 0]\n"),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
>>>>>>> replace
<<<<<<< find
        .args(["--pins", &path("pins.json"), "--out", &path(out)])
=======
        .args([
            "--pins",
            &path("pins.json"),
            "--by-hand",
            &path("by-hand"),
            "--out",
            &path(out),
        ])
>>>>>>> replace
<<<<<<< find
        "3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n"
=======
        "0 parts given points by hand: 0 stale; 0 lost and 0 no longer needed\n\
         3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n"
>>>>>>> replace
<<<<<<< find
#[test]
fn converts_only_the_parts_named() {
=======
#[test]
fn adds_the_points_placed_by_hand_and_lists_what_became_of_them() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let finger = serde_json::json!({
        "type": "fgr", "position": [20.0, 12.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        "values": { "genderofs": "M", "mirror": "cor", "seq": "8" },
    });
    let entry = |part: &str| serde_json::json!({ "part": part, "note": "Measured.", "points": [finger] });
    let points = serde_json::json!({ "parts": [entry("3006"), entry("3999")], "without": [] });
    // 3999 is gone from the library, and 3006 changed since its files were recorded.
    let recorded = r#"{ "3006": { "3006.dat": "0" }, "3999": { "3999.dat": "0" } }"#;
    write_files(
        dir.path(),
        &[
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/sources.json", recorded),
        ],
    );
    // Naming another part does not make 3006 one the build does not convert.
    for extra in [&["--part", "3005"][..], &[]] {
        let output = run(dir.path(), "out", "2", extra);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("1 parts given points by hand: 1 stale; 1 lost and 0 no longer needed\n"),
            "{stdout}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("3006: points placed by hand, stale: files changed since: 3006.dat\n"),
            "{stderr}"
        );
        assert!(
            stderr.contains("3999: points placed by hand, lost: not converted, and files changed since: 3999.dat\n"),
            "{stderr}"
        );
    }
    let out = dir.path().join("out");
    let list: Value = serde_json::from_str(&fs::read_to_string(out.join("connections.json")).unwrap()).unwrap();
    assert_eq!(
        list["by_hand"],
        serde_json::json!({ "given": ["3006"], "stale": { "3006": ["3006.dat"] },
                            "lost": { "3999": ["3999.dat"] }, "unneeded": {} })
    );
    let file: Value = serde_json::from_str(&fs::read_to_string(out.join("connections/3006.json")).unwrap()).unwrap();
    assert_eq!(file["points"].as_array().unwrap().len(), 1);
    assert_eq!(file["points"][0]["added"], true);
}

#[test]
fn converts_only_the_parts_named() {
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
};
use brick_part_data::package::index::Previous;
=======
};
use brick_part_data::checks::sample::Candidates;
use brick_part_data::package::index::Previous;
>>>>>>> replace
<<<<<<< find
    let connections = json!({ "parts": [
=======
    let connections = json!({ "by_hand": { "given": ["3001"], "stale": { "3001": ["stud.dat"] },
                                           "lost": { "3998": ["3998.dat"] }, "unneeded": { "3999": ["ball"] } },
                              "parts": [
>>>>>>> replace
<<<<<<< find
    );
    assert_eq!(report.renames_left_out[0]["name"], "4000");
=======
    );
    assert_eq!(
        serde_json::to_value(&report).unwrap()["by_hand"],
        json!({ "given": ["3001"], "stale": { "3001": ["stud.dat"] }, "lost": { "3998": ["3998.dat"] },
                "unneeded": { "3999": ["ball"] } })
    );
    assert_eq!(report.renames_left_out[0]["name"], "4000");
>>>>>>> replace
<<<<<<< find
        ["3002"]
    );
}
=======
        ["3002"]
    );
}

#[test]
fn samples_points_placed_by_hand_when_new_or_changed_and_when_stale() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    let gather = || Candidates::gather(dir.path(), &report).unwrap();
    // Only its grid changed, so its points were looked at for the release before.
    assert_eq!(gather().by_hand, Vec::<String>::new());
    assert_eq!(gather().by_hand_stale, ["3001"]);
    for changes in [
        json!({ "previous": "1.0.0", "added": [], "changed": [ { "name": "3001", "outputs": ["connections"] } ] }),
        json!({ "previous": "1.0.0", "added": ["3001"], "changed": [] }),
        json!({ "previous": null, "added": [], "changed": [] }),
    ] {
        write_files(dir.path(), &[("changes.json", &changes.to_string())]);
        assert_eq!(gather().by_hand, ["3001"], "{changes}");
    }
}
>>>>>>> replace
```

```rust edit path=tests/sample.rs
<<<<<<< find
//! stale reference, 60 parts at random, up to 40 whose shape changed, up to 20 of each of the run
=======
//! stale reference, every one given new points by hand or whose points by hand are stale, 60 parts
//! at random, up to 40 whose shape changed, up to 20 of each of the run
>>>>>>> replace
<<<<<<< find
        stale: names("t", 30),
=======
        stale: names("t", 30),
        by_hand: names("h", 30),
        by_hand_stale: names("k", 30),
>>>>>>> replace
<<<<<<< find
    assert_eq!(with(&sample, why::STALE).len(), 30);
=======
    assert_eq!(with(&sample, why::STALE).len(), 30);
    assert_eq!(with(&sample, why::BY_HAND).len(), 30);
    assert_eq!(with(&sample, why::BY_HAND_STALE).len(), 30);
>>>>>>> replace
<<<<<<< find
    assert_eq!(sample.len(), 3 + 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED);
=======
    assert_eq!(sample.len(), 3 + 3 * 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED);
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
=======
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only, the points brick-part-data placed there by hand included.",
>>>>>>> replace
<<<<<<< find
        "- `connections/`: CC BY-SA 4.0",
=======
        "- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.",
        "A point with\n  `added` set to `true` was placed by hand by brick-part-data, where the LDCad Shadow Library has none",
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
/// references, no limit and a viewer.
=======
/// references, a ball point placed by hand on the 1x2, no limit and a viewer.
>>>>>>> replace
<<<<<<< find
            ("references/placements.json", r#"{ "pairs": [] }"#),
=======
            ("references/placements.json", r#"{ "pairs": [] }"#),
            (
                "by-hand/points.json",
                r#"{ "parts": [ { "part": "3004", "note": "A test.", "points": [
                     { "type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
                       "values": { "bounding": "sph 8", "gender": "M", "mirror": "cor" } } ] } ],
                     "without": [] }"#,
            ),
            (
                "by-hand/sources.json",
                &json!({ "3004": { "3004.dat": sha256_bytes(small.as_bytes()) } }).to_string(),
            ),
>>>>>>> replace
<<<<<<< find
    assert!(page.contains("\"name\":\"3004p01\""), "{page}");
=======
    assert!(page.contains("\"name\":\"3004p01\""), "{page}");
    assert!(page.contains("new points placed by hand"), "{page}");
>>>>>>> replace
<<<<<<< find
        json!({ "3003": "scg", "3004": "sg", "3004p01": ["p", "3004"], "3660": ["r", "3003"] })
=======
        json!({ "3003": "scg", "3004": "scg", "3004p01": ["p", "3004"], "3660": ["r", "3003"] })
>>>>>>> replace
<<<<<<< find
        json!({ "parts": 2, "shapes": 2, "connections": 1, "grids": 2 })
=======
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2 })
>>>>>>> replace
<<<<<<< find
    assert_eq!(report["failed"], json!([]));
=======
    assert_eq!(report["failed"], json!([]));
    assert_eq!(
        report["by_hand"],
        json!({ "given": ["3004"], "stale": {}, "lost": {}, "unneeded": {} })
    );
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
=======
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test connections --test run_report --test sample --test credits --test build --test package`
Expected: FAIL: `Candidates` has no field named `by_hand`.

- [ ] **Step 3: Add the points when they are gathered**

```rust edit path=src/connections/convert.rs
<<<<<<< find

use crate::connections::check::{OffPart, off_part};
=======

use crate::connections::by_hand::Report;
use crate::connections::check::{OffPart, off_part};
>>>>>>> replace
<<<<<<< find
/// the connections folder in `out`. `covers` is the last LDraw update the Shadow Library covers, as
/// (year, number). A part with no points is kept with the reason (RUN-2).
=======
/// the connections folder in `out`. `added` holds the points placed by hand, by the key of the file each
/// belongs to. `covers` is the last LDraw update the Shadow Library covers, as (year, number). A
/// part with no points is kept with the reason (RUN-2).
>>>>>>> replace
<<<<<<< find
    shadow: &Library,
=======
    shadow: &Library,
    added: BTreeMap<String, Vec<Connection>>,
>>>>>>> replace
<<<<<<< find
    let inheritance = Inheritance::new(library, shadow);
=======
    let inheritance = Inheritance::new(library, shadow).with_added(added);
>>>>>>> replace
<<<<<<< find
/// Writes the list of parts and their connection points as JSON.
=======
/// Writes the list of parts and their connection points, and what became of the points placed by hand,
/// `by_hand`, as JSON.
>>>>>>> replace
<<<<<<< find
pub fn write_list(parts: &[PartConnections], out: &Path) -> Result<()> {
=======
pub fn write_list(parts: &[PartConnections], by_hand: &Report, out: &Path) -> Result<()> {
>>>>>>> replace
<<<<<<< find
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
=======
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "by_hand": by_hand, "parts": parts }))?;
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
        pins: PathBuf,
        /// The folder to write the connection points and their list into.
=======
        pins: PathBuf,
        /// The folder of what is set by hand, which holds points the Shadow Library lacks.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// The folder to write the connection points and their list into.
>>>>>>> replace
<<<<<<< find
    references: PathBuf,
    /// The committed limits.
=======
    references: PathBuf,
    /// The folder of what is set by hand.
    #[arg(long, default_value = BY_HAND)]
    by_hand: PathBuf,
    /// The committed limits.
>>>>>>> replace
<<<<<<< find
            pins,
            out,
=======
            pins,
            by_hand,
            out,
>>>>>>> replace
<<<<<<< find
        } => connections(&ldraw, &shadow, &pins, &out, &parts, renames.as_deref()),
=======
        } => connections(&ldraw, &shadow, &pins, &by_hand, &out, &parts, renames.as_deref()),
>>>>>>> replace
<<<<<<< find
    connections(&ldraw, &shadow, &args.pins, &build, &[], Some(&renames_file))?;
=======
    connections(
        &ldraw,
        &shadow,
        &args.pins,
        &args.by_hand,
        &build,
        &[],
        Some(&renames_file),
    )?;
>>>>>>> replace
<<<<<<< find
    pins_file: &Path,
    out: &Path,
=======
    pins_file: &Path,
    by_hand: &Path,
    out: &Path,
>>>>>>> replace
<<<<<<< find
    let parts = connections_convert::convert(&library, &shadow, &keys, covers, out)?;
    connections_convert::write_list(&parts, out)?;
=======
    let converted: BTreeSet<String> = if names.is_empty() {
        keys.iter().cloned().collect()
    } else {
        selected(&library, &[], renames)?
            .into_iter()
            .map(|part| part.key)
            .collect()
    };
    let settled = by_hand::settle(
        &by_hand::read_points(by_hand)?,
        &by_hand::read_sources(by_hand)?,
        &library,
        &shadow,
        &converted,
    )?;
    print_by_hand(&settled.report);
    let parts = connections_convert::convert(&library, &shadow, settled.points, &keys, covers, out)?;
    connections_convert::write_list(&parts, &settled.report, out)?;
>>>>>>> replace
<<<<<<< find
         {updated} updated after the Shadow Library"
    );
    Ok(())
}

=======
         {updated} updated after the Shadow Library"
    );
    Ok(())
}

/// Says what became of the points placed by hand (PNT-4).
fn print_by_hand(report: &by_hand::Report) {
    for (part, files) in &report.stale {
        eprintln!(
            "{part}: points placed by hand, stale: files changed since: {}",
            files.join(", ")
        );
    }
    for (part, files) in &report.lost {
        eprintln!(
            "{part}: points placed by hand, lost: not converted, and files changed since: {}",
            files.join(", ")
        );
    }
    for part in report.unneeded.keys() {
        eprintln!("{part}: points placed by hand, no longer needed: the Shadow Library gives it its own");
    }
    println!(
        "{} parts given points by hand: {} stale; {} lost and {} no longer needed",
        report.given.len(),
        report.stale.len(),
        report.lost.len(),
        report.unneeded.len()
    );
}

>>>>>>> replace
```

- [ ] **Step 4: Report them, sample them, and say what `added` means**

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::checks::results::{self, Coverage};
=======
use crate::checks::results::{self, Coverage};
use crate::connections::by_hand;
>>>>>>> replace
<<<<<<< find
    pub updated_after_shadow: BTreeMap<String, String>,
=======
    pub updated_after_shadow: BTreeMap<String, String>,
    /// What became of the points placed by hand: the parts given them, and those stale, lost and no
    /// longer needed (PNT-4).
    pub by_hand: by_hand::Report,
>>>>>>> replace
<<<<<<< find

/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
=======

/// What became of the points placed by hand, as the connections list gives it.
#[derive(Deserialize)]
struct ConnectionsView {
    by_hand: by_hand::Report,
}

/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
>>>>>>> replace
<<<<<<< find
        updated_after_shadow: BTreeMap::new(),
=======
        updated_after_shadow: BTreeMap::new(),
        by_hand: read::<ConnectionsView>(&build.join(connections::LIST_FILE))?.by_hand,
>>>>>>> replace
```

```rust edit path=src/checks/sample.rs
<<<<<<< find
//! random; every part with a stale reference (CHK-2a); up to 20 each, at random, of the parts with a
=======
//! random; every part with a stale reference (CHK-2a), given points by hand that are new or changed since
//! the release before (VER-4), or whose points by hand are stale (PNT-4); up to 20 each, at random, of the parts with a
>>>>>>> replace
<<<<<<< find
    pub const STALE: &str = "a reference of it is stale";
=======
    pub const STALE: &str = "a reference of it is stale";
    /// The part was given points by hand, and its points changed since the release before (VER-4).
    pub const BY_HAND: &str = "new points placed by hand";
    /// A file of the part changed since its points were placed by hand (PNT-4).
    pub const BY_HAND_STALE: &str = "its points placed by hand are stale";
>>>>>>> replace
<<<<<<< find
    pub stale: Vec<String>,
=======
    pub stale: Vec<String>,
    /// The parts given points by hand whose points changed since the release before.
    pub by_hand: Vec<String>,
    /// The parts whose points placed by hand are stale.
    pub by_hand_stale: Vec<String>,
>>>>>>> replace
<<<<<<< find
struct ChangesView {
=======
struct ChangesView {
    previous: Option<String>,
    added: Vec<String>,
>>>>>>> replace
<<<<<<< find
        let off_part: BTreeSet<String> = report.points_off_part.iter().map(|off| off.part.clone()).collect();
=======
        let off_part: BTreeSet<String> = report.points_off_part.iter().map(|off| off.part.clone()).collect();
        let new_points: BTreeSet<&str> = changes
            .changed
            .iter()
            .filter(|changed| changed.outputs.iter().any(|output| output == "connections"))
            .map(|changed| changed.name.as_str())
            .chain(changes.added.iter().map(String::as_str))
            .collect();
        let by_hand = report
            .by_hand
            .given
            .iter()
            .filter(|part| changes.previous.is_none() || new_points.contains(part.as_str()))
            .cloned()
            .collect();
>>>>>>> replace
<<<<<<< find
            stale: references.stale_parts().into_iter().map(str::to_owned).collect(),
=======
            stale: references.stale_parts().into_iter().map(str::to_owned).collect(),
            by_hand,
            by_hand_stale: report.by_hand.stale.keys().cloned().collect(),
>>>>>>> replace
<<<<<<< find
    let groups: [(&str, &[String], Option<usize>); 11] = [
=======
    let groups: [(&str, &[String], Option<usize>); 13] = [
>>>>>>> replace
<<<<<<< find
        (why::STALE, &candidates.stale, None),
=======
        (why::STALE, &candidates.stale, None),
        (why::BY_HAND, &candidates.by_hand, None),
        (why::BY_HAND_STALE, &candidates.by_hand_stale, None),
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
=======
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only, the \
         points brick-part-data placed there by hand included.",
>>>>>>> replace
<<<<<<< find
- `connections/<part>.json`: each part's connection points, in the part's coordinates.
=======
- `connections/<part>.json`: each part's connection points, in the part's coordinates. A point with
  `added` set to `true` was placed by hand by brick-part-data, where the LDCad Shadow Library has none;
  every other point is the Shadow Library's.
>>>>>>> replace
<<<<<<< find
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is.
=======
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
=======
came from, gathers their connection points from the LDCad Shadow Library and the few placed by hand in
`by-hand/`, fills each shape into a
>>>>>>> replace
<<<<<<< find
the Shadow Library was made, or why it has no points.
=======
the Shadow Library was made, or why it has no points. The command also adds the points in `by-hand/`,
which the Shadow Library lacks, or those in the folder `--by-hand` names. Each is marked `added` in its
part's file, and `<folder>/connections.json` says which parts were given them, and which entries are
stale, lost or no longer needed (see `by-hand/README.md`).
>>>>>>> replace
````

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test connections --test run_report --test sample --test credits --test build --test package`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add README.md src/checks/report.rs src/checks/sample.rs src/connections/convert.rs src/main.rs \
  src/package/credits.rs tests/build.rs tests/connections.rs tests/credits.rs tests/package.rs \
  tests/run_report.rs tests/sample.rs
git commit -m "feat(connections): add the points placed by hand to a release"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 5: A release built from the pinned sources has the points, and they sit where the joints are

**Implements:** PNT-1, PNT-1a, PNT-2, PNT-3, PNT-4, FIL-4

**Check:** Build release 2.0.1 from the kept sources of the current pins, with release 2.0.0 as the one before. The build passes. It prints `30 parts given points by hand: 0 stale; 0 lost and 0 no longer needed`, and says that 59 parts changed since 2.0.0. `changes.json` lists those 59 with `connections` as their only changed output, `4275b`, `4276b` and `30637` among them, and not `15680`, `15875`, `2698c01`, `92250` or `92818`. In `connections/44568.json`, two finger points have `added` set to `true`, and no point of `3001` does. The archive's readme says what `added` means. Then open `review.html`: each of the 30 parts is there with the reason "new points placed by hand", and its new markers sit on its hinge fingers or at the middle of its ball or socket. The owner looks over those 30; a marker that is off is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command (Task 4) on the pinned sources, and release 2.0.0's files.
- Produces: nothing; the owner's check.
