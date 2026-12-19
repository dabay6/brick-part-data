//! STP-3 and STP-4: the free ranges a hinge's whole free degrees make, and where a turned half goes.

use brick_part_data::joints::hinge::{Way, place, ranges};
use brick_part_data::joints::row::Row;
use serde_json::json;

/// The free ranges of a hinge free only from the first to the last degree of each of `free`; a degree can
/// be named a turn away.
fn tidied(free: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let is_free = |angle: i32| {
        free.iter().any(|[start, end]| {
            [angle - 360, angle, angle + 360]
                .iter()
                .any(|angle| (start..=end).contains(&angle))
        })
    };
    let mut degrees = [false; 360];
    for (angle, degree) in (-180..).zip(&mut degrees) {
        *degree = is_free(angle);
    }
    ranges(&degrees)
}

#[test]
fn gives_a_range_across_0_and_one_across_180() {
    assert_eq!(tidied(&[[-100, 50]]), [[-100, 50]]);
    assert_eq!(tidied(&[[72, 288]]), [[72, 288]]);
    assert_eq!(tidied(&[[150, 200], [-100, 20]]), [[-100, 20], [150, 200]]);
}

#[test]
fn gives_a_hinge_that_never_stops_one_whole_turn_and_one_always_stopped_none() {
    assert_eq!(tidied(&[[-180, 179]]), [[0, 360]]);
    assert_eq!(tidied(&[]), [[0; 2]; 0]);
}

#[test]
fn joins_two_ranges_whose_ends_are_at_most_6_degrees_apart() {
    assert_eq!(tidied(&[[-40, 10], [16, 50]]), [[-40, 50]]);
    assert_eq!(tidied(&[[-40, 10], [17, 50]]), [[-40, 10], [17, 50]]);
}

#[test]
fn joins_a_range_to_itself_when_its_own_ends_nearly_meet() {
    assert_eq!(tidied(&[[-160, 194]]), [[0, 360]]);
    assert_eq!(tidied(&[[-160, 193]]), [[-160, 193]]);
}

#[test]
fn drops_a_range_at_most_6_degrees_wide() {
    assert_eq!(tidied(&[[-40, 10], [20, 26]]), [[-40, 10]]);
    assert_eq!(tidied(&[[-40, 10], [20, 27]]), [[-40, 10], [20, 27]]);
}

#[test]
fn joins_before_it_drops() {
    assert_eq!(tidied(&[[20, 24], [30, 34]]), [[20, 34]]);
}

#[test]
fn sets_an_end_within_3_degrees_of_a_right_angle_to_it() {
    assert_eq!(tidied(&[[-3, 87]]), [[0, 90]]);
    assert_eq!(tidied(&[[3, 93]]), [[0, 90]]);
    assert_eq!(tidied(&[[-4, 86]]), [[-4, 86]]);
    assert_eq!(tidied(&[[-93, 183]]), [[-90, 180]]);
}

#[test]
fn starts_every_range_from_minus_180_to_179() {
    assert_eq!(tidied(&[[178, 230]]), [[-180, -130]]);
    assert_eq!(tidied(&[[-178, -130]]), [[-180, -130]]);
}

#[test]
fn turns_the_second_half_about_the_y_of_the_first_half_by_the_right_hand_rule() {
    let row = |position: [f64; 3]| {
        let point = serde_json::from_value(json!({
            "type": "fgr", "position": position, "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
            "values": { "genderofs": "M", "seq": "8" },
        }))
        .unwrap();
        Row::read(0, &point).unwrap()
    };
    let (first, second) = (row([10.0, 0.0, 0.0]), row([0.0, 5.0, 0.0]));
    let at = |way: Way, angle: i32, place_in_second: [f64; 3]| {
        let placed = place((&first, first.middle), (&second, second.middle), way, angle);
        [0, 1, 2].map(|axis| {
            let turned: f64 = (0..3)
                .map(|from| placed.rotation[3 * axis + from] * place_in_second[from])
                .sum();
            (turned + placed.position[axis]).round()
        })
    };
    // The middles meet whatever the angle; a place 3 LDU along the second half's x shows the turn.
    for way in [Way::Same, Way::Opposite] {
        assert_eq!(at(way, 37, [0.0, 5.0, 0.0]), [10.0, 0.0, 0.0]);
        assert_eq!(at(way, 0, [3.0, 5.0, 0.0]), [13.0, 0.0, 0.0]);
        assert_eq!(at(way, 90, [3.0, 5.0, 0.0]), [10.0, 0.0, -3.0]);
    }
    assert_eq!(at(Way::Same, 0, [0.0, 7.0, 0.0]), [10.0, 2.0, 0.0]);
    assert_eq!(at(Way::Opposite, 0, [0.0, 7.0, 0.0]), [10.0, -2.0, 0.0]);
}
