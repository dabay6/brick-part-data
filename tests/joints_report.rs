//! VER-3 and VER-4: the run report counts the ways joints go together by what is known of their stops;
//! the review page draws every joint of a known pair and up to 20 others at random, the version the
//! seed, each at its stops.

use std::collections::BTreeMap;

use brick_part_data::checks::joints::{JOINTS, KNOWN, RANDOM, draw, draw_ball, pick};
use brick_part_data::joints::ball::BallPoint;
use brick_part_data::joints::by_hand::{Outcome, Report};
use brick_part_data::joints::convert::{Hinge, Joints, Reason, Stops, count};
use brick_part_data::joints::hinge::Way;
use brick_part_data::joints::row::Row;
use brick_part_data::joints::tilts::{self, Ball, Limit};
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

fn ball(socket: &str, tilts: Limit) -> Ball {
    Ball {
        parts: ["ball".to_owned(), socket.to_owned()],
        points: [0, 0],
        positions: [[0.0; 3]; 2],
        tilts,
        uneven: 0,
        by_hand: false,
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
    hinges.push(hinge("blocked", Stops::Unknown(Reason::Blocked), None));
    hinges.push(hinge("known", Stops::Unknown(Reason::Blocked), None));
    let joints = Joints {
        hinges,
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
            ..Report::default()
        },
        seconds: 0.0,
    };
    let picked = |version: &str| -> Vec<(String, &str)> {
        pick(&joints, version)
            .into_iter()
            .map(|(joint, why)| (joint.parts()[1].clone(), why))
            .collect()
    };
    let first = picked("2.0.1");
    assert_eq!(first[..2], [("known".to_owned(), KNOWN), ("known".to_owned(), KNOWN)]);
    assert_eq!(first.len(), 2 + JOINTS);
    assert!(first[2..].iter().all(|(part, why)| *why == RANDOM && part != "blocked"));
    for kind in ["part", "socket"] {
        assert!(first.iter().any(|(part, _)| part.starts_with(kind)), "{kind}");
    }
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
        [
            "same, -90°",
            "same, 0°",
            "same, 150°",
            "same, 200°",
            "opposite, blocked (drawn at 0°)"
        ]
    );
    assert_eq!(drawn.poses[1].position, [0.0, -1.0, 0.0]);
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
