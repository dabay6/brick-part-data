//! CHK-13: each print that stands in as a plain part is compared with it, where its end places the
//! plain part; one that reaches more than 4 LDU beyond it on any side, or lies apart from it, is
//! listed, with its own shape; and the command never fails for what it finds.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::prints::{self, Outlier};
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
