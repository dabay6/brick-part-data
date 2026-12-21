//! PNT-2 to PNT-4: points placed by hand join a part's own, give way by kind to the Shadow Library's,
//! and are listed when a file of the part changed or the part is no longer converted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::connections::by_hand::{
    JointKind, POINTS_FILE, Points, Report, SOURCES_FILE, Settled, read_points, read_sources, record, settle,
};
use brick_part_data::connections::convert::unique;
use brick_part_data::connections::inherit::Inheritance;
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn finger() -> Value {
    json!({ "type": "fgr", "position": [0.0, 2.0, 0.0], "orientation": IDENTITY,
            "values": { "genderofs": "M", "mirror": "cor", "seq": "8" } })
}

fn tube() -> Value {
    json!({ "type": "tube", "position": [0.0, 8.0, 0.0], "orientation": IDENTITY, "values": {} })
}

fn ball() -> Value {
    json!({ "type": "gen", "position": [0.0, 9.0, 0.0], "orientation": IDENTITY,
            "values": { "bounding": "sph 8", "gender": "M", "mirror": "cor" } })
}

/// In `dir`, an LDraw library of a hinge made from a sub-part and an assembly that holds the hinge
/// mirrored, a Shadow Library that gives the hinge `shadow`, and a folder that gives it a finger and a
/// ball by hand, with its files recorded.
fn sources(dir: &Path, shadow: &str) {
    let points = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), ball()] } ],
                         "without": [ { "part": "block", "kind": "finger", "why": "It has none." } ] });
    write_files(
        dir,
        &[
            (
                "ldraw/parts/hinge.dat",
                "0 Hinge\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 s/sub.dat\n",
            ),
            ("ldraw/parts/s/sub.dat", "0 ~Sub\n"),
            (
                "ldraw/parts/assembly.dat",
                "0 Assembly\n1 16 5 0 0 -1 0 0 0 1 0 0 0 1 hinge.dat\n",
            ),
            ("shadow/parts/hinge.dat", shadow),
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    record(&ldraw(dir), &dir.join("by-hand"), &["hinge".to_owned()]).unwrap();
}

fn ldraw(dir: &Path) -> Library {
    Library::open(&dir.join("ldraw")).unwrap()
}

fn settled(dir: &Path, converted: &[&str]) -> anyhow::Result<Settled> {
    let folder = dir.join("by-hand");
    let converted: BTreeSet<String> = converted.iter().map(|key| (*key).to_owned()).collect();
    settle(
        &read_points(&folder)?,
        &read_sources(&folder)?,
        &ldraw(dir),
        &Library::open(&dir.join("shadow")).unwrap(),
        &converted,
    )
}

fn parts(files: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    files
        .iter()
        .map(|(part, files)| {
            (
                (*part).to_owned(),
                files.iter().map(|file| (*file).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn adds_the_points_to_the_part_and_to_what_uses_it() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 !LDCAD SNAP_CYL [pos=0 0 0]\n");
    let settled = settled(dir.path(), &["hinge.dat", "assembly.dat"]).unwrap();
    assert_eq!(
        settled.report,
        Report {
            given: vec!["hinge".to_owned()],
            ..Report::default()
        }
    );
    let (library, shadow) = (ldraw(dir.path()), Library::open(&dir.path().join("shadow")).unwrap());
    let inheritance = Inheritance::new(&library, &shadow).with_added(settled.points);
    let written = |key: &str| serde_json::to_value(unique(&inheritance.points(key).unwrap())).unwrap();
    let mut added = [finger(), ball()];
    for point in &mut added {
        point["added"] = true.into();
    }
    let hinge = written("hinge.dat");
    assert_eq!(hinge[0]["type"], "cyl");
    assert!(hinge[0].get("added").is_none(), "{hinge}");
    assert_eq!(hinge[1], added[0]);
    assert_eq!(hinge[2], added[1]);
    // Kept through the mirrored reference, and still marked.
    let assembly = written("assembly.dat");
    assert_eq!(assembly.as_array().unwrap().len(), 3);
    assert_eq!(assembly[2]["position"], json!([5.0, 9.0, 0.0]));
    assert_eq!(assembly[2]["added"], true);
}

#[test]
fn gives_way_by_kind_to_the_shadow_library() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 !LDCAD SNAP_FGR [pos=0 2.5 0] [seq=8]\n");
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(
        settled.report.unneeded,
        [("hinge".to_owned(), [JointKind::Finger].into())].into()
    );
    assert_eq!(settled.report.given, ["hinge"]);
    let added: Vec<&str> = settled.points["hinge.dat"]
        .iter()
        .map(|point| point.kind.as_str())
        .collect();
    assert_eq!(added, ["gen"]);
}

#[test]
fn adds_nothing_when_the_shadow_library_gives_every_kind() {
    let dir = tempfile::tempdir().unwrap();
    sources(
        dir.path(),
        "0 !LDCAD SNAP_FGR [seq=8]\n0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    );
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(
        settled.report.unneeded["hinge"],
        [JointKind::Finger, JointKind::Ball].into()
    );
    assert!(settled.report.given.is_empty() && settled.points.is_empty());
}

#[test]
fn still_adds_stale_points_and_lists_the_files_that_changed() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    write_files(dir.path(), &[("ldraw/parts/s/sub.dat", "0 ~Sub, moved\n")]);
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    assert_eq!(settled.report.stale, parts(&[("hinge", &["s/sub.dat"])]));
    assert_eq!(settled.points["hinge.dat"].len(), 2);
}

#[test]
fn leaves_out_the_points_of_a_part_lost_to_a_changed_file() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    fs::remove_file(dir.path().join("ldraw/parts/hinge.dat")).unwrap();
    let settled = settled(dir.path(), &["assembly.dat"]).unwrap();
    assert_eq!(settled.report.lost, parts(&[("hinge", &["hinge.dat"])]));
    assert!(settled.report.given.is_empty() && settled.points.is_empty());
}

#[test]
fn fails_on_a_part_not_converted_whose_files_are_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    let error = format!("{:#}", settled(dir.path(), &["assembly.dat"]).unwrap_err());
    assert_eq!(
        error,
        "hinge has points by hand, but is not converted, and none of its files changed: the entry is wrong"
    );
}

#[test]
fn fails_on_a_part_whose_files_were_never_recorded() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    write_files(dir.path(), &[("by-hand/sources.json", "{}")]);
    let error = format!("{:#}", settled(dir.path(), &["hinge.dat"]).unwrap_err());
    assert_eq!(
        error,
        "hinge has points by hand, but sources.json lacks its files: run `by-hand record --part hinge`"
    );
}

#[test]
fn records_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    let folder = dir.path().join("by-hand");
    let mut sources = read_sources(&folder).unwrap();
    assert_eq!(sources["hinge"].keys().collect::<Vec<_>>(), ["hinge.dat", "s/sub.dat"]);
    let entry = |part: &str| json!({ "part": part, "note": "Measured.", "points": [finger()] });
    let points = json!({ "parts": [entry("hinge"), entry("other")], "without": [] });
    fs::write(folder.join(POINTS_FILE), points.to_string()).unwrap();
    sources.insert("other".to_owned(), BTreeMap::new());
    fs::write(folder.join(SOURCES_FILE), serde_json::to_string(&sources).unwrap()).unwrap();
    record(&ldraw(dir.path()), &folder, &["hinge".to_owned()]).unwrap();
    assert_eq!(read_sources(&folder).unwrap(), sources);
}

#[test]
fn drops_the_files_of_a_part_with_no_entry() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path(), "0 Hinge\n");
    let folder = dir.path().join("by-hand");
    let kept = read_sources(&folder).unwrap();
    let mut sources = kept.clone();
    sources.insert("gone".to_owned(), BTreeMap::new());
    fs::write(folder.join(SOURCES_FILE), serde_json::to_string(&sources).unwrap()).unwrap();
    let error = format!(
        "{:#}",
        record(&ldraw(dir.path()), &folder, &["gone".to_owned()]).unwrap_err()
    );
    assert!(error.ends_with("sets nothing by hand for gone"), "{error}");
    record(&ldraw(dir.path()), &folder, &["hinge".to_owned()]).unwrap();
    assert_eq!(read_sources(&folder).unwrap(), kept);
}

#[test]
fn refuses_a_part_named_twice_and_a_point_that_is_no_joint() {
    let dir = tempfile::tempdir().unwrap();
    let mut stud = ball();
    stud["values"] = json!({ "bounding": "box 8 8 8" });
    let entry = |points: &[Value]| json!({ "part": "hinge", "note": "Measured.", "points": points });
    for (parts, wrong) in [
        (vec![entry(&[finger()]), entry(&[ball()])], "names hinge twice"),
        (
            vec![entry(&[finger(), stud])],
            "point 1 of hinge is neither a finger, a ball nor a tube",
        ),
    ] {
        let text = json!({ "parts": parts, "without": [] }).to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        let error = format!("{:#}", read_points(dir.path()).unwrap_err());
        assert!(error.ends_with(wrong), "{error}");
    }
    let empty: Points = serde_json::from_value(json!({ "parts": [], "without": [] })).unwrap();
    assert_eq!(empty, Points::default());
}

#[test]
fn takes_a_tube_point_and_adds_it_whatever_the_shadow_library_gives() {
    let dir = tempfile::tempdir().unwrap();
    sources(
        dir.path(),
        "0 !LDCAD SNAP_FGR [seq=8]\n0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    );
    let points = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), tube()] } ],
                         "without": [] });
    write_files(dir.path(), &[("by-hand/points.json", &points.to_string())]);
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    // The finger gives way to the Shadow Library's. A tube point has nothing there to give way to.
    assert_eq!(
        settled.report.unneeded,
        [("hinge".to_owned(), [JointKind::Finger].into())].into()
    );
    assert_eq!(settled.report.given, ["hinge"]);
    let added = &settled.points["hinge.dat"];
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].kind, "tube");
    assert!(added[0].added && added[0].values.is_empty());
}

#[test]
fn refuses_a_tube_point_a_reader_could_not_use() {
    let dir = tempfile::tempdir().unwrap();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut point = tube();
        change(&mut point);
        point
    };
    let turned = |orientation: [f64; 9]| with(&|point| point["orientation"] = json!(orientation));
    for (point, wrong) in [
        (
            with(&|point| point["values"] = json!({ "mirror": "cor" })),
            "its values are not empty",
        ),
        (
            turned([1.0, 0.0, 0.0, 0.0, 0.009, 0.0, 0.0, 0.0, 1.0]),
            "its y direction is shorter than 0.01",
        ),
        (
            turned([1.02, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its x or z direction is more than 1 in 100 from one unit long",
        ),
        (
            turned([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.98]),
            "its x or z direction is more than 1 in 100 from one unit long",
        ),
        (
            turned([1.0, 0.1, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its directions are out of square by more than 1 in 100",
        ),
        (
            turned([-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its three directions are left-handed",
        ),
    ] {
        let text = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), point] } ],
                           "without": [] })
        .to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        let error = format!("{:#}", read_points(dir.path()).unwrap_err());
        let wrong = format!("point 1 of hinge is a tube point a reader could not use: {wrong}");
        assert!(error.ends_with(&wrong), "{error}");
    }
    // A brick's tube, five times as long, and one turned about its own line are fine.
    for orientation in [
        [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    ] {
        let text = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [turned(orientation)] } ],
                           "without": [] })
        .to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        assert_eq!(read_points(dir.path()).unwrap().parts[0].points[0].kind, "tube");
    }
}
