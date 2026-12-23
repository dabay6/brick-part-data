# Take fit points by hand, check them, and show their pairs: implementation plan

<!-- The spec's file name has the word in LDraw's spelling. -->
<!-- cspell:ignore tyres -->

**Goal:** `by-hand/points.json` takes the fit points of tires, wheels, glass and frames, a build checks them against LDraw's assemblies and shows them put together, and the release says how a reader joins them, tried the whole way through on the tires `44771` and `23799`, the glass `60602`, and their wheels and frame.

**Architecture:** A fit point placed by hand goes the way a ball point does today: `connections::by_hand` reads and settles it, and inheritance carries it into the parts that hold its part. A new module, `src/connections/fits.rs`, holds what is fit points' own: which points are ones, why one is refused, which are filled, and what the later steps need, which `connections.json` keeps under `fits`. A second one, `src/checks/fits.rs`, walks every file of the library's `parts/` with those points, compares each pair with where the assembly has it, and picks the pairs the review page draws; it writes `fits.json`, which the run report takes in whole.

**Spec:** docs/specs/2026-12-22-tyres-on-wheels-and-glass-in-frames-design.md

**Implements:** TIR-1, GLS-1, HAN-1 to HAN-6, FUL-1, FUL-2, CHE-1 to CHE-5, PAG-1 to PAG-3, REL-1 to REL-3

This is the first of the spec's two plans. The second places the rest of the tires, wheels, glass and frames, and carries TIR-2 to TIR-6, GLS-2 and GLS-3. No release is made between the two, since CHE-2's lists are to be empty in the first release that has these points, and the readme's list of what was left without one is complete only then.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- No point of the Shadow Library's, no tube point and no point placed by hand before this changes or moves. A point gains `filled` and nothing else (FUL-1).
- The numbers are the spec's: put together within 3 LDU, one axle line within 1 LDU, one seat within 15 LDU along it (FUL-1); out of place beyond 1 LDU along any axis or 1 degree (CHE-1).
- Nothing CHE-1 or CHE-2 finds fails a build. A fit point HAN-1 refuses, and a library group no point of the Shadow Library has (HAN-6), do.
- The format version stays 2 (REL-1). `connections/` and `by-hand/` stay under CC BY-SA 4.0.
- Every text from the sources goes into the page as text, never as HTML, and the page stays one file that loads nothing (CHK-9).
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **Four more kinds of joint:** `tire`, `wheel`, `glass` and `frame`, told by `bounding` and `gender`. HAN-3's rule by kind, and the `kind` of an entry under `without`, then work as they do for fingers and balls. A Shadow Library point with no `gender` counts as `M`, that library's own default.
- **`beside` belongs to an entry, and only its fit points mind it.** Absent, `null` and a name are three different things, so it is read as such.
- **Two directions count as square, and one as a unit long, within 1 in 1,000.** The spec gives no number; the points are typed as exact ones.
- **A fit point placed by hand is held only against its part's box in every part that gets it,** an assembly too. The Shadow Library's own are held against the surface, as before.
- **`connections.json` gains `fits`:** the library groups, the tires and glass under `without`, and each part's own fit points. `by_hand` there gains `only_fits`, the parts given fit points and no others, and `unlisted`, for CHE-2; both are left out when empty. A part's entry gains `filled`, left out when 0.
- **The check runs in `build` alone,** after the names' ends are known, since a print is taken for its plain part. It has no command of its own.
- **How a tire's wheel is found (TIR-2 item 1).** The nearest wheel's point along the tire's axle line; among the points of that seat, the one of the tire's own group, so that `6014a`'s wrong point does not win. When no wheel is on the axle, the nearest wheel of the tire's group is taken, so that a point typed off its axle is listed and not passed over. Glass is held against the nearest frame, and a frame's points within 3 LDU of it.
- **A print and a renamed file are not walked as assemblies:** each holds what the file it stands for holds.
- **The page says what an assembly shows for every pair,** those of the Shadow Library's own points too, but CHE-1 lists only pairs with a point placed by hand. A pair with one assembly that agrees and one that does not is said to be elsewhere, and names the latter.
- **The page's pairs are drawn as its joints are,** in the same group of the list, with one stop named "together". The tire or glass is see-through.
- **The page holds each shape a joint draws once,** under `joint_shapes`, by name, for the hinges and balls as well.
- **PAG-1's pair across two groups made one waits for the second plan,** which is where groups are made one. Here no group is.
- **The groups are `rim65_76`** (`44771` and `15038`), **`rim74_96`** (`23799`, `23800`, `37383` and `68577`) **and `glass60602`.** `44771` is in no assembly. Its inside, 64.86 LDU in radius and 76 wide, is that of the tire `23798`, which `15038c01` has on `15038` with its middle at z -3. `23798` itself waits for the second plan. The numbers were read from LDraw's files by script; the owner sees the pairs in Task 8.
- **`references remake` takes the points placed by hand,** from `--by-hand`, since a build's file holds them and CHE-5 holds four such parts by reference.
- **The checksums in `by-hand/sources.json` are written by `by-hand record`,** in Task 3, and not printed here. Task 3 records them as an amendment, "written by the command this task names".
- **The four reference files are made in Task 7 by a converter built from the committed work of Tasks 1 to 6,** as the tube points' four were. They are not printed here: each names the commit that made it. Task 7 records them as an amendment, "written by the command this task names".

## Review focus

- **No other point moved, on the real library.** The tests hold it on made-up files. Task 8 compares every connection file with release 2.0.3's: only a part with a new fit point may differ, and only by it and by `filled`.
- **A point typed in the wrong place.** `compares_every_assembly_with_where_the_points_put_its_tire` pins one beside the axle and one along it, in Task 4.
- **A pair of the Shadow Library's own points said to be in no assembly.** `does_not_check_a_pair_with_no_point_placed_by_hand` pins what the page says of it, in Task 5.
- **An assembly turned with rounded numbers.** Inheritance takes a direction more than one part in a million from its length as scaled, and drops the point, so such an assembly would be neither marked nor checked. No assembly that uses a part of this plan is turned so. The second plan has to look again for its own parts.
- **The connection file of an older test or folder with no `fits`.** The check, the run report and the release refuse it with the file's name. `build.rs`'s whole build pins that a real one has it.
- **A fit point lost through a mirrored reference.** `keeps_a_fit_point_through_a_mirrored_reference_marked_as_added` pins it, in Task 1.
- **The pairs as the browser draws them.** The viewer's own file cannot be loaded by a test. Task 8 opens the page.

### Task 1: Take fit points by hand, and mark those of a full assembly

**Implements:** HAN-1, HAN-2, HAN-3, HAN-4, HAN-6, FUL-1, FUL-2, CHE-3, CHE-5

**Test:** `cargo test --locked --test fits_by_hand --test fit_points --test by_hand --test compare`

**Files:**
- Create: `src/connections/fits.rs`
- Modify: `src/connections.rs`, `src/connections/by_hand.rs`, `src/connections/check.rs`, `src/connections/convert.rs`, `src/connections/inherit.rs`, `src/connections/tubes.rs`, `src/ldraw/library.rs`, `src/main.rs`
- Test: `tests/fits_by_hand.rs`, `tests/fit_points.rs`, `tests/by_hand.rs`, `tests/compare.rs`

**Interfaces:**
- Consumes: `by_hand::{read_points, settle, record}`, `Inheritance` and `inherit::through`, `convert::arrange`, `check::off_part`, `meta::parse`.
- Produces: `connections::fits::{Fits, kind, group, refused, fill, gather, read, one_seat, from_axle, line_turned, turned, TOGETHER, ON_AXLE, SEAT, TURNED}`; `JointKind::{Tire, Wheel, Glass, Frame}` with `partner`, `is_fit` and `is_rim`; `Points::library_groups`, `Entry::beside` and `Beside`; `by_hand::Report::{unlisted, only_fits}`; `Written::filled`; `convert::ByHand`; `Inheritance::shadow_points`, in place of `shadow_gives`; `Library::keys`; `check::off_part_but`; `connections.json` with `fits`, and `filled` in a part's entry.

- [ ] **Step 1: Write the failing tests: what a fit point by hand is refused for, when it gives way, what an assembly marks as filled, and what the list says**

```rust path=tests/fits_by_hand.rs
//! HAN-1, HAN-3, HAN-4 and HAN-6: the file of points placed by hand takes the fit points of tires, wheels,
//! glass and frames, and refuses one a reader could not use; one gives way to a point of the Shadow
//! Library's of its own kind, unless it is placed beside it on purpose; and the list of library groups names
//! groups the Shadow Library has.

use std::collections::BTreeMap;
use std::path::Path;

use brick_part_data::connections::by_hand::{JointKind, Settled, read_points, read_sources, record, settle};
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A wheel's fit point, with its axle along z.
fn wheel() -> Value {
    json!({ "type": "gen", "position": [0.0, 0.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": "cyl 10 4", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor" } })
}

/// Writes, in `dir`, the wheel `wheel` whose Shadow Library file is `shadow`, a tire of that library's in the
/// group `rim8_6`, and `points` as the points placed by hand; and keeps the wheel's files.
fn write(dir: &Path, shadow: &str, points: &Value) {
    write_files(
        dir,
        &[
            ("ldraw/parts/wheel.dat", "0 Wheel\n"),
            ("shadow/parts/wheel.dat", shadow),
            (
                "shadow/parts/tire.dat",
                "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=F] [bounding=cyl 8 3]\n",
            ),
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
}

/// The points by hand of `entry`, with the library group `rim8_6`.
fn with(entry: &Value) -> Value {
    json!({ "parts": [entry], "without": [], "library_groups": ["rim8_6"] })
}

fn entry(point: &Value) -> Value {
    json!({ "part": "wheel", "note": "Measured.", "points": [point] })
}

fn settled(dir: &Path) -> anyhow::Result<Settled> {
    let (ldraw, folder) = (Library::open(&dir.join("ldraw"))?, dir.join("by-hand"));
    record(&ldraw, &folder, &["wheel".to_owned()])?;
    let shadow = Library::open(&dir.join("shadow"))?;
    let converted = ["wheel.dat".to_owned()].into();
    settle(
        &read_points(&folder)?,
        &read_sources(&folder)?,
        &ldraw,
        &shadow,
        &converted,
    )
}

#[test]
fn takes_a_fit_point_and_says_the_part_has_no_other() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "", &with(&entry(&wheel())));
    let settled = settled(dir.path()).unwrap();
    assert_eq!(settled.points["wheel.dat"].len(), 1);
    assert!(settled.points["wheel.dat"][0].added);
    assert_eq!(settled.report.given, ["wheel"]);
    assert_eq!(settled.report.only_fits, ["wheel"]);
}

#[test]
fn tells_the_four_halves_of_a_fit_and_a_ball_apart() {
    let kind = |bounding: &str, gender: Option<&str>| {
        let mut values = BTreeMap::from([("bounding".to_owned(), bounding.to_owned())]);
        values.extend(gender.map(|gender| ("gender".to_owned(), gender.to_owned())));
        JointKind::of("gen", &values)
    };
    assert_eq!(kind("cyl 8 3", Some("F")), Some(JointKind::Tire));
    assert_eq!(kind("cyl 8 3", Some("M")), Some(JointKind::Wheel));
    assert_eq!(
        kind("cyl 8 3", None),
        Some(JointKind::Wheel),
        "the Shadow Library's default gender"
    );
    assert_eq!(kind("box 1 2 3", Some("M")), Some(JointKind::Glass));
    assert_eq!(kind("box 1 2 3", Some("F")), Some(JointKind::Frame));
    assert_eq!(kind("sph 8", Some("M")), Some(JointKind::Ball));
    assert_eq!(kind("pnt", Some("M")), None);
}

#[test]
fn refuses_a_fit_point_a_reader_could_not_use() {
    let dir = tempfile::tempdir().unwrap();
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut point = wheel();
        change(&mut point);
        write(dir.path(), "", &with(&entry(&point)));
        let error = read_points(&dir.path().join("by-hand")).unwrap_err().to_string();
        let (_, why) = error
            .split_once("point 0 of wheel is a fit point a reader could not use: ")
            .unwrap_or_else(|| panic!("{error}"));
        why.to_owned()
    };
    let without = |name: &str| {
        let name = name.to_owned();
        refused(&move |point: &mut Value| {
            point["values"].as_object_mut().unwrap().remove(&name);
        })
    };
    let set = |name: &str, value: &str| {
        let (name, value) = (name.to_owned(), value.to_owned());
        refused(&move |point: &mut Value| point["values"][&name] = json!(value))
    };
    assert_eq!(without("group"), "it has no `group`");
    let gender = "its `gender` is not `M` or `F`";
    assert_eq!((without("gender"), set("gender", "B")), (gender.into(), gender.into()));
    let bounding = "its `bounding` is not `cyl` with a radius and half a length, or `box` with three half sizes";
    assert_eq!(without("bounding"), bounding);
    for wrong in [
        "pnt",
        "cyl",
        "cyl 8",
        "cyl 8 3 1",
        "cyl 8 wide",
        "cyl 8 0",
        "box 1 2",
        "cylinder 8 3",
    ] {
        assert_eq!(set("bounding", wrong), bounding, "{wrong}");
    }
    let mirror = "its `mirror` is not `cor`, so a mirrored part would lose it";
    assert_eq!(
        (without("mirror"), set("mirror", "none")),
        (mirror.into(), mirror.into())
    );
    let matching = "its `match` is not `group`";
    assert_eq!(
        (without("match"), set("match", "size")),
        (matching.into(), matching.into())
    );
    let directions = "its directions are not one unit long, square to each other and right-handed";
    for wrong in [
        [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [1.0, 0.1, 0.0, 0.0, 0.995, 0.0, 0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [0.0; 9],
    ] {
        let why = refused(&move |point: &mut Value| point["orientation"] = json!(wrong));
        assert_eq!(why, directions, "{wrong:?}");
    }
}

#[test]
fn gives_way_to_a_point_of_its_kind_the_shadow_library_gives() {
    let dir = tempfile::tempdir().unwrap();
    let own = |line: &str| {
        write(dir.path(), line, &with(&entry(&wheel())));
        settled(dir.path()).unwrap()
    };
    let gone = own("0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 9 9] [pos=0 0 50]\n");
    assert!(gone.points.is_empty());
    assert_eq!(gone.report.unneeded["wheel"], [JointKind::Wheel].into());
    assert!(gone.report.unlisted.is_empty(), "its group is a library group");
    // One of another name, or of none, joins no partner here until it is made a library group.
    let other = own("0 !LDCAD SNAP_GEN [group=rim9_9] [gender=M] [bounding=cyl 9 9]\n");
    assert_eq!(other.report.unlisted["wheel"], [Some("rim9_9".to_owned())].into());
    let none = own("0 !LDCAD SNAP_GEN [gender=M] [bounding=cyl 9 9]\n");
    assert_eq!(none.report.unlisted["wheel"], [None].into());
    // The other half, or another shape, is not the same kind.
    for line in [
        "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=F] [bounding=cyl 9 9]\n",
        "0 !LDCAD SNAP_GEN [group=win] [gender=M] [bounding=box 9 9 9]\n",
        "0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    ] {
        let kept = own(line);
        assert_eq!(kept.points["wheel.dat"].len(), 1, "{line}");
        assert!(kept.report.unneeded.is_empty(), "{line}");
    }
}

#[test]
fn stays_beside_the_group_its_entry_names_and_no_other() {
    let dir = tempfile::tempdir().unwrap();
    let stays = |beside: Value, line: &str| {
        let mut entry = entry(&wheel());
        entry["beside"] = beside;
        write(dir.path(), line, &with(&entry));
        !settled(dir.path()).unwrap().points.is_empty()
    };
    let (named, unnamed) = (
        "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 9 9]\n",
        "0 !LDCAD SNAP_GEN [gender=M] [bounding=cyl 9 9]\n",
    );
    assert!(stays(json!("rim8_6"), named));
    assert!(!stays(json!("rim8_6"), unnamed));
    assert!(stays(Value::Null, unnamed), "null means the point with no group");
    assert!(!stays(Value::Null, named));
}

#[test]
fn takes_tires_and_glass_left_without_a_point() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "parts": [], "library_groups": [], "without": [
        { "part": "2997", "kind": "tire", "why": "No wheel fits it." },
        { "part": "2918", "kind": "glass", "why": "No frame fits it." } ] });
    write(dir.path(), "", &points);
    let points = read_points(&dir.path().join("by-hand")).unwrap();
    let kinds: Vec<JointKind> = points.without.iter().map(|part| part.kind).collect();
    assert_eq!(kinds, [JointKind::Tire, JointKind::Glass]);
}

#[test]
fn refuses_a_library_group_the_shadow_library_lacks() {
    let dir = tempfile::tempdir().unwrap();
    let mut points = with(&entry(&wheel()));
    // `rim8` is only the start of a name the library has.
    points["library_groups"] = json!(["rim8", "rim8_6"]);
    write(dir.path(), "", &points);
    assert_eq!(
        settled(dir.path()).unwrap_err().to_string(),
        "points.json lists the library group rim8, which no point of the Shadow Library has"
    );
}
```

```rust path=tests/fit_points.rs
//! FUL-1, FUL-2, HAN-2 and CHE-3 from the command line: a fit point placed by hand is marked as added and
//! kept through a mirrored reference; an assembly that holds both halves of a pair, put together, has both
//! points marked as filled, with every other point of the same seat, and one with a single half has none; a
//! fit point in the open middle of its part is not off the part; and the connections list says what the build
//! knows of fit points.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, PLATE, command, json, ldraw_file, list, part, points, succeeds, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// A fit point along z at `z`, as `by-hand/points.json` holds one.
fn fit(gender: &str, bounding: &str, group: &str, z: f64) -> Value {
    json!({ "type": "gen", "position": [0.0, 0.0, z],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": bounding, "gender": gender, "group": group, "match": "group", "mirror": "cor" } })
}

/// Runs the connections command in `dir` on a wheel, a tire, glass and a frame given fit points by hand, a
/// wheel `two` with a point of the Shadow Library's 6 LDU from its own, and `assemblies`, each a name and
/// the lines of its file.
fn convert(dir: &Path, assemblies: &[(&str, String)]) {
    let entry = |part: &str, point: Value| json!({ "part": part, "note": "Measured.", "points": [point] });
    let mut two = entry("two", fit("M", "cyl 12 4", "rim12_6", 0.0));
    two["beside"] = json!("rim8_6");
    let by_hand = json!({ "parts": [
        entry("frame", fit("F", "box 9 9 2", "glass1", 0.0)), entry("glass", fit("M", "box 9 9 2", "glass1", 0.0)),
        entry("tire", fit("F", "cyl 12 4", "rim12_6", 0.0)), two, entry("wheel", fit("M", "cyl 12 4", "rim12_6", 0.0)),
    ], "without": [ { "part": "odd", "kind": "tire", "why": "No wheel fits it." } ], "library_groups": ["rim8_6"] });
    // A ring of four walls, 30 LDU from the axle: its middle is open.
    let ring = "4 16 -30 -30 -9 30 -30 -9 30 -30 9 -30 -30 9\n4 16 -30 30 -9 30 30 -9 30 30 9 -30 30 9\n";
    let mut files: Vec<(String, String)> = ["wheel", "tire", "glass", "frame", "two"]
        .map(|name| (format!("ldraw/parts/{name}.dat"), ldraw_file("A part", "2026-08", ring)))
        .into();
    files.extend(assemblies.iter().map(|(name, lines)| {
        (
            format!("ldraw/parts/{name}.dat"),
            ldraw_file("An assembly", "2026-08", lines),
        )
    }));
    files.extend(
        [
            ("ldraw/p/plate.dat", PLATE),
            (
                "shadow/parts/two.dat",
                "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 10 3.5] [pos=0 0 6] [ori=1 0 0 0 0 -1 0 1 0]\n",
            ),
            ("by-hand/points.json", &by_hand.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ]
        .map(|(path, text)| (path.to_owned(), text.to_owned())),
    );
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    succeeds(&command(dir, "1", &["by-hand", "record", "--ldraw", "ldraw"]));
    let pins = Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json");
    fs::copy(pins, dir.join("pins.json")).unwrap();
    succeeds(&command(dir, "2", &CONNECTIONS));
}

/// A reference to `name` moved `z` along the axle.
fn at(name: &str, z: f64) -> String {
    format!("1 16 0 0 {z} {IDENTITY} {name}.dat\n")
}

/// Whether each point of `name` is marked as filled, in the order its file holds them.
fn filled(dir: &Path, name: &str) -> Vec<bool> {
    let marked = |point: &Value| match point.get("filled") {
        None => false,
        Some(filled) => {
            assert_eq!(filled, true, "it is left out when it is not");
            true
        }
    };
    points(dir, name).iter().map(marked).collect()
}

#[test]
fn marks_both_halves_of_a_pair_put_together() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[
            ("full", at("wheel", 0.0) + &at("tire", 0.0)),
            ("near", at("wheel", 0.0) + &at("tire", 2.9)),
            ("far", at("wheel", 0.0) + &at("tire", 3.1)),
            ("round", at("wheel", 0.0) + "1 16 0 0 0 1 0 0 0 -1 0 0 0 -1 tire.dat\n"),
            ("across", at("wheel", 0.0) + "1 16 0 0 0 0 0 1 0 1 0 -1 0 0 tire.dat\n"),
            ("window", at("frame", 0.0) + &at("glass", 0.0)),
            ("mixed", at("frame", 0.0) + &at("tire", 0.0)),
            ("bare", at("wheel", 0.0)),
            (
                "two-of-each",
                at("wheel", 0.0) + &at("wheel", 40.0) + &at("tire", 40.0) + &at("tire", 90.0),
            ),
        ],
    );
    let filled = |name: &str| filled(dir.path(), name);
    assert_eq!(filled("full"), [true, true]);
    assert_eq!(filled("near"), [true, true]);
    assert_eq!(filled("far"), [false, false]);
    assert_eq!(filled("round"), [true, true], "either way round is right");
    assert_eq!(filled("across"), [false, false], "the axles do not lie along one line");
    assert_eq!(filled("window"), [true, true]);
    assert_eq!(filled("mixed"), [false, false]);
    assert_eq!(filled("bare"), [false]);
    assert_eq!(filled("two-of-each"), [false, true, true, false]);
    assert_eq!(filled("wheel"), [false], "a part by itself is not full");
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(part(&parts, "full")["connections"]["filled"], 2);
    assert!(part(&parts, "bare")["connections"].get("filled").is_none());
}

#[test]
fn marks_every_point_of_a_seat_that_has_its_tire() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[
            ("seat", at("two", 0.0) + &at("tire", 0.0)),
            ("seats", at("two", 0.0) + &at("two", 34.5) + &at("tire", 0.0)),
        ],
    );
    assert_eq!(filled(dir.path(), "two"), [false, false], "a seat with no tire");
    // The Shadow Library's point, of another group, is 6 LDU from the one the tire is at.
    assert_eq!(filled(dir.path(), "seat"), [true, true, true]);
    assert_eq!(filled(dir.path(), "seats"), [true, true, false, false, true]);
}

#[test]
fn keeps_a_fit_point_through_a_mirrored_reference_marked_as_added() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[("mirrored", "1 16 50 0 0 1 0 0 0 1 0 0 0 -1 wheel.dat\n".to_owned())],
    );
    let points = points(dir.path(), "mirrored");
    assert_eq!(points.len(), 1);
    assert_eq!(points[0]["position"], json!([50.0, 0.0, 0.0]));
    assert_eq!(points[0]["added"], true);
    assert_eq!(
        points[0]["orientation"],
        json!([-1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, -1.0, 0.0]),
        "right-handed again"
    );
}

#[test]
fn does_not_call_a_fit_point_in_the_open_middle_of_its_part_off_the_part() {
    let dir = tempfile::tempdir().unwrap();
    convert(dir.path(), &[]);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert!(part(&parts, "wheel")["connections"].get("off_part").is_none());
    // The Shadow Library's own point there is still held against the surface.
    assert_eq!(
        part(&parts, "two")["connections"]["off_part"],
        json!([ { "point": 0, "reason": "more than 8 LDU from the part's surface" } ])
    );
}

#[test]
fn lists_what_the_build_knows_of_fit_points() {
    let dir = tempfile::tempdir().unwrap();
    convert(dir.path(), &[("full", at("wheel", 0.0) + &at("tire", 0.0))]);
    let list = json(&dir.path().join("out/connections.json"));
    let fits = &list["fits"];
    assert_eq!(fits["library_groups"], json!(["rim8_6"]));
    assert_eq!(
        fits["without"],
        json!([ { "part": "odd", "kind": "tire", "why": "No wheel fits it." } ])
    );
    let parts: Vec<&String> = fits["points"].as_object().unwrap().keys().collect();
    assert_eq!(
        parts,
        ["frame", "glass", "tire", "two", "wheel"],
        "not the assembly, which only holds two of them"
    );
    let groups: Vec<&Value> = fits["points"]["two"]
        .as_array()
        .unwrap()
        .iter()
        .map(|point| &point["values"]["group"])
        .collect();
    assert_eq!(groups, ["rim8_6", "rim12_6"]);
    assert_eq!(
        list["by_hand"]["only_fits"],
        json!(["frame", "glass", "tire", "two", "wheel"])
    );
}
```

```rust edit path=tests/by_hand.rs
<<<<<<< find
    stud["values"] = json!({ "bounding": "box 8 8 8" });
=======
    stud["type"] = json!("cyl");
>>>>>>> replace
<<<<<<< find
            "point 1 of hinge is neither a finger, a ball nor a tube",
=======
            "point 1 of hinge is neither a finger, a ball, a tube nor a fit point",
>>>>>>> replace
```

```rust edit path=tests/compare.rs
<<<<<<< find
        added: false,
        out: None,
=======
        added: false,
        filled: false,
        out: None,
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test fits_by_hand --test fit_points --test by_hand --test compare`
Expected: FAIL: the tests do not compile, since `JointKind::Tire` and `Written::filled` do not exist.

- [ ] **Step 3: Take the points, carry and mark them, and list them**

```rust path=src/connections/fits.rs
//! Fit points: the `gen` points by which a tire joins its wheel and window glass its frame. Which points
//! are ones, why a build refuses one placed by hand (HAN-1), and which of an assembly's are filled already
//! (FUL-1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{JointKind, Points, Settled, Without};
use crate::connections::convert::{LIST_FILE, Written};
use crate::connections::inherit::{Inheritance, determinant, dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::Point;
use crate::ldraw::library::{Library, part_name};

/// How far apart, in LDU, the points of two halves put together may be (FUL-1).
pub const TOGETHER: f64 = 3.0;
/// How far, in LDU, a point may be from an axle line and still be on it (FUL-1, TIR-2).
pub const ON_AXLE: f64 = 1.0;
/// How far apart along one axle line, in LDU, two rim points of one gender still make one seat (FUL-1).
pub const SEAT: f64 = 15.0;
/// How far two directions may be turned from each other, in degrees, and count as the same (CHE-1).
pub const TURNED: f64 = 1.0;
/// How far a direction of a point placed by hand may be from one unit long, and two of them from square, as
/// the cosine of the angle between them (HAN-1).
const OUT_OF_SHAPE: f64 = 0.001;

/// What a build knows of fit points, as the connections list keeps it for the steps after it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fits {
    /// The Shadow Library's groups whose points are fit points (HAN-6).
    pub library_groups: BTreeSet<String>,
    /// The tires and glass looked at and left without a point, with why (HAN-4).
    pub without: Vec<Without>,
    /// Each converted part's own fit points, placed by hand or given by its own Shadow Library file, by
    /// part. A part that only holds such a part is not here.
    pub points: BTreeMap<String, Vec<Written>>,
}

/// What the connections list of the build in `build` holds of fit points.
///
/// # Errors
///
/// Fails when the list cannot be read or holds nothing of them.
pub fn read(build: &Path) -> Result<Fits> {
    #[derive(Deserialize)]
    struct List {
        fits: Fits,
    }
    let path = build.join(LIST_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List = serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    Ok(list.fits)
}

/// Which half of a fit `point` is, when it is a fit point: one placed by hand, or one of the Shadow
/// Library's whose group is among `library_groups`.
#[must_use]
pub fn kind(point: &Written, library_groups: &BTreeSet<String>) -> Option<JointKind> {
    let listed = || {
        let group = point.values.get("group");
        group.is_some_and(|group| library_groups.contains(group))
    };
    JointKind::of(&point.kind, &point.values).filter(|kind| kind.is_fit() && (point.added || listed()))
}

/// The group of a fit point: empty for a point that gives none, which no fit point does.
#[must_use]
pub fn group(point: &Written) -> &str {
    point.values.get("group").map_or("", String::as_str)
}

/// Why a build refuses a fit point placed by hand, when it does (HAN-1).
#[must_use]
pub fn refused(point: &Written) -> Option<&'static str> {
    let value = |name: &str| point.values.get(name).map_or("", String::as_str);
    if value("group").is_empty() {
        return Some("it has no `group`");
    }
    if !matches!(value("gender"), "M" | "F") {
        return Some("its `gender` is not `M` or `F`");
    }
    let mut words = value("bounding").split_whitespace();
    let sizes = match words.next() {
        Some("cyl") => 2,
        Some("box") => 3,
        _ => 0,
    };
    let given: Vec<Option<f64>> = words.map(|word| word.parse().ok()).collect();
    if sizes == 0 || given.len() != sizes || !given.iter().all(|size| size.is_some_and(|size| size > 0.0)) {
        return Some("its `bounding` is not `cyl` with a radius and half a length, or `box` with three half sizes");
    }
    if value("mirror") != "cor" {
        return Some("its `mirror` is not `cor`, so a mirrored part would lose it");
    }
    if value("match") != "group" {
        return Some("its `match` is not `group`");
    }
    let turn = &point.orientation;
    let square = |a: usize, b: usize| dot(&column(turn, a), &column(turn, b)).abs() <= OUT_OF_SHAPE;
    if lengths(turn).iter().any(|length| (length - 1.0).abs() > OUT_OF_SHAPE)
        || !(square(0, 1) && square(1, 2) && square(0, 2))
        || determinant(turn) < 0.0
    {
        return Some("its directions are not one unit long, square to each other and right-handed");
    }
    None
}

/// Marks as `filled` each fit point of `points`, one part's, whose partner is in the part too and put
/// together with it, and every other rim point of its seat (FUL-1). Returns how many it marked.
pub fn fill(points: &mut [Written], library_groups: &BTreeSet<String>) -> usize {
    let found: Vec<(usize, JointKind, Written)> = points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| Some((at, kind(point, library_groups)?, point.clone())))
        .collect();
    let joined: Vec<&(usize, JointKind, Written)> = found
        .iter()
        .filter(|(_, kind, point)| {
            found
                .iter()
                .any(|(_, other, partner)| kind.partner() == Some(*other) && together(*kind, point, partner))
        })
        .collect();
    let mut filled = 0;
    for (at, kind, point) in &found {
        let same_seat = |(_, other, taken): &&(usize, JointKind, Written)| {
            other == kind && (taken == point || (kind.is_rim() && one_seat(point, taken)))
        };
        if joined.iter().any(same_seat) {
            points[*at].filled = true;
            filled += 1;
        }
    }
    filled
}

/// Whether `point`, a half of the kind `kind`, and its partner are put together (FUL-1).
fn together(kind: JointKind, point: &Written, partner: &Written) -> bool {
    group(point) == group(partner)
        && length(&apart(&point.position, &partner.position)) <= TOGETHER
        && (!kind.is_rim() || line_turned(&point.orientation, &partner.orientation) <= TURNED)
}

/// Whether two rim points of one gender are one place for one tire (FUL-1).
#[must_use]
pub fn one_seat(first: &Written, second: &Written) -> bool {
    let (along, off) = from_axle(&second.position, &first.position, &first.orientation);
    off <= ON_AXLE && along.abs() <= SEAT && line_turned(&first.orientation, &second.orientation) <= TURNED
}

/// How far `position` is from `origin` along the axle, the y direction of `orientation`, and how far it is
/// from that line.
#[must_use]
pub fn from_axle(position: &Point, origin: &Point, orientation: &Matrix) -> (f64, f64) {
    let way = column(orientation, 1);
    let way = way.map(|value| value / length(&way));
    let gap = apart(position, origin);
    let along = dot(&gap, &way);
    (along, length(&[0, 1, 2].map(|axis| gap[axis] - along * way[axis])))
}

/// How far the y directions of two orientations are turned from one line, in degrees, either way round.
#[must_use]
pub fn line_turned(first: &Matrix, second: &Matrix) -> f64 {
    let turned = turned(first, second, 1);
    turned.min(180.0 - turned)
}

/// How far column `at` of two orientations is turned from one to the other, in degrees.
#[must_use]
pub fn turned(first: &Matrix, second: &Matrix, at: usize) -> f64 {
    let (a, b) = (column(first, at), column(second, at));
    (dot(&a, &b) / (length(&a) * length(&b)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

/// Column `at` of a matrix: where it takes that axis.
fn column(matrix: &Matrix, at: usize) -> Point {
    [matrix[at], matrix[3 + at], matrix[6 + at]]
}

/// What moves `second` to `first`.
pub(crate) fn apart(first: &Point, second: &Point) -> Point {
    [0, 1, 2].map(|axis| first[axis] - second[axis])
}

/// A vector's length.
pub(crate) fn length(vector: &Point) -> f64 {
    dot(vector, vector).sqrt()
}

/// What a build of the files under the keys `converted` knows of fit points: the lists of `points`, and
/// each part's own points, those `settled` adds and those of the Shadow Library's. A part whose Shadow
/// Library file does not read is passed over: its entry in the connections list says why.
#[must_use]
pub fn gather(
    points: &Points,
    settled: &Settled,
    library: &Library,
    shadow: &Library,
    converted: &BTreeSet<String>,
) -> Fits {
    let inheritance = Inheritance::new(library, shadow);
    let mut own: BTreeMap<String, Vec<Written>> = BTreeMap::new();
    for key in converted {
        let given = inheritance.shadow_points(key).unwrap_or_default();
        let added = settled.points.get(key).into_iter().flatten();
        let fits: Vec<Written> = given
            .iter()
            .chain(added)
            .map(Written::new)
            .filter(|point| kind(point, &points.library_groups).is_some())
            .collect();
        if !fits.is_empty() {
            own.insert(part_name(key).to_owned(), fits);
        }
    }
    let without = points.without.iter().filter(|part| part.kind.is_fit());
    Fits {
        library_groups: points.library_groups.clone(),
        without: without.cloned().collect(),
        points: own,
    }
}
```

```rust edit path=src/connections.rs
<<<<<<< find
//! the part references, and those placed by hand where it has none, checked against its shape, each ball
//! point with the way it points out of the part, and written apart from the shapes (OUT-4, OUT-7, OUT-2a,
//! CHK-4, CHK-4a, PNT-2, JNT-3).
=======
//! the part references, and those placed by hand where it has none, the points of tires, wheels, glass and
//! frames among them, checked against its shape, each ball point with the way it points out of the part, and
//! written apart from the shapes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-2, JNT-3).
>>>>>>> replace
<<<<<<< find
mod direction;
pub mod inherit;
=======
mod direction;
pub mod fits;
pub mod inherit;
>>>>>>> replace
```

```rust edit path=src/connections/by_hand.rs
<<<<<<< find
//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, and the tube
//! points of tubes a part draws without a tube file, committed to this repository, each part's with the
//! SHA-256 of every LDraw file it is made from (PNT-2, HND-1). The Shadow Library's own points come first:
//! a finger or ball point gives way to them, by kind (PNT-4).
=======
//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, the tube points
//! of tubes a part draws without a tube file, and the fit points of tires, wheels, glass and frames,
//! committed to this repository, each part's with the SHA-256 of every LDraw file it is made from (PNT-2,
//! HND-1). The Shadow Library's own points come first: any but a tube point gives way to them, by kind
//! (PNT-4, HAN-3).
>>>>>>> replace
<<<<<<< find
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::tubes;
=======
use serde::{Deserialize, Deserializer, Serialize};

use crate::connections::convert::Written;
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::meta::{self, Meta};
use crate::connections::{fits, tubes};
>>>>>>> replace
<<<<<<< find
    Ball,
}
=======
    Ball,
    /// A tire, which goes on a wheel.
    Tire,
    /// A wheel, or any part a tire sits on.
    Wheel,
    /// Window glass, which goes in a frame.
    Glass,
    /// A frame that takes glass.
    Frame,
}
>>>>>>> replace
<<<<<<< find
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
=======
    /// `fgr`; and for a `gen` point, a ball when it is bounded by a sphere, a tire or a wheel by a cylinder,
    /// and glass or a frame by a box, by its gender. A point that gives no gender has the Shadow Library's
    /// default, `M`.
    #[must_use]
    pub fn of(kind: &str, values: &BTreeMap<String, String>) -> Option<Self> {
        let starts = |shape: &str| {
            values
                .get("bounding")
                .is_some_and(|bounding| bounding.to_ascii_lowercase().starts_with(shape))
        };
        let female = values
            .get("gender")
            .is_some_and(|gender| gender.eq_ignore_ascii_case("F"));
        match kind {
            "fgr" => Some(Self::Finger),
            "gen" if starts("sph") => Some(Self::Ball),
            "gen" if starts("cyl") => Some(if female { Self::Tire } else { Self::Wheel }),
            "gen" if starts("box") => Some(if female { Self::Frame } else { Self::Glass }),
            _ => None,
        }
    }

    /// The kind that joins this one in a fit; none for a finger or a ball.
    #[must_use]
    pub fn partner(self) -> Option<Self> {
        match self {
            Self::Finger | Self::Ball => None,
            Self::Tire => Some(Self::Wheel),
            Self::Wheel => Some(Self::Tire),
            Self::Glass => Some(Self::Frame),
            Self::Frame => Some(Self::Glass),
        }
    }

    /// Whether it is half of a fit: a tire on its wheel, or glass in its frame.
    #[must_use]
    pub fn is_fit(self) -> bool {
        self.partner().is_some()
    }

    /// Whether it is a tire or a wheel.
    #[must_use]
    pub fn is_rim(self) -> bool {
        matches!(self, Self::Tire | Self::Wheel)
>>>>>>> replace
<<<<<<< find
    /// The parts that proved to have no such joint (PNT-2a).
    pub without: Vec<Without>,
=======
    /// The parts that proved to have no such joint (PNT-2a, HAN-4).
    pub without: Vec<Without>,
    /// The Shadow Library's groups whose points are fit points (HAN-6).
    #[serde(default)]
    pub library_groups: BTreeSet<String>,
>>>>>>> replace
<<<<<<< find
    pub note: String,
    /// The points, as a connection file holds them.
=======
    pub note: String,
    /// The Shadow Library's group these fit points are placed beside on purpose, when they are (HAN-3).
    #[serde(default, deserialize_with = "beside")]
    pub beside: Option<Beside>,
    /// The points, as a connection file holds them.
>>>>>>> replace
<<<<<<< find
/// A part that proved to have no joint of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
=======
/// The group of the Shadow Library's points that a part's own by hand stand beside: none for points of the
/// library's that give no group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside(pub Option<String>);

/// Reads `beside`, where `null` says something: that the library's point gives no group.
fn beside<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Beside>, D::Error> {
    Ok(Some(Beside(Option::deserialize(deserializer)?)))
}

/// A part that proved to have no joint of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
>>>>>>> replace
<<<<<<< find
    pub unneeded: BTreeMap<String, BTreeSet<JointKind>>,
}
=======
    pub unneeded: BTreeMap<String, BTreeSet<JointKind>>,
    /// Of those, the parts whose fit points gave way to a point whose group is not among the library groups,
    /// so that no partner joins it, with those groups: none for a point that gives none (CHE-2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unlisted: BTreeMap<String, BTreeSet<Option<String>>>,
    /// The parts given fit points and no others (PAG-3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only_fits: Vec<String>,
}
>>>>>>> replace
<<<<<<< find
/// a ball nor a tube, or a tube point a reader could not use (HND-1).
=======
/// a ball, a tube nor a fit point, or a tube point or a fit point a reader could not use (HND-1, HAN-1).
>>>>>>> replace
<<<<<<< find
            } else if JointKind::of(&point.kind, &point.values).is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger, a ball nor a tube",
=======
                continue;
            }
            let kind = JointKind::of(&point.kind, &point.values);
            if point.kind == "gen" && kind != Some(JointKind::Ball) {
                if let Some(wrong) = fits::refused(point) {
                    bail!(
                        "{}: point {at} of {} is a fit point a reader could not use: {wrong}",
                        path.display(),
                        entry.part
                    );
                }
            } else if kind.is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger, a ball, a tube nor a fit point",
>>>>>>> replace
<<<<<<< find
/// became of the others (PNT-4). `sources` gives the files each part was made from when its points were
=======
/// became of the others (PNT-4, HAN-3). `sources` gives the files each part was made from when its points were
>>>>>>> replace
<<<<<<< find
/// Fails when a part has no files in `sources`, when one is not converted though its files are
/// unchanged, or when a file cannot be read.
=======
/// Fails when a library group is no group of the Shadow Library's, when a part has no files in `sources`,
/// when one is not converted though its files are unchanged, or when a file cannot be read.
>>>>>>> replace
<<<<<<< find
    let mut settled = Settled::default();
    for entry in &points.parts {
=======
    let mut settled = Settled::default();
    check_groups(&points.library_groups, shadow)?;
    for entry in &points.parts {
>>>>>>> replace
<<<<<<< find
        let own: BTreeSet<JointKind> = shadow_only
            .points(&key)
            .iter()
            .flat_map(|points| points.iter())
            .filter_map(|point| JointKind::of(&point.kind, &point.values))
            .collect();
=======
        let own: BTreeSet<(JointKind, Option<String>)> = shadow_only
            .points(&key)
            .iter()
            .flat_map(|points| points.iter())
            .filter_map(|point| {
                let kind = JointKind::of(&point.kind, &point.values)?;
                Some((kind, point.values.get("group").cloned()))
            })
            .filter(|(kind, group)| !(kind.is_fit() && entry.beside.as_ref().is_some_and(|beside| beside.0 == *group)))
            .collect();
        let gives = |kind: JointKind| own.iter().any(|(own, _)| *own == kind);
>>>>>>> replace
<<<<<<< find
                Some(kind) if own.contains(&kind) => {
=======
                Some(kind) if gives(kind) => {
>>>>>>> replace
<<<<<<< find
                _ => added.push(Connection::by_hand(point)),
            }
        }
        if !unneeded.is_empty() {
=======
                _ => added.push(Connection::by_hand(point)),
            }
        }
        let unlisted: BTreeSet<Option<String>> = own
            .iter()
            .filter(|(kind, group)| {
                let listed = group
                    .as_ref()
                    .is_some_and(|group| points.library_groups.contains(group));
                kind.is_fit() && unneeded.contains(kind) && !listed
            })
            .map(|(_, group)| group.clone())
            .collect();
        if !unlisted.is_empty() {
            settled.report.unlisted.insert(part.clone(), unlisted);
        }
        if !unneeded.is_empty() {
>>>>>>> replace
<<<<<<< find
        if added.is_empty() {
            continue;
        }
        settled.points.insert(key, added);
=======
        if added.is_empty() {
            continue;
        }
        if added
            .iter()
            .all(|point| JointKind::of(&point.kind, &point.values).is_some_and(JointKind::is_fit))
        {
            settled.report.only_fits.push(part.clone());
        }
        settled.points.insert(key, added);
>>>>>>> replace
<<<<<<< find
    Ok(settled)
}
=======
    Ok(settled)
}

/// Refuses a name among `groups` that no point of `shadow`, the Shadow Library, has (HAN-6).
fn check_groups(groups: &BTreeSet<String>, shadow: &Library) -> Result<()> {
    let mut left: BTreeSet<&String> = groups.iter().collect();
    for key in shadow.keys() {
        if left.is_empty() {
            return Ok(());
        }
        let text = shadow.text(key)?;
        if !left.iter().any(|group| text.contains(group.as_str())) {
            continue;
        }
        for line in meta::parse(&text).with_context(|| format!("reading the Shadow Library's {key}"))? {
            if let Meta::Snap { values, .. } = line
                && let Some(group) = values.get("group")
            {
                left.remove(group);
            }
        }
    }
    if let Some(group) = left.first() {
        bail!("{POINTS_FILE} lists the library group {group}, which no point of the Shadow Library has");
    }
    Ok(())
}
>>>>>>> replace
```

```rust edit path=src/connections/check.rs
<<<<<<< find
pub fn off_part(triangles: &[Triangle], positions: &[Point]) -> Vec<OffPart> {
    let off = |point: usize, reason: &str| OffPart {
=======
pub fn off_part(triangles: &[Triangle], positions: &[Point]) -> Vec<OffPart> {
    off_part_but(triangles, positions, |_| false)
}

/// As [`off_part`], but a point whose place in the list `in_the_open` holds is tested only against the box:
/// it stands in the empty middle of its part (CHE-3).
#[must_use]
pub fn off_part_but(triangles: &[Triangle], positions: &[Point], in_the_open: impl Fn(usize) -> bool) -> Vec<OffPart> {
    let off = |point: usize, reason: &str| OffPart {
>>>>>>> replace
<<<<<<< find
        } else if !cells.near(triangles, p) {
=======
        } else if !in_the_open(index) && !cells.near(triangles, p) {
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
use std::collections::{BTreeMap, HashSet};
=======
use std::collections::{BTreeMap, BTreeSet, HashSet};
>>>>>>> replace
<<<<<<< find
use crate::connections::by_hand::Report;
use crate::connections::check::{OffPart, off_part};
use crate::connections::direction::point_out;
=======
use crate::connections::by_hand::{JointKind, Report};
use crate::connections::check::{OffPart, off_part_but};
use crate::connections::direction::point_out;
use crate::connections::fits::{self, Fits};
>>>>>>> replace
<<<<<<< find
    pub points: usize,
    /// The points that are not on the part's shape (CHK-4).
=======
    pub points: usize,
    /// How many of them are fit points whose partner is in the part already (FUL-1).
    #[serde(skip_serializing_if = "is_zero")]
    pub filled: usize,
    /// The points that are not on the part's shape (CHK-4).
>>>>>>> replace
<<<<<<< find
    pub updated_after_shadow: Option<String>,
}
=======
    pub updated_after_shadow: Option<String>,
}

/// Whether a count is left out of the list: when it is none.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde calls it with a reference")]
fn is_zero(count: &usize) -> bool {
    *count == 0
}
>>>>>>> replace
<<<<<<< find
    pub added: bool,
    /// For a ball or a socket that turns freely, the way the ball's stem leaves it or the socket opens, of
=======
    pub added: bool,
    /// Whether it is a fit point whose partner is in the part already, so that it takes no other (FUL-1);
    /// left out when it is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filled: bool,
    /// For a ball or a socket that turns freely, the way the ball's stem leaves it or the socket opens, of
>>>>>>> replace
<<<<<<< find
            added: point.added,
            out: None,
=======
            added: point.added,
            filled: false,
            out: None,
>>>>>>> replace
<<<<<<< find
/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to the
/// connections folder in `out`. `added` holds the points placed by hand, by the key of the file each belongs
/// to, and `outs` the ball points whose `out` is corrected by hand. `covers` is the last LDraw update the
=======
/// What is set by hand that a part's file takes besides the points added to it.
#[derive(Clone, Copy, Debug)]
pub struct ByHand<'a> {
    /// The ball points whose `out` is corrected.
    pub outs: &'a [Out],
    /// The Shadow Library's groups whose points are fit points (HAN-6).
    pub library_groups: &'a BTreeSet<String>,
}

/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to the
/// connections folder in `out`. `added` holds the points placed by hand, by the key of the file each belongs
/// to, and `by_hand` what else is set by hand. `covers` is the last LDraw update the
>>>>>>> replace
<<<<<<< find
    added: BTreeMap<String, Vec<Connection>>,
    outs: &[Out],
=======
    added: BTreeMap<String, Vec<Connection>>,
    by_hand: ByHand,
>>>>>>> replace
<<<<<<< find
        .map(|key| convert_part(library, &inheritance, &resolver, outs, key, covers, out))
=======
        .map(|key| convert_part(library, &inheritance, &resolver, by_hand, key, covers, out))
>>>>>>> replace
<<<<<<< find
/// `by_hand`, and what the rules for tubes do not cover, as JSON.
=======
/// `by_hand`, what the build knows of fit points, `fits`, and what the rules for tubes do not cover, as JSON.
>>>>>>> replace
<<<<<<< find
pub fn write_list(converted: &Converted, by_hand: &Report, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let list = serde_json::json!({
        "by_hand": by_hand,
=======
pub fn write_list(converted: &Converted, by_hand: &Report, fits: &Fits, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let list = serde_json::json!({
        "by_hand": by_hand,
        "fits": fits,
>>>>>>> replace
<<<<<<< find
    outs: &[Out],
=======
    by_hand: ByHand,
>>>>>>> replace
<<<<<<< find
        let triangles = resolver.resolve(key)?;
        point_out(&mut points, &part.name, &triangles.triangles, outs);
=======
        let filled = fits::fill(&mut points, by_hand.library_groups);
        let triangles = resolver.resolve(key)?;
        point_out(&mut points, &part.name, &triangles.triangles, by_hand.outs);
        // A fit point placed by hand stands in the open middle of a tire, a wheel or a frame (CHE-3).
        let in_the_open = |at: usize| {
            let point = &points[at];
            point.added && JointKind::of(&point.kind, &point.values).is_some_and(JointKind::is_fit)
        };
>>>>>>> replace
<<<<<<< find
            off_part: off_part(
                &triangles.triangles,
                &points.iter().map(|point| point.position).collect::<Vec<_>>(),
=======
            filled,
            off_part: off_part_but(
                &triangles.triangles,
                &points.iter().map(|point| point.position).collect::<Vec<_>>(),
                in_the_open,
>>>>>>> replace
```

```rust edit path=src/connections/inherit.rs
<<<<<<< find
    /// How many points the Shadow Library's own file for the LDraw file under `key` gives by itself: none
    /// when it has no such file.
=======
    /// The points the Shadow Library's own file for the LDraw file under `key` gives by itself: none when it
    /// has no such file.
>>>>>>> replace
<<<<<<< find
    pub fn shadow_gives(&self, key: &str) -> Result<usize> {
=======
    pub fn shadow_points(&self, key: &str) -> Result<Vec<Connection>> {
>>>>>>> replace
<<<<<<< find
        Ok(out.len())
=======
        Ok(out)
>>>>>>> replace
<<<<<<< find
fn through(point: &Connection, rotation: &Matrix, position: &Point) -> Option<Connection> {
=======
pub(crate) fn through(point: &Connection, rotation: &Matrix, position: &Point) -> Option<Connection> {
>>>>>>> replace
```

```rust edit path=src/connections/tubes.rs
<<<<<<< find
        if is_tube_file(library, key) && inheritance.shadow_gives(key)? > 0 {
=======
        if is_tube_file(library, key) && !inheritance.shadow_points(key)?.is_empty() {
>>>>>>> replace
```

```rust edit path=src/ldraw/library.rs
<<<<<<< find

    /// Whether the library holds a file under this key.
=======

    /// The keys of every file, sorted.
    #[must_use]
    pub fn keys(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.files.keys().map(String::as_str).collect();
        keys.sort_unstable();
        keys
    }

    /// Whether the library holds a file under this key.
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
=======
use brick_part_data::connections::convert::{self as connections_convert, ByHand, NO_POINTS};
use brick_part_data::connections::fits;
>>>>>>> replace
<<<<<<< find
    let settled = by_hand::settle(
        &by_hand::read_points(by_hand)?,
        &by_hand::read_sources(by_hand)?,
        &library,
        &shadow,
        &converted,
    )?;
    print_by_hand(&settled.report);
    let outs = stops_by_hand::read(by_hand)?.outs;
    let converted = connections_convert::convert(&library, &shadow, settled.points, &outs, &keys, covers, out)?;
    connections_convert::write_list(&converted, &settled.report, out)?;
=======
    let points = by_hand::read_points(by_hand)?;
    let settled = by_hand::settle(&points, &by_hand::read_sources(by_hand)?, &library, &shadow, &converted)?;
    print_by_hand(&settled.report);
    let known = fits::gather(&points, &settled, &library, &shadow, &converted);
    let set = ByHand {
        outs: &stops_by_hand::read(by_hand)?.outs,
        library_groups: &points.library_groups,
    };
    let converted = connections_convert::convert(&library, &shadow, settled.points, set, &keys, covers, out)?;
    connections_convert::write_list(&converted, &settled.report, &known, out)?;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test fits_by_hand --test fit_points --test by_hand --test compare`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/connections.rs src/connections/by_hand.rs src/connections/check.rs src/connections/convert.rs src/connections/fits.rs src/connections/inherit.rs src/connections/tubes.rs src/ldraw/library.rs tests/fits_by_hand.rs tests/fit_points.rs tests/by_hand.rs tests/compare.rs src/main.rs
git commit -m "feat(connections): take fit points by hand and mark those already filled"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Remake a reference with the points placed by hand

**Implements:** CHE-5

**Test:** `cargo test --locked --test references`

**Files:**
- Modify: `src/references/check.rs`, `references/README.md`, `src/main.rs`
- Test: `tests/references.rs`

**Interfaces:**
- Consumes: `fits::fill`, `by_hand::settle` and `Points::library_groups` (Task 1).
- Produces: `references::check::remake(library, shadow, set_by_hand, references, name)`; `references remake --by-hand <folder>`, `by-hand` when left out.

- [ ] **Step 1: Write the failing test: a remade reference holds the points placed by hand as the build marks them; the older tests get a `by-hand` folder of their own**

```rust edit path=tests/references.rs
<<<<<<< find
//! remakes a reference from what the converter makes of the part now, tube points included.
=======
//! remakes a reference from what the converter makes of the part now, tube points and those placed by hand
//! included.
>>>>>>> replace
<<<<<<< find
        &[
            (
=======
        &[
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            (
>>>>>>> replace
<<<<<<< find
    let (ldraw, shadow, out) = (path("ldraw"), path("shadow"), path("out"));
=======
    let (ldraw, shadow, out, by_hand) = (path("ldraw"), path("shadow"), path("out"), path("by-hand"));
>>>>>>> replace
<<<<<<< find
        command.args(["--build", &out]);
    }
=======
        command.args(["--build", &out]);
    }
    if args[0] == "connections" || args.get(1) == Some(&"remake") {
        command.args(["--by-hand", &by_hand]);
    }
>>>>>>> replace
<<<<<<< find
#[test]
fn remaking_a_part_with_no_reference_is_refused() {
=======
#[test]
fn remakes_a_parts_points_with_those_placed_by_hand_marked_as_a_build_marks_them() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    sources(dir);
    // The brick holds both halves of a pair, so both are filled.
    let half = |gender: &str| {
        serde_json::json!({ "type": "gen", "position": [0.0, 0.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": "cyl 8 4", "gender": gender, "group": "rim8_4", "match": "group", "mirror": "cor" } })
    };
    let points = serde_json::json!({ "without": [], "parts": [
        { "part": "3003", "note": "A test.", "points": [half("M"), half("F")] } ] });
    write_files(dir, &[("by-hand/points.json", &points.to_string())]);
    let folder = dir.join("by-hand");
    let ldraw = dir.join("ldraw");
    let recorded = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["by-hand", "record", "--part", "3003", "--ldraw"])
        .arg(&ldraw)
        .arg("--by-hand")
        .arg(&folder)
        .output()
        .unwrap();
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let reference = json(&dir.join("references/points/3003.json"));
    let written = json(&dir.join("out/connections/3003.json"));
    assert_eq!(reference["points"], written["points"]);
    let last = &reference["points"].as_array().unwrap()[5];
    assert_eq!(
        (&last["added"], &last["filled"]),
        (&Value::Bool(true), &Value::Bool(true))
    );
}

#[test]
fn remaking_a_part_with_no_reference_is_refused() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test references`
Expected: FAIL: `references remake` knows no `--by-hand`.

- [ ] **Step 3: Give the remake the points placed by hand**

```rust edit path=src/references/check.rs
<<<<<<< find
use crate::connections::convert::{CONNECTIONS_FOLDER, Written, arrange};
=======
use crate::connections::by_hand;
use crate::connections::convert::{CONNECTIONS_FOLDER, Written, arrange};
use crate::connections::fits;
>>>>>>> replace
<<<<<<< find
/// from (CHK-2a). The points are those a build writes into the part's file, less any placed by hand: its
/// tube points follow the others, each tube once (TCK-2). Returns which it remade.
///
/// # Errors
///
/// Fails when the part has no reference, or it cannot be resolved, or a file cannot be read or
/// written.
pub fn remake(library: &Library, shadow: &Library, references: &Path, name: &str) -> Result<Vec<&'static str>> {
=======
/// from (CHK-2a). The points are those a build writes into the part's file, those the folder `set_by_hand`
/// holds among them: its tube points follow the others, each tube once (TCK-2, CHE-5). Returns which it remade.
///
/// # Errors
///
/// Fails when the part has no reference, or it cannot be resolved, the points placed by hand are refused, or
/// a file cannot be read or written.
pub fn remake(
    library: &Library,
    shadow: &Library,
    set_by_hand: &Path,
    references: &Path,
    name: &str,
) -> Result<Vec<&'static str>> {
>>>>>>> replace
<<<<<<< find
        let points = arrange(&Inheritance::new(library, shadow).points(&key)?).points;
=======
        let by_hand = by_hand::read_points(set_by_hand)?;
        let converted: BTreeSet<String> = library.parts().iter().cloned().collect();
        let settled = by_hand::settle(
            &by_hand,
            &by_hand::read_sources(set_by_hand)?,
            library,
            shadow,
            &converted,
        )?;
        let inheritance = Inheritance::new(library, shadow).with_added(settled.points);
        let mut points = arrange(&inheritance.points(&key)?).points;
        fits::fill(&mut points, &by_hand.library_groups);
>>>>>>> replace
```

````markdown edit path=references/README.md
<<<<<<< find
points as a build writes them, less any placed by hand: the Shadow Library's points, then the tube
points, each tube once. It names no `types`, so it covers every kind.
=======
points as a build writes them: the Shadow Library's points, those placed by hand in `by-hand/`, or in
the folder `--by-hand` names, then the tube points, each tube once. It names no `types`, so it covers every kind.
>>>>>>> replace
<<<<<<< find
under CC BY-SA 4.0 with the rest of its file. `placements.json` is this repository's, under its MIT
license.
=======
under CC BY-SA 4.0 with the rest of its file, and so is a point marked `added`, placed by hand.
`placements.json` is this repository's, under its MIT license.
>>>>>>> replace
````

```rust edit path=src/main.rs
<<<<<<< find
        references: PathBuf,
        /// A part whose references to remake, by name, such as 3001; repeat for more.
=======
        references: PathBuf,
        /// The folder of what is set by hand.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// A part whose references to remake, by name, such as 3001; repeat for more.
>>>>>>> replace
<<<<<<< find
            references,
            parts,
=======
            references,
            by_hand,
            parts,
>>>>>>> replace
<<<<<<< find
                let remade = references_check::remake(&library, &shadow, &references, part)?;
=======
                let remade = references_check::remake(&library, &shadow, &by_hand, &references, part)?;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test references`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/references/check.rs references/README.md tests/references.rs src/main.rs
git commit -m "feat(references): remake a reference with the points placed by hand"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Place the tires, wheels, glass and frame

**Implements:** TIR-1, GLS-1, HAN-2, HAN-5

**Test:** `cargo test --locked --test by_hand_points`

**Files:**
- Modify: `by-hand/points.json`, `by-hand/README.md`
- Modify, by command: `by-hand/sources.json`
- Test: `tests/by_hand_points.rs`

**Interfaces:**
- Consumes: The entries `read_points` takes (Task 1).
- Produces: Entries for `15038`, `23799`, `23800`, `37383`, `44771`, `60593`, `60602` and `68577`, with their files' checksums as `by-hand record` wrote them; the three library groups; how to place a fit point, in `by-hand/README.md`.

- [ ] **Step 1: Write the failing test: each of the eight parts has the point its partner's assembly puts there**

```rust edit path=tests/by_hand_points.rs
<<<<<<< find
//! it was made from.
=======
//! it was made from. TIR-1, GLS-1, HAN-2 and CHE-5: so do the first tires, wheels, glass and frames, each
//! with the points of its partner.
>>>>>>> replace
<<<<<<< find
use brick_part_data::connections::by_hand::{Entry, JointKind, read_points, read_sources};

=======
use brick_part_data::connections::by_hand::{Entry, JointKind, read_points, read_sources};
use brick_part_data::connections::convert::Written;

>>>>>>> replace
<<<<<<< find
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if point.kind == "fgr" {
=======
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if JointKind::of(&point.kind, &point.values).is_some_and(JointKind::is_fit) {
                // What reading the file refuses one for is its values and directions.
                continue;
            }
            if point.kind == "fgr" {
>>>>>>> replace
<<<<<<< find
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
=======
}

/// The one fit point of the part `name`.
fn fit(parts: &[Entry], name: &str) -> Written {
    let entry = parts.iter().find(|entry| entry.part == name);
    let points = &entry.unwrap_or_else(|| panic!("{name} has no points")).points;
    assert_eq!(points.len(), 1, "{name}");
    points[0].clone()
}

#[test]
fn the_tires_and_glass_the_set_models_use_have_the_points_of_their_partners() {
    let parts = read_points(&folder()).unwrap().parts;
    // Each part, the assembly's place for its partner's point, and their group: an assembly has the glass and
    // the tire 23799 at its own origin, and the tire 23798, of the same inside as 44771, there too.
    for (part, kind, position, group) in [
        ("44771", JointKind::Tire, [0.0, 0.0, 0.0], "rim65_76"),
        ("15038", JointKind::Wheel, [0.0, 0.0, -3.0], "rim65_76"),
        ("23799", JointKind::Tire, [0.0, 0.0, 0.0], "rim74_96"),
        ("23800", JointKind::Wheel, [0.0, 0.0, 0.0], "rim74_96"),
        ("37383", JointKind::Wheel, [0.0, 0.0, 26.4], "rim74_96"),
        ("68577", JointKind::Wheel, [0.0, 0.0, 26.4], "rim74_96"),
        ("60602", JointKind::Glass, [0.0, 33.5, -5.0], "glass60602"),
        ("60593", JointKind::Frame, [0.0, 33.5, -5.0], "glass60602"),
    ] {
        let point = fit(&parts, part);
        assert_eq!(JointKind::of(&point.kind, &point.values), Some(kind), "{part}");
        assert_eq!(point.position, position, "{part}");
        assert_eq!(point.values["group"], group, "{part}");
        let along_z = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];
        let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            point.orientation,
            if kind.is_rim() { along_z } else { as_drawn },
            "{part}"
        );
    }
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test by_hand_points`
Expected: FAIL: `the_tires_and_glass_the_set_models_use_have_the_points_of_their_partners` finds no points for `44771`.

- [ ] **Step 3: Place the points, keep the files they were made from, and say how it is done**

```json edit path=by-hand/points.json
<<<<<<< find
        {"type": "gen", "position": [0.0, 40.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
=======
        {"type": "gen", "position": [0.0, 40.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 8", "gender": "M", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "15038",
      "note": "A wheel, with the middle of its rim where LDraw's 15038c01 has the middle of its tire 23798. The group is named for the rim: 65 LDU in radius under the tire, with 76 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -3.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 70 42", "gender": "M", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "23799",
      "note": "A tire, at the middle of its inside, which is even about its origin.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 74 48", "gender": "F", "group": "rim74_96", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "23800",
      "note": "A wheel, with the middle of its rim where LDraw's 23800c01 has the middle of its tire 23799.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 78 52", "gender": "M", "group": "rim74_96", "match": "group", "mirror": "cor"}}
      ]
>>>>>>> replace
<<<<<<< find
    {
      "part": "3779",
=======
    {
      "part": "37383",
      "note": "A wheel, with the middle of its rim where LDraw's 37383c01 has the middle of its tire 23799. The group is named for the rim: 74 LDU in radius under the tire, with 96 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 26.4], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 78 52", "gender": "M", "group": "rim74_96", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3779",
>>>>>>> replace
<<<<<<< find
        {"type": "fgr", "position": [20.0, 2.0, -20.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
=======
        {"type": "fgr", "position": [20.0, 2.0, -20.0], "orientation": [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"genderofs": "M", "group": "lckHng", "mirror": "cor", "seq": "8"}}
      ]
    },
    {
      "part": "44771",
      "note": "A tire, at the middle of its inside, which is even about its origin. No LDraw assembly has it on a wheel. Its inside is that of the tire 23798, 64.86 LDU in radius and 76 wide, so it goes on that tire's wheel, 15038, as set 42077-1 has it.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
>>>>>>> replace
<<<<<<< find
    {
      "part": "61053",
=======
    {
      "part": "60593",
      "note": "A frame, at the middle of the pane of its glass 60602, which LDraw's 60593c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 33.5, -5.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16.5 31.5 2", "gender": "F", "group": "glass60602", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "60602",
      "note": "Window glass, at the middle of its pane. LDraw's 60593c01 has it in the frame 60593, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 33.5, -5.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16.5 31.5 2", "gender": "M", "group": "glass60602", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "61053",
>>>>>>> replace
<<<<<<< find
        {"type": "gen", "position": [40.0, 10.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
=======
        {"type": "gen", "position": [40.0, 10.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "sph 12.7", "gender": "F", "group": "techBallJnt", "match": "size", "mirror": "cor", "placement": "free"}}
      ]
    },
    {
      "part": "68577",
      "note": "A wheel, with the middle of its rim where LDraw's 68577c01 has the middle of its tire 23799.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 26.4], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 78 52", "gender": "M", "group": "rim74_96", "match": "group", "mirror": "cor"}}
      ]
>>>>>>> replace
<<<<<<< find
      "why": "Its three fingers are beams with pin holes, and none turns on another part's fingers."
    }
  ]
}
=======
      "why": "Its three fingers are beams with pin holes, and none turns on another part's fingers."
    }
  ],
  "library_groups": ["rim42_31", "rim47_31", "rim8_6"]
}
>>>>>>> replace
```

````markdown edit path=by-hand/README.md
<<<<<<< find
  the ball points of ball joints, and the tube points of tubes a part draws without a tube file. Each
  entry under `parts` names a part, says in `note` how its points were placed, and gives them as a
  connection-point file holds them. `without` lists the parts looked at and given no finger or ball
  point, with why.
=======
  the ball points of ball joints, the tube points of tubes a part draws without a tube file, and the fit
  points of tires, wheels, window glass and frames. Each entry under `parts` names a part, says in `note`
  how its points were placed, and gives them as a connection-point file holds them. `without` lists the
  parts looked at and given no finger, ball, tire or glass point, with why. `library_groups` names the
  Shadow Library's own groups whose points are fit points too: a build refuses a name no point of that
  library has, and the release's readme lists them.
>>>>>>> replace
<<<<<<< find
another part that holds this one: the entry is still needed.

=======
another part that holds this one: the entry is still needed.

## Placing a fit point

A tire joins its wheel, and glass its frame, where a fit point of each meet. `type` is `gen`, and all five
`values` are needed:

- `group` is a name shared by the parts that fit: for tires and wheels `rim`, the smallest radius on the
  wheel where the tire touches it and the distance between the ridges that hold the tire, in whole LDU, as in
  `rim65_76`; for glass and frames `glass` and the first glass by name, as in `glass60602`. When the Shadow
  Library has a name for the fit, use that one, and list it under `library_groups`.
- `gender` is `F` for a tire or a frame, and `M` for a wheel or glass.
- `bounding` is the shape: `cyl` with a radius and half a length for a tire or a wheel, `box` with half its
  size along x, y and z for glass or a frame, in LDU. The sizes describe the part, and nothing compares them.
- `mirror` is `cor`, and `match` is `group`.

A tire's point is at the middle of the part of its inside that sits on the wheel, and the wheel's is where
that middle comes when the tire is on. The y direction, the second column of the `orientation`, lies along the
axle. This is a tire whose axle is z:

```json
{ "type": "gen", "position": [0, 0, 0], "orientation": [1, 0, 0, 0, 0, -1, 0, 1, 0],
  "values": { "bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor" } }
```

Glass and its frame each have a point at the middle of the pane, the same place and the same three directions
once the glass is in, with z square to the pane. This is glass in the x and y directions:

```json
{ "type": "gen", "position": [0, 33.5, -5], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
  "values": { "bounding": "box 16.5 31.5 2", "gender": "M", "group": "glass60602", "match": "group", "mirror": "cor" } }
```

A build refuses a fit point with one of these values missing or wrong, or whose three directions are not one
unit long, square to each other and right-handed. The note says where the place came from: the LDraw assembly
that has the two together, a tire with the same inside, or what the drawing shows.

When the Shadow Library's own point of the same kind stands in a part, the entry's gives way to it. To keep
both, give the entry `beside`, with the `group` of that library's point, or `null` when it has none:

```json
{ "part": "6014a", "beside": "rim8_6", "note": "...", "points": [] }
```

The build compares each pair with every LDraw assembly that has the two together, and prints one that is more
than 1 LDU or 1 degree off, a point no part joins, and an assembly whose two parts are of different groups.
None of these fails the build. The run report lists them under `fits`.

>>>>>>> replace
<<<<<<< find
  uses that one. Remove the entry's points of that kind.
=======
  uses that one. Remove the entry's points of that kind. When it was a fit point, the partners may be of
  another group than the Shadow Library's: give them its name, and add the name to `library_groups`. The build
  prints the part until then.
>>>>>>> replace
````

- [ ] **Step 4: Keep the checksums of the files the eight parts were made from**

With the LDraw library that `sources/pins.json` names, unpacked in an empty scratch folder, `<scratch>`, outside the repository:

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --dir <scratch>
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw --part 15038 --part 23799 \
  --part 23800 --part 37383 --part 44771 --part 60593 --part 60602 --part 68577
git diff --stat by-hand/sources.json
```
Expected: the checksum is the one `sources/pins.json` gives; the command prints `kept the files of 8 parts`; the diff is 8 lines added and none removed. The file is not printed here, being checksums alone. It is recorded as an amendment, "written by the command this task names".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test by_hand_points`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add by-hand/points.json by-hand/sources.json by-hand/README.md tests/by_hand_points.rs
git commit -m "feat(by-hand): place the tires, wheels, glass and frame the set models use"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 4: Check the points against LDraw's assemblies

**Implements:** CHE-1, CHE-2, CHE-4, CHE-5, FUL-2

**Test:** `cargo test --locked --test fits --test run_report`

**Files:**
- Create: `src/checks/fits.rs`
- Modify: `src/checks.rs`, `src/checks/report.rs`, `src/main.rs`
- Test: `tests/fits.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: `connections.json`'s `fits`, `by_hand.unlisted` and each part's `filled` (Task 1); `names::read` and `End`; `inherit::through`; `Library::parts`.
- Produces: `checks::fits::{Report, OutOfPlace, Alone, OtherGroups, Together, check, write, read, REPORT_FILE}`; `fits.json` in the build's folder; `fits` in the run report; a line on the build's output, and one on its error output for each thing found.

- [ ] **Step 1: Write the failing tests: assemblies that agree and that do not, two wheels on one axle, a seat with two points, a turned pane, a print, a point nothing joins, and the report's counts**

```rust path=tests/fits.rs
//! CHE-1, CHE-2 and CHE-4: every assembly that holds both halves of a pair is compared with
//! where the points put them, a print in it taken for its plain part; and a point nothing joins and an
//! assembly whose halves are of two groups are listed.

use std::path::Path;

use brick_part_data::checks::fits::{self, Alone, OtherGroups, Report};
use brick_part_data::connections::by_hand::JointKind;
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// An orientation whose y direction, the axle, is z.
const ALONG_Z: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];

/// A fit point of a part, by hand when `added`.
fn point(gender: &str, shape: &str, group: &str, z: f64, added: bool) -> Value {
    let mut point = json!({ "type": "gen", "position": [0.0, 0.0, z], "orientation": ALONG_Z,
        "values": { "bounding": format!("{shape} 9 9 9"), "gender": gender, "group": group } });
    if added {
        point["added"] = true.into();
    }
    point
}

fn tire(group: &str) -> Value {
    json!([point("F", "cyl", group, 0.0, true)])
}

fn wheel(group: &str) -> Value {
    json!([point("M", "cyl", group, 0.0, true)])
}

/// Writes, in `dir`, a build whose parts have the fit points `points` and an LDraw library of those parts
/// and `assemblies`, each a name and the lines of its file, and checks the one against the other.
fn check(dir: &Path, points: &Value, assemblies: &[(&str, String)]) -> Report {
    let parts: Vec<&String> = points.as_object().unwrap().keys().collect();
    let list = json!({ "parts": [ { "connections": { "filled": 2 } }, { "connections": {} }, {} ],
        "by_hand": { "given": parts, "stale": {}, "lost": {}, "unneeded": {}, "unlisted": { "9": ["rim9_9", null] } },
        "fits": { "library_groups": ["rim8_6"], "points": points,
                  "without": [ { "part": "7", "kind": "glass", "why": "No frame fits it." } ] } });
    let mut ends: serde_json::Map<String, Value> = parts
        .iter()
        .map(|part| ((*part).clone(), json!({ "end": "exact" })))
        .collect();
    ends.insert(
        "tire-print".to_owned(),
        json!({ "end": "stand_in", "part": "tire", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] }),
    );
    let mut files: Vec<(String, String)> = parts
        .iter()
        .map(|part| (format!("ldraw/parts/{part}.dat"), "0 A part\n".to_owned()))
        .collect();
    files.push(("ldraw/parts/tire-print.dat".to_owned(), "0 A print\n".to_owned()));
    files.push(("connections.json".to_owned(), list.to_string()));
    files.push(("names.json".to_owned(), json!({ "names": ends }).to_string()));
    files.extend(
        assemblies
            .iter()
            .map(|(name, lines)| (format!("ldraw/parts/{name}.dat"), format!("0 An assembly\n{lines}"))),
    );
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    let report = fits::check(dir, &Library::open(&dir.join("ldraw")).unwrap()).unwrap();
    fits::write(&report, dir).unwrap();
    report
}

/// A reference to `name` at `x`, 0, `z`.
fn at(name: &str, x: f64, z: f64) -> String {
    format!("1 16 {x} 0 {z} {IDENTITY} {name}.dat\n")
}

/// Each assembly found out of place, with its two parts.
fn out_of_place(report: &Report) -> Vec<(&str, [&str; 2])> {
    report
        .out_of_place
        .iter()
        .map(|found| (found.assembly.as_str(), found.parts.each_ref().map(String::as_str)))
        .collect()
}

#[test]
fn compares_every_assembly_with_where_the_points_put_its_tire() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "tire": tire("a"), "wheel": wheel("a") });
    let report = check(
        dir.path(),
        &points,
        &[
            ("a-right", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 0.0)),
            ("b-near", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 1.0)),
            ("c-far", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 1.5)),
            ("d-beside", at("wheel", 0.0, 0.0) + &at("tire", 5.0, 0.0)),
            (
                "e-round",
                at("wheel", 0.0, 0.0) + "1 16 0 0 0 0 1 0 1 0 0 0 0 -1 tire.dat\n",
            ),
            (
                "f-tilted",
                at("wheel", 0.0, 0.0)
                    + "1 16 0 0 0 1 0 0 0 0.999390827 0.034899497 0 -0.034899497 0.999390827 tire.dat\n",
            ),
            ("g-print", at("wheel", 0.0, 0.0) + &at("tire-print", 0.0, 7.0)),
            ("h-inside", at("a-right", 100.0, 0.0) + &at("wheel", 0.0, 0.0)),
            ("i-alone", at("tire", 0.0, 0.0)),
        ],
    );
    assert_eq!(report.checked, 8);
    assert_eq!(
        out_of_place(&report),
        [
            ("c-far", ["wheel", "tire"]),
            ("d-beside", ["wheel", "tire"]),
            ("f-tilted", ["wheel", "tire"]),
            ("g-print", ["wheel", "tire"]),
        ]
    );
    let far = &report.out_of_place[0];
    assert_eq!((far.is_at, far.put_at), ([0.0, 0.0, 1.5], [0.0, 0.0, 0.0]));
    assert!((report.out_of_place[2].turned - 2.0).abs() < 0.01);
}

#[test]
fn holds_each_tire_against_the_nearest_wheel_on_its_axle_and_the_point_of_its_own_group() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "big-tire": tire("b"), "tire": tire("a"), "wheel": wheel("a"),
        // Two points of one seat, as wheel 6014a has: the nearer is of another group.
        "both": [point("M", "cyl", "rim8_6", 1.0, false), point("M", "cyl", "b", -0.5, true)],
    });
    let report = check(
        dir.path(),
        &points,
        &[
            (
                "axle",
                at("wheel", 0.0, 0.0) + &at("both", 0.0, 40.0) + &at("tire", 0.0, 0.5) + &at("big-tire", 0.0, 40.4),
            ),
            ("wrong", at("wheel", 0.0, 0.0) + &at("big-tire", 0.0, 0.0)),
        ],
    );
    assert_eq!(out_of_place(&report), []);
    assert_eq!(report.checked, 1);
    assert_eq!(
        report.other_groups,
        [OtherGroups {
            assembly: "wrong".to_owned(),
            parts: ["wheel".to_owned(), "big-tire".to_owned()],
            groups: ["a".to_owned(), "b".to_owned()],
        }]
    );
}

#[test]
fn holds_glass_to_every_direction_of_its_frame() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "frame": [point("F", "box", "g", 0.0, true)], "glass": [point("M", "box", "g", 0.0, true)] });
    let report = check(
        dir.path(),
        &points,
        &[
            ("right", at("frame", 0.0, 0.0) + &at("glass", 0.0, 0.0)),
            (
                "turned",
                at("frame", 0.0, 0.0) + "1 16 0 0 0 -1 0 0 0 1 0 0 0 -1 glass.dat\n",
            ),
        ],
    );
    assert_eq!(out_of_place(&report), [("turned", ["frame", "glass"])]);
}

#[test]
fn does_not_check_a_pair_with_no_point_placed_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    let own = |gender: &str| json!([point(gender, "cyl", "rim8_6", 0.0, false)]);
    let points = json!({ "tire": own("F"), "wheel": own("M") });
    let report = check(
        dir.path(),
        &points,
        &[("apart", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 2.0))],
    );
    assert_eq!((report.checked, report.pairs), (0, 1));
    assert!(report.out_of_place.is_empty() && report.alone.is_empty() && report.placed.is_empty());
}

#[test]
fn counts_the_points_and_lists_one_that_nothing_joins() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "tire": tire("a"), "wheel": wheel("a"), "wheel-2": wheel("a"), "lone": tire("b"),
        "frame": [point("F", "box", "b", 0.0, true)],
    });
    let report = check(dir.path(), &points, &[]);
    assert_eq!(
        report.placed,
        [(JointKind::Tire, 2), (JointKind::Wheel, 2), (JointKind::Frame, 1)].into()
    );
    assert_eq!(report.without, [(JointKind::Glass, 1)].into());
    assert_eq!((report.pairs, report.filled), (2, 2));
    assert_eq!(report.unlisted["9"], [None, Some("rim9_9".to_owned())].into());
    let alone = |part: &str, kind| Alone {
        part: part.to_owned(),
        kind,
        group: "b".to_owned(),
    };
    assert_eq!(
        report.alone,
        [alone("frame", JointKind::Frame), alone("lone", JointKind::Tire)],
        "the same group does not join a tire to a frame"
    );
}
```

```rust edit path=tests/run_report.rs
<<<<<<< find
    dir.join("release/part-data-1.1.0.zip")
}

/// A build of three parts: 3001, printed and converted as its own shape, with every output; 3002 too
=======
    dir.join("release/part-data-1.1.0.zip")
}

/// What the check of fit points found.
const FITS: &str = r#"{ "placed": { "tire": 2, "wheel": 4 }, "without": { "glass": 1 }, "pairs": 3, "checked": 5,
    "filled": 8, "out_of_place": [ { "assembly": "15038c01", "parts": ["15038", "44771"], "is_at": [0.0, 0.0, 3.0],
    "put_at": [0.0, 0.0, 0.0], "turned": 0.0 } ], "alone": [ { "part": "7860", "kind": "tire", "group": "rim1_1" } ],
    "other_groups": [], "unlisted": {}, "together": [] }"#;

/// A build of three parts: 3001, printed and converted as its own shape, with every output; 3002 too
>>>>>>> replace
<<<<<<< find
            ("connections.json", &connections.to_string()),
            ("joints.json", &joints.to_string()),
=======
            ("connections.json", &connections.to_string()),
            ("fits.json", FITS),
            ("joints.json", &joints.to_string()),
>>>>>>> replace
<<<<<<< find
        assert!(run.processor.is_some() && run.peak_memory_bytes.is_some());
    }
}
=======
        assert!(run.processor.is_some() && run.peak_memory_bytes.is_some());
    }
}

#[test]
fn gives_what_the_check_of_fit_points_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    let report = serde_json::to_value(&report).unwrap();
    assert_eq!(report["fits"], serde_json::from_str::<Value>(FITS).unwrap());
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test fits --test run_report`
Expected: FAIL: the tests do not compile, since `checks::fits` does not exist.

- [ ] **Step 3: Walk the assemblies, compare, and report**

```rust path=src/checks/fits.rs
//! Whether tires sit on their wheels, and glass in its frames, where LDraw's assemblies have them, going by
//! the parts' fit points (CHE-1), and the points nothing joins (CHE-2). Nothing here fails a build: a sources
//! update can move an assembly.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{self, JointKind};
use crate::connections::convert::{LIST_FILE, Written};
use crate::connections::fits::{
    Fits, ON_AXLE, SEAT, TOGETHER, TURNED, apart, from_axle, group, kind, length, line_turned, turned,
};
use crate::connections::inherit::{Connection, through};
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::{Library, part_name};
use crate::tables::names::{self, End, NAMES_FILE};

/// What the check found, inside the build's folder.
pub const REPORT_FILE: &str = "fits.json";
/// How far, in LDU along any axis, an assembly may have a tire or glass from where the points put it (CHE-1).
const OUT_OF_PLACE: f64 = 1.0;

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// How many fit points are placed by hand, by what they are on (CHE-4).
    pub placed: BTreeMap<JointKind, usize>,
    /// How many tires and glasses were looked at and left without a point (HAN-4).
    pub without: BTreeMap<JointKind, usize>,
    /// How many pairs of parts the fit points join.
    pub pairs: usize,
    /// How many assemblies hold a pair with a point placed by hand, and were compared.
    pub checked: usize,
    /// How many fit points stand in an assembly that holds their partner already (FUL-1).
    pub filled: usize,
    /// The assemblies that have a tire or glass elsewhere than its points put it (CHE-1).
    pub out_of_place: Vec<OutOfPlace>,
    /// The points placed by hand that no part in the release joins (CHE-2).
    pub alone: Vec<Alone>,
    /// The assemblies whose two halves both have a fit point, but not of one group (CHE-2).
    pub other_groups: Vec<OtherGroups>,
    /// The parts whose points by hand gave way to a point of a group that is not a library group, with those
    /// groups (CHE-2).
    pub unlisted: BTreeMap<String, BTreeSet<Option<String>>>,
    /// The pairs an assembly has together, each once for each assembly, those with no point placed by hand
    /// among them.
    pub together: Vec<Together>,
}

/// A tire or glass that an assembly has elsewhere than its points put it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutOfPlace {
    /// The assembly.
    pub assembly: String,
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// Where the assembly has the tire's or glass's point, in its own coordinates.
    pub is_at: Point,
    /// Where the wheel's or frame's point puts it.
    pub put_at: Point,
    /// How far its axle or its pane is turned from there, in degrees.
    pub turned: f64,
}

/// A point placed by hand that no part joins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alone {
    /// The part.
    pub part: String,
    /// What the point is on.
    pub kind: JointKind,
    /// Its group.
    pub group: String,
}

/// Two parts an assembly has together whose points are not of one group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtherGroups {
    /// The assembly.
    pub assembly: String,
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// Each part's group.
    pub groups: [String; 2],
}

/// Two parts of one group that an assembly has together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Together {
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// The assembly.
    pub assembly: String,
    /// Whether it has them where their points put them.
    pub agrees: bool,
}

/// The connections list as this check reads it.
#[derive(Deserialize)]
struct ListView {
    by_hand: by_hand::Report,
    fits: Fits,
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    connections: Option<FilledView>,
}

#[derive(Deserialize)]
struct FilledView {
    #[serde(default)]
    filled: usize,
}

/// A part's fit point, where a file that holds the part has it.
#[derive(Clone, Debug)]
struct Found {
    part: String,
    kind: JointKind,
    point: Connection,
}

impl Found {
    fn group(&self) -> &str {
        self.point.values.get("group").map_or("", String::as_str)
    }
}

/// Finds the fit points of the parts each file holds, a print's being its plain part's.
struct Finder<'a> {
    library: &'a Library,
    fits: &'a Fits,
    names: &'a BTreeMap<String, End>,
    known: HashMap<String, Arc<Vec<Found>>>,
}

impl Finder<'_> {
    /// The fit points of the parts in the file under `key`, in its coordinates. A file that is missing, does
    /// not read, or holds itself gives none: converting it says why.
    fn find(&mut self, key: &str) -> Arc<Vec<Found>> {
        if let Some(known) = self.known.get(key) {
            return Arc::clone(known);
        }
        self.known.insert(key.to_owned(), Arc::default());
        let name = part_name(key);
        let found = if let Some(points) = self.fits.points.get(name) {
            points.iter().filter_map(|point| self.own(name, point)).collect()
        } else if let Some(End::StandIn(plain)) = self.names.get(name) {
            let points = self.find(&format!("{}.dat", plain.part));
            placed(&points, &plain.rotation, &plain.position)
        } else if self.library.is_primitive(key) {
            Vec::new()
        } else {
            let lines = self.library.read(key).map_or_default(|file| file.lines);
            let mut all = Vec::new();
            for line in &lines {
                if let Line::Reference {
                    position,
                    rotation,
                    file,
                    ..
                } = line
                {
                    let points = self.find(&Library::key(file));
                    all.extend(placed(&points, rotation, position));
                }
            }
            all
        };
        let found = Arc::new(found);
        self.known.insert(key.to_owned(), Arc::clone(&found));
        found
    }

    fn own(&self, part: &str, point: &Written) -> Option<Found> {
        let mut own = Connection::by_hand(point);
        own.added = point.added;
        Some(Found {
            part: part.to_owned(),
            kind: kind(point, &self.fits.library_groups)?,
            point: own,
        })
    }
}

/// `points`, as a reference places them.
fn placed(points: &[Found], rotation: &[f64; 9], position: &Point) -> Vec<Found> {
    let place = |found: &Found| {
        Some(Found {
            point: through(&found.point, rotation, position)?,
            ..found.clone()
        })
    };
    points.iter().filter_map(place).collect()
}

/// The wheel that `half`, a tire, is on, or the frame that it, a glass, is in, among the parts of one
/// assembly. A tire is on the nearest wheel along its axle line, and glass in the nearest frame; of the
/// points of one seat, the one of its own group comes first. A tire on no wheel's axle line, which a point
/// typed wrong leaves, is held against the nearest wheel of its group.
fn partner<'a>(half: &Found, all: &'a [Found]) -> Option<&'a Found> {
    let gap = |other: &Found| length(&apart(&half.point.position, &other.point.position));
    let others = || all.iter().filter(|other| half.kind.partner() == Some(other.kind));
    let same_group = |other: &&Found| other.group() == half.group();
    let nearest = |found: &mut dyn Iterator<Item = &'a Found>| found.min_by(|a, b| gap(a).total_cmp(&gap(b)));
    let on_axle = |other: &&Found| {
        let (_, off) = from_axle(&half.point.position, &other.point.position, &other.point.orientation);
        !half.kind.is_rim() || off <= ON_AXLE
    };
    let Some(first) = nearest(&mut others().filter(on_axle)) else {
        return nearest(&mut others().filter(same_group));
    };
    let one_place = if half.kind.is_rim() { SEAT } else { TOGETHER };
    let beside = |other: &&Found| length(&apart(&first.point.position, &other.point.position)) <= one_place;
    nearest(&mut others().filter(on_axle).filter(beside).filter(same_group)).or(Some(first))
}

/// How far `half` is turned from the way its partner's point puts it, in degrees: a tire's axle from the
/// wheel's, either way round, and glass in any direction (CHE-1).
fn turn_between(half: &Found, partner: &Found) -> f64 {
    let (a, b) = (&half.point.orientation, &partner.point.orientation);
    if half.kind.is_rim() {
        line_turned(a, b)
    } else {
        (0..3).map(|at| turned(a, b, at)).fold(0.0, f64::max)
    }
}

/// Checks the fit points of the build in `build`, made from `library`, against every assembly of the library
/// and against each other.
///
/// # Errors
///
/// Fails when the connections list or the names' ends cannot be read.
pub fn check(build: &Path, library: &Library) -> Result<Report> {
    let list: ListView = read_json(&build.join(LIST_FILE))?;
    let ends = names::read(&build.join(NAMES_FILE))?;
    let mut report = Report {
        filled: list
            .parts
            .iter()
            .filter_map(|part| Some(part.connections.as_ref()?.filled))
            .sum(),
        unlisted: list.by_hand.unlisted,
        ..Report::default()
    };
    for without in &list.fits.without {
        *report.without.entry(without.kind).or_default() += 1;
    }
    report.pairs = pairs(&list.fits).len();
    for (part, point, kind) in each(&list.fits).filter(|(_, point, _)| point.added) {
        *report.placed.entry(kind).or_default() += 1;
        let joins = |(_, other, other_kind): (&String, &Written, JointKind)| {
            kind.partner() == Some(other_kind) && group(other) == group(point)
        };
        if !each(&list.fits).any(joins) {
            report.alone.push(Alone {
                part: part.clone(),
                kind,
                group: group(point).to_owned(),
            });
        }
    }
    let mut finder = Finder {
        library,
        fits: &list.fits,
        names: &ends,
        known: HashMap::new(),
    };
    for key in library.parts() {
        let assembly = part_name(key);
        // A print and an old name hold what the part they are drawn as does, which is checked by itself.
        if matches!(ends.get(assembly), Some(End::StandIn(_) | End::Renamed(_))) {
            continue;
        }
        compare(assembly, &finder.find(key), &mut report);
    }
    Ok(report)
}

/// Compares each tire and glass in `all`, the fit points of one assembly, with where its partner's point
/// puts it, into `report`.
fn compare(assembly: &str, all: &[Found], report: &mut Report) {
    let mut compared = false;
    for half in all
        .iter()
        .filter(|found| matches!(found.kind, JointKind::Tire | JointKind::Glass))
    {
        let Some(partner) = partner(half, all) else { continue };
        let parts = [partner.part.clone(), half.part.clone()];
        if partner.group() != half.group() {
            report.other_groups.push(OtherGroups {
                assembly: assembly.to_owned(),
                parts,
                groups: [partner.group().to_owned(), half.group().to_owned()],
            });
            continue;
        }
        let turned = turn_between(half, partner);
        let gap = apart(&half.point.position, &partner.point.position);
        let agrees = turned <= TURNED && gap.iter().all(|gap| gap.abs() <= OUT_OF_PLACE);
        let by_hand = half.point.added || partner.point.added;
        compared |= by_hand;
        if by_hand && !agrees {
            report.out_of_place.push(OutOfPlace {
                assembly: assembly.to_owned(),
                parts: parts.clone(),
                is_at: half.point.position,
                put_at: partner.point.position,
                turned,
            });
        }
        report.together.push(Together {
            parts,
            assembly: assembly.to_owned(),
            agrees,
        });
    }
    report.checked += usize::from(compared);
}

/// Every fit point of `fits`, with its part and its kind.
fn each(fits: &Fits) -> impl Iterator<Item = (&String, &Written, JointKind)> {
    fits.points.iter().flat_map(move |(part, points)| {
        points
            .iter()
            .filter_map(move |point| Some((part, point, kind(point, &fits.library_groups)?)))
    })
}

/// Every pair of parts the points of `fits` join, by the two parts' names, the wheel or frame first. Two
/// parts that can join in several ways are one pair.
fn pairs(fits: &Fits) -> BTreeSet<[&str; 2]> {
    let mut pairs = BTreeSet::new();
    for (first, socket, kind) in each(fits).filter(|(.., kind)| matches!(kind, JointKind::Wheel | JointKind::Frame)) {
        for (second, ..) in
            each(fits).filter(|(_, half, other)| kind.partner() == Some(*other) && group(half) == group(socket))
        {
            pairs.insert([first.as_str(), second.as_str()]);
        }
    }
    pairs
}

/// Writes what the check found into the build's folder.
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

/// Reads what the check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold what the check found.
pub fn read(build: &Path) -> Result<Report> {
    read_json(&build.join(REPORT_FILE))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

```rust edit path=src/checks.rs
<<<<<<< find

pub mod joints;
=======

pub mod fits;
pub mod joints;
>>>>>>> replace
```

```rust edit path=src/checks/report.rs
<<<<<<< find

use crate::checks::joints::{self, JointsReport};
=======

use crate::checks::fits;
use crate::checks::joints::{self, JointsReport};
>>>>>>> replace
<<<<<<< find
    pub by_hand: by_hand::Report,
    /// What became of the tubes (TCK-3).
=======
    pub by_hand: by_hand::Report,
    /// What became of the fit points of tires, wheels, glass and frames (CHE-1 to CHE-4).
    pub fits: fits::Report,
    /// What became of the tubes (TCK-3).
>>>>>>> replace
<<<<<<< find
        by_hand: list.by_hand,
        tubes: Tubes {
=======
        by_hand: list.by_hand,
        fits: fits::read(build)?,
        tubes: Tubes {
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::{joints as joints_check, overlap, prints, results, review};
=======
use brick_part_data::checks::{fits as fits_check, joints as joints_check, overlap, prints, results, review};
>>>>>>> replace
<<<<<<< find
    let prints = prints_check(&build, &files)?;
    let unreached = package(
=======
    let prints = prints_check(&build, &files)?;
    check_fits(&build, &files)?;
    let unreached = package(
>>>>>>> replace
<<<<<<< find
    }
    Ok(report)
}

=======
    }
    Ok(report)
}

/// Checks where the fit points of the build in `build` put tires and glass against the assemblies of
/// `library`, and writes what it found there (CHE-1, CHE-2).
fn check_fits(build: &Path, library: &Library) -> Result<()> {
    let report = fits_check::check(build, library)?;
    fits_check::write(&report, build)?;
    for found in &report.out_of_place {
        let ([first, second], [x, y, z], [px, py, pz]) = (&found.parts, found.is_at, found.put_at);
        eprintln!(
            "{}: has {second} at {x} {y} {z}, where the point of {first} puts it at {px} {py} {pz}, turned by {:.1} \
             degrees",
            found.assembly, found.turned
        );
    }
    for alone in &report.alone {
        eprintln!("{}: no part joins its point of the group {}", alone.part, alone.group);
    }
    for found in &report.other_groups {
        let ([first, second], [one, other]) = (&found.parts, &found.groups);
        eprintln!(
            "{}: has {second}, of the group {other}, on {first}, of the group {one}",
            found.assembly
        );
    }
    for part in report.unlisted.keys() {
        eprintln!("{part}: the Shadow Library's own point is used, but its group is not a library group");
    }
    println!(
        "{} fit points placed by hand; {} pairs; {} assemblies checked, {} out of place; {} points filled",
        report.placed.values().sum::<usize>(),
        report.pairs,
        report.checked,
        report.out_of_place.len(),
        report.filled
    );
    Ok(())
}

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test fits --test run_report`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/checks/fits.rs src/checks.rs src/checks/report.rs src/main.rs tests/fits.rs tests/run_report.rs
git commit -m "feat(checks): check fit points against LDraw's assemblies"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 5: Draw the pairs on the review page

**Implements:** PAG-1, PAG-2, PAG-3

**Test:** `cargo test --locked --test fits --test review --test run_report && npm run viewer:types`

**Files:**
- Modify: `src/checks/fits.rs`, `src/checks/joints.rs`, `src/checks/review.rs`, `src/checks/sample.rs`, `review/types/data.type.ts`, `review/types/joint.type.ts`, `review/viewer.ts`, `src/main.rs`
- Test: `review/list.test.ts`, `tests/fits.rs`, `tests/review.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: `checks::fits::Report` and `pairs` (Task 4), `joints::{Drawn, Pose}`, `by_hand::Report::only_fits` (Task 1), `changes.json`, and the viewer's `seeThrough`.
- Produces: `checks::fits::sample(build) -> Result<Vec<Drawn>>`; `Drawn::see_through`; the page's `joint_shapes`, a map by part name, in place of each joint's `shapes`.

- [ ] **Step 1: Write the failing tests: which pairs are drawn, when, and what is said of each; the pose that puts them together; each shape once; and a part left to the pairs**

```ts edit path=review/list.test.ts
<<<<<<< find
  return { parts: [first, second], about: "", why: "", poses: [], shapes: ["", ""] };
=======
  return { parts: [first, second], about: "", why: "", poses: [] };
>>>>>>> replace
```

```rust edit path=tests/fits.rs
<<<<<<< find
//! CHE-1, CHE-2 and CHE-4: every assembly that holds both halves of a pair is compared with
//! where the points put them, a print in it taken for its plain part; and a point nothing joins and an
//! assembly whose halves are of two groups are listed.
=======
//! CHE-1, CHE-2, CHE-4 and PAG-1 to PAG-3: every assembly that holds both halves of a pair is compared with
//! where the points put them, a print in it taken for its plain part; a point nothing joins and an assembly
//! whose halves are of two groups are listed; and the review page is given the pairs to draw, put together.
>>>>>>> replace
<<<<<<< find
    assert!(report.out_of_place.is_empty() && report.alone.is_empty() && report.placed.is_empty());
}
=======
    assert!(report.out_of_place.is_empty() && report.alone.is_empty() && report.placed.is_empty());
    // The page still says what the assembly shows, and draws the pair no more than any other.
    let drawn = sample(dir.path(), None);
    let about = "wheel tire: Group rim8_6. LDraw's apart has the two together, but elsewhere.";
    assert_eq!(
        drawn,
        [(about.to_owned(), "one tire for each group of wheels".to_owned())]
    );
    assert_eq!(sample(dir.path(), Some(&[])), []);
}
>>>>>>> replace
<<<<<<< find
        "the same group does not join a tire to a frame"
    );
}
=======
        "the same group does not join a tire to a frame"
    );
}

/// What the page draws of the build in `dir`, whose parts in `changed` have changed points since the release
/// before, or which has none before it: each pair and why.
fn sample(dir: &Path, changed: Option<&[&str]>) -> Vec<(String, String)> {
    let list = json!({ "previous": changed.map(|_| "2.0.3"), "added": [], "changed": changed.unwrap_or(&[]).iter()
        .map(|name| json!({ "name": name, "outputs": ["connections"] })).collect::<Vec<_>>() });
    write_files(dir, &[("changes.json", &list.to_string())]);
    fits::sample(dir)
        .unwrap()
        .into_iter()
        .map(|drawn| (drawn.parts.join(" ") + ": " + &drawn.about, drawn.why))
        .collect()
}

#[test]
fn draws_a_tire_for_each_group_all_glass_and_what_no_assembly_has() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "tire-1": tire("a"), "tire-2": tire("a"), "tire-3": tire("a"), "wheel-1": wheel("a"), "wheel-2": wheel("a"),
        "frame": [point("F", "box", "g", 0.0, true)], "glass": [point("M", "box", "g", 0.0, true)],
    });
    check(
        dir.path(),
        &points,
        &[
            ("one", at("wheel-2", 0.0, 0.0) + &at("tire-2", 0.0, 0.0)),
            ("two", at("wheel-2", 0.0, 0.0) + &at("tire-3", 0.0, 9.0)),
        ],
    );
    let pair = |about: &str, why: &str| (about.to_owned(), why.to_owned());
    let none = "no assembly has it with a partner";
    let all = [
        pair("frame glass: Group g. No LDraw assembly has the two together.", none),
        pair("wheel-1 tire-1: Group a. No LDraw assembly has the two together.", none),
        pair(
            "wheel-2 tire-2: Group a. LDraw's one has the two together, and agrees.",
            "one tire for each group of wheels",
        ),
        pair(
            "wheel-2 tire-3: Group a. LDraw's two has the two together, but elsewhere.",
            "an assembly has it elsewhere",
        ),
    ];
    assert_eq!(sample(dir.path(), None), all, "the first release draws every one");
    // Later, only what changed, and what an assembly has elsewhere.
    assert_eq!(sample(dir.path(), Some(&["glass"])), [all[0].clone(), all[3].clone()]);
    assert_eq!(sample(dir.path(), Some(&["wheel-2"])), [all[2].clone(), all[3].clone()]);
    assert_eq!(sample(dir.path(), Some(&[])), [all[3].clone()]);
}

#[test]
fn draws_a_pair_put_together_by_its_points() {
    let dir = tempfile::tempdir().unwrap();
    let mut points = json!({ "tire": tire("a"), "wheel": wheel("a") });
    points["tire"][0]["position"] = json!([0.0, 5.0, 0.0]);
    points["tire"][0]["orientation"] = json!([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    points["wheel"][0]["position"] = json!([1.0, 2.0, 3.0]);
    check(dir.path(), &points, &[]);
    sample(dir.path(), None);
    let drawn = fits::sample(dir.path()).unwrap();
    assert_eq!(drawn.len(), 1);
    assert!(drawn[0].see_through);
    // The tire's point, 5 along its own y, lands on the wheel's once y is turned to z.
    assert_eq!(drawn[0].poses[0].position, [1.0, 2.0, -2.0]);
    assert_eq!(drawn[0].poses[0].rotation, ALONG_Z);
}
>>>>>>> replace
```

```rust edit path=tests/review.rs
<<<<<<< find
fn writes_each_sampled_joint_with_both_shapes_and_its_poses() {
=======
fn writes_each_sampled_joint_with_its_poses_and_each_shape_once() {
>>>>>>> replace
<<<<<<< find
    };
    let path = review::write(dir.path(), "1.0.0", &[], &[joint("3002")], "", dir.path()).unwrap();
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["joints"],
        json!([ { "parts": ["3001", "3002"], "about": "Free: same: 0 to 90.", "why": "picked at random",
                  "poses": [ { "label": "same, 0°", "position": [0.0, 1.0, 0.0],
                               "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } ],
                  "shapes": [base64(&gzip(b"glTF")), base64(&gzip(b"glTF2"))] } ])
=======
        see_through: second == "3001",
    };
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[],
        &[joint("3002"), joint("3001")],
        "",
        dir.path(),
    )
    .unwrap();
    let data = data(&fs::read_to_string(path).unwrap());
    assert_eq!(
        data["joints"][0],
        json!({ "parts": ["3001", "3002"], "about": "Free: same: 0 to 90.", "why": "picked at random",
                  "poses": [ { "label": "same, 0°", "position": [0.0, 1.0, 0.0],
                               "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } ] })
    );
    assert_eq!(data["joints"][1]["see_through"], true);
    assert_eq!(
        data["joint_shapes"],
        json!({ "3001": base64(&gzip(b"glTF")), "3002": base64(&gzip(b"glTF2")) }),
        "each shape once, however many joints draw it"
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
#[test]
fn samples_parts_with_tube_points_when_their_points_are_new_or_changed() {
=======
#[test]
fn leaves_a_part_whose_only_points_by_hand_are_fit_points_to_the_pairs() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let mut report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    write_files(
        dir.path(),
        &[("changes.json", r#"{ "previous": null, "added": [], "changed": [] }"#)],
    );
    report.by_hand.given = names(&["3001", "3002"]);
    report.by_hand.only_fits = names(&["3002"]);
    let candidates = Candidates::gather(dir.path(), &report).unwrap();
    assert_eq!(candidates.by_hand, ["3001"]);
}

#[test]
fn samples_parts_with_tube_points_when_their_points_are_new_or_changed() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test fits --test review --test run_report && npm run viewer:types`
Expected: FAIL: the tests do not compile, since `fits::sample` and `Drawn::see_through` do not exist.

- [ ] **Step 3: Pick the pairs, put them together, and draw the second half see-through**

```rust edit path=src/checks/fits.rs
<<<<<<< find
//! the parts' fit points (CHE-1), and the points nothing joins (CHE-2). Nothing here fails a build: a sources
//! update can move an assembly.
=======
//! the parts' fit points (CHE-1), the points nothing joins (CHE-2), and the pairs the review page draws put
//! together (PAG-1 to PAG-3). Nothing here fails a build: a sources update can move an assembly.
>>>>>>> replace
<<<<<<< find

use crate::connections::by_hand::{self, JointKind};
=======

use crate::checks::joints::{Drawn, Pose};
use crate::connections::by_hand::{self, JointKind};
>>>>>>> replace
<<<<<<< find
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::{Library, part_name};
=======
use crate::connections::meta::{multiply, turn};
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::{Library, part_name};
use crate::package::changes::CHANGES_FILE;
>>>>>>> replace
<<<<<<< find
    filled: usize,
}
=======
    filled: usize,
}

/// The change list as the page's pairs read it.
#[derive(Deserialize)]
struct ChangesView {
    previous: Option<String>,
    added: Vec<String>,
    changed: Vec<ChangedView>,
}

#[derive(Deserialize)]
struct ChangedView {
    name: String,
    outputs: Vec<String>,
}
>>>>>>> replace
<<<<<<< find
/// Every pair of parts the points of `fits` join, by the two parts' names, the wheel or frame first. Two
/// parts that can join in several ways are one pair.
fn pairs(fits: &Fits) -> BTreeSet<[&str; 2]> {
    let mut pairs = BTreeSet::new();
    for (first, socket, kind) in each(fits).filter(|(.., kind)| matches!(kind, JointKind::Wheel | JointKind::Frame)) {
        for (second, ..) in
            each(fits).filter(|(_, half, other)| kind.partner() == Some(*other) && group(half) == group(socket))
        {
            pairs.insert([first.as_str(), second.as_str()]);
        }
    }
    pairs
=======
/// Two parts whose fit points join, the wheel or frame first, with those points.
struct Pair<'a> {
    kind: JointKind,
    points: [&'a Written; 2],
}

/// Every pair of parts the points of `fits` join, by the two parts' names, the wheel or frame first. Two
/// parts that can join in several ways are one pair, by the first point of each.
fn pairs(fits: &Fits) -> BTreeMap<[&str; 2], Pair<'_>> {
    let mut pairs = BTreeMap::new();
    for (first, socket, kind) in each(fits).filter(|(.., kind)| matches!(kind, JointKind::Wheel | JointKind::Frame)) {
        for (second, half, _) in
            each(fits).filter(|(_, half, other)| kind.partner() == Some(*other) && group(half) == group(socket))
        {
            pairs.entry([first.as_str(), second.as_str()]).or_insert(Pair {
                kind,
                points: [socket, half],
            });
        }
    }
    pairs
}

/// The pairs the review page draws of the build in `build`: every glass in its frame, one tire for each
/// group of wheels, and every tire, wheel and frame that no assembly has with a partner, each when a point of
/// either part is new, changed or stale; and every pair that an assembly has elsewhere (PAG-1, PAG-3). A
/// part with several partners is drawn with the first by name that an assembly has it with, or else the
/// first by name (PAG-2).
///
/// # Errors
///
/// Fails when the connections list, the change list, the names' ends or what [`check`] wrote cannot be read.
pub fn sample(build: &Path) -> Result<Vec<Drawn>> {
    let list: ListView = read_json(&build.join(LIST_FILE))?;
    let changes: ChangesView = read_json(&build.join(CHANGES_FILE))?;
    let ends = names::read(&build.join(NAMES_FILE))?;
    let report: Report = read(build)?;
    let drawable = |part: &str| matches!(ends.get(part), Some(End::Exact));
    let mut pairs = pairs(&list.fits);
    pairs.retain(|parts, _| parts.iter().all(|part| drawable(part)));
    let mut seen: BTreeMap<[&str; 2], (&str, bool)> = BTreeMap::new();
    for together in &report.together {
        let parts = together.parts.each_ref().map(String::as_str);
        let known = seen.entry(parts).or_insert((&together.assembly, together.agrees));
        if known.1 && !together.agrees {
            *known = (&together.assembly, false);
        }
    }
    let first = |chosen: &dyn Fn(&[&str; 2]) -> bool| {
        let known = pairs.keys().find(|parts| chosen(parts) && seen.contains_key(*parts));
        known.or_else(|| pairs.keys().find(|parts| chosen(parts))).copied()
    };
    let mut wanted: BTreeMap<[&str; 2], &str> = BTreeMap::new();
    let mut want = |parts, why| {
        if let Some(parts) = parts {
            wanted.entry(parts).or_insert(why);
        }
    };
    let mut groups = BTreeSet::new();
    let mut tires: Vec<_> = pairs.iter().filter(|(_, pair)| pair.kind == JointKind::Wheel).collect();
    tires.sort_by_key(|(parts, _)| (parts[1], parts[0]));
    for (parts, pair) in tires {
        if seen.contains_key(parts) && groups.insert(group(pair.points[0])) {
            want(Some(*parts), "one tire for each group of wheels");
        }
    }
    for (part, _, kind) in each(&list.fits) {
        let half = usize::from(matches!(kind, JointKind::Tire | JointKind::Glass));
        let of_part = |parts: &[&str; 2]| parts[half] == part;
        if kind == JointKind::Glass {
            want(first(&of_part), "every glass in its frame");
        } else if !seen.keys().any(of_part) {
            want(first(&of_part), "no assembly has it with a partner");
        }
    }
    let stale = &list.by_hand.stale;
    let fresh: BTreeSet<&str> = changes
        .changed
        .iter()
        .filter(|part| part.outputs.iter().any(|output| output == "connections"))
        .map(|part| &part.name)
        .chain(&changes.added)
        .chain(stale.keys())
        .map(String::as_str)
        .collect();
    wanted.retain(|parts, _| changes.previous.is_none() || parts.iter().any(|part| fresh.contains(part)));
    for found in &report.out_of_place {
        if let Some((parts, _)) = pairs.get_key_value(&found.parts.each_ref().map(String::as_str)) {
            wanted.insert(*parts, "an assembly has it elsewhere");
        }
    }
    Ok(wanted
        .into_iter()
        .map(|(parts, why)| draw(parts, &pairs[&parts], seen.get(&parts).copied(), why))
        .collect())
}

/// `pair` put together by its points, the second part see-through. `seen` names an assembly that has the
/// two together, when one does, and says whether it agrees.
fn draw(parts: [&str; 2], pair: &Pair, seen: Option<(&str, bool)>, why: &str) -> Drawn {
    let [socket, half] = pair.points;
    let back = [0, 3, 6, 1, 4, 7, 2, 5, 8].map(|at| half.orientation[at]);
    let rotation = multiply(&socket.orientation, &back);
    let status = match seen {
        Some((assembly, true)) => format!("LDraw's {assembly} has the two together, and agrees"),
        Some((assembly, false)) => format!("LDraw's {assembly} has the two together, but elsewhere"),
        None => "No LDraw assembly has the two together".to_owned(),
    };
    Drawn {
        parts: parts.map(str::to_owned),
        about: format!("Group {}. {status}.", group(socket)),
        why: why.to_owned(),
        poses: vec![Pose {
            label: "together".to_owned(),
            position: apart(&socket.position, &turn(&rotation, &half.position)),
            rotation,
        }],
        see_through: true,
    }
>>>>>>> replace
```

```rust edit path=src/checks/joints.rs
<<<<<<< find
    pub poses: Vec<Pose>,
}
=======
    pub poses: Vec<Pose>,
    /// Whether the second half is drawn see-through, as a tire on its wheel is (PAG-1); left out when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub see_through: bool,
}
>>>>>>> replace
<<<<<<< find
        poses,
    }
=======
        poses,
        see_through: false,
    }
>>>>>>> replace
<<<<<<< find
        poses: tilts.into_iter().filter_map(pose).collect(),
    }
=======
        poses: tilts.into_iter().filter_map(pose).collect(),
        see_through: false,
    }
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
//! grid or connection points (CHK-13). It holds the sampled joints too, each with both its parts'
//! shapes and where the second is at each stop (VER-4), and what the build found that its rules for tubes
=======
//! grid or connection points (CHK-13). It holds the sampled joints too, each with where its
//! second part is at each stop (VER-4), the pairs of tires and wheels, and of glass and frames, put together
//! (PAG-1), the shape of each part of those once, and what the build found that its rules for tubes
>>>>>>> replace
<<<<<<< find
    joints: Vec<Joint<'a>>,
=======
    joints: Vec<&'a Drawn>,
    /// The GLB of each part a joint draws, by name, gzipped, in base64: each once, however many joints draw it.
    joint_shapes: BTreeMap<&'a str, String>,
>>>>>>> replace
<<<<<<< find
}

/// A sampled joint, as the page holds it.
#[derive(Serialize)]
struct Joint<'a> {
    #[serde(flatten)]
    drawn: &'a Drawn,
    /// Each half's GLB, gzipped, in base64, the first half's first.
    shapes: Vec<String>,
=======
>>>>>>> replace
<<<<<<< find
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
=======
    let mut joint_shapes = BTreeMap::new();
    for name in joints.iter().flat_map(|drawn| &drawn.parts) {
        if !joint_shapes.contains_key(name.as_str()) {
            let shape = by_name.get(name).and_then(|part| part.shape.as_ref());
            let shape = shape.with_context(|| format!("{name} is in a sampled joint, but has no shape"))?;
            joint_shapes.insert(name.as_str(), read_packed(build, shape)?);
        }
    }
>>>>>>> replace
<<<<<<< find
        joints,
=======
        joints: joints.iter().collect(),
        joint_shapes,
>>>>>>> replace
```

```rust edit path=src/checks/sample.rs
<<<<<<< find
    /// The parts given points by hand whose points changed since the release before.
=======
    /// The parts given points by hand whose points changed since the release before, but for those given only
    /// fit points, which the page draws in pairs (PAG-3).
>>>>>>> replace
<<<<<<< find
            .given
            .iter()
            .filter(|part| is_new(part))
            .cloned()
=======
            .given
            .iter()
            .filter(|part| is_new(part) && !report.by_hand.only_fits.contains(part))
            .cloned()
>>>>>>> replace
```

```ts edit path=review/types/data.type.ts
<<<<<<< find
  joints: Joint[];
  tube_finds: TubeFinds;
=======
  joints: Joint[];
  /** The shape of each part a joint draws, by name: each once. */
  joint_shapes: Record<string, string>;
  tube_finds: TubeFinds;
>>>>>>> replace
```

```ts edit path=review/types/joint.type.ts
<<<<<<< find
/** A sampled joint, as the page holds it: its two parts, the first half's first, and it at each stop. */
=======
/**
 * A sampled joint, as the page holds it: its two parts, the first half's first, and it at each stop; or a
 * tire on its wheel or glass in its frame, put together, the second half see-through (PAG-1).
 */
>>>>>>> replace
<<<<<<< find
  shapes: [string, string];
=======
  see_through?: boolean;
>>>>>>> replace
```

```ts edit path=review/viewer.ts
<<<<<<< find
 * (VER-4). Above the list it says what the build found that its rules for tubes do not cover (TUB-5). Every
 * text from the sources goes into the page as text, never as HTML.
=======
 * (VER-4), or put together, for a tire on its wheel and glass in its frame (PAG-1). Above the list it says
 * what the build found that its rules for tubes do not cover (TUB-5). Every text from the sources goes into
 * the page as text, never as HTML.
>>>>>>> replace
<<<<<<< find
 * Shows `joint`: what it is and why it is in the sample, then its two halves, the second in blue, with a
 * button for each of its stops.
=======
 * Shows `joint`: what it is and why it is in the sample, then its two halves, the second in blue, and
 * see-through when the joint says so, with a button for each of its stops.
>>>>>>> replace
<<<<<<< find
  header.replaceChildren(
    text("h1", joint.parts.join(" with ")),
    text("p", joint.about),
    text("p", `In the sample: ${joint.why}. The second part is drawn in blue.`),
  );
  try {
    const [first, second] = await Promise.all(joint.shapes.map(load));
=======
  const color = joint.see_through ? "blue, see-through" : "blue";
  header.replaceChildren(
    text("h1", joint.parts.join(" with ")),
    text("p", joint.about),
    text("p", `In the sample: ${joint.why}. The second part is drawn in ${color}.`),
  );
  try {
    const [first, second] = await Promise.all(joint.parts.map((name) => load(data.joint_shapes[name])));
>>>>>>> replace
<<<<<<< find
    });
    const half = new Group();
=======
    });
    if (joint.see_through) {
      seeThrough(second, true);
    }
    const half = new Group();
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    let drawn = joints_check::sample(&build, &report.version)?;
=======
    let mut drawn = joints_check::sample(&build, &report.version)?;
    drawn.extend(fits_check::sample(&build)?);
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test fits --test review --test run_report && npm run viewer:types`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/checks/fits.rs src/checks/joints.rs src/checks/review.rs src/checks/sample.rs review/list.test.ts review/types/data.type.ts review/types/joint.type.ts review/viewer.ts tests/fits.rs tests/review.rs tests/run_report.rs src/main.rs
git commit -m "feat(review): show tires on their wheels and glass in its frame"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 6: Say in the release how the pairs join

**Implements:** REL-1, REL-2, REL-3

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`, `README.md`, `CONTRIBUTING.md`, `src/main.rs`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: `connections::fits::{Fits, read}` (Task 1).
- Produces: `credits::readme(version, fits)` and `credits::write(out, version, pins, authors, fits)`; the readme's section "Tires on wheels and glass in frames"; what to read before publishing, in `CONTRIBUTING.md`.

- [ ] **Step 1: Write the failing test: the readme's rule for a pair, its library groups, and what was left without a point**

```rust edit path=tests/credits.rs
<<<<<<< find
use brick_part_data::checks::results::Checks;
use brick_part_data::ldraw::library::Library;
=======
use brick_part_data::checks::results::Checks;
use brick_part_data::connections::by_hand::{JointKind, Without};
use brick_part_data::connections::fits::Fits;
use brick_part_data::ldraw::library::Library;
>>>>>>> replace
<<<<<<< find
    let readme = credits::readme(Version::parse("2.0.2").unwrap());
=======
    let readme = credits::readme(Version::parse("2.0.2").unwrap(), &Fits::default());
>>>>>>> replace
<<<<<<< find
#[test]
fn copies_the_license_texts_from_the_sources() {
=======
#[test]
fn the_readme_says_how_a_tire_joins_its_wheel_and_glass_its_frame() {
    let without = |part: &str, kind| Without {
        part: part.to_owned(),
        kind,
        why: "Nothing fits it.".to_owned(),
    };
    let mut fits = Fits {
        library_groups: ["rim42_31".to_owned(), "rim8_6".to_owned()].into(),
        ..Fits::default()
    };
    let readme = |fits: &Fits| credits::readme(Version::parse("2.0.4").unwrap(), fits);
    let text = readme(&fits);
    for expected in [
        "## Tires on wheels and glass in frames\n",
        "- it has `added`, or its `group` is one of these groups of the LDCad Shadow Library's:\n\n  - `rim42_31`\n  - `rim8_6`\n\n",
        "Two fit points join when their `group` is the same and their `gender` opposite",
        "group's name can change in a later release, so a reader compares the names and keeps none of its own.",
        "two y directions along one line, the axle. Any turn\n  about it is right, and so is either way round.",
        "- For `box`, put the two positions at one place and all three directions the same way.",
        "One with `filled` set to `true` takes none",
        "no\npoint moved.",
        "take one partner between them. Wheel `6014a` has two such points.",
        "A frame such as `60593` also has a hinge point, for glass that opens.",
        "may have a tire a few LDU from its place.",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
    assert!(!text.contains("were looked at"), "nothing was left without a point");
    let (tubes, own, grids) = (
        text.find("## Tubes").unwrap(),
        text.find("## Tires on wheels").unwrap(),
        text.find("## Suspect grids").unwrap(),
    );
    assert!(tubes < own && own < grids);
    fits.without = vec![
        without("2997", JointKind::Tire),
        without("7860", JointKind::Tire),
        without("2918", JointKind::Glass),
    ];
    let text = readme(&fits);
    for expected in [
        "These tires were looked at and have no fit point, since nothing was found that they go on or in: `2997`, `7860`.",
        "These glass parts were looked at and have no fit point, since nothing was found that they go on or in: `2918`.",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}

#[test]
fn copies_the_license_texts_from_the_sources() {
>>>>>>> replace
<<<<<<< find
    credits::write(dir.path(), Version::parse("1.2.3").unwrap(), &pins(), &BTreeMap::new()).unwrap();
=======
    credits::write(
        dir.path(),
        Version::parse("1.2.3").unwrap(),
        &pins(),
        &BTreeMap::new(),
        &Fits::default(),
    )
    .unwrap();
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test credits`
Expected: FAIL: the tests do not compile, since `credits::readme` takes the version alone.

- [ ] **Step 3: Write the section, and the project's own documents**

```rust edit path=src/package/credits.rs
<<<<<<< find
//! TRL-3).
=======
//! TRL-3) and of tires, wheels, glass and frames (REL-2, REL-3).
>>>>>>> replace
<<<<<<< find

use crate::grids::fill::SUSPECT_PERCENT;
=======

use crate::connections::by_hand::JointKind;
use crate::connections::fits::Fits;
use crate::grids::fill::SUSPECT_PERCENT;
>>>>>>> replace
<<<<<<< find
pub fn write(out: &Path, version: Version, pins: &Pins, authors: &Credits) -> Result<()> {
    for (name, text) in [(CREDITS_FILE, credits(pins, authors)), (README_FILE, readme(version))] {
=======
pub fn write(out: &Path, version: Version, pins: &Pins, authors: &Credits, fits: &Fits) -> Result<()> {
    let texts = [
        (CREDITS_FILE, credits(pins, authors)),
        (README_FILE, readme(version, fits)),
    ];
    for (name, text) in texts {
>>>>>>> replace
<<<<<<< find
/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, what a tube point is, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2).
#[must_use]
pub fn readme(version: Version) -> String {
=======
/// The readme's part on tires, wheels, glass and frames, before its list of library groups (REL-2).
const FITS: &str = "\
## Tires on wheels and glass in frames

A connection point of type `gen` is a fit point, by which a tire joins its wheel or window glass its frame,
when both of these hold:

- its `bounding` starts with `cyl`, for a tire or a wheel, or with `box`, for glass or a frame; and
- it has `added`, or its `group` is one of these groups of the LDCad Shadow Library's:";

/// The rest of that part (REL-2).
const FITS_JOIN: &str = "\
How to join any other `gen` point that is no ball is not said here.

Two fit points join when their `group` is the same and their `gender` opposite: `F` for a tire or a frame, `M`
for a wheel or glass. The sizes in `bounding` are not compared, since a tire's and its wheel's differ. A
group's name can change in a later release, so a reader compares the names and keeps none of its own.

- For `cyl`, put the two positions at one place and the two y directions along one line, the axle. Any turn
  about it is right, and so is either way round.
- For `box`, put the two positions at one place and all three directions the same way.

A point takes one partner at a time. One with `filled` set to `true` takes none: it is in an assembly that
holds its partner already, such as a wheel with its tire on. `filled` is new in the first release with fit
points placed by hand, so that release lists every such assembly as having changed connection points, but no
point moved.

Points of tires or of wheels in one part, of one `gender`, that lie on one axle line, within 1 LDU, and within
15 LDU of each other along it, take one partner between them. Wheel `6014a` has two such points. The one whose
`group` is `rim8_6` is a mistake of the Shadow Library's: the tires of that group are too small for it.

A frame such as `60593` also has a hinge point, for glass that opens. The two share one opening, so once
either is used the other is not free. The points do not say so; the parts' solid grids show it.

A set model made by someone else may have a tire a few LDU from its place. A reader that looks for joined
parts in one should allow for that along the axle.";

/// The readme's part on fit points, with the library groups and the tires and glass left without a point that
/// `fits` holds (REL-2, REL-3).
fn fit_points(fits: &Fits) -> String {
    let mut text = format!("{FITS}\n\n");
    for group in &fits.library_groups {
        let _ = writeln!(text, "  - `{group}`");
    }
    let _ = write!(text, "\n{FITS_JOIN}");
    for (kind, what) in [(JointKind::Tire, "tires"), (JointKind::Glass, "glass parts")] {
        let without: Vec<String> = fits
            .without
            .iter()
            .filter(|part| part.kind == kind)
            .map(|part| format!("`{}`", part.part))
            .collect();
        if !without.is_empty() {
            let _ = write!(
                text,
                "\n\nThese {what} were looked at and have no fit point, since nothing was found that they go on or \
                 in: {}.",
                without.join(", ")
            );
        }
    }
    text
}

/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, what a tube point is, how tires, wheels, glass and frames join by the
/// points `fits` tells of, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8,
/// OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2).
#[must_use]
pub fn readme(version: Version, fits: &Fits) -> String {
    let fit_points = fit_points(fits);
>>>>>>> replace
<<<<<<< find
  LDCad Shadow Library's. `out` and `up` say which way a ball or a socket points (see below).
=======
  LDCad Shadow Library's. `filled` marks a point that takes no partner (see below). `out` and `up` say which
  way a ball or a socket points (see below).
>>>>>>> replace
<<<<<<< find

## Suspect grids
=======

{fit_points}

## Suspect grids
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
stale, lost or no longer needed (see `by-hand/README.md`). A ball, or a socket for one, that turns freely also
=======
stale, lost or no longer needed (see `by-hand/README.md`). A tire's, a wheel's, a window glass's or a frame's
point is marked `filled` in an assembly that holds its partner already, so that a reader puts no second tire on
a wheel that has one. A ball, or a socket for one, that turns freely also
>>>>>>> replace
<<<<<<< find
connection points and their solid grids, and a sample of the joints at their stops, and lists the files
=======
connection points and their solid grids, a sample of the joints at their stops, and new tires on their wheels
and glass in its frame, put together, and lists the files
>>>>>>> replace
````

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
   socket where its tilt is that of the ball turned a quarter about its stem. The list's groups, one for
   each category and one for the joints, start closed, all but the first: "Open every group", above the
   first heading, opens them all. Press it before searching the page for a part by its number, since a
   browser's search may not look inside a closed group. Read what the page says above those buttons of
   what the build found that its rules for tubes do not cover, when it says anything there.
=======
   socket where its tilt is that of the ball turned a quarter about its stem. Look too at each tire on its
   wheel and each glass in its frame, listed with the joints, the tire or glass see-through: it sits where a
   real one does. The text beside it says whether an LDraw assembly has the two together, and agrees. The
   list's groups, one for each category and one for the joints, start closed, all but the first: "Open every
   group", above the first heading, opens them all. Press it before searching the page for a part by its
   number, since a browser's search may not look inside a closed group. Read what the page says above those
   buttons of what the build found that its rules for tubes do not cover, when it says anything there.
>>>>>>> replace
<<<<<<< find
   added, removed or changed. Under `prints`, read `turns`, the prints whose listed turn from their plain
   part is in doubt, and `unused_turns`, the listed prints whose turn was not used, with why: either may need
   its entry in `src/tables/names.rs` changed. A listed print can also be under `unresolved`, when its file
   could not be read. `counts` gives the number of files in the archive and of names in `lookup.json`, for
   anyone who checks a release by them.
=======
   added, removed or changed. Under `fits`, read `out_of_place`, the LDraw assemblies that have a tire or glass
   elsewhere than its points put it; `alone`, the points placed by hand that no part joins; `other_groups`, the
   assemblies whose two halves are of different groups; and `unlisted`, the parts whose own Shadow Library point
   is now used but is of a group not listed in `by-hand/points.json`. Under `prints`, read `turns`, the
   prints whose listed turn from their plain part is in doubt, and `unused_turns`, the listed prints whose
   turn was not used, with why: either may need its entry in `src/tables/names.rs` changed. A listed print
   can also be under `unresolved`, when its file could not be read. `counts` gives the number of files in
   the archive and of names in `lookup.json`, for anyone who checks a release by them.
>>>>>>> replace
````

```rust edit path=src/main.rs
<<<<<<< find
    credits::write(build, version, &pins, &authors)?;
=======
    credits::write(build, version, &pins, &authors, &fits::read(build)?)?;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/package/credits.rs README.md CONTRIBUTING.md tests/credits.rs src/main.rs
git commit -m "feat(package): say how a tire joins its wheel and glass its frame"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 7: Hold two pairs by reference

**Implements:** CHE-5

**Test:** `cargo test --locked --test reference_facts`

**Files:**
- Create, by command: `references/points/44771.json`, `references/points/15038.json`, `references/points/60602.json`, `references/points/60593.json`
- Test: `tests/reference_facts.rs`

**Interfaces:**
- Consumes: `references remake` as Task 2 left it, built from the committed work of Tasks 1 to 6; the LDraw library and the Shadow Library that `sources/pins.json` names.
- Produces: four files in `references/points/`, each holding every point of its part, with no `types`, so a build fails when one is changed, lost or added (CHK-5).

- [ ] **Step 1: Build the converter from the committed work, before anything of this task is written**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
git status --porcelain
cargo build --release --locked
cp target/release/brick-part-data <scratch>/converter
```
Expected: `git status` prints nothing, so the converter names its commit with no uncommitted changes; the build passes.

- [ ] **Step 2: Write the failing test: the four parts' fit points**

```rust edit path=tests/reference_facts.rs
<<<<<<< find
//! CHK-2, CHK-5, CHK-6 and TCK-2: the committed references hold what the checks need. At least 50 shape
//! references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; the tube points of four parts; and the demo's
//! placements.
=======
//! CHK-2, CHK-5, CHK-6, TCK-2 and CHE-5: the committed references hold what the checks need. At least 50
//! shape references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; the tube points of four parts; the fit points of
//! two pairs; and the demo's placements.
>>>>>>> replace
<<<<<<< find
#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
=======
#[test]
fn two_pairs_have_their_fit_points() {
    let along_z = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];
    let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, position, orientation, group, gender) in [
        ("44771", [0.0, 0.0, 0.0], along_z, "rim65_76", "F"),
        ("15038", [0.0, 0.0, -3.0], along_z, "rim65_76", "M"),
        ("60602", [0.0, 33.5, -5.0], as_drawn, "glass60602", "M"),
        ("60593", [0.0, 33.5, -5.0], as_drawn, "glass60602", "F"),
    ] {
        let reference = points(part);
        assert_eq!(reference.types, None, "{part}: it covers every type of point");
        let added: Vec<&Written> = reference.points.iter().filter(|point| point.added).collect();
        assert_eq!(added.len(), 1, "{part}");
        assert_eq!(
            (added[0].position, added[0].orientation),
            (position, orientation),
            "{part}"
        );
        assert_eq!(
            (value(added[0], "group"), value(added[0], "gender")),
            (group, gender),
            "{part}"
        );
        assert!(!added[0].filled, "{part} holds no partner");
    }
}

#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
>>>>>>> replace
```

- [ ] **Step 3: Run the tests to see them fail**

Run: `cargo test --locked --test reference_facts`
Expected: FAIL: `two_pairs_have_their_fit_points` finds no reference for `44771`.

- [ ] **Step 4: Make the four files with the converter of Step 1**

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --pattern shadow-library.zip --dir <scratch>
sha256sum <scratch>/complete.zip <scratch>/shadow-library.zip
<scratch>/converter sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
<scratch>/converter sources unpack --archive <scratch>/shadow-library.zip --dest <scratch>/shadow
mkdir -p <scratch>/remade/points
for part in 44771 15038 60602 60593; do echo '{}' > <scratch>/remade/points/$part.json; done
<scratch>/converter references remake --ldraw <scratch>/library/ldraw \
  --shadow <scratch>/shadow/LDCadShadowLibrary-9b1131fb1991f8c0bfc072325e4e12f6271aba35 \
  --by-hand by-hand --references <scratch>/remade --part 44771 --part 15038 --part 60602 --part 60593
cp <scratch>/remade/points/44771.json <scratch>/remade/points/15038.json <scratch>/remade/points/60602.json \
  <scratch>/remade/points/60593.json references/points/
git status --short references
```
Expected: the two checksums are those `sources/pins.json` gives; each part's line says `remade its connection points`; `git status` lists the four new files and nothing else.

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test reference_facts`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/reference_facts.rs references/points/44771.json references/points/15038.json references/points/60602.json references/points/60593.json
git commit -m "test(references): hold the fit points of two pairs"
```
Expected: the format, check and spelling report nothing to fix; the commit is made. The four files are recorded as an amendment, "written by the command this task names".

### Task 8: A full build puts the tires on their wheels and the glass in its frame, and moves nothing else

**Implements:** REL-1, CHE-1, CHE-2, CHE-4, PAG-1, PAG-2, PAG-3

**Check:** Build release 2.0.4 from the kept sources that `sources/pins.json` names, with release 2.0.3 as the one before, into a scratch folder. It is a scratch build, and nothing is published from it. The build passes, its comparison with the references among its checks, the four new files included. It prints 8 fit points placed by hand, and nothing out of place, no point that no part joins, no assembly of two groups and no unlisted group. The run report's `fits` says the same: `placed` with 2 tires, 4 wheels, 1 glass and 1 frame, and `out_of_place`, `alone`, `other_groups` and `unlisted` empty. A throwaway script compares every connection file with release 2.0.3's: a part differs only by a new fit point and by `filled`, and each part marked `filled` is an assembly that holds a tire on its wheel or glass in its frame, `4624c01`, `37383c01` and `60593c01` among them. The index's format version is 2, and `changes.json` counts no joint added, removed or changed. The readme in the archive has its section "Tires on wheels and glass in frames", with the three library groups. Then the owner opens the build's `review.html`. In the group of joints are the pairs with a new point: `60593 with 60602`, `15038 with 44771`, and tires of the group `rim74_96` on `23800`, `37383` and `68577` as far as PAG-1 picks them. Each says its group, and whether an LDraw assembly has the two together; for `15038 with 44771` it says none has. The tire or glass is see-through, sits where a real one does, and does not cut through its wheel or frame. A hinge and a ball joint from the list still draw at their stops as before. None of the eight parts is among the page's single parts for the reason that it was given points by hand. A tire or glass that sits wrong is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command and `npm run viewer` (Tasks 1 to 7) on the pinned sources, and release 2.0.3's files.
- Produces: nothing; the owner's check.
