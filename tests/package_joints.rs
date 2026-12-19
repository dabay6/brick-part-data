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
        // Free all the way round in one, with a narrow stop near 0 in the other.
        (free(0, 360), free(4, 360), true),
        (free(4, 360), free(0, 360), true),
        (free(0, 360), free(0, 360), false),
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
