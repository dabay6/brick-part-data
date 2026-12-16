//! CHK-2, CHK-2a, CHK-5 and CHK-6: the references command compares a build with its references and
//! fails only on a part that differs from a reference that is not stale, or on a wrong placement; it
//! remakes a reference from what the converter makes of the part now.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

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
    let (ldraw, shadow, out) = (path("ldraw"), path("shadow"), path("out"));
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
    let report = fs::read_to_string(dir.join("out/references.json")).unwrap();
    (output, serde_json::from_str(&report).unwrap())
}

#[test]
fn a_build_that_matches_its_references_passes() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let shape: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/shapes/3003.json")).unwrap()).unwrap();
    assert!(shape["made_by"].as_str().unwrap().starts_with("the converter"));
    assert_eq!(shape["triangles"].as_array().unwrap().len(), 12);
    assert_eq!(shape["credits"]["CC BY 4.0"], serde_json::json!(["Alice"]));
    assert_eq!(shape["ldraw"].as_object().unwrap().len(), 2);
    let points: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/points/3003.json")).unwrap()).unwrap();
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
fn remaking_a_part_with_no_reference_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    ready(dir.path());
    let output = run(dir.path(), &["references", "remake", "--part", "3001"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("3001 has no reference to remake"));
}
