//! HAN-1, HAN-3, HAN-4 and HAN-6: the file of points placed by hand takes the fit points of tires, wheels,
//! glass and frames, and refuses one a reader could not use; one gives way to a point of the Shadow
//! Library's of its own kind, unless it is placed beside it on purpose; and the list of library groups names
//! groups the Shadow Library has.

use std::collections::BTreeMap;
use std::path::Path;

use brick_part_data::connections::by_hand::{JointKind, Settled, read_points, read_sources, record, settle};
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A wheel's fit point, with its axle along z.
fn wheel() -> Value {
    json!({ "type": "gen", "position": [0.0, 0.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": "cyl 10 4", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor" } })
}

/// Writes, in `dir`, the wheel `wheel` whose Shadow Library file is `shadow`, a tire of that library's in the
/// group `rim8_6`, and `points` as the points placed by hand; and keeps the wheel's files.
fn write(dir: &Path, shadow: &str, points: &Value) {
    write_files(
        dir,
        &[
            ("ldraw/parts/wheel.dat", "0 Wheel\n"),
            ("shadow/parts/wheel.dat", shadow),
            (
                "shadow/parts/tire.dat",
                "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=F] [bounding=cyl 8 3]\n",
            ),
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
}

/// The points by hand of `entry`, with the library group `rim8_6`.
fn with(entry: &Value) -> Value {
    json!({ "parts": [entry], "without": [], "library_groups": ["rim8_6"] })
}

fn entry(point: &Value) -> Value {
    json!({ "part": "wheel", "note": "Measured.", "points": [point] })
}

fn settled(dir: &Path) -> anyhow::Result<Settled> {
    let (ldraw, folder) = (Library::open(&dir.join("ldraw"))?, dir.join("by-hand"));
    record(&ldraw, &folder, &["wheel".to_owned()])?;
    let shadow = Library::open(&dir.join("shadow"))?;
    let converted = ["wheel.dat".to_owned()].into();
    settle(
        &read_points(&folder)?,
        &read_sources(&folder)?,
        &ldraw,
        &shadow,
        &converted,
    )
}

#[test]
fn takes_a_fit_point_and_says_the_part_has_no_other() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "", &with(&entry(&wheel())));
    let settled = settled(dir.path()).unwrap();
    assert_eq!(settled.points["wheel.dat"].len(), 1);
    assert!(settled.points["wheel.dat"][0].added);
    assert_eq!(settled.report.given, ["wheel"]);
    assert_eq!(settled.report.only_fits, ["wheel"]);
}

#[test]
fn tells_the_four_halves_of_a_fit_and_a_ball_apart() {
    let kind = |bounding: &str, gender: Option<&str>| {
        let mut values = BTreeMap::from([("bounding".to_owned(), bounding.to_owned())]);
        values.extend(gender.map(|gender| ("gender".to_owned(), gender.to_owned())));
        JointKind::of("gen", &values)
    };
    assert_eq!(kind("cyl 8 3", Some("F")), Some(JointKind::Tire));
    assert_eq!(kind("cyl 8 3", Some("M")), Some(JointKind::Wheel));
    assert_eq!(
        kind("cyl 8 3", None),
        Some(JointKind::Wheel),
        "the Shadow Library's default gender"
    );
    assert_eq!(kind("box 1 2 3", Some("M")), Some(JointKind::Glass));
    assert_eq!(kind("box 1 2 3", Some("F")), Some(JointKind::Frame));
    assert_eq!(kind("sph 8", Some("M")), Some(JointKind::Ball));
    assert_eq!(kind("pnt", Some("M")), None);
}

#[test]
fn refuses_a_fit_point_a_reader_could_not_use() {
    let dir = tempfile::tempdir().unwrap();
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut point = wheel();
        change(&mut point);
        write(dir.path(), "", &with(&entry(&point)));
        let error = read_points(&dir.path().join("by-hand")).unwrap_err().to_string();
        let (_, why) = error
            .split_once("point 0 of wheel is a fit point a reader could not use: ")
            .unwrap_or_else(|| panic!("{error}"));
        why.to_owned()
    };
    let without = |name: &str| {
        let name = name.to_owned();
        refused(&move |point: &mut Value| {
            point["values"].as_object_mut().unwrap().remove(&name);
        })
    };
    let set = |name: &str, value: &str| {
        let (name, value) = (name.to_owned(), value.to_owned());
        refused(&move |point: &mut Value| point["values"][&name] = json!(value))
    };
    assert_eq!(without("group"), "it has no `group`");
    let gender = "its `gender` is not `M` or `F`";
    assert_eq!((without("gender"), set("gender", "B")), (gender.into(), gender.into()));
    let bounding = "its `bounding` is not `cyl` with a radius and half a length, or `box` with three half sizes";
    assert_eq!(without("bounding"), bounding);
    for wrong in [
        "pnt",
        "cyl",
        "cyl 8",
        "cyl 8 3 1",
        "cyl 8 wide",
        "cyl 8 0",
        "box 1 2",
        "cylinder 8 3",
    ] {
        assert_eq!(set("bounding", wrong), bounding, "{wrong}");
    }
    let mirror = "its `mirror` is not `cor`, so a mirrored part would lose it";
    assert_eq!(
        (without("mirror"), set("mirror", "none")),
        (mirror.into(), mirror.into())
    );
    let matching = "its `match` is not `group`";
    assert_eq!(
        (without("match"), set("match", "size")),
        (matching.into(), matching.into())
    );
    let directions = "its directions are not one unit long, square to each other and right-handed";
    for wrong in [
        [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [1.0, 0.1, 0.0, 0.0, 0.995, 0.0, 0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [0.0; 9],
    ] {
        let why = refused(&move |point: &mut Value| point["orientation"] = json!(wrong));
        assert_eq!(why, directions, "{wrong:?}");
    }
}

#[test]
fn gives_way_to_a_point_of_its_kind_the_shadow_library_gives() {
    let dir = tempfile::tempdir().unwrap();
    let own = |line: &str| {
        write(dir.path(), line, &with(&entry(&wheel())));
        settled(dir.path()).unwrap()
    };
    let gone = own("0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 9 9] [pos=0 0 50]\n");
    assert!(gone.points.is_empty());
    assert_eq!(gone.report.unneeded["wheel"], [JointKind::Wheel].into());
    assert!(gone.report.unlisted.is_empty(), "its group is a library group");
    // One of another name, or of none, joins no partner here until it is made a library group.
    let other = own("0 !LDCAD SNAP_GEN [group=rim9_9] [gender=M] [bounding=cyl 9 9]\n");
    assert_eq!(other.report.unlisted["wheel"], [Some("rim9_9".to_owned())].into());
    let none = own("0 !LDCAD SNAP_GEN [gender=M] [bounding=cyl 9 9]\n");
    assert_eq!(none.report.unlisted["wheel"], [None].into());
    // The other half, or another shape, is not the same kind.
    for line in [
        "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=F] [bounding=cyl 9 9]\n",
        "0 !LDCAD SNAP_GEN [group=win] [gender=M] [bounding=box 9 9 9]\n",
        "0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    ] {
        let kept = own(line);
        assert_eq!(kept.points["wheel.dat"].len(), 1, "{line}");
        assert!(kept.report.unneeded.is_empty(), "{line}");
    }
}

#[test]
fn stays_beside_the_group_its_entry_names_and_no_other() {
    let dir = tempfile::tempdir().unwrap();
    let stays = |beside: Value, line: &str| {
        let mut entry = entry(&wheel());
        entry["beside"] = beside;
        write(dir.path(), line, &with(&entry));
        !settled(dir.path()).unwrap().points.is_empty()
    };
    let (named, unnamed) = (
        "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 9 9]\n",
        "0 !LDCAD SNAP_GEN [gender=M] [bounding=cyl 9 9]\n",
    );
    assert!(stays(json!("rim8_6"), named));
    assert!(!stays(json!("rim8_6"), unnamed));
    assert!(stays(Value::Null, unnamed), "null means the point with no group");
    assert!(!stays(Value::Null, named));
}

#[test]
fn takes_tires_and_glass_left_without_a_point() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "parts": [], "library_groups": [], "without": [
        { "part": "2997", "kind": "tire", "why": "No wheel fits it." },
        { "part": "2918", "kind": "glass", "why": "No frame fits it." } ] });
    write(dir.path(), "", &points);
    let points = read_points(&dir.path().join("by-hand")).unwrap();
    let kinds: Vec<JointKind> = points.without.iter().map(|part| part.kind).collect();
    assert_eq!(kinds, [JointKind::Tire, JointKind::Glass]);
}

#[test]
fn refuses_a_library_group_the_shadow_library_lacks() {
    let dir = tempfile::tempdir().unwrap();
    let mut points = with(&entry(&wheel()));
    // `rim8` is only the start of a name the library has.
    points["library_groups"] = json!(["rim8", "rim8_6"]);
    write(dir.path(), "", &points);
    assert_eq!(
        settled(dir.path()).unwrap_err().to_string(),
        "points.json lists the library group rim8, which no point of the Shadow Library has"
    );
}
