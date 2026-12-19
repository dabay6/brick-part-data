//! PNT-2, PNT-2a and PNT-3: the committed points placed by hand cover the parts the spec lists, each
//! with a note, with values that pair with its mates and pass a mirrored reference, and with the files
//! it was made from.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use brick_part_data::connections::by_hand::{Entry, JointKind, read_points, read_sources};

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
    assert_eq!(points.without.len(), 1);
    assert_eq!(points.without[0].part, "19086");
}

#[test]
fn every_point_has_the_values_its_mates_pair_by() {
    for entry in read_points(&folder()).unwrap().parts {
        assert!(!entry.note.is_empty(), "{}", entry.part);
        for point in &entry.points {
            let value = |name: &str| point.values.get(name).map(String::as_str);
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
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
fn every_part_has_the_files_it_was_made_from() {
    let points = read_points(&folder()).unwrap();
    let sources = read_sources(&folder()).unwrap();
    let parts: BTreeSet<&str> = points.parts.iter().map(|entry| entry.part.as_str()).collect();
    assert_eq!(sources.keys().map(String::as_str).collect::<BTreeSet<_>>(), parts);
    for (part, files) in &sources {
        assert!(files.contains_key(&format!("{part}.dat")), "{part}");
        assert!(files.values().all(|sha| sha.len() == 64), "{part}");
    }
}
