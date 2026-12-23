//! CHK-2, CHK-5, CHK-6, TCK-2, CHE-5 and RND-5: the committed references hold what the checks need. At
//! least 50 shape references, each with the checksums and credits of the files it was made from; the
//! connection points the two-scenario demo's placements depend on; the tube points of four parts; the fit
//! points of two pairs; the points of two parts whose pieces are turned with rounded numbers; and the
//! demo's placements.

use std::path::{Path, PathBuf};

use brick_part_data::connections::convert::Written;
use brick_part_data::references::files::{PointsReference, read_placements, read_points, read_shapes};

fn references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("references")
}

fn points(part: &str) -> PointsReference {
    read_points(&references())
        .unwrap()
        .into_iter()
        .find(|reference| reference.part == part)
        .unwrap()
}

fn value<'a>(point: &'a Written, name: &str) -> &'a str {
    point.values.get(name).map_or("", String::as_str)
}

/// Whether two positions are the same, to well within the 1/64 LDU the files round to.
fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// The direction of a point's own y axis, along which LDCad runs its cylinder.
fn axis(point: &Written) -> [f64; 3] {
    let o = point.orientation;
    [o[1], o[4], o[7]]
}

#[test]
fn there_are_at_least_fifty_shape_references_with_their_sources_and_credits() {
    let shapes = read_shapes(&references()).unwrap();
    assert!(shapes.len() >= 50, "{} shape references", shapes.len());
    for part in [
        "3003", "3701", "2780", "3001", "3020", "3039", "15068", "32523", "3937c01",
    ] {
        assert!(
            shapes.iter().any(|reference| reference.part == part),
            "no reference for {part}"
        );
    }
    for reference in &shapes {
        assert!(
            reference.ldraw.contains_key(&format!("{}.dat", reference.part)),
            "{}",
            reference.part
        );
        assert!(
            !reference.credits.is_empty() && !reference.triangles.is_empty(),
            "{}",
            reference.part
        );
    }
}

#[test]
fn the_2x2_brick_has_four_studs_on_top_lined_up_with_four_sockets_underneath() {
    let reference = points("3003");
    let studs: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "gender") == "M")
        .collect();
    assert_eq!(studs.len(), 4);
    for stud in &studs {
        assert_eq!(stud.position[1], 0.0);
        assert_eq!(stud.position[0].abs(), 10.0);
        assert_eq!(stud.position[2].abs(), 10.0);
        let below = [stud.position[0], 24.0, stud.position[2]];
        let sockets = reference
            .points
            .iter()
            .filter(|point| value(point, "gender") == "F" && near(point.position, below))
            .count();
        assert_eq!(sockets, 1, "{:?}", stud.position);
    }
}

#[test]
fn the_technic_bricks_three_holes_are_20_ldu_apart_with_parallel_axes() {
    let reference = points("3701");
    let mut holes: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "id") == "connhole")
        .collect();
    holes.sort_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    assert_eq!(holes.len(), 3);
    for pair in holes.windows(2) {
        assert_eq!(pair[1].position[0] - pair[0].position[0], 20.0);
        assert_eq!(pair[1].position[1..], pair[0].position[1..]);
        assert_eq!(axis(pair[1]), axis(pair[0]));
    }
}

#[test]
fn the_pin_has_a_connection_at_each_end_along_one_axis() {
    let reference = points("2780");
    let pins: Vec<&Written> = reference
        .points
        .iter()
        .filter(|point| value(point, "gender") == "M")
        .collect();
    assert_eq!(pins.len(), 1);
    let pin = pins[0];
    assert_eq!(value(pin, "center"), "true");
    let words: Vec<&str> = value(pin, "secs").split_whitespace().collect();
    let lengths: Vec<f64> = words.chunks(3).map(|section| section[2].parse().unwrap()).collect();
    let reversed: Vec<f64> = lengths.iter().rev().copied().collect();
    assert_eq!(lengths, reversed, "the sections are the same from either end");
    assert_eq!(lengths.iter().sum::<f64>(), 40.0, "20 LDU to each side of its center");
}

/// A reference's tube points, each as its position and its orientation, sorted.
fn tubes(reference: &PointsReference) -> Vec<([f64; 3], [f64; 9])> {
    let mut tubes: Vec<([f64; 3], [f64; 9])> = reference
        .points
        .iter()
        .filter(|point| point.kind == "tube")
        .map(|point| (point.position, point.orientation))
        .collect();
    tubes.sort_by(|a, b| a.partial_cmp(b).expect("no position or direction is not a number"));
    tubes
}

#[test]
fn four_parts_have_their_tube_points_after_their_other_points() {
    const PLATE: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    const BRICK: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0];
    let at = |positions: &[[f64; 3]], orientation: [f64; 9]| -> Vec<([f64; 3], [f64; 9])> {
        positions.iter().map(|position| (*position, orientation)).collect()
    };
    for (part, expected) in [
        ("3022", at(&[[0.0, 8.0, 0.0]], PLATE)),
        (
            "3020",
            at(&[[-20.0, 8.0, 0.0], [0.0, 8.0, 0.0], [20.0, 8.0, 0.0]], PLATE),
        ),
        (
            "3001",
            at(&[[-20.0, 24.0, 0.0], [0.0, 24.0, 0.0], [20.0, 24.0, 0.0]], BRICK),
        ),
        (
            "30565",
            at(
                &[
                    [-20.0, 8.0, -20.0],
                    [-20.0, 8.0, 0.0],
                    [-20.0, 8.0, 20.0],
                    [0.0, 8.0, 0.0],
                    [0.0, 8.0, 20.0],
                    [20.0, 8.0, 20.0],
                ],
                PLATE,
            ),
        ),
    ] {
        let reference = points(part);
        assert_eq!(reference.types, None, "{part}: it covers every type of point");
        assert!(
            reference.made_by.starts_with("the converter at "),
            "{part}: {}",
            reference.made_by
        );
        assert_eq!(tubes(&reference), expected, "{part}");
        let first = reference.points.iter().position(|point| point.kind == "tube").unwrap();
        assert!(first > 0, "{part} has other points too");
        assert!(
            reference.points[first..].iter().all(|point| point.kind == "tube"),
            "{part}: its tube points come last"
        );
        for tube in &reference.points[first..] {
            assert!(tube.values.is_empty() && !tube.added, "{part}: {tube:?}");
        }
    }
}

#[test]
fn two_pairs_have_their_fit_points() {
    let along_z = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];
    let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, position, orientation, group, gender) in [
        ("44771", [0.0, 0.0, 0.0], along_z, "rim65_76", "F"),
        ("15038", [0.0, 0.0, -3.0], along_z, "rim65_76", "M"),
        ("60602", [0.0, 33.5, -5.0], as_drawn, "glass60602", "M"),
        ("60593", [0.0, 33.5, -5.0], as_drawn, "glass60602", "F"),
    ] {
        let reference = points(part);
        assert_eq!(reference.types, None, "{part}: it covers every type of point");
        let added: Vec<&Written> = reference.points.iter().filter(|point| point.added).collect();
        assert_eq!(added.len(), 1, "{part}");
        assert_eq!(
            (added[0].position, added[0].orientation),
            (position, orientation),
            "{part}"
        );
        assert_eq!(
            (value(added[0], "group"), value(added[0], "gender")),
            (group, gender),
            "{part}"
        );
        assert!(!added[0].filled, "{part} holds no partner");
    }
}

#[test]
fn two_parts_have_the_points_of_their_pieces_turned_with_rounded_numbers() {
    // A torso with 5 points, two arms with 3 each, a hand with 3 and a baseball glove with 1.
    let torso = points("12896");
    assert_eq!(torso.types, None, "it covers every type of point");
    assert_eq!(torso.points.len(), 15);
    // The hand's grip is the only clip among them.
    assert_eq!(torso.points.iter().filter(|point| point.kind == "clp").count(), 1);

    // A wheel with six pin holes in a ring, four of them turned by 60 degrees, 20 LDU from its axle.
    let wheel = points("15038");
    assert_eq!(wheel.points.len(), 8);
    let holes: Vec<&Written> = wheel
        .points
        .iter()
        .filter(|point| value(point, "id") == "connhole")
        .collect();
    assert_eq!(holes.len(), 6);
    for hole in holes {
        let [x, y, z] = hole.position;
        let from_axle = (x * x + y * y).sqrt();
        assert!(
            (from_axle - 20.0).abs() < 0.05 && (z + 3.0).abs() < 1e-6,
            "{:?}",
            hole.position
        );
    }
}

#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
    for part in ["2780", "3003", "3701"] {
        assert_eq!(points(part).types, Some(vec!["cyl".to_owned()]), "{part}");
    }
}

#[test]
fn the_placements_are_the_demos() {
    let placements = read_placements(&references()).unwrap();
    let overlapping: Vec<&str> = placements
        .pairs
        .iter()
        .filter(|pair| pair.overlap)
        .map(|pair| pair.name.as_str())
        .collect();
    assert_eq!(
        overlapping,
        [
            "a 2x2 brick on another, half a stud off sideways",
            "a 2x2 brick on another, one plate down into it",
            "a Technic pin pushed into the middle of a Technic brick's hole",
        ]
    );
    assert_eq!(placements.pairs.len(), 7);
}
