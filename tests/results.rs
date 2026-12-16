//! OUT-1b and CHK-8: a build's check results are the overlap check's pairs and share and the share of
//! the catalog's part numbers that reach a published shape.

use brick_part_data::checks::overlap::{self, Overlap, Report};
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

#[test]
fn coverage_is_the_share_of_part_numbers_the_catalog_gives_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001", "file": "3001", "matched": "mapping" },
        { "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" },
        { "number": "3002" },
        { "number": "bb0001" },
    ] });
    write_files(dir.path(), &[("catalog.json", &catalog.to_string())]);
    assert_eq!(
        coverage(&dir.path().join("catalog.json")).unwrap(),
        Coverage {
            percent: 50.0,
            reached: 2,
            parts: 4
        }
    );
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert_eq!(coverage(&dir.path().join("catalog.json")).unwrap().percent, 0.0);
    write_files(dir.path(), &[("catalog.json", r#"{ "colors": [] }"#)]);
    assert!(
        coverage(&dir.path().join("catalog.json"))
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
        ..Report::default()
    };
    overlap::write(&report, dir.path()).unwrap();
    write_files(
        dir.path(),
        &[(
            "catalog.json",
            r#"{ "parts": [ { "number": "3001", "file": "3001" } ] }"#,
        )],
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
        }
    );
}

#[test]
fn refuses_a_build_the_overlap_check_has_not_run_on() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert!(format!("{:#}", results::read(dir.path()).unwrap_err()).contains("overlap.json"));
}
