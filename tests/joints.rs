//! STP-1, STP-2, STP-6 to STP-8, VER-1, VER-5 and FIX-1 from the command line: the joints command works
//! out where small hinges with known stops stop, says why when it cannot, gives the same list on any
//! number of threads, puts corrections in, and fails, once the list is written, when a pair whose stops
//! are known comes out wrong.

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
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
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
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("2 hinge joints, by way: "));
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
