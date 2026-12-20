//! OUT-5, OUT-5a, OUT-2a and RUN-2: the grids command writes every part's solid grid in a folder of
//! their own, and lists every part with its grid, whether it is suspect, or why it has none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::grids::fill::Grid;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{cuboid, list, part, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// An LDraw library in `dir`: a brick, two far-apart cubes (a suspect grid), an open box (no solid
/// cube), a part too big for a grid, and a part that references a file the library lacks.
fn library(dir: &Path) {
    let part = |description: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    // The top is the last of a box's six faces.
    let open: String = cuboid([-10, 0, -10], [10, 24, 10])
        .split_inclusive('\n')
        .take(5)
        .collect();
    let apart = cuboid([0, 0, 0], [4, 4, 4]) + &cuboid([500, 0, 0], [504, 4, 4]);
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &part("Brick  2 x  2", &format!("1 16 0 0 0 {IDENTITY} box.dat\n")),
            ),
            ("ldraw/parts/3004.dat", &part("Brick  1 x  2", &apart)),
            ("ldraw/parts/3005.dat", &part("Brick  1 x  1", &open)),
            (
                "ldraw/parts/3006.dat",
                &part("Brick  1 x  1 Huge", "3 16 0 0 0 1000 0 0 0 1000 1000\n"),
            ),
            (
                "ldraw/parts/3007.dat",
                &part("Brick  2 x  8", &format!("1 16 0 0 0 {IDENTITY} gone.dat\n")),
            ),
            ("ldraw/p/box.dat", &part("Box", &cuboid([-20, 0, -20], [20, 24, 20]))),
        ],
    );
}

fn run(dir: &Path, out: &str, threads: &str, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["grids", "--ldraw", &path("ldraw"), "--out", &path(out)])
        .args(extra)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

#[test]
fn writes_each_parts_grid_in_its_own_folder_and_lists_every_part() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let output = run(dir.path(), "out", "4", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 grids written, 1 of them suspect; 3 parts without a grid\n"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "3005: no grid: its grid has no solid cube",
            "3006: no grid: its grid would have 1003003001 cubes, more than the 120000000 allowed",
            "3007: no grid: gone.dat is not in the library, reached through 3007.dat",
        ]
    );

    let out = dir.path().join("out");
    let parts = list(&out, "grids.json");
    let names: Vec<&str> = parts.iter().map(|part| part["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3003", "3004", "3005", "3006", "3007"]);

    let brick = &part(&parts, "3003")["grid"];
    assert_eq!(brick["file"], "grids/3003.grid");
    assert_eq!(brick["origin"], serde_json::json!([-19, 1, -19]));
    assert_eq!(brick["size"], serde_json::json!([39, 23, 39]));
    assert_eq!(brick["solid"], 39 * 23 * 39);
    assert!(brick.get("suspect").is_none());
    let bytes = fs::read(out.join("grids/3003.grid")).unwrap();
    assert_eq!(brick["sha256"], brick_part_data::sources::pins::sha256_bytes(&bytes));
    assert_eq!(
        brick["content_sha256"],
        Grid::from_bytes(&bytes).unwrap().content_checksum()
    );

    assert_eq!(part(&parts, "3004")["grid"]["suspect"], true);
    assert_eq!(part(&parts, "3005")["missing"], "its grid has no solid cube");
    assert!(part(&parts, "3005").get("grid").is_none());

    let mut files: Vec<String> = fs::read_dir(out.join("grids"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(files, ["3003.grid", "3004.grid"], "the folder holds only grid files");
}

#[test]
fn fills_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let output = run(dir.path(), "out", "1", &["--part", "3004"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&dir.path().join("out"), "grids.json");
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["name"], "3004");
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        assert!(run(dir.path(), out, threads, &[]).status.success());
    }
    let checksums = |out: &str| {
        list(&dir.path().join(out), "grids.json")
            .iter()
            .map(|part| part["grid"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
    assert!(checksums("first")[0].is_string());
}
