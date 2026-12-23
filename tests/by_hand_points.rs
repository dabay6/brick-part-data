//! PNT-2, PNT-2a and PNT-3: the committed points placed by hand cover the parts the spec lists, each
//! with a note, with values that pair with its mates and pass a mirrored reference, and with the files
//! it was made from. TIR-1, GLS-1, HAN-2 and CHE-5: so do the first tires, wheels, glass and frames, each
//! with the points of its partner. TIR-2 to TIR-6: every tire the spec counts is placed or left out by name, in
//! a group that has a wheel.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use brick_part_data::connections::by_hand::{Beside, Entry, JointKind, read_points, read_sources};
use brick_part_data::connections::convert::Written;

const FINGERS: [&str; 7] = ["44568", "50337", "51482", "53923", "65132", "65133", "95120"];
const BALLS: [&str; 24] = [
    "100943", "2578a", "30395", "32476", "3779", "41668", "47297", "47972", "50922", "51482", "60176", "61053",
    "61054", "62386", "67695", "67696", "90605", "90607", "90608", "90613", "90615", "90616", "90634", "93571",
];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("by-hand")
}

fn with(parts: &[Entry], kind: JointKind) -> BTreeSet<&str> {
    parts
        .iter()
        .filter(|entry| {
            entry
                .points
                .iter()
                .any(|point| JointKind::of(&point.kind, &point.values) == Some(kind))
        })
        .map(|entry| entry.part.as_str())
        .collect()
}

#[test]
fn every_part_the_spec_lists_has_its_points() {
    let points = read_points(&folder()).unwrap();
    assert_eq!(with(&points.parts, JointKind::Finger), FINGERS.into());
    assert_eq!(with(&points.parts, JointKind::Ball), BALLS.into());
    let without: Vec<(&str, JointKind)> = points
        .without
        .iter()
        .map(|entry| (entry.part.as_str(), entry.kind))
        .collect();
    assert_eq!(without, [("19086", JointKind::Finger), ("46335", JointKind::Tire)]);
}

#[test]
fn every_point_has_the_values_its_mates_pair_by() {
    for entry in read_points(&folder()).unwrap().parts {
        assert!(!entry.note.is_empty(), "{}", entry.part);
        for point in &entry.points {
            let value = |name: &str| point.values.get(name).map(String::as_str);
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if JointKind::of(&point.kind, &point.values).is_some_and(JointKind::is_fit) {
                // What reading the file refuses one for is its values and directions.
                continue;
            }
            if point.kind == "fgr" {
                assert_eq!(value("group"), Some("lckHng"), "{}", entry.part);
                assert_eq!(value("genderofs"), Some("M"), "{}", entry.part);
                assert!(matches!(value("seq"), Some("8" | "4.5 8 4.5")), "{}", entry.part);
            } else {
                assert_eq!(value("placement"), Some("free"), "{}", entry.part);
                assert!(matches!(value("gender"), Some("M" | "F")), "{}", entry.part);
                let sizes = (value("bounding"), value("group"));
                assert!(
                    matches!(sizes, (Some("sph 8"), None) | (Some("sph 12.7"), Some("techBallJnt"))),
                    "{}: {sizes:?}",
                    entry.part
                );
            }
        }
    }
}

/// The one fit point of the part `name`.
fn fit(parts: &[Entry], name: &str) -> Written {
    let entry = parts.iter().find(|entry| entry.part == name);
    let points = &entry.unwrap_or_else(|| panic!("{name} has no points")).points;
    assert_eq!(points.len(), 1, "{name}");
    points[0].clone()
}

#[test]
fn the_tires_and_glass_the_set_models_use_have_the_points_of_their_partners() {
    let parts = read_points(&folder()).unwrap().parts;
    // Each part, the assembly's place for its partner's point, and their group: an assembly has the glass and
    // the tire 23799 at its own origin, and the tire 23798, of the same inside as 44771, there too.
    for (part, kind, position, group) in [
        ("44771", JointKind::Tire, [0.0, 0.0, 0.0], "rim65_76"),
        ("15038", JointKind::Wheel, [0.0, 0.0, -3.0], "rim65_76"),
        ("23799", JointKind::Tire, [0.0, 0.0, 0.0], "rim74_96"),
        ("23800", JointKind::Wheel, [0.0, 0.0, 0.0], "rim74_96"),
        ("37383", JointKind::Wheel, [0.0, 0.0, 26.4], "rim74_96"),
        ("68577", JointKind::Wheel, [0.0, 0.0, 26.4], "rim74_96"),
        ("60602", JointKind::Glass, [0.0, 33.5, -5.0], "glass60602"),
        ("60593", JointKind::Frame, [0.0, 33.5, -5.0], "glass60602"),
    ] {
        let point = fit(&parts, part);
        assert_eq!(JointKind::of(&point.kind, &point.values), Some(kind), "{part}");
        assert_eq!(point.position, position, "{part}");
        assert_eq!(point.values["group"], group, "{part}");
        let along_z = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];
        let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            point.orientation,
            if kind.is_rim() { along_z } else { as_drawn },
            "{part}"
        );
    }
}

/// The parts with a point of each of the two kinds `kinds`, by the group of the point.
fn groups(parts: &[Entry], kinds: [JointKind; 2]) -> BTreeMap<&str, [BTreeSet<&str>; 2]> {
    let mut groups: BTreeMap<&str, [BTreeSet<&str>; 2]> = BTreeMap::new();
    for entry in parts {
        for point in &entry.points {
            let kind = JointKind::of(&point.kind, &point.values);
            if let Some(half) = kinds.iter().position(|of| Some(*of) == kind) {
                groups.entry(&point.values["group"]).or_default()[half].insert(&entry.part);
            }
        }
    }
    groups
}

#[test]
fn every_tire_has_a_wheel_of_its_group() {
    let points = read_points(&folder()).unwrap();
    // The 89 with no connection file in release 2.0.3, without 46335, and 4267, which had one but no fit point.
    assert_eq!(with(&points.parts, JointKind::Tire).len(), 89);
    for (group, [tires, wheels]) in groups(&points.parts, [JointKind::Tire, JointKind::Wheel]) {
        let sizes = group.strip_prefix("rim").and_then(|sizes| sizes.split_once('_'));
        let whole = sizes.is_some_and(|(radius, width)| radius.parse::<u32>().is_ok() && width.parse::<u32>().is_ok());
        assert!(whole, "{group}");
        // The Shadow Library gives the partners in its own groups.
        let library = points.library_groups.contains(group);
        assert!(library || !(tires.is_empty() || wheels.is_empty()), "{group}");
    }
}

#[test]
fn a_wheel_has_its_point_where_its_tire_goes() {
    let parts = read_points(&folder()).unwrap().parts;
    for (part, z, group) in [
        // Between the places two assemblies have its tires in, 2 LDU apart.
        ("20", 1.0, "rim8_6"),
        ("30027a", 0.0, "rim8_6"),
        ("32004a", -1.5, "rim47_31"),
        ("4489a", -6.5, "rim42_7"),
        ("49294", 0.0, "rim65_76"),
        ("5428", 30.0, "rim89_92"),
        ("6014a", -6.0, "rim12_6"),
        ("6527", 3.0, "rim24_18"),
        ("7039", -2.0, "rim19_13"),
        ("867", -16.0, "rim20_12"),
    ] {
        let point = fit(&parts, part);
        assert_eq!(
            JointKind::of(&point.kind, &point.values),
            Some(JointKind::Wheel),
            "{part}"
        );
        assert_eq!(point.position, [0.0, 0.0, z], "{part}");
        assert_eq!(point.values["group"], group, "{part}");
    }
    // An axle along x, and a brick with two wheels on one.
    let along_x = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let wheel = fit(&parts, "3739");
    assert_eq!((wheel.position, wheel.orientation), ([-30.0, 0.0, 0.0], along_x));
    let brick = parts.iter().find(|entry| entry.part == "3137c02").unwrap();
    let places: Vec<_> = brick
        .points
        .iter()
        .map(|point| (point.position, point.orientation))
        .collect();
    assert_eq!(places, [([-31.0, 22.0, 0.0], along_x), ([31.0, 22.0, 0.0], along_x)]);
    // The Shadow Library's own points of these two are elsewhere, and theirs stand beside them on purpose.
    for part in ["30027a", "6014a"] {
        let entry = parts.iter().find(|entry| entry.part == part).unwrap();
        assert_eq!(entry.beside, Some(Beside(Some("rim8_6".to_owned()))), "{part}");
    }
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
    let points = read_points(&folder()).unwrap();
    let sources = read_sources(&folder()).unwrap();
    for entry in &points.parts {
        assert!(sources.contains_key(&entry.part), "{}", entry.part);
    }
    for (part, files) in &sources {
        assert!(files.contains_key(&format!("{part}.dat")), "{part}");
        assert!(files.values().all(|sha| sha.len() == 64), "{part}");
    }
}
