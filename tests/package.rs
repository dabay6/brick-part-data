//! PKG-1, PKG-2, PKG-4, PTP-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10 and CHK-11 from the command
//! line: the package command writes a build's index, lookup, color table, change list, credits,
//! readme and license texts, packs them with every part's files into one archive beside its
//! `SHA256SUMS`, marks in the index the grids the grids command found suspect, gives the same content
//! checksums whatever the thread count, and fails, once all is written, when the lookup lacks a name.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::sources::pins::sha256_file;
use serde_json::{Value, json};

#[expect(
    dead_code,
    reason = "these tests write folders of files and gzip files, never a zip archive"
)]
mod common;
use common::{write_files, write_gz};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// The committed limits. This build checks none of the set models, so its share stays under any limit.
const LIMITS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/limits.json");

/// The faces of a closed box from `low` to `high`, as LDraw quads.
fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    [
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y1} {z0} {x0} {y1} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x1} {y0} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"),
    ]
    .join("\n")
        + "\n"
}

fn part(description: &str, author: &str, license: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: {author}\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
         0 !LICENSE Licensed under {license} : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// Every source a build reads, in `dir`: an LDraw library of two bricks and a redirect, with its
/// colors and license texts; a Shadow Library that gives one brick a stud; Rebrickable's files; and
/// the repository's pins.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &part(
                    "Brick  2 x  2",
                    "Alice",
                    "CC BY 4.0",
                    &format!("1 16 0 0 0 {IDENTITY} box.dat\n"),
                ),
            ),
            (
                "ldraw/parts/3004.dat",
                &part(
                    "Brick  1 x  2",
                    "Bob",
                    "CC BY 2.0",
                    &cuboid([-20, 0, -10], [20, 24, 10]),
                ),
            ),
            (
                "ldraw/parts/3003old.dat",
                &part(
                    "~Moved to 3003",
                    "Carol",
                    "CC BY 4.0",
                    &format!("1 16 0 0 0 {IDENTITY} 3003.dat\n"),
                ),
            ),
            (
                "ldraw/p/box.dat",
                &part("Box", "Dave", "CC BY 4.0", &cuboid([-20, 0, -20], [20, 24, 20])),
            ),
            (
                "ldraw/LDConfig.ldr",
                "0 LDraw.org Configuration File\n0 Author: LDraw.org\n\
                 0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n",
            ),
            ("ldraw/CAlicense.txt", "Attribution 2.0\n"),
            ("ldraw/CAlicense4.txt", "Attribution 4.0 International\n"),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    let rebrickable = dir.join("rebrickable");
    write_gz(&rebrickable.join("parts.csv.gz"), "part_num,name\n3003,Brick 2 x 2\n");
    write_gz(&rebrickable.join("colors.csv.gz"), "id,name\n4,Red\n");
    write_gz(
        &rebrickable.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3003old,True\n",
    );
    write_gz(
        &rebrickable.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
    );
    write_gz(
        &rebrickable.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n",
    );
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

/// Runs the shapes, connections, grids, joints, tables and overlap commands into `out`, on `threads`
/// threads. The pins name set models this folder does not keep, so the overlap check reads none.
fn build(dir: &Path, out: &str, threads: &str) {
    let steps: [&[&str]; 6] = [
        &["shapes", "--ldraw", "ldraw", "--out", out],
        &[
            "connections",
            "--ldraw",
            "ldraw",
            "--shadow",
            "shadow",
            "--pins",
            "pins.json",
            "--out",
            out,
        ],
        &["grids", "--ldraw", "ldraw", "--out", out],
        &["joints", "--ldraw", "ldraw", "--build", out],
        &[
            "tables",
            "--ldraw",
            "ldraw",
            "--rebrickable",
            "rebrickable",
            "--shapes",
            &format!("{out}/shapes.json"),
            "--out",
            out,
        ],
        &[
            "overlap",
            "--build",
            out,
            "--models",
            "models",
            "--pins",
            "pins.json",
            "--limits",
            LIMITS,
        ],
    ];
    for args in steps {
        let output = command(dir, threads, args);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}

fn package(dir: &Path, out: &str, version: &str, extra: &[&str]) -> Output {
    let args = [
        "package",
        "--build",
        out,
        "--ldraw",
        "ldraw",
        "--shadow",
        "shadow",
        "--pins",
        "pins.json",
        "--version",
        version,
        "--out",
        &format!("{out}-release"),
    ];
    command(dir, "4", &[&args[..], extra].concat())
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn packs_a_build_into_one_archive_beside_its_checksum() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("out-release");
    let archive = release.join("part-data-2.0.0.zip");
    let sha256 = sha256_file(&archive).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "2 parts; the first release\n3 names in lookup.json\n\
             0 hinge joints and 0 ball joints; no release before to compare them with\n\
             out-release/part-data-2.0.0.zip: 17 files, SHA-256 {sha256}\n"
        )
    );
    assert_eq!(
        fs::read_to_string(release.join("SHA256SUMS")).unwrap(),
        format!("{sha256}  part-data-2.0.0.zip\n")
    );
    let mut zip = zip::ZipArchive::new(File::open(&archive).unwrap()).unwrap();
    let names: BTreeSet<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
    let expected: BTreeSet<String> = [
        "README.md",
        "CREDITS.md",
        "index.json",
        "lookup.json",
        "colors.json",
        "catalog.json",
        "renames.json",
        "changes.json",
        "licenses/CC-BY-2.0.txt",
        "licenses/CC-BY-4.0.txt",
        "licenses/CC-BY-SA-4.0.md",
        "shapes/3003.glb",
        "shapes/3004.glb",
        "connections/3003.json",
        "grids/3003.grid",
        "grids/3004.grid",
        "joints/joints.json",
    ]
    .iter()
    .map(|name| format!("part-data-2.0.0/{name}"))
    .collect();
    assert_eq!(names, expected);
    let mut index = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("part-data-2.0.0/index.json").unwrap(), &mut index).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    assert_eq!(index["format_version"], 2);
    assert_eq!(index["version"], "2.0.0");
    assert_eq!(index["parts"][0]["credits"], json!({ "CC BY 4.0": ["Alice", "Dave"] }));
    assert_eq!(
        index["checks"],
        json!({ "overlap": { "percent": 0.0, "checked": 0, "overlapping": [] },
                "coverage": { "percent": 100.0, "reached": 1, "parts": 1 }, "no_shape": {} })
    );
    assert_eq!(
        index["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points" })
    );
    let lookup = json(&dir.path().join("out/lookup.json"));
    assert_eq!(
        lookup,
        json!({ "format_version": 2, "version": "2.0.0",
                "names": { "3003": "scg", "3003old": ["r", "3003"], "3004": "sg" } })
    );
    let colors = json(&dir.path().join("out/colors.json"));
    assert_eq!(colors["colors"][0]["name"], "Red");
    let credits = fs::read_to_string(dir.path().join("out/CREDITS.md")).unwrap();
    assert!(credits.contains("### CC BY 2.0\n\n- Bob\n\n### CC BY 4.0\n\n- Alice\n- Carol\n- Dave\n- LDraw.org\n"));
}

#[test]
fn packs_only_the_part_files_the_index_names() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    write_files(
        &dir.path().join("out"),
        &[
            ("shapes/3005.glb", "left from an earlier run"),
            ("connections/3004.json", "{}"),
            ("grids/3005.grid", "left from an earlier run"),
        ],
    );
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let archive = File::open(dir.path().join("out-release/part-data-2.0.0.zip")).unwrap();
    let zip = zip::ZipArchive::new(archive).unwrap();
    let parts: Vec<String> = zip
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .filter(|name| {
            ["shapes/", "connections/", "grids/"]
                .iter()
                .any(|folder| name.contains(folder))
        })
        .collect();
    assert_eq!(
        parts,
        [
            "part-data-2.0.0/shapes/3003.glb",
            "part-data-2.0.0/shapes/3004.glb",
            "part-data-2.0.0/connections/3003.json",
            "part-data-2.0.0/grids/3003.grid",
            "part-data-2.0.0/grids/3004.grid",
        ]
    );
}

#[test]
fn fails_once_all_is_written_when_the_lookup_lacks_a_name() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    let path = dir.path().join("out/names.json");
    let mut names = json(&path);
    names["names"].as_object_mut().unwrap().remove("3004");
    fs::write(&path, names.to_string()).unwrap();
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "3004: not in the lookup\nerror: the lookup lacks a name, leads a name nowhere, or does not agree \
             with the index\n"
        ),
        "{stderr}"
    );
    assert!(dir.path().join("out-release/part-data-2.0.0.zip").is_file());
}

#[test]
fn lists_what_changed_and_refuses_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    assert!(package(dir.path(), "out", "2.0.0", &[]).status.success());
    fs::rename(dir.path().join("out"), dir.path().join("before")).unwrap();
    write_gz(
        &dir.path().join("rebrickable/part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3004,True\n",
    );
    write_files(
        dir.path(),
        &[
            (
                "ldraw/parts/3004.dat",
                &part(
                    "Brick  1 x  2",
                    "Bob",
                    "CC BY 2.0",
                    &cuboid([-20, 0, -10], [20, 32, 10]),
                ),
            ),
            (
                "ldraw/parts/3005.dat",
                &part(
                    "Brick  1 x  1",
                    "Bob",
                    "CC BY 4.0",
                    &cuboid([-10, 0, -10], [10, 24, 10]),
                ),
            ),
        ],
    );
    build(dir.path(), "next", "4");
    let refused = package(dir.path(), "next", "2.1.0", &["--previous", "before/index.json"]);
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("after 2.0.0, whose sources this build keeps, the version must be 2.0.1")
    );
    let output = package(dir.path(), "next", "2.0.1", &["--previous", "before/index.json"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(
        "3 parts; since 2.0.0: 1 added, 0 removed, 0 renamed, 1 changed, 0 renames dropped, \
                          1 catalog part numbers drawn as another part\n"
    ));
    assert_eq!(
        json(&dir.path().join("next/changes.json")),
        json!({ "previous": "2.0.0", "added": ["3005"], "removed": [], "renamed": [],
                "changed": [ { "name": "3004", "outputs": ["shape", "grid"] } ], "dropped_renames": [],
                "catalog": { "redrawn": 1, "listed_in": "run-report.json" },
                "joints": { "added": 0, "removed": 0, "changed": 0 } })
    );
    assert_eq!(json(&dir.path().join("before/moved-stops.json")), Value::Null);
    assert_eq!(
        json(&dir.path().join("next/moved-stops.json")),
        json!({ "hinges": [], "balls": [] })
    );
    assert_eq!(
        json(&dir.path().join("next/redrawn.json")),
        json!([{ "number": "3003", "previous": "3003", "now": "3004" }])
    );
}

#[test]
fn marks_in_the_index_the_grids_the_grids_command_found_suspect() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    // Two small boxes far apart: their solid cubes fill less than 2% of the grid's box.
    let apart = cuboid([0, 0, 0], [4, 4, 4]) + &cuboid([500, 0, 0], [504, 4, 4]);
    write_files(
        dir.path(),
        &[(
            "ldraw/parts/3005.dat",
            &part("Brick  1 x  1", "Bob", "CC BY 4.0", &apart),
        )],
    );
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let marks = |file: &str| {
        json(&dir.path().join("out").join(file))["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| (part["name"].clone(), part["grid"]["suspect"].clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        marks("index.json"),
        [
            (json!("3003"), json!(false)),
            (json!("3004"), json!(false)),
            (json!("3005"), json!(true)),
        ]
    );
    assert_eq!(
        marks("grids.json"),
        [
            (json!("3003"), Value::Null),
            (json!("3004"), Value::Null),
            (json!("3005"), json!(true)),
        ],
        "the grids list leaves the mark out when it is false; the index writes it always"
    );
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let checksums = |out: &str, threads: &str| {
        build(dir.path(), out, threads);
        assert!(package(dir.path(), out, "2.0.0", &[]).status.success());
        json(&dir.path().join(out).join("index.json"))["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| {
                let sum = |output: &str| part[output]["content_sha256"].clone();
                (part["name"].clone(), sum("shape"), sum("connections"), sum("grid"))
            })
            .collect::<Vec<_>>()
    };
    let one = checksums("one", "1");
    assert_eq!(one, checksums("eight", "8"));
    assert!(one[0].1.is_string() && one[0].2.is_string() && one[0].3.is_string());
}
