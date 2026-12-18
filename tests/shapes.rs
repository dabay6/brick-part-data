//! RUN-1, RUN-2, CNV-2, KND-1 and KND-4: the shapes command converts every file selected for
//! conversion, writes each shape that passes its checks, and lists every part with its shape or why
//! it has none, and whether a parts picker offers it.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

fn library(dir: &Path) {
    let part = |description: &str, file_type: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-01\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    let box_body = format!("1 16 0 0 0 {IDENTITY} box.dat\n2 24 0 0 0 1 0 0\n");
    write_files(
        dir,
        &[
            ("ldraw/parts/3001.dat", &part("Brick  2 x  4", "Part", &box_body)),
            (
                "ldraw/parts/73983.dat",
                &part(
                    "Hinge Plate  1 x  4 (Complete)",
                    "Shortcut",
                    &format!("1 4 0 0 0 {IDENTITY} 3001.dat\n"),
                ),
            ),
            (
                "ldraw/parts/3001p11.dat",
                &part("Brick  2 x  4 with Pattern", "Part", &box_body),
            ),
            (
                "ldraw/parts/3660a.dat",
                &part(
                    "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
                    "Part",
                    &box_body,
                ),
            ),
            (
                "ldraw/parts/3750.dat",
                &part("~Winch  2 x  4 x  2 Base", "Part", &box_body),
            ),
            (
                "ldraw/parts/loop.dat",
                &part("Brick Looped", "Part", &format!("1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ),
            (
                "ldraw/parts/s/a.dat",
                &part("~Loop", "Subpart", &format!("1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ),
            (
                "ldraw/p/box.dat",
                &part("Box", "Primitive", "4 16 0 0 0 1 0 0 1 1 0 0 1 0\n"),
            ),
        ],
    );
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("shapes.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn converts_every_selected_file_and_lists_them() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let output = run(&[
        "shapes",
        "--ldraw",
        ldraw.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3 shapes written, 1 parts without a shape\n"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("loop: no shape: a reference loop"));

    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["3001", "3660a", "73983", "loop"],
        "the print with a plain part and the helper no rename leads to are not converted"
    );

    let brick = &parts[0];
    assert_eq!(brick["kind"], "plain");
    assert_eq!(brick["pick"], true);
    assert!(brick.get("converted_by").is_none());
    let obsolete = &parts[1];
    assert_eq!(obsolete["kind"], "plain");
    assert_eq!(obsolete["pick"], false);
    assert_eq!(obsolete["converted_by"], "obsolete");
    assert_eq!(obsolete["category"], "Slope");
    assert_eq!(brick["description"], "Brick  2 x  4");
    assert_eq!(brick["category"], "Brick");
    let shape = &brick["shape"];
    assert_eq!(shape["file"], "shapes/3001.glb");
    assert_eq!(shape["triangles"], 2);
    assert_eq!(shape["credits"]["CC BY 4.0"], serde_json::json!(["Alice"]));
    let bytes = fs::read(out.join("shapes/3001.glb")).unwrap();
    assert_eq!(shape["sha256"], brick_part_data::sources::pins::sha256_bytes(&bytes));
    assert_eq!(shape["content_sha256"].as_str().unwrap().len(), 64);

    assert_eq!(parts[2]["kind"], "assembly");
    assert!(parts[3].get("shape").is_none());
    assert_eq!(parts[3]["missing"], "a reference loop: s/a.dat -> s/a.dat");
    assert!(!out.join("shapes/loop.glb").exists());
}

#[test]
fn converts_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let args = |part: &'static str| {
        let mut args = vec![
            "shapes",
            "--ldraw",
            ldraw.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend(["--part", part]);
        args
    };
    let output = run(&args("3001"));
    assert!(output.status.success());
    assert_eq!(list(&out).len(), 1);

    let printed = run(&args("3001p11"));
    assert!(!printed.status.success());
    assert!(String::from_utf8_lossy(&printed.stderr).contains("is not selected for conversion"));
    assert!(!run(&args("9999")).status.success());
}

#[test]
fn converts_the_helper_files_the_renames_table_leads_to() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let renames = dir.path().join("renames.json");
    fs::write(
        &renames,
        r#"{ "renames": [ { "name": "103a", "kind": "redirect", "to": "3750",
                            "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] } ] }"#,
    )
    .unwrap();
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let output = run(&[
        "shapes",
        "--ldraw",
        ldraw.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--renames",
        renames.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&out);
    let winch = parts.iter().find(|part| part["name"] == "3750").unwrap();
    assert_eq!(winch["pick"], false);
    assert_eq!(winch["converted_by"], "rename_target");
    assert_eq!(winch["shape"]["file"], "shapes/3750.glb");
}

#[test]
fn gives_the_same_content_checksums_every_run() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let checksums = |out: &str| {
        let out = dir.path().join(out);
        assert!(
            run(&[
                "shapes",
                "--ldraw",
                ldraw.to_str().unwrap(),
                "--out",
                out.to_str().unwrap()
            ])
            .status
            .success()
        );
        list(&out)
            .iter()
            .map(|p| p["shape"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
}
