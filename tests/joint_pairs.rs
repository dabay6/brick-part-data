//! JNT-1, JNT-4, JNT-5, STP-3a and STP-7: which finger points of two parts make a hinge joint, where the
//! rows and gaps of fingers lie, and how deep a joint's halves may go into each other.

use std::collections::BTreeMap;

use brick_part_data::connections::convert::Written;
use brick_part_data::joints::pairs::{Pair, pairs};
use brick_part_data::joints::row::Row;
use serde_json::{Value, json};

const UPRIGHT: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// Turned so that the point's y runs toward the part's -x, as the parts the spec names have it.
const ALONG_X: [f64; 9] = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn point(position: [f64; 3], orientation: [f64; 9], values: &Value) -> Written {
    serde_json::from_value(json!({ "type": "fgr", "position": position, "orientation": orientation, "values": values }))
        .unwrap()
}

/// A row at `height` along y, with `gender` M when a finger comes first.
fn row(height: f64, gender: &str, seq: &str) -> Written {
    point([0.0, height, 0.0], UPRIGHT, &json!({ "genderofs": gender, "seq": seq }))
}

/// `row` with another value.
fn with(mut row: Written, name: &str, value: &str) -> Written {
    row.values.insert(name.to_owned(), value.to_owned());
    row
}

fn read(points: &[Written]) -> Vec<Row> {
    points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| Row::read(at, point))
        .collect()
}

fn found(parts: &[(&str, &[Written])]) -> Vec<Pair> {
    let parts: BTreeMap<String, Vec<Row>> = parts
        .iter()
        .map(|(name, points)| ((*name).to_owned(), read(points)))
        .collect();
    pairs(&parts)
}

fn pair(first: (&str, usize), second: (&str, usize), gap: Option<usize>) -> Pair {
    Pair {
        first: (first.0.to_owned(), first.1),
        second: (second.0.to_owned(), second.1),
        gap,
    }
}

#[test]
fn pairs_whole_rows_of_the_same_widths_one_starting_with_a_finger() {
    let base = row(0.0, "F", "18 4 18");
    let top = || row(0.0, "M", "18 4 18");
    assert_eq!(
        found(&[("a", &[base]), ("b", &[top()])]),
        [pair(("b", 0), ("a", 0), None)]
    );
    for other in [
        row(0.0, "M", "18 4 18"),
        row(0.0, "F", "18 4 17"),
        row(0.0, "F", "18 4 18 4"),
        with(row(0.0, "F", "18 4 18"), "radius", "4"),
        with(row(0.0, "F", "18 4 18"), "group", "hgBrC"),
    ] {
        assert_eq!(
            found(&[("a", std::slice::from_ref(&other)), ("b", &[top()])]),
            [],
            "{other:?}"
        );
    }
}

#[test]
fn pairs_rows_whose_group_and_radius_are_the_same_whatever_the_case() {
    let half =
        |gender: &str, group: &str, radius: &str| with(with(row(0.0, gender, "4 4"), "group", group), "radius", radius);
    let of =
        |radius: &str, group: &str| found(&[("a", &[half("M", "hgBrC", "4")]), ("b", &[half("F", group, radius)])]);
    assert_eq!(of("4.0", "HGBrC"), [pair(("a", 0), ("b", 0), None)]);
    assert_eq!(of("5", "hgBrC"), []);
    assert_eq!(of("4", "other"), []);
}

#[test]
fn puts_a_single_finger_in_each_gap_it_fits_to_half_an_ldu() {
    let finger = row(0.0, "M", "8");
    let of = |gender: &str, seq: &str| {
        found(&[
            ("finger", std::slice::from_ref(&finger)),
            ("row", &[row(0.0, gender, seq)]),
        ])
    };
    let gap = |gap: usize| pair(("finger", 0), ("row", 0), Some(gap));
    assert_eq!(of("M", "4 8 4"), [gap(0)]);
    assert_eq!(of("M", "4 8.5 4 7.5 4 8 4"), [gap(0), gap(1), gap(2)]);
    assert_eq!(of("M", "4 8.6 4 7.4 4"), []);
    assert_eq!(of("F", "8 4 8"), [gap(0), gap(1)]);
    // One gap alone pairs whole, by the first rule.
    assert_eq!(of("F", "8"), [pair(("finger", 0), ("row", 0), None)]);
    let female = found(&[("a", &[row(0.0, "F", "8")]), ("b", &[row(0.0, "M", "4 8 4")])]);
    assert_eq!(female, [], "a gap goes in no gap");
}

#[test]
fn pairs_a_part_with_another_of_its_own_kind() {
    assert_eq!(
        found(&[("a", &[row(0.0, "M", "4 4"), row(90.0, "F", "4 4")])]),
        [pair(("a", 0), ("a", 1), None)]
    );
}

#[test]
fn reads_no_row_from_a_point_that_gives_none() {
    let mut ball = row(0.0, "M", "8");
    ball.kind = "gen".to_owned();
    for point in [
        ball,
        row(0.0, "M", ""),
        row(0.0, "M", "4 wide"),
        row(0.0, "M", "4 0 4"),
        row(0.0, "N", "8"),
    ] {
        assert_eq!(Row::read(0, &point), None, "{point:?}");
    }
}

#[test]
fn lists_a_point_held_twice_once_and_keeps_one_that_is_not_the_same() {
    let part = [
        row(0.0, "M", "4 4"),
        row(0.9, "M", "4 4"),
        row(1.1, "M", "4 4"),
        with(row(0.0, "M", "4 4"), "group", "other"),
    ];
    let mate = [row(0.0, "F", "4 4")];
    assert_eq!(
        found(&[("part", &part), ("mate", &mate)]),
        [
            pair(("part", 0), ("mate", 0), None),
            pair(("part", 2), ("mate", 0), None)
        ]
    );
}

#[test]
fn leaves_out_the_joint_an_assembly_already_has() {
    let joined = [row(0.0, "M", "4 4"), row(0.5, "F", "4 4")];
    let apart = [row(0.0, "M", "4 4"), row(1.5, "F", "4 4")];
    let mate = [row(0.0, "F", "4 4")];
    assert_eq!(found(&[("joined", &joined), ("mate", &mate)]), []);
    assert_eq!(
        found(&[("apart", &apart), ("mate", &mate)]),
        [
            pair(("apart", 0), ("apart", 1), None),
            pair(("apart", 0), ("mate", 0), None)
        ]
    );
}

#[test]
fn leaves_open_the_gap_of_an_assembly_that_is_not_filled() {
    // The gaps of the row, from the top: 10 to 2, and -2 to -10. A finger is in the second.
    let assembly = [row(0.0, "M", "4 8 4 8 4"), row(-6.0, "M", "8")];
    let finger = [row(0.0, "M", "8")];
    assert_eq!(
        found(&[("assembly", &assembly), ("finger", &finger)]),
        [pair(("finger", 0), ("assembly", 0), Some(0))]
    );
}

#[test]
fn centers_an_uneven_row_on_its_point_unless_told_not_to() {
    // 30263's row at x -51: fingers from -60 to -54 and -46 to -42, so its gap's middle is at -50.
    let centered = point(
        [-51.0, 25.0, 230.0],
        ALONG_X,
        &json!({ "genderofs": "M", "seq": "6 8 4" }),
    );
    // 4715's at x -19: a finger to -16, then its gap to -12.
    let from_its_end = point(
        [-19.0, 0.0, 0.0],
        ALONG_X,
        &json!({ "center": "false", "genderofs": "M", "seq": "3 4 4" }),
    );
    let rows = read(&[centered, from_its_end]);
    assert_eq!(rows[0].middle, [-51.0, 25.0, 230.0]);
    assert_eq!(rows[0].gaps(), [(-1.0, 8.0)]);
    assert_eq!(rows[0].place(-1.0), [-50.0, 25.0, 230.0]);
    assert_eq!(rows[1].middle, [-13.5, 0.0, 0.0]);
    assert_eq!(rows[1].gaps(), [(0.5, 4.0)]);
    assert_eq!(rows[1].place(0.5), [-14.0, 0.0, 0.0]);
}

#[test]
fn goes_together_both_ways_only_when_the_row_reads_the_same_from_either_end() {
    for (seq, both) in [("4 8 4", true), ("8", true), ("4 8 6", false), ("4 4", false)] {
        assert_eq!(read(&[row(0.0, "M", seq)])[0].reads_both_ways(), both, "{seq}");
    }
}

#[test]
fn lets_the_halves_of_a_locking_hinge_go_deeper_into_each_other() {
    for seq in ["4.5 8 4.5", "8"] {
        let of = |row: Written| read(&[row])[0].allowance();
        assert_eq!(of(with(row(0.0, "M", seq), "group", "lckHng")), 0.3, "{seq}");
        assert_eq!(of(with(row(0.0, "M", seq), "group", "hgBrC")), 0.15, "{seq}");
        assert_eq!(of(row(0.0, "M", seq)), 0.15, "{seq}");
    }
}
