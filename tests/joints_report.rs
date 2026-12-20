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
        balls: Vec::new(),
        by_hand: Report {
            checks: vec![Outcome {
                parts: ["finger".to_owned(), "known".to_owned()],
                way: Some(Way::Same),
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
