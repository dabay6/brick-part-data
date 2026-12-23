//! CHK-2, CHK-2a, CHK-5, CHK-6 and TCK-2: the references command compares a build with its references
//! and fails only on a part that differs from a reference that is not stale, or on a wrong placement; it
//! remakes a reference from what the converter makes of the part now, tube points and those placed by hand
//! included.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{json, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// A closed box from `low` to `high`, as LDraw quads.
fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    [
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x0} {y1} {z1} {x1} {y1} {z1} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y0} {z1} {x0} {y1} {z1} {x0} {y1} {z0}"),
        format!("4 16 {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1} {x1} {y0} {z0}"),
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y0} {z0} {x0} {y0} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
    ]
    .join("\n")
        + "\n"
}

/// The sources in `dir`: a 2x2 brick whose shape is a box, with a stud point from the Shadow
/// Library.
fn sources(dir: &Path) {
    let part = |description: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    write_files(
        dir,
        &[
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            (
                "ldraw/parts/3003.dat",
                &part("Brick  2 x  2", &format!("1 16 0 0 0 {IDENTITY} box.dat\n")),
            ),
            ("ldraw/p/box.dat", &part("Box", &cuboid([-20, 0, -20], [20, 24, 20]))),
            (
                "shadow/parts/3003.dat",
                "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4] [pos=0 0 0] [grid=C 2 C 2 20 20]\n",
            ),
            ("references/shapes/3003.json", "{}"),
            ("references/points/3003.json", "{}"),
        ],
    );
    placements(dir, false, false);
}

/// The placements: the brick square on another, and one plate down into it; each says it shares
/// cubes as given.
fn placements(dir: &Path, on_top: bool, plate_down: bool) {
    let pair = |name: &str, y: i32, overlap: bool| {
        serde_json::json!({
            "name": name,
            "a": {"part": "3003", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1]},
            "b": {"part": "3003", "position": [0, y, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1]},
            "overlap": overlap,
        })
    };
    let pairs = serde_json::json!({"pairs": [pair("on top", -24, on_top), pair("a plate down", -16, !plate_down)]});
    fs::write(dir.join("references/placements.json"), pairs.to_string()).unwrap();
}

fn run(dir: &Path, args: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let (ldraw, shadow, out, by_hand) = (path("ldraw"), path("shadow"), path("out"), path("by-hand"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_brick-part-data"));
    command.args(args).args(["--ldraw", &ldraw]);
    match args.first().copied() {
        Some("shapes" | "grids") => command.args(["--out", &out]),
        Some("connections") => command.args(["--shadow", &shadow, "--out", &out]).args([
            "--pins",
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("sources/pins.json")
                .to_str()
                .unwrap(),
        ]),
        _ => command.args(["--shadow", &shadow, "--references", &path("references")]),
    };
    if args.get(1) == Some(&"check") {
        command.args(["--build", &out]);
    }
    if args[0] == "connections" || args.get(1) == Some(&"remake") {
        command.args(["--by-hand", &by_hand]);
    }
    command.output().unwrap()
}

fn build(dir: &Path) {
    for step in ["shapes", "connections", "grids"] {
        let output = run(dir, &[step]);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}

/// Sources, a build, and references remade from it.
fn ready(dir: &Path) {
    sources(dir);
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3003: remade its shape and connection points\n"
    );
}

fn check(dir: &Path) -> (Output, Value) {
    let output = run(dir, &["references", "check"]);
    (output, json(&dir.join("out/references.json")))
}

#[test]
fn a_build_that_matches_its_references_passes() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let shape = json(&dir.path().join("references/shapes/3003.json"));
    assert!(shape["made_by"].as_str().unwrap().starts_with("the converter"));
    assert_eq!(shape["triangles"].as_array().unwrap().len(), 12);
    assert_eq!(shape["credits"]["CC BY 4.0"], serde_json::json!(["Alice"]));
    assert_eq!(shape["ldraw"].as_object().unwrap().len(), 2);
    let points = json(&dir.path().join("references/points/3003.json"));
    assert_eq!(points["points"].as_array().unwrap().len(), 4);
    assert_eq!(points["shadow"]["box.dat"], Value::Null);

    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 shapes, 1 connection points and 2 placements compared; 0 stale; \
         0 of 1 shape references made by the spikes' Python converter\n"
    );
    assert_eq!(report["shapes"][0].get("problem"), None);
    assert_eq!(report["placements"][0]["shared"], 0);
    assert!(report["placements"][1]["shared"].as_u64().unwrap() > 0);
}

#[test]
fn a_part_that_differs_from_a_reference_that_is_not_stale_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let path = dir.path().join("references/points/3003.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R 6 4\"", "\"R 6 5\"");
    fs::write(&path, text).unwrap();
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    let problem = report["points"][0]["problem"].as_str().unwrap();
    assert!(problem.starts_with("CHK-5: 4 reference points"), "{problem}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("3003: connection points: CHK-5"));
}

#[test]
fn a_changed_source_makes_the_reference_stale_and_does_not_fail_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let path = dir.path().join("ldraw/p/box.dat");
    let text = fs::read_to_string(&path).unwrap().replace("4 16 ", "4 4 ");
    fs::write(&path, text).unwrap();
    build(dir.path());
    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(report["shapes"][0]["stale"], serde_json::json!(["box.dat"]));
    assert!(report["shapes"][0]["problem"].as_str().unwrap().contains("CHK-2"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("3003: shape reference stale, made from files changed since: box.dat"),
        "{stderr}"
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("; 1 stale;"));
}

/// Sources whose brick draws one tube twice, the second time turned about its own line; a build; and
/// references remade from it.
fn ready_with_a_tube(dir: &Path) {
    sources(dir);
    let brick = dir.join("ldraw/parts/3003.dat");
    let tubes = "1 16 0 4 0 1 0 0 0 -5 0 0 0 1 stud4.dat\n1 16 0 4 0 0 0 1 0 -5 0 -1 0 0 stud4.dat\n";
    fs::write(&brick, fs::read_to_string(&brick).unwrap() + tubes).unwrap();
    write_files(dir, &[("ldraw/p/stud4.dat", "0 Stud Tube Open\n")]);
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn remakes_a_parts_points_as_a_build_writes_them_with_its_tube_points() {
    let dir = tempfile::tempdir().unwrap();
    ready_with_a_tube(dir.path());
    let reference = json(&dir.path().join("references/points/3003.json"));
    assert_eq!(reference.get("types"), None, "it covers every type of point");
    assert_eq!(reference["ldraw"].as_object().unwrap().len(), 3);
    let written = json(&dir.path().join("out/connections/3003.json"));
    assert_eq!(reference["points"], written["points"]);
    let points = reference["points"].as_array().unwrap();
    let kinds: Vec<&str> = points.iter().map(|point| point["type"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["cyl", "cyl", "cyl", "cyl", "tube"],
        "the tube drawn twice is one point"
    );
    assert_eq!(
        points[4],
        serde_json::json!({ "type": "tube", "position": [0.0, 24.0, 0.0],
                            "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
    );
    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(report["points"][0].get("problem"), None);
}

#[test]
fn a_tube_point_changed_lost_or_added_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready_with_a_tube(dir.path());
    let path = dir.path().join("references/points/3003.json");
    let reference = json(&path);
    let tube = reference["points"][4].clone();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut changed = reference.clone();
        change(&mut changed);
        fs::write(&path, changed.to_string()).unwrap();
        let (output, report) = check(dir.path());
        assert!(!output.status.success());
        report["points"][0]["problem"].as_str().unwrap().to_owned()
    };
    // The reference has the tube as long as a plate's; it has none; it has one the build does not.
    assert_eq!(
        with(&|changed| changed["points"][4]["orientation"][4] = 1.0.into()),
        "CHK-5: 1 reference points have no converted point, 1 converted points are not in the reference"
    );
    assert_eq!(
        with(&|changed| drop(changed["points"].as_array_mut().unwrap().pop())),
        "CHK-5: 0 reference points have no converted point, 1 converted points are not in the reference"
    );
    assert_eq!(
        with(&|changed| {
            let mut second = tube.clone();
            second["position"][0] = 20.0.into();
            changed["points"].as_array_mut().unwrap().push(second);
        }),
        "CHK-5: 1 reference points have no converted point, 0 converted points are not in the reference"
    );
}

#[test]
fn a_placement_that_does_not_come_out_as_written_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    placements(dir.path(), true, true);
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    assert_eq!(
        report["placements"][0]["problem"],
        "CHK-6: the grids share no cube, and should"
    );
    assert!(
        report["placements"][1]["problem"]
            .as_str()
            .unwrap()
            .ends_with("cubes, and should share none")
    );
}

#[test]
fn a_part_missing_from_the_build_fails_against_its_reference() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    fs::remove_file(dir.path().join("out/shapes/3003.glb")).unwrap();
    let (output, report) = check(dir.path());
    assert!(!output.status.success());
    assert!(report["shapes"][0]["problem"].as_str().unwrap().starts_with("reading "));
}

#[test]
fn remakes_a_parts_points_with_those_placed_by_hand_marked_as_a_build_marks_them() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    sources(dir);
    // The brick holds both halves of a pair, so both are filled.
    let half = |gender: &str| {
        serde_json::json!({ "type": "gen", "position": [0.0, 0.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "values": { "bounding": "cyl 8 4", "gender": gender, "group": "rim8_4", "match": "group", "mirror": "cor" } })
    };
    let points = serde_json::json!({ "without": [], "parts": [
        { "part": "3003", "note": "A test.", "points": [half("M"), half("F")] } ] });
    write_files(dir, &[("by-hand/points.json", &points.to_string())]);
    let folder = dir.join("by-hand");
    let ldraw = dir.join("ldraw");
    let recorded = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["by-hand", "record", "--part", "3003", "--ldraw"])
        .arg(&ldraw)
        .arg("--by-hand")
        .arg(&folder)
        .output()
        .unwrap();
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let reference = json(&dir.join("references/points/3003.json"));
    let written = json(&dir.join("out/connections/3003.json"));
    assert_eq!(reference["points"], written["points"]);
    let last = &reference["points"].as_array().unwrap()[5];
    assert_eq!(
        (&last["added"], &last["filled"]),
        (&Value::Bool(true), &Value::Bool(true))
    );
}

#[test]
fn remaking_a_part_with_no_reference_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let output = run(dir.path(), &["references", "remake", "--part", "3001"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("3001 has no reference to remake"));
}
