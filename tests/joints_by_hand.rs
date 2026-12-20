//! FIX-1 to FIX-4, VER-1 and VER-7: the committed checks and corrections read and have their files; a
//! correction replaces what was worked out and says so; one whose files changed is stale or lost, and one
//! that names no joint fails; a known pair is wrong only when its stops are, and fails the build only
//! when its files are unchanged.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use brick_part_data::connections::by_hand::{Sources, parts, read_sources};
use brick_part_data::joints::ball::{BallPoint, DIRECTIONS};
use brick_part_data::joints::by_hand::{ByHand, Report, STOPS_FILE, read, settle};
use brick_part_data::joints::convert::{Hinge, Reason, Stops};
use brick_part_data::joints::hinge::Way;
use brick_part_data::joints::tilts::{Ball, Limit};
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
    settled_with_balls(by_hand, changed, hinges, &mut [])
}

/// The same with `balls` too, and a ball point of `finger` whose `out` was set by hand.
fn settled_with_balls(
    by_hand: &ByHand,
    changed: bool,
    hinges: &mut [Hinge],
    balls: &mut [Ball],
) -> anyhow::Result<Report> {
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
    let point = json!({ "type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
                        "values": { "bounding": "sph 8", "placement": "free" },
                        "out": [1, 0, 0], "up": [0, -1, 0], "out_by_hand": true });
    let point = BallPoint::read(0, &serde_json::from_value(point).unwrap()).unwrap();
    let points = BTreeMap::from([("finger".to_owned(), vec![point])]);
    let library = Library::open(dir.path()).unwrap();
    settle(by_hand, &sources, &library, hinges, balls, &points)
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
    let balls: Vec<&[String; 2]> = committed.ball_checks.iter().map(|check| &check.parts).collect();
    assert_eq!(balls, [&["14417", "14418"]]);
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
    assert!(
        error.contains("is no joint or ball point, and none of its files changed"),
        "{error}"
    );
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
