//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-12 to CHK-15 and LKP-1: the build command makes a release from the
//! kept sources in one run, writes the run report and the review page beside its archive, and fails
//! only once all is written, when a reference check or the overlap check fails, 3660 does not end at an
//! exact shape, or a listed print is no longer turned (TRN-4); it refuses sources that do not match their
//! pins, or a missing viewer, before any work.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::sources::pins::{sha256_bytes, sha256_file};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write no link into an archive")]
mod common;
use common::{Entry, cuboid, json, write_files, write_gz, write_zip};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
const REBRICKABLE: [&str; 5] = [
    "parts.csv.gz",
    "colors.csv.gz",
    "part_mappings.csv.gz",
    "color_mappings.csv.gz",
    "part_relationships.csv.gz",
];

/// The 1x2 brick's file.
fn small() -> String {
    part("Brick  1 x  2", &cuboid([-20, 0, -10], [20, 24, 10]))
}

fn part(description: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
         0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// The kept sources in `dir/sources`, as a sources release keeps them, with their pins: an LDraw
/// library of a 2x2 brick, a 1x2 brick, a print of it 10 LDU longer and 3660, a redirect to the 2x2;
/// a Shadow Library that gives the 2x2 a stud; Rebrickable's files; and a set model that stacks two
/// 2x2 bricks, one through the redirect, and puts the 1x2 inside the lower one. Also empty
/// references, a ball point placed by hand on the 1x2, no limit and a viewer.
fn sources(dir: &Path) {
    let sources = dir.join("sources");
    fs::create_dir_all(&sources).unwrap();
    let brick = part("Brick  2 x  2", &cuboid([-20, 0, -20], [20, 24, 20]));
    let small = small();
    let print = part("Brick  1 x  2 with Pattern", &cuboid([-20, 0, -10], [30, 24, 10]));
    let moved = part("~Moved to 3003", &format!("1 16 0 0 0 {IDENTITY} 3003.dat\n"));
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3003.dat", brick.as_bytes()),
            Entry::File("ldraw/parts/3004.dat", small.as_bytes()),
            Entry::File("ldraw/parts/3004p01.dat", print.as_bytes()),
            Entry::File("ldraw/parts/3660.dat", moved.as_bytes()),
            Entry::Folder("ldraw/p/"),
            Entry::File(
                "ldraw/LDConfig.ldr",
                b"0 LDraw.org Configuration File\n0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n",
            ),
            Entry::File("ldraw/CAlicense.txt", b"Attribution 2.0\n"),
            Entry::File("ldraw/CAlicense4.txt", b"Attribution 4.0 International\n"),
        ],
    );
    write_zip(
        &sources.join("shadow-library.zip"),
        &[
            Entry::File(
                "LDCadShadowLibrary-abc/parts/3003.dat",
                b"0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n",
            ),
            Entry::File(
                "LDCadShadowLibrary-abc/LICENSE.md",
                b"Attribution-ShareAlike 4.0 International\n",
            ),
        ],
    );
    let texts = [
        "part_num,name\n3003,Brick 2 x 2\n3004,Brick 1 x 2\n",
        "id,name\n4,Red\n",
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3660,True\n",
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
        "rel_type,child_part_num,parent_part_num\n",
    ];
    for (name, text) in REBRICKABLE.iter().zip(texts) {
        write_gz(&sources.join(name), text);
    }
    let model = format!(
        "0 A model\n1 4 0 0 0 {IDENTITY} 3003.dat\n1 4 0 -24 0 {IDENTITY} 3660.dat\n\
         1 4 0 0 0 {IDENTITY} 3004.dat\n"
    );
    write_files(
        dir,
        &[
            ("sources/model.ldr", &model),
            ("references/placements.json", r#"{ "pairs": [] }"#),
            (
                "by-hand/points.json",
                r#"{ "parts": [ { "part": "3004", "note": "A test.", "points": [
                     { "type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
                       "values": { "bounding": "sph 8", "gender": "M", "mirror": "cor" } } ] } ],
                     "without": [] }"#,
            ),
            (
                "by-hand/sources.json",
                &json!({ "3004": { "3004.dat": sha256_bytes(small.as_bytes()) } }).to_string(),
            ),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            ("limits.json", r#"{ "overlap_percent": null }"#),
            ("viewer.js", "viewer();"),
        ],
    );
    fs::create_dir_all(dir.join("references/shapes")).unwrap();
    fs::create_dir_all(dir.join("references/points")).unwrap();
    let pinned = |name: &str| json!({ "name": name, "sha256": sha256_file(&sources.join(name)).unwrap() });
    let pins = json!({
        "release": "sources-2026-12-15-1",
        "ldraw": { "version": "2026-11", "files": [pinned("complete.zip")] },
        "shadow": { "commit": "abc", "date": "2026-09-10", "covers": "2026-08", "files": [pinned("shadow-library.zip")] },
        "rebrickable": { "version": "2026-12-15", "files": REBRICKABLE.map(pinned) },
        "models": { "version": "2026-12-15", "files": [pinned("model.ldr")] },
    });
    write_files(dir, &[("pins.json", &pins.to_string())]);
}

fn build(dir: &Path, version: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args([
            "build",
            "--sources",
            "sources",
            "--pins",
            "pins.json",
            "--version",
            version,
        ])
        .args(["--viewer", "viewer.js", "--work", "work", "--out", "release"])
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap()
}

#[test]
fn builds_a_release_and_its_run_report_from_the_kept_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "2.0.0");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("release");
    for file in ["part-data-2.0.0.zip", "SHA256SUMS", "run-report.json", "review.html"] {
        assert!(release.join(file).is_file(), "{file}");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "1 models: 1 of 3 pairs checked share a cube, 33.33%; 0 pairs and 0 parts skipped; no limit yet\n"
        ),
        "{stdout}"
    );
    assert!(stdout.contains("2.0.0: built in "), "{stdout}");
    assert!(
        stdout.contains("1 prints compared with their plain parts; 1 do not sit on theirs\n"),
        "{stdout}"
    );
    assert!(stdout.contains("3 parts and 0 joints to review in "), "{stdout}");
    let page = fs::read_to_string(release.join("review.html")).unwrap();
    assert!(page.contains("\"name\":\"3003\""), "{page}");
    assert!(page.contains("\"name\":\"3004\""), "{page}");
    assert!(page.contains("\"name\":\"3004p01\""), "{page}");
    assert!(page.contains("new points placed by hand"), "{page}");
    assert!(page.contains("<script>\nviewer();\n</script>"), "{page}");
    let index = json(&dir.path().join("work/build/index.json"));
    assert_eq!(index["parts"][0]["pick"], true);
    let names = json(&dir.path().join("work/build/names.json"));
    assert_eq!(names["names"]["3003"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3660"]["part"], "3003");
    let lookup = json(&dir.path().join("work/build/lookup.json"));
    assert_eq!(
        lookup["names"],
        json!({ "3003": "scg", "3004": "scg", "3004p01": ["p", "3004"], "3660": ["r", "3003"] })
    );
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
    assert_eq!(
        index["checks"]["overlap"]["overlapping"],
        json!([ { "model": "model.ldr", "parts": ["3003", "3004"], "pairs": 1 } ])
    );
    assert_eq!(
        index["checks"]["coverage"],
        json!({ "percent": 100.0, "reached": 2, "parts": 2 })
    );
    let report = json(&release.join("run-report.json"));
    assert_eq!(report["version"], "2.0.0");
    assert_eq!(
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2, "archive_files": 19, "lookup_names": 4,
                "search_parts": 2, "search_numbers": 1, "search_without_print": 0 })
    );
    assert!(stdout.contains("part-data-2.0.0.zip: 19 files, SHA-256 "), "{stdout}");
    assert!(stdout.contains("4 names in lookup.json\n"), "{stdout}");
    assert_eq!(
        report["tubes"]["other_points"],
        Value::Null,
        "no release before to set them against"
    );
    assert_eq!(report["failed"], json!([]));
    assert_eq!(
        report["by_hand"],
        json!({ "given": ["3004"], "stale": {}, "lost": {}, "unneeded": {} })
    );
    assert_eq!(report["prints"]["outliers"][0]["print"], "3004p01");
    assert_eq!(report["overlap"]["percent"], index["checks"]["overlap"]["percent"]);
    assert_eq!(report["run"]["threads"], 2);
    let zip = fs::metadata(release.join("part-data-2.0.0.zip")).unwrap().len();
    assert_eq!(report["growth"]["archive_bytes"], zip);
    let lookup = fs::metadata(dir.path().join("work/build/lookup.json")).unwrap().len();
    assert_eq!(report["growth"]["lookup"]["raw"], lookup);
    let search = fs::metadata(dir.path().join("work/build/search.json")).unwrap().len();
    assert_eq!(report["growth"]["search"]["raw"], search);
    assert_eq!(report["growth"]["previous_archive_bytes"], Value::Null);
    assert!(stdout.contains(&format!("lookup.json: {lookup} bytes, ")), "{stdout}");
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
}

#[test]
fn counts_no_other_point_changed_in_a_release_built_again_from_the_same_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let first = build(dir.path(), "2.0.0");
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    // The build's folder holds every file its archive does, so it stands for the release unpacked.
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["build", "--sources", "sources", "--pins", "pins.json"])
        .args(["--version", "2.0.1", "--previous", "work/build"])
        .args(["--viewer", "viewer.js", "--work", "again", "--out", "next"])
        .current_dir(dir.path())
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let report = json(&dir.path().join("next/run-report.json"));
    assert_eq!(report["previous"], "2.0.0");
    assert_eq!(report["tubes"]["other_points"], json!({ "parts": 0, "first": [] }));
}

#[test]
fn fails_once_all_is_written_when_a_check_fails() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let reference = json!({ "part": "3004", "made_by": "a test", "credits": {}, "triangles": [],
                            "ldraw": { "3004.dat": sha256_bytes(small().as_bytes()) } });
    write_files(
        dir.path(),
        &[
            ("limits.json", r#"{ "overlap_percent": 30.0 }"#),
            ("references/shapes/3004.json", &reference.to_string()),
        ],
    );
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "the build fails: a part differs from its reference, or a placement is wrong; the share of checked \
             pairs that share a cube is above the committed limit"
        ),
        "{stderr}"
    );
    let release = dir.path().join("release");
    assert!(release.join("part-data-2.0.0.zip").is_file());
    assert_eq!(json(&release.join("run-report.json"))["overlap"]["limit"], 30.0);
}

#[test]
fn fails_once_all_is_written_when_3660_has_no_exact_shape() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let sources = dir.path().join("sources");
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3004.dat", small().as_bytes()),
            Entry::Folder("ldraw/p/"),
            Entry::File("ldraw/LDConfig.ldr", b"0 LDraw.org Configuration File\n"),
            Entry::File("ldraw/CAlicense.txt", b"Attribution 2.0\n"),
            Entry::File("ldraw/CAlicense4.txt", b"Attribution 4.0 International\n"),
        ],
    );
    let mut pins = json(&dir.path().join("pins.json"));
    pins["ldraw"]["files"][0]["sha256"] = json!(sha256_file(&sources.join("complete.zip")).unwrap());
    write_files(dir.path(), &[("pins.json", &pins.to_string())]);
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("the build fails: 3660 does not end at an exact shape\n"),
        "{stderr}"
    );
    assert!(dir.path().join("release/part-data-2.0.0.zip").is_file());
}

#[test]
fn fails_once_all_is_written_when_a_listed_print_is_no_longer_turned() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let sources = dir.path().join("sources");
    let wing = |description: &str| part(description, &cuboid([5, 5, -10], [40, 24, 10]));
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3004.dat", small().as_bytes()),
            Entry::File("ldraw/parts/3660.dat", small().as_bytes()),
            Entry::File("ldraw/parts/30231.dat", wing("Wing").as_bytes()),
            Entry::File("ldraw/parts/30231p02.dat", wing("Wing with Pattern").as_bytes()),
            Entry::Folder("ldraw/p/"),
            Entry::File("ldraw/LDConfig.ldr", b"0 LDraw.org Configuration File\n"),
            Entry::File("ldraw/CAlicense.txt", b"Attribution 2.0\n"),
            Entry::File("ldraw/CAlicense4.txt", b"Attribution 4.0 International\n"),
        ],
    );
    let mut pins = json(&dir.path().join("pins.json"));
    pins["ldraw"]["files"][0]["sha256"] = json!(sha256_file(&sources.join("complete.zip")).unwrap());
    write_files(dir.path(), &[("pins.json", &pins.to_string())]);
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("the build fails: a print listed as turned from its plain part no longer is\n"),
        "{stderr}"
    );
    let report = json(&dir.path().join("release/run-report.json"));
    assert_eq!(report["prints"]["turns"][0]["print"], "30231p02");
}

#[test]
fn refuses_before_any_work_sources_that_do_not_match_their_pins() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(dir.path(), &[("sources/model.ldr", "0 Changed\n")]);
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the sources do not match their pins"));
    assert!(!dir.path().join("work").exists());
}

#[test]
fn refuses_before_any_work_without_the_viewer() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("viewer.js")).unwrap();
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the review page's viewer is made by `npm run viewer`"));
    assert!(!dir.path().join("work").exists());
}

#[test]
fn refuses_before_any_work_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "2.1.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("version 2.1.0: "));
    assert!(!dir.path().join("work").exists());
}
