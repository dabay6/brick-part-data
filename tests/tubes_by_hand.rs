//! HND-1 from the command line: a tube point placed by hand is written among a part's tube points, marked
//! as added, and reaches the parts that use the part through a mirrored reference; one that repeats a tube
//! point the part already has is left out, and the build says so.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, PLATE, command, json, ldraw_file, list, part, points, succeeds, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// A reference to the tube file, turned over under a plate, with its mouth at 0, 8, 0.
const TUBE: &str = "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stud4.dat\n";

/// A tube point as `by-hand/points.json` holds one, with its mouth at `x`, 8, 0.
fn by_hand(x: f64) -> Value {
    json!({ "type": "tube", "position": [x, 8.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
}

/// In `dir`: `hand`, a plate that draws its tube without a tube file and is given the point by hand;
/// `drawn`, a plate that draws its tube with one, and is given a point by hand 0.25 LDU from it all the
/// same; `mirrored`, which holds `hand` mirrored and five times as high; `both`, which draws a tube
/// where the `hand` it holds has its point; and `twice`, a plate like `hand` that is given its point by
/// hand twice, the second written a little off the first, where a file holds the same point.
fn sources(dir: &Path) {
    let plate = format!("1 16 0 0 0 {IDENTITY} plate.dat\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let entry = |part: &str, x: f64| json!({ "part": part, "note": "Measured.", "points": [by_hand(x)] });
    let twice = json!({ "part": "twice", "note": "Measured.", "points": [by_hand(0.0), by_hand(0.001)] });
    let points = json!({ "parts": [entry("hand", 0.0), entry("drawn", 0.25), twice], "without": [] });
    write_files(
        dir,
        &[
            ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            ("ldraw/p/plate.dat", &ldraw_file("Plate", "2026-08", PLATE)),
            ("ldraw/parts/hand.dat", &ldraw_file("Hand", "2026-08", &plate)),
            ("ldraw/parts/twice.dat", &ldraw_file("Twice", "2026-08", &plate)),
            (
                "ldraw/parts/drawn.dat",
                &ldraw_file("Drawn", "2026-08", &format!("{TUBE}{plate}")),
            ),
            (
                "ldraw/parts/mirrored.dat",
                &ldraw_file("Mirrored", "2026-08", "1 16 50 0 0 -1 0 0 0 5 0 0 0 1 hand.dat\n"),
            ),
            (
                "ldraw/parts/both.dat",
                &ldraw_file("Both", "2026-08", &format!("{TUBE}1 16 0 0 0 {IDENTITY} hand.dat\n")),
            ),
            ("shadow/p/stud.dat", "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4]\n"),
            ("shadow/parts/.keep", ""),
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    succeeds(&command(dir, "1", &["by-hand", "record", "--ldraw", "ldraw"]));
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

#[test]
fn writes_a_tube_point_placed_by_hand_marked_as_added_and_passes_it_on_mirrored() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let hand = points(dir.path(), "hand");
    let mut added = by_hand(0.0);
    added["added"] = true.into();
    assert_eq!(hand.len(), 2);
    assert_eq!(hand[0]["type"], "cyl");
    assert_eq!(hand[1], added, "after the part's other points, with no `mirror` value");
    // Through a reference that mirrors it and makes it five times as high: still right-handed, and long.
    let mirrored = points(dir.path(), "mirrored");
    assert_eq!(mirrored.len(), 1, "the stud's point does not pass the stretch");
    assert_eq!(mirrored[0]["type"], "tube");
    assert_eq!(mirrored[0]["position"], json!([50.0, 40.0, 0.0]));
    assert_eq!(
        mirrored[0]["orientation"],
        json!([1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0])
    );
    assert_eq!(mirrored[0]["added"], true);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "hand")["tubes"],
        json!({ "points": 1, "repeats": 0, "dropped": 0 })
    );
    let whole = json(&dir.path().join("out/connections.json"));
    assert_eq!(whole["by_hand"]["given"], json!(["hand", "drawn", "twice"]));
    assert_eq!(
        whole["by_hand"]["unneeded"],
        json!({}),
        "that list stays one of fingers and balls"
    );
}

#[test]
fn leaves_out_one_that_repeats_a_tube_point_of_its_part_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let drawn = points(dir.path(), "drawn");
    let kinds: Vec<&str> = drawn.iter().map(|point| point["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["cyl", "tube"]);
    assert!(
        drawn[1].get("added").is_none(),
        "the drawn tube's point is the one kept"
    );
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "drawn")["tubes"],
        json!({ "points": 1, "repeats": 1, "repeats_by_hand": [[0.25, 8.0, 0.0]], "dropped": 0 })
    );
    // In `both` the point by hand of the part it holds repeats the tube it draws itself. The entry is
    // still needed, for `hand`, so nothing is said of it.
    assert_eq!(
        part(&parts, "both")["tubes"],
        json!({ "points": 1, "repeats": 1, "dropped": 0 })
    );
    // Of the two given `twice`, which a file holds as the same point, the first is the one kept: only the
    // second is left out.
    let twice = points(dir.path(), "twice");
    assert_eq!(twice.len(), 2);
    assert_eq!(twice[1]["position"], json!([0.0, 8.0, 0.0]));
    assert_eq!(
        part(&parts, "twice")["tubes"],
        json!({ "points": 1, "repeats": 1, "repeats_by_hand": [[0.001, 8.0, 0.0]], "dropped": 0 })
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let left_out = |part: &str, at: &str| {
        format!(
            "{part}: the tube point placed by hand at {at} is left out: it repeats a tube point the part \
             already has, so its entry can be removed"
        )
    };
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [left_out("drawn", "0.25 8 0"), left_out("twice", "0.001 8 0")]
    );
}
