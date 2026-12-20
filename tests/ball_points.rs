//! JNT-2, JNT-4, JNT-5 and STP-5: which ball points of two parts make a ball joint, and where the socket's
//! part lies once the ball is tilted.

use std::collections::BTreeMap;

use brick_part_data::grids::overlap::Placement;
use brick_part_data::joints::ball::{BallPoint, place};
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
