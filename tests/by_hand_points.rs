//! PNT-2, PNT-2a and PNT-3: the committed points placed by hand cover the parts the spec lists, each
//! with a note, with values that pair with its mates and pass a mirrored reference, and with the files
//! it was made from. TIR-1, GLS-1, HAN-2 and CHE-5: so do the first tires, wheels, glass and frames, each
//! with the points of its partner. TIR-2 to TIR-6: every tire the spec counts is placed or left out by name, in
//! a group that has a wheel. GLS-2 and GLS-3: every glass is placed, in a group that has a frame. CHD-1: the
//! tubes drawn without a tube file have their points, the wing plates' in full.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use brick_part_data::connections::by_hand::{Beside, Entry, JointKind, read_points, read_sources};
use brick_part_data::connections::convert::Written;

const FINGERS: [&str; 7] = ["44568", "50337", "51482", "53923", "65132", "65133", "95120"];
const BALLS: [&str; 24] = [
    "100943", "2578a", "30395", "32476", "3779", "41668", "47297", "47972", "50922", "51482", "60176", "61053",
    "61054", "62386", "67695", "67696", "90605", "90607", "90608", "90613", "90615", "90616", "90634", "93571",
];

/// The glass with no connection file in release 2.0.3 (GLS-2).
const GLASS: [&str; 16] = [
    "11297", "15537", "2918", "30186", "30321", "35157", "3762", "4034", "4036", "4448", "46103", "4862", "60602",
    "65066", "7757", "89649",
];

/// The parts with tubes they draw without a tube file (DRW-1, DRW-3).
const TUBES: [&str; 102] = [
    "11290", "11833", "12622", "12622p01", "12622p02", "14181", "17485", "22391", "22888", "2350a", "2350b", "2350c",
    "24599", "2680a", "2680b", "2681", "27191c01", "2856", "28738", "2904", "29115", "2928", "30183", "30246", "3049a",
    "3137", "3396", "3544", "3545", "41767", "41768", "41769a", "41769b", "41770a", "41770b", "41948", "42021", "422",
    "42862", "4320", "43720", "43721", "44665", "46524", "47122", "47397", "47398", "47405", "47407", "47432", "47452",
    "47454", "47846", "47855", "48165", "48169", "48170", "48171", "48172", "48205", "48208", "49612", "49743",
    "49949", "50304", "50305", "52040", "54383", "54384", "54929c01", "5518", "5651", "57792", "58124c02", "60474",
    "6051c01", "6051c02", "6051c03", "6051c04", "6061b", "6065", "6222", "62501c01", "6259", "65426", "65429", "67361",
    "74569", "74569p01", "76795", "78443", "78444", "80015", "87081", "87559", "91405", "92340", "95188", "98286",
    "t1001c01", "u9251", "u9327c01",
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
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if point.kind == "tube" {
                // It has no values, and reading the file refuses one that does.
                continue;
            }
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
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

#[test]
fn every_tube_drawn_without_a_tube_file_has_its_points() {
    let parts = read_points(&folder()).unwrap().parts;
    let tubes: BTreeMap<&str, Vec<&Written>> = parts
        .iter()
        .map(|entry| {
            let points = entry.points.iter().filter(|point| point.kind == "tube");
            (entry.part.as_str(), points.collect::<Vec<_>>())
        })
        .filter(|(_, points)| !points.is_empty())
        .collect();
    assert_eq!(tubes.keys().copied().collect::<Vec<_>>(), TUBES);
    assert_eq!(tubes.values().map(Vec::len).sum::<usize>(), 316);
    // The wing plates, whose two tubes are listed as ordinary sockets too.
    let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, mouths) in [
        ("54383", [[-10.0, 8.0, 40.0], [10.0, 8.0, -20.0]]),
        ("54384", [[-10.0, 8.0, -20.0], [10.0, 8.0, 40.0]]),
        ("50304", [[-10.0, 8.0, 20.0], [10.0, 8.0, -40.0]]),
        ("50305", [[-10.0, 8.0, -40.0], [10.0, 8.0, 20.0]]),
    ] {
        let points: Vec<_> = tubes[part]
            .iter()
            .map(|point| (point.position, point.orientation))
            .collect();
        assert_eq!(points, mouths.map(|mouth| (mouth, as_drawn)), "{part}");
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
fn every_glass_has_a_frame_of_its_group() {
    let points = read_points(&folder()).unwrap();
    assert_eq!(with(&points.parts, JointKind::Glass), GLASS.into());
    for (group, [glass, frames]) in groups(&points.parts, [JointKind::Glass, JointKind::Frame]) {
        assert!(!glass.is_empty() && !frames.is_empty(), "{group}");
        let named = glass.first().map(|first| format!("glass{first}"));
        assert!(
            points.library_groups.contains(group) || named.as_deref() == Some(group),
            "{group}"
        );
    }
}

#[test]
fn a_frame_has_its_points_where_its_glass_goes() {
    let parts = read_points(&folder()).unwrap().parts;
    // Each frame, its glass, and where the glass goes in the frame.
    for (frame, glass, places) in [
        ("11293", "11297", &[[0.0, 0.0, 0.0]][..]),
        ("6556", "4034", &[[0.0, 0.0, 0.0]]),
        ("3233", "4036", &[[0.0, 0.0, 0.0]]),
        ("4447", "4448", &[[0.0, 0.0, 0.0]]),
        ("4863", "4862", &[[-20.0, 0.0, 0.0], [20.0, 0.0, 0.0]]),
        ("6798", "7757", &[[0.0, 4.5, 5.0]]),
        ("30288", "30321", &[[0.0, 40.0, -52.0]]),
        ("43967", "35157", &[[0.0, 0.0, 0.0]]),
    ] {
        let pane = fit(&parts, glass);
        let openings = &parts.iter().find(|entry| entry.part == frame).unwrap().points;
        assert_eq!(openings.len(), places.len(), "{frame}");
        for (opening, place) in openings.iter().zip(places) {
            assert_eq!(opening.values["group"], pane.values["group"], "{frame}");
            assert_eq!(opening.orientation, pane.orientation, "{frame}");
            for axis in 0..3 {
                let off = opening.position[axis] - pane.position[axis] - place[axis];
                assert!(off.abs() < 0.001, "{frame}: {off}");
            }
        }
    }
    // The pane of 4448 slopes, and z is square to it: it rises 60 LDU over 52 of depth.
    let slope = fit(&parts, "4448").orientation;
    assert!((slope[5] * 60.0 - slope[8] * 52.0).abs() < 0.1, "{slope:?}");
    // The door 42819 is the other hand of 43967, so its glass goes in turned round.
    let door = fit(&parts, "42819");
    assert_eq!(door.position, [-4.0, 36.0, 30.0]);
    assert_eq!(door.orientation, [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]);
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
