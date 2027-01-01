//! TBL-1 to TBL-5, PTP-3, NAM-1 and NAM-2 from the command line: the tables command writes the
//! renames table, the catalog table, what it left out and where every name ends, and carries forward
//! the previous release's renames.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::json;

#[expect(
    dead_code,
    reason = "these tests write folders of files and gzip files, never a zip archive"
)]
mod common;
use common::{json, write_files, write_gz};

/// An LDraw library, Rebrickable's files and a shapes list in `dir`.
fn sources(dir: &Path) {
    let file = |description: &str, file_type: &str, body: &str| {
        format!("0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-08\n{body}")
    };
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3001.dat",
                &file("Brick  2 x  4", "Part", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n"),
            ),
            (
                "ldraw/parts/3001old.dat",
                &file("~Moved to 3001", "Part", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n"),
            ),
            (
                "ldraw/parts/9999.dat",
                &file(
                    "Brick Pair Red",
                    "Shortcut Physical_Colour",
                    "1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n1 4 0 -24 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
                ),
            ),
            (
                "out/shapes.json",
                r#"{ "parts": [ { "name": "3001", "shape": { "file": "shapes/3001.glb" } } ] }"#,
            ),
            (
                "previous.json",
                r#"{ "renames": [ { "name": "4000", "kind": "redirect", "to": "3001old",
                     "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
                   { "name": "4001", "kind": "alias", "to": "removed",
                     "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] } ] }"#,
            ),
        ],
    );
    let rebrickable = dir.join("rebrickable");
    write_gz(
        &rebrickable.join("parts.csv.gz"),
        "part_num,name\n3001,Brick 2 x 4\n3002,Brick 2 x 3\n",
    );
    write_gz(
        &rebrickable.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3001,LD,3001old,True\n",
    );
    write_gz(
        &rebrickable.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n",
    );
    write_gz(&rebrickable.join("colors.csv.gz"), "id,name\n4,Red\n");
    write_gz(
        &rebrickable.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
    );
}

fn run(dir: &Path, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args([
            "tables",
            "--ldraw",
            &path("ldraw"),
            "--rebrickable",
            &path("rebrickable"),
        ])
        .args(["--shapes", &path("out/shapes.json"), "--out", &path("out")])
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn writes_the_renames_and_catalog_tables_and_what_it_left_out() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3 names: 1 exact, 1 renamed, 0 stand-in, 1 no shape\n\
         1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "9999: left out of the renames: it places 2 files, not one\n\
         32531: its correction is not used: its file is gone; remove its entry from src/tables/renames.rs\n\
         32532: its correction is not used: its file is gone; remove its entry from src/tables/renames.rs\n"
    );
    let out = dir.path().join("out");
    assert_eq!(json(&out.join("renames.json"))["renames"][0]["to"], "3001");
    let catalog = json(&out.join("catalog.json"));
    assert_eq!(
        catalog["parts"],
        json!([
            { "number": "3001", "file": "3001old", "matched": "mapping" },
            { "number": "3002" },
        ])
    );
    assert_eq!(catalog["colors"], json!([{ "number": 4, "ldraw": 4 }]));
    assert_eq!(
        json(&out.join("tables.json")),
        json!({
            "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }],
            "dropped": [],
            "unused_corrections": {
                "32531": "its file is gone; remove its entry from src/tables/renames.rs",
                "32532": "its file is gone; remove its entry from src/tables/renames.rs",
            },
        })
    );
    let names = json(&out.join("names.json"));
    assert_eq!(names["names"]["3001"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3001old"]["end"], "renamed");
    assert_eq!(names["names"]["3001old"]["part"], "3001");
    assert_eq!(
        names["names"]["9999"],
        json!({ "end": "no_shape", "reason": "not-converted" })
    );
}

#[test]
fn carries_forward_the_previous_releases_renames() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let previous = dir.path().join("previous.json");
    let output = run(dir.path(), &["--previous", previous.to_str().unwrap()]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "4 names: 1 exact, 2 renamed, 0 stand-in, 1 no shape\n\
         2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("4001: rename dropped: removed is gone\n"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let out = dir.path().join("out");
    let renames = json(&out.join("renames.json"));
    assert_eq!(renames["renames"][1]["name"], "4000");
    assert_eq!(renames["renames"][1]["to"], "3001");
    assert_eq!(json(&out.join("names.json"))["names"]["4000"]["part"], "3001");
    assert_eq!(json(&out.join("tables.json"))["dropped"][0]["name"], "4001");
}

#[test]
fn refuses_a_shapes_list_that_is_not_one() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::write(dir.path().join("out/shapes.json"), "{}").unwrap();
    let output = run(dir.path(), &[]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("shapes.json has no list of parts"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
