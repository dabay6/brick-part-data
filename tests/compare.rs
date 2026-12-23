//! CHK-2 and CHK-5: a decoded shape is compared with its reference triangles as CHK-1 compares it
//! with its resolved ones, and a part's points with its reference points, each matched once.

use std::collections::BTreeMap;

use brick_part_data::connections::convert::Written;
use brick_part_data::references::compare::{compare_points, compare_shape};
use brick_part_data::references::files::{PointsReference, ShapeReference};
use brick_part_data::shapes::glb::Decoded;

const STEP: f64 = 1.0 / 64.0;
const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// A shape of two triangles in color 16, as the GLB would decode it.
fn decoded() -> Decoded {
    Decoded {
        positions: vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 0.0, 20.0], [20.0, 0.0, 20.0]],
        faces: vec![(16, vec![[0, 1, 2], [1, 3, 2]])],
        lines: Vec::new(),
        step: STEP,
        copyright: String::new(),
    }
}

fn shape(triangles: Vec<(u32, [f64; 9])>) -> ShapeReference {
    ShapeReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        ldraw: BTreeMap::new(),
        credits: BTreeMap::new(),
        triangles,
    }
}

#[test]
fn a_shape_matches_its_reference_within_half_a_step() {
    let near = 0.004;
    let reference = shape(vec![
        (16, [near, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0]),
        (16, [20.0, 0.0, 0.0, 20.0, 0.0, 20.0, 0.0, -near, 20.0]),
        (16, [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 2.0, 0.0, 2.0]),
    ]);
    let checked = compare_shape(&reference, &decoded()).unwrap();
    assert_eq!((checked.triangles, checked.zero_area, checked.duplicates), (2, 1, 0));
}

#[test]
fn a_shape_that_lacks_a_reference_triangle_or_holds_another_fails() {
    let one = shape(vec![(16, [0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0])]);
    let error = format!("{:#}", compare_shape(&one, &decoded()).unwrap_err());
    assert!(error.starts_with("compared with its reference (CHK-2)"), "{error}");
    assert!(error.contains("1 in it that the part does not resolve to"), "{error}");

    let other_color = shape(vec![
        (4, [0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 20.0]),
        (16, [20.0, 0.0, 0.0, 20.0, 0.0, 20.0, 0.0, 0.0, 20.0]),
    ]);
    let error = format!("{:#}", compare_shape(&other_color, &decoded()).unwrap_err());
    assert!(error.contains("1 triangles missing from the GLB"), "{error}");
}

fn point(kind: &str, position: [f64; 3], values: &[(&str, &str)]) -> Written {
    Written {
        kind: kind.to_owned(),
        position,
        orientation: IDENTITY,
        values: values
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        added: false,
        filled: false,
        out: None,
        up: None,
        out_by_hand: false,
    }
}

fn points(types: Option<&[&str]>, points: Vec<Written>) -> PointsReference {
    PointsReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        types: types.map(|types| types.iter().map(|kind| (*kind).to_owned()).collect()),
        ldraw: BTreeMap::new(),
        shadow: BTreeMap::new(),
        points,
    }
}

#[test]
fn points_match_with_the_default_values_numbers_as_numbers_and_words_in_any_case() {
    let reference = points(
        Some(&["cyl"]),
        vec![
            point(
                "cyl",
                [10.0, 0.0, -10.0],
                &[
                    ("gender", "m"),
                    ("caps", "one"),
                    ("center", "false"),
                    ("secs", "R 6.0 4.0"),
                ],
            ),
            point("cyl", [-10.0, 24.0, 10.0], &[("gender", "F"), ("secs", "R 6 20")]),
        ],
    );
    let converted = [
        point(
            "cyl",
            [-10.0, 24.0, 10.0],
            &[("gender", "F"), ("secs", "R  6   20"), ("id", "x")],
        ),
        point("cyl", [10.0 + 0.007, 0.0, -10.0], &[("secs", "R 6 4")]),
        point("clp", [0.0, 0.0, 0.0], &[]),
    ];
    compare_points(&reference, &converted).unwrap();
}

#[test]
fn a_point_missing_or_extra_or_out_of_place_fails() {
    let reference = points(None, vec![point("cyl", [0.0, 0.0, 0.0], &[("gender", "F")])]);
    let message = |converted: &[Written]| compare_points(&reference, converted).unwrap_err().to_string();
    assert_eq!(
        message(&[]),
        "CHK-5: 1 reference points have no converted point, 0 converted points are not in the reference"
    );
    let far = point("cyl", [0.01, 0.0, 0.0], &[("gender", "F")]);
    assert_eq!(
        message(std::slice::from_ref(&far)),
        "CHK-5: 1 reference points have no converted point, 1 converted points are not in the reference"
    );
    let male = point("cyl", [0.0, 0.0, 0.0], &[]);
    assert!(message(&[male]).starts_with("CHK-5: 1 reference points"));
    let twice = point("cyl", [0.0, 0.0, 0.0], &[("gender", "F")]);
    assert_eq!(
        message(&[twice.clone(), twice]),
        "CHK-5: 0 reference points have no converted point, 1 converted points are not in the reference"
    );
    let clip = point("clp", [0.0, 0.0, 0.0], &[("gender", "F")]);
    assert!(message(&[clip]).ends_with("1 converted points are not in the reference"));
}

#[test]
fn a_turned_point_does_not_match() {
    let reference = points(None, vec![point("cyl", [0.0; 3], &[])]);
    let mut turned = point("cyl", [0.0; 3], &[]);
    turned.orientation = [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0];
    assert!(compare_points(&reference, &[turned]).is_err());
}
