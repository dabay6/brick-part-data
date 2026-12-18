//! CHK-7, CHK-12 and CHK-17: the grids checked on set models. Each placed part is the part its name
//! ends at; pairs whose boxes meet and whose grids line up are checked, the rest counted by why, and
//! the share that share a cube fails the build only above a committed limit. Names with no shape are
//! counted by why, and a part the model carries is not one.

use std::fs;
use std::path::Path;
use std::process::Command;

use brick_part_data::checks::overlap::{
    self, CARRIED, Limits, NO_GRID, NOT_ALIGNED, NoShape, Overlap, Report, UNKNOWN, check, read_limits,
};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const NO_LIMIT: Limits = Limits { overlap_percent: None };

/// A 1x1 brick's grid, as the fill leaves it: x and z from -9 to 9, y from 1 to 23.
fn brick() -> Vec<u8> {
    let size: [u32; 3] = [19, 23, 19];
    let mut bytes: Vec<u8> = [-9i32, 1, -9].iter().flat_map(|value| value.to_le_bytes()).collect();
    bytes.extend(size.iter().flat_map(|value| value.to_le_bytes()));
    let cubes = usize::try_from(size.iter().product::<u32>()).unwrap();
    let mut bits = vec![u8::MAX; cubes.div_ceil(8)];
    *bits.last_mut().unwrap() = u8::MAX >> (8 - cubes % 8);
    bytes.extend(bits);
    bytes
}

/// A build whose grids command listed 3005, with a grid, and 3006, without; where 3005old is drawn as
/// 3005, 24 LDU lower, its print 3005p01 stands in as 3005, and a sticker, a helper file and a part
/// whose build failed have no shape; and a model kept as `model.ldr` that places `lines`.
fn build(dir: &Path, lines: &str) {
    let grids = json!({ "parts": [
        { "name": "3005", "grid": { "file": "grids/3005.grid" } },
        { "name": "3006", "missing": "its grid has no solid cube" },
    ] });
    let unturned = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let names = json!({ "names": {
        "3005": { "end": "exact" },
        "3005old": { "end": "renamed", "part": "3005", "position": [0.0, 24.0, 0.0], "rotation": unturned },
        "3005p01": { "end": "stand_in", "part": "3005", "position": [0.0, 0.0, 0.0], "rotation": unturned },
        "3005d01": { "end": "no_shape", "reason": "sticker" },
        "3006": { "end": "exact" },
        "3007": { "end": "no_shape", "reason": "failed" },
        "3008s": { "end": "no_shape", "reason": "not-converted" },
    } });
    write_files(
        dir,
        &[
            ("build/grids.json", &grids.to_string()),
            ("build/names.json", &names.to_string()),
            ("models/model.ldr", lines),
        ],
    );
    fs::create_dir_all(dir.join("build/grids")).unwrap();
    fs::write(dir.join("build/grids/3005.grid"), brick()).unwrap();
}

fn line(position: [i32; 3], rotation: &str, part: &str) -> String {
    let [x, y, z] = position;
    format!("1 4 {x} {y} {z} {rotation} {part}\n")
}

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

fn run(dir: &Path, limits: Limits) -> Report {
    let models = ["model.ldr".to_owned()];
    check(&dir.join("build"), &dir.join("models"), &models, limits).unwrap()
}

#[test]
fn checks_the_pairs_whose_boxes_meet_and_counts_those_that_share_a_cube() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([100, 0, 0], IDENTITY, "3005.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 3, "the brick 100 LDU away meets none");
    assert_eq!(
        report.overlapping,
        [Overlap {
            model: "model.ldr".to_owned(),
            parts: ["3005".to_owned(), "3005".to_owned()],
            pairs: 1
        }]
    );
    assert!((report.percent - 100.0 / 3.0).abs() < 1e-9);
    assert_eq!(report.models[0].placed, 4);
    assert_eq!(report.models[0].overlapping, 1);
    assert!(!report.fails());
}

#[test]
fn counts_by_why_the_pairs_and_parts_it_skips() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([5, 0, 0], "0.7071 0 0.7071 0 1 0 -0.7071 0 0.7071", "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005d01.dat"),
        line([0, 24, 0], IDENTITY, "3006.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 0);
    assert_eq!(report.percent, 0.0);
    assert_eq!(report.skipped_pairs, [(NOT_ALIGNED.to_owned(), 1)].into());
    assert_eq!(
        report.skipped_parts,
        [("sticker".to_owned(), 1), (NO_GRID.to_owned(), 1)].into()
    );
}

#[test]
fn a_renamed_part_is_checked_as_the_part_it_leads_to_where_the_rename_puts_it() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([0, -48, 0], IDENTITY, "3005OLD.DAT"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!((report.checked, report.overlapping_pairs()), (1, 0), "{report:?}");
    assert!(report.skipped_parts.is_empty());
}

#[test]
fn a_print_is_checked_as_its_plain_part() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005p01.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 1);
    assert_eq!(report.overlapping[0].parts, ["3005", "3005"]);
    assert!(report.no_shape.is_empty(), "{report:?}");
}

#[test]
fn counts_the_names_with_no_shape_by_why_and_not_the_parts_the_model_carries() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        "0 FILE main.ldr\n".to_owned(),
        line([0, 0, 0], IDENTITY, "3005d01.dat"),
        line([0, 0, 0], IDENTITY, "3005D01.DAT"),
        line([0, 0, 0], IDENTITY, "3007.dat"),
        line([0, 0, 0], IDENTITY, "3008s.dat"),
        line([0, 0, 0], IDENTITY, "nowhere.dat"),
        line([0, 0, 0], IDENTITY, "4-4cyli.dat"),
        line([0, 0, 0], IDENTITY, "u1234.dat"),
        "0 FILE u1234.dat\n0 A part the model carries\n".to_owned(),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    let count = |why: &str, names, placed| (why.to_owned(), NoShape { names, placed });
    assert_eq!(
        report.no_shape,
        [
            count("failed", 1, 1),
            count("not-converted", 1, 1),
            count("sticker", 1, 2),
            count(UNKNOWN, 2, 2),
        ]
        .into()
    );
    assert_eq!((report.models[0].placed, report.models[0].no_shape), (7, 6));
    assert_eq!(report.skipped_parts[CARRIED], 1);
    assert_eq!(report.skipped_parts["sticker"], 2);
}

#[test]
fn lists_a_model_that_does_not_read_and_checks_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path(), &line([0, 0, 0], IDENTITY, "3005.dat"));
    let models = ["missing.ldr".to_owned(), "model.ldr".to_owned()];
    let report = check(&dir.path().join("build"), &dir.path().join("models"), &models, NO_LIMIT).unwrap();
    assert!(report.models[0].problem.as_ref().unwrap().starts_with("reading "));
    assert_eq!(report.models[1].placed, 1);
    assert_eq!(report.models[1].problem, None);
}

#[test]
fn fails_only_above_a_committed_limit() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    assert!(!run(dir.path(), NO_LIMIT).fails());
    let report = run(
        dir.path(),
        Limits {
            overlap_percent: Some(100.0),
        },
    );
    assert!(!report.fails(), "a share equal to the limit passes");
    let report = run(
        dir.path(),
        Limits {
            overlap_percent: Some(99.9),
        },
    );
    assert_eq!(report.limit, Some(99.9));
    assert!(report.fails());
    overlap::write(&report, &dir.path().join("build")).unwrap();
    assert_eq!(overlap::read(&dir.path().join("build")).unwrap(), report);
}

#[test]
fn reads_the_committed_limits_and_refuses_anything_else() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limits.json");
    fs::write(&path, r#"{ "overlap_percent": null }"#).unwrap();
    assert_eq!(read_limits(&path).unwrap(), NO_LIMIT);
    fs::write(&path, r#"{ "overlap_percent": 1.1 }"#).unwrap();
    assert_eq!(read_limits(&path).unwrap().overlap_percent, Some(1.1));
    fs::write(&path, r#"{ "overlap_share": 1.1 }"#).unwrap();
    assert!(read_limits(&path).is_err());
    fs::write(&path, "{}").unwrap();
    assert!(
        read_limits(&path).is_err(),
        "the limit is stated, even when there is none"
    );
}

#[test]
fn the_committed_limit_is_the_first_release_share_plus_a_quarter_point() {
    // Release 1.0.0 measured 0.3068% of checked pairs sharing a cube.
    let limits = read_limits(&Path::new(env!("CARGO_MANIFEST_DIR")).join(overlap::LIMITS_FILE)).unwrap();
    assert_eq!(
        limits,
        Limits {
            overlap_percent: Some(0.5568),
        }
    );
}

#[test]
fn the_overlap_command_writes_the_report_and_fails_above_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005d01.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let mut pins: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
    )
    .unwrap();
    pins["models"]["files"] = json!([ { "name": "model.ldr", "sha256": "" } ]);
    write_files(
        dir.path(),
        &[
            ("pins.json", &pins.to_string()),
            ("limits.json", r#"{ "overlap_percent": 50.0 }"#),
        ],
    );
    let run = |limits: &str| {
        Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
            .args([
                "overlap",
                "--build",
                "build",
                "--models",
                "models",
                "--pins",
                "pins.json",
            ])
            .args(["--limits", limits])
            .current_dir(dir.path())
            .output()
            .unwrap()
    };
    let output = run("limits.json");
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 models: 1 of 1 pairs checked share a cube, 100.00%; 0 pairs and 1 parts skipped; limit 50%\n\
         no shape, sticker: 1 names, placed 1 times\n"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("the share of checked pairs that share a cube is above the committed limit")
    );
    assert_eq!(overlap::read(&dir.path().join("build")).unwrap().checked, 1);
    fs::write(dir.path().join("limits.json"), r#"{ "overlap_percent": null }"#).unwrap();
    let output = run("limits.json");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("; no limit yet\n"));
}
