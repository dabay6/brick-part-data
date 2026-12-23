//! FUL-1, FUL-2, HAN-2 and CHE-3 from the command line: a fit point placed by hand is marked as added and
//! kept through a mirrored reference; an assembly that holds both halves of a pair, put together, has both
//! points marked as filled, with every other point of the same seat, and one with a single half has none; a
//! fit point in the open middle of its part is not off the part; and the connections list says what the build
//! knows of fit points, those given in a subpart's file among them, which the check of the assemblies reads.

use std::fs;
use std::path::Path;

use brick_part_data::checks::fits::{self, Together};
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, PLATE, command, json, ldraw_file, list, part, points, succeeds, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// A fit point along z at `z`, as `by-hand/points.json` holds one.
fn fit(gender: &str, bounding: &str, group: &str, z: f64) -> Value {
    json!({ "type": "gen", "position": [0.0, 0.0, z],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": bounding, "gender": gender, "group": group, "match": "group", "mirror": "cor" } })
}

/// Runs the connections command in `dir` on a wheel, a tire, glass and a frame given fit points by hand, a
/// wheel `two` with a point of the Shadow Library's 6 LDU from its own, and `assemblies`, each a name and
/// the lines of its file.
fn convert(dir: &Path, assemblies: &[(&str, String)]) {
    let entry = |part: &str, point: Value| json!({ "part": part, "note": "Measured.", "points": [point] });
    let mut two = entry("two", fit("M", "cyl 12 4", "rim12_6", 0.0));
    two["beside"] = json!("rim8_6");
    let by_hand = json!({ "parts": [
        entry("frame", fit("F", "box 9 9 2", "glass1", 0.0)), entry("glass", fit("M", "box 9 9 2", "glass1", 0.0)),
        entry("tire", fit("F", "cyl 12 4", "rim12_6", 0.0)), two, entry("wheel", fit("M", "cyl 12 4", "rim12_6", 0.0)),
    ], "without": [ { "part": "odd", "kind": "tire", "why": "No wheel fits it." } ], "library_groups": ["rim8_6"] });
    // A ring of four walls, 30 LDU from the axle: its middle is open.
    let ring = "4 16 -30 -30 -9 30 -30 -9 30 -30 9 -30 -30 9\n4 16 -30 30 -9 30 30 -9 30 30 9 -30 30 9\n";
    let mut files: Vec<(String, String)> = ["wheel", "tire", "glass", "frame", "two"]
        .map(|name| (format!("ldraw/parts/{name}.dat"), ldraw_file("A part", "2026-08", ring)))
        .into();
    files.extend(assemblies.iter().map(|(name, lines)| {
        (
            format!("ldraw/parts/{name}.dat"),
            ldraw_file("An assembly", "2026-08", lines),
        )
    }));
    files.extend(
        [
            ("ldraw/p/plate.dat", PLATE),
            (
                "shadow/parts/two.dat",
                "0 !LDCAD SNAP_GEN [group=rim8_6] [gender=M] [bounding=cyl 10 3.5] [pos=0 0 6] [ori=1 0 0 0 0 -1 0 1 0]\n",
            ),
            ("by-hand/points.json", &by_hand.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ]
        .map(|(path, text)| (path.to_owned(), text.to_owned())),
    );
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    succeeds(&command(dir, "1", &["by-hand", "record", "--ldraw", "ldraw"]));
    let pins = Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json");
    fs::copy(pins, dir.join("pins.json")).unwrap();
    succeeds(&command(dir, "2", &CONNECTIONS));
}

/// A reference to `name` moved `z` along the axle.
fn at(name: &str, z: f64) -> String {
    format!("1 16 0 0 {z} {IDENTITY} {name}.dat\n")
}

/// Whether each point of `name` is marked as filled, in the order its file holds them.
fn filled(dir: &Path, name: &str) -> Vec<bool> {
    let marked = |point: &Value| match point.get("filled") {
        None => false,
        Some(filled) => {
            assert_eq!(filled, true, "it is left out when it is not");
            true
        }
    };
    points(dir, name).iter().map(marked).collect()
}

#[test]
fn marks_both_halves_of_a_pair_put_together() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[
            ("full", at("wheel", 0.0) + &at("tire", 0.0)),
            ("near", at("wheel", 0.0) + &at("tire", 2.9)),
            ("far", at("wheel", 0.0) + &at("tire", 3.1)),
            ("round", at("wheel", 0.0) + "1 16 0 0 0 1 0 0 0 -1 0 0 0 -1 tire.dat\n"),
            ("across", at("wheel", 0.0) + "1 16 0 0 0 0 0 1 0 1 0 -1 0 0 tire.dat\n"),
            ("window", at("frame", 0.0) + &at("glass", 0.0)),
            ("mixed", at("frame", 0.0) + &at("tire", 0.0)),
            ("bare", at("wheel", 0.0)),
            (
                "two-of-each",
                at("wheel", 0.0) + &at("wheel", 40.0) + &at("tire", 40.0) + &at("tire", 90.0),
            ),
        ],
    );
    let filled = |name: &str| filled(dir.path(), name);
    assert_eq!(filled("full"), [true, true]);
    assert_eq!(filled("near"), [true, true]);
    assert_eq!(filled("far"), [false, false]);
    assert_eq!(filled("round"), [true, true], "either way round is right");
    assert_eq!(filled("across"), [false, false], "the axles do not lie along one line");
    assert_eq!(filled("window"), [true, true]);
    assert_eq!(filled("mixed"), [false, false]);
    assert_eq!(filled("bare"), [false]);
    assert_eq!(filled("two-of-each"), [false, true, true, false]);
    assert_eq!(filled("wheel"), [false], "a part by itself is not full");
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(part(&parts, "full")["connections"]["filled"], 2);
    assert!(part(&parts, "bare")["connections"].get("filled").is_none());
}

#[test]
fn marks_every_point_of_a_seat_that_has_its_tire() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[
            ("seat", at("two", 0.0) + &at("tire", 0.0)),
            ("seats", at("two", 0.0) + &at("two", 34.5) + &at("tire", 0.0)),
        ],
    );
    assert_eq!(filled(dir.path(), "two"), [false, false], "a seat with no tire");
    // The Shadow Library's point, of another group, is 6 LDU from the one the tire is at.
    assert_eq!(filled(dir.path(), "seat"), [true, true, true]);
    assert_eq!(filled(dir.path(), "seats"), [true, true, false, false, true]);
}

#[test]
fn keeps_a_fit_point_through_a_mirrored_reference_marked_as_added() {
    let dir = tempfile::tempdir().unwrap();
    convert(
        dir.path(),
        &[("mirrored", "1 16 50 0 0 1 0 0 0 1 0 0 0 -1 wheel.dat\n".to_owned())],
    );
    let points = points(dir.path(), "mirrored");
    assert_eq!(points.len(), 1);
    assert_eq!(points[0]["position"], json!([50.0, 0.0, 0.0]));
    assert_eq!(points[0]["added"], true);
    assert_eq!(
        points[0]["orientation"],
        json!([-1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, -1.0, 0.0]),
        "right-handed again"
    );
}

#[test]
fn does_not_call_a_fit_point_in_the_open_middle_of_its_part_off_the_part() {
    let dir = tempfile::tempdir().unwrap();
    convert(dir.path(), &[]);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert!(part(&parts, "wheel")["connections"].get("off_part").is_none());
    // The Shadow Library's own point there is still held against the surface.
    assert_eq!(
        part(&parts, "two")["connections"]["off_part"],
        json!([ { "point": 0, "reason": "more than 8 LDU from the part's surface" } ])
    );
}

#[test]
fn lists_what_the_build_knows_of_fit_points() {
    let dir = tempfile::tempdir().unwrap();
    convert(dir.path(), &[("full", at("wheel", 0.0) + &at("tire", 0.0))]);
    let list = json(&dir.path().join("out/connections.json"));
    let fits = &list["fits"];
    assert_eq!(fits["library_groups"], json!(["rim8_6"]));
    assert_eq!(
        fits["without"],
        json!([ { "part": "odd", "kind": "tire", "why": "No wheel fits it." } ])
    );
    let parts: Vec<&String> = fits["points"].as_object().unwrap().keys().collect();
    assert_eq!(
        parts,
        ["frame", "glass", "tire", "two", "wheel"],
        "not the assembly, which only holds two of them"
    );
    let groups: Vec<&Value> = fits["points"]["two"]
        .as_array()
        .unwrap()
        .iter()
        .map(|point| &point["values"]["group"])
        .collect();
    assert_eq!(groups, ["rim8_6", "rim12_6"]);
    assert_eq!(
        list["by_hand"]["only_fits"],
        json!(["frame", "glass", "tire", "two", "wheel"])
    );
}

#[test]
fn knows_a_fit_point_given_in_a_subparts_file_and_checks_the_assemblies_by_it() {
    let dir = tempfile::tempdir().unwrap();
    let given = |gender: &str| {
        format!(
            "0 !LDCAD SNAP_GEN [group=rim8_6] [gender={gender}] [bounding=cyl 10 3.5] [mirror=cor] [pos=0 0 5] \
             [ori=1 0 0 0 0 -1 0 1 0]\n"
        )
    };
    write_files(
        dir.path(),
        &[
            ("shadow/parts/s/hubs01.dat", &given("M")),
            ("shadow/parts/s/treads01.dat", &given("F")),
        ],
    );
    convert(
        dir.path(),
        &[
            ("s/hubs01", "1 16 0 0 0 9 0 0 0 9 0 0 0 9 plate.dat\n".to_owned()),
            ("s/treads01", "1 16 0 0 0 9 0 0 0 9 0 0 0 9 plate.dat\n".to_owned()),
            // Two halves, one the other mirrored: the point in their middle is one point.
            (
                "hub",
                at("s\\hubs01", 10.0) + "1 16 0 0 10 -1 0 0 0 1 0 0 0 1 s\\hubs01.dat\n",
            ),
            ("tread", at("s\\treads01", 0.0)),
            ("whole", at("hub", 0.0) + &at("tread", 10.0)),
        ],
    );
    let out = dir.path().join("out");
    let known = &json(&out.join("connections.json"))["fits"]["points"];
    let positions = |name: &str| -> Vec<&Value> {
        let points = known[name].as_array().into_iter().flatten();
        points.map(|point| &point["position"]).collect()
    };
    assert_eq!(
        positions("hub"),
        [&json!([0.0, 0.0, 15.0])],
        "where the subpart is placed"
    );
    assert_eq!(positions("tread"), [&json!([0.0, 0.0, 5.0])]);
    assert!(known.get("whole").is_none(), "it only holds the two");
    assert_eq!(filled(dir.path(), "whole"), [true, true]);

    write_files(&out, &[("names.json", r#"{ "names": {} }"#)]);
    let report = fits::check(&out, &Library::open(&dir.path().join("ldraw")).unwrap()).unwrap();
    assert_eq!(
        report.together,
        [Together {
            parts: ["hub".to_owned(), "tread".to_owned()],
            assembly: "whole".to_owned(),
            agrees: true,
        }]
    );
}
