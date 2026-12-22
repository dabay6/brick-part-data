//! CHK-13: each print that stands in as a plain part is compared with it, where its end places the
//! plain part; one that reaches more than 4 LDU beyond it on any side, or lies apart from it, is
//! listed, with its own shape; and the command does not fail for it. TRN-4 to TRN-7: a print listed as
//! turned from its plain part is compared with it by their corners; one no longer turned fails the
//! command, one in doubt is reported, and one that is not a stand-in is named with why.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::prints::{self, Doubt, Outlier};
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A file of one upright rectangle, from `x0` to `x1`, 24 LDU high, at `z`.
fn file(description: &str, x0: i32, x1: i32, z: i32) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n0 !CATEGORY Tile\n\
         4 16 {x0} 0 {z} {x1} 0 {z} {x1} 24 {z} {x0} 24 {z}\n"
    )
}

/// An end at the plain part 3001, or at 4000 moved and turned a quarter about y.
fn stand_in(part: &str) -> Value {
    if part == "4000" {
        json!({ "end": "stand_in", "part": part, "position": [100.0, 0.0, 0.0],
                "rotation": [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0] })
    } else {
        json!({ "end": "stand_in", "part": part, "position": [0.0, 0.0, 0.0],
                "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] })
    }
}

/// A library of a plain part 3001, 40 LDU wide, and its prints: p01 the same, p02 reaching 4 LDU
/// beyond it and p03 5, p04 a small one 2 LDU in front of it, and p05, whose file does not resolve; a
/// rename to p03; and 4000p01, whose plain part is placed elsewhere. The build says where they end.
fn build(dir: &Path) {
    let names = json!({ "names": {
        "3001": { "end": "exact" },
        "3001p01": stand_in("3001"),
        "3001p02": stand_in("3001"),
        "3001p03": stand_in("3001"),
        "3001p04": stand_in("3001"),
        "3001p05": stand_in("3001"),
        "3001old": stand_in("3001"),
        "3001d01": { "end": "no_shape", "reason": "sticker" },
        "4000": { "end": "exact" },
        "4000p01": stand_in("4000"),
    } });
    let renames = json!({ "renames": [
        { "name": "3001old", "kind": "redirect", "to": "3001p03", "position": [0.0, 0.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
    let turned = "0 Tile with Pattern\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
                  4 16 100 0 -20 100 0 20 100 24 20 100 24 -20\n";
    write_files(
        dir,
        &[
            ("ldraw/parts/3001.dat", &file("Tile", -20, 20, 0)),
            ("ldraw/parts/3001p01.dat", &file("Tile with Pattern", -20, 20, 0)),
            ("ldraw/parts/3001p02.dat", &file("Tile with Pattern", -20, 24, 0)),
            ("ldraw/parts/3001p03.dat", &file("Tile with Wide Pattern", -25, 20, 0)),
            ("ldraw/parts/3001p04.dat", &file("Tile with Pattern", -5, 5, -2)),
            (
                "ldraw/parts/3001p05.dat",
                "0 Tile with Pattern\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 missing.dat\n",
            ),
            ("ldraw/parts/4000.dat", &file("Tile", -20, 20, 0)),
            ("ldraw/parts/4000p01.dat", turned),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", &renames.to_string()),
        ],
    );
}

fn outlier(print: &str, beyond: f64, apart: bool, description: &str) -> Outlier {
    Outlier {
        print: print.to_owned(),
        plain: "3001".to_owned(),
        beyond,
        apart,
        description: description.to_owned(),
        category: "Tile".to_owned(),
        shape: Some(format!("prints/shapes/{print}.glb")),
        missing: None,
    }
}

#[test]
fn lists_the_prints_that_do_not_sit_on_their_plain_part_with_their_own_shape() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let out = dir.path().join("build");
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let report = prints::check(&out, &library).unwrap();
    assert_eq!(report.compared, 5, "the rename is not a print of its own");
    assert_eq!(
        report.outliers,
        [
            outlier("3001p03", 5.0, false, "Tile with Wide Pattern"),
            outlier("3001p04", 2.0, true, "Tile with Pattern"),
        ]
    );
    for listed in &report.outliers {
        assert!(out.join(listed.shape.as_ref().unwrap()).is_file());
    }
    assert!(
        !out.join("shapes").exists(),
        "nothing goes where the archive packs from"
    );
    assert_eq!(report.unresolved.keys().collect::<Vec<_>>(), ["3001p05"]);
    prints::write(&report, &out).unwrap();
    assert_eq!(prints::read(&out).unwrap(), report);
}

#[test]
fn the_prints_command_says_what_it_found_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["prints", "--build", "build", "--ldraw", "ldraw"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "5 prints compared with their plain parts; 2 do not sit on theirs\n"
    );
    for line in [
        "3001p03: reaches 5.0 LDU beyond its plain part, 3001\n",
        "3001p04: reaches 2.0 LDU beyond its plain part, 3001, and lies apart from it\n",
        "3001p05: not compared with its plain part: ",
    ] {
        assert!(stderr.contains(line), "{stderr}");
    }
    assert!(dir.path().join("build/prints.json").is_file());
}

/// A file of one flat face through four corners, on the plane z = 0.
fn face(description: &str, corners: [[i32; 2]; 4]) -> String {
    let corners = corners.map(|[x, y]| format!("{x} {y} 0")).join(" ");
    format!("0 {description}\n0 !LDRAW_ORG Part UPDATE 2026-08\n4 16 {corners}\n")
}

/// The corners of a face with no corner on the origin, which half a turn about z takes elsewhere.
const FACE: [[i32; 2]; 4] = [[10, 10], [50, 10], [50, 30], [10, 30]];
/// Half a turn about z.
const HALF_ABOUT_Z: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];

/// A library of the listed print 30231p02, whose face has `corners`, and its plain part, with a build
/// that turns the plain part as the list does.
fn listed(dir: &Path, corners: [[i32; 2]; 4]) {
    let end = json!({ "end": "stand_in", "part": "30231", "position": [0.0, 0.0, 0.0], "rotation": HALF_ABOUT_Z });
    let names = json!({ "names": { "30231": { "end": "exact" }, "30231p02": end } });
    write_files(
        dir,
        &[
            ("ldraw/parts/30231.dat", &face("Wing", FACE)),
            ("ldraw/parts/30231p02.dat", &face("Wing with Pattern", corners)),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", r#"{ "renames": [] }"#),
        ],
    );
}

/// What the check finds of the library in `dir`.
fn checked(dir: &Path) -> prints::Report {
    prints::check(&dir.join("build"), &Library::open(&dir.join("ldraw")).unwrap()).unwrap()
}

/// Runs the prints command in `dir`: whether it succeeded, and what it printed to stderr.
fn prints_command(dir: &Path) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["prints", "--build", "build", "--ldraw", "ldraw"])
        .current_dir(dir)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn says_nothing_of_a_listed_print_that_is_turned_as_listed() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), FACE.map(|[x, y]| [-x, -y]));
    let report = checked(dir.path());
    assert_eq!(report.turns, []);
    assert!(!report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert!(!stderr.contains("30231p02"), "{stderr}");
}

#[test]
fn fails_for_a_listed_print_that_is_no_longer_turned_though_a_corner_moved() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), [[10, 10], [50, 10], [50, 30], [10, 34]]);
    let report = checked(dir.path());
    assert_eq!(
        report.turns,
        [Doubt {
            print: "30231p02".to_owned(),
            plain: "30231".to_owned(),
            turned: 0.0,
            unturned: 75.0,
            wrong: true,
        }]
    );
    assert!(report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(!succeeded);
    for line in [
        "30231p02: 0.0% of the corners of its plain part, 30231, match as turned, and 75.0% without the turn: \
         correct or remove its entry in src/tables/names.rs\n",
        "error: a print listed as turned from its plain part no longer is\n",
    ] {
        assert!(stderr.contains(line), "{stderr}");
    }
    assert!(
        dir.path().join("build/prints.json").is_file(),
        "it fails once all is written"
    );
}

#[test]
fn reports_a_listed_turn_in_doubt_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), [[100, 100], [140, 100], [140, 130], [100, 130]]);
    let report = checked(dir.path());
    assert_eq!(report.turns.len(), 1);
    assert!(!report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert!(
        stderr.contains(
            "30231p02: 0.0% of the corners of its plain part, 30231, match as turned, and 0.0% without the turn: \
             its turn is in doubt\n"
        ),
        "{stderr}"
    );
}

#[test]
fn undoes_only_the_listed_turn_when_the_plain_part_goes_through_a_rename() {
    let dir = tempfile::tempdir().unwrap();
    // The rename moves the plain part by 5, 7, so the print, no longer turned, has its face there.
    listed(dir.path(), FACE.map(|[x, y]| [x + 5, y + 7]));
    let end = json!({ "end": "stand_in", "part": "30231", "position": [-5.0, -7.0, 0.0], "rotation": HALF_ABOUT_Z });
    let names = json!({ "names": { "30231": { "end": "exact" }, "30231p02": end } });
    write_files(dir.path(), &[("build/names.json", &names.to_string())]);
    let report = checked(dir.path());
    assert_eq!((report.turns[0].turned, report.turns[0].unturned), (0.0, 100.0));
}

#[test]
fn names_each_listed_print_whose_turn_is_not_used_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let names = json!({ "names": {
        "30230p02": { "end": "stand_in", "part": "30230", "position": [0.0, 0.0, 0.0], "rotation": HALF_ABOUT_Z },
        "30230": { "end": "exact" },
        "30231p02": { "end": "exact" },
        "309p02": { "end": "no_shape", "reason": "failed" },
    } });
    let renames = json!({ "renames": [
        { "name": "30230p02", "kind": "redirect", "to": "30230p05", "position": [0.0, 0.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
    write_files(
        dir.path(),
        &[
            ("ldraw/parts/30230.dat", &face("Wing", FACE)),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", &renames.to_string()),
        ],
    );
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    for (print, why) in [
        (
            "30230p02",
            "it is now a rename to 30230p05, which its entry may have to move to",
        ),
        ("30231p02", "it is not drawn as a plain part"),
        ("309p02", "it draws no shape: failed"),
        ("98127pd7f", "the library has no such part"),
    ] {
        let line = format!("{print}: its turn in src/tables/names.rs is not used: {why}\n");
        assert!(stderr.contains(&line), "{stderr}");
    }
    assert_eq!(checked(dir.path()).unused_turns.len(), 4);
}

#[test]
fn says_once_that_a_listed_print_whose_file_does_not_resolve_was_not_compared() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), FACE);
    let broken = "0 Wing with Pattern\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 missing.dat\n";
    write_files(dir.path(), &[("ldraw/parts/30231p02.dat", broken)]);
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert_eq!(stderr.matches("30231p02: ").count(), 1, "{stderr}");
    assert!(
        stderr.contains("30231p02: not compared with its plain part: "),
        "{stderr}"
    );
}
