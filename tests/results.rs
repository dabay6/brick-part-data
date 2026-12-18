//! OUT-1b and CHK-8: a build's check results are the overlap check's pairs and share and the share of
//! the catalog's part numbers whose name draws a part, and the set models' names with no shape
//! (CHK-12).

use brick_part_data::checks::overlap::{self, NoShape, Overlap, Report};
use brick_part_data::checks::results::{self, Checks, Coverage, OverlapResult, coverage};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}

/// Where the names end: 3001 drawn as itself, 3001old as 3001, and 3001d01, a sticker, as nothing.
fn names() -> serde_json::Value {
    json!({ "names": {
        "3001": { "end": "exact" },
        "3001old": { "end": "renamed", "part": "3001", "position": [0.0, 0.0, 0.0],
                     "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
        "3001d01": { "end": "no_shape", "reason": "sticker" },
    } })
}

#[test]
fn coverage_is_the_share_of_part_numbers_whose_name_draws_a_part() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001", "file": "3001", "matched": "mapping" },
        { "number": "3001pr0001", "file": "3001old", "matched": "mapping" },
        { "number": "3002" },
        { "number": "bb0001", "file": "3001d01", "matched": "mapping" },
    ] });
    write_files(
        dir.path(),
        &[
            ("catalog.json", &catalog.to_string()),
            ("names.json", &names().to_string()),
        ],
    );
    assert_eq!(
        coverage(dir.path()).unwrap(),
        Coverage {
            percent: 50.0,
            reached: 2,
            parts: 4
        }
    );
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert_eq!(coverage(dir.path()).unwrap().percent, 0.0);
    write_files(dir.path(), &[("catalog.json", r#"{ "colors": [] }"#)]);
    assert!(
        coverage(dir.path())
            .unwrap_err()
            .to_string()
            .ends_with("has no list of parts")
    );
}

#[test]
fn reads_what_the_overlap_check_and_the_tables_command_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let report = Report {
        percent: 25.0,
        checked: 4,
        overlapping: vec![overlap("10030-1.mpd", "3001", "3003")],
        limit: Some(1.1),
        no_shape: [("sticker".to_owned(), NoShape { names: 1, placed: 2 })].into(),
        ..Report::default()
    };
    overlap::write(&report, dir.path()).unwrap();
    write_files(
        dir.path(),
        &[
            (
                "catalog.json",
                r#"{ "parts": [ { "number": "3001", "file": "3001" } ] }"#,
            ),
            ("names.json", &names().to_string()),
        ],
    );
    assert_eq!(
        results::read(dir.path()).unwrap(),
        Checks {
            overlap: OverlapResult {
                percent: 25.0,
                checked: 4,
                overlapping: vec![overlap("10030-1.mpd", "3001", "3003")],
            },
            coverage: Coverage {
                percent: 100.0,
                reached: 1,
                parts: 1
            },
            no_shape: Some([("sticker".to_owned(), NoShape { names: 1, placed: 2 })].into()),
        }
    );
}

#[test]
fn refuses_a_build_the_overlap_check_has_not_run_on() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert!(format!("{:#}", results::read(dir.path()).unwrap_err()).contains("overlap.json"));
}
