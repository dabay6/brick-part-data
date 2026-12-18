//! PTP-4: the part each of the catalog's part numbers draws is the one its name ends at in the lookup,
//! or the catalog table's own in a format-1 release; and the numbers two releases draw as different
//! parts are listed.

use std::path::Path;

use brick_part_data::package::drawn::{self, Redrawn};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A format-2 release in `dir`: a number for each way a name can end, one whose name the lookup lacks,
/// one with no name, and one the release before did not have.
fn release(dir: &Path) {
    let catalog = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001", "file": "3001", "matched": "mapping" },
        { "number": "3001pr0001", "file": "3001p01", "matched": "mapping" },
        { "number": "3660", "file": "3660", "matched": "number" },
        { "number": "4150", "file": "4150c07", "matched": "mapping" },
        { "number": "925pr0001", "file": "925p0z", "matched": "mapping" },
        { "number": "gone", "file": "gone", "matched": "mapping" },
        { "number": "new", "file": "3001", "matched": "mapping" },
        { "number": "none" },
    ] });
    let lookup = json!({ "format_version": 2, "version": "2.0.0", "names": {
        "3001": "scg",
        "3001p01": ["p", "3001"],
        "3660": ["r", "3660a", [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], 4],
        "3660a": "s-",
        "4150c07": ["n", "sticker"],
        "925": "s",
        "925p0z": ["p", "925"],
    } });
    write_files(
        dir,
        &[
            ("catalog.json", &catalog.to_string()),
            ("lookup.json", &lookup.to_string()),
        ],
    );
}

#[test]
fn reads_the_part_each_number_draws_through_the_lookup() {
    let dir = tempfile::tempdir().unwrap();
    release(dir.path());
    let drawn = drawn::read(dir.path(), 2).unwrap();
    let expected = [
        ("3001", Some("3001")),
        ("3001pr0001", Some("3001")),
        ("3660", Some("3660a")),
        ("4150", None),
        ("925pr0001", Some("925")),
        ("gone", None),
        ("new", Some("3001")),
        ("none", None),
    ]
    .map(|(number, part)| (number.to_owned(), part.map(str::to_owned)));
    assert_eq!(drawn, expected.into());
}

#[test]
fn lists_the_numbers_a_format_1_release_drew_as_another_part() {
    let dir = tempfile::tempdir().unwrap();
    release(&dir.path().join("now"));
    let before = json!({ "parts": [
        { "number": "3001", "file": "3001" },
        { "number": "3001pr0001", "file": "3001", "print_of": "3001" },
        { "number": "3660" },
        { "number": "4150", "file": "4150" },
        { "number": "925pr0001", "file": "3008", "print_of": "3008" },
        { "number": "gone" },
        { "number": "none" },
        { "number": "removed", "file": "3001" },
    ] });
    write_files(dir.path(), &[("before/catalog.json", &before.to_string())]);
    let previous = drawn::read(&dir.path().join("before"), 1).unwrap();
    let redrawn = drawn::compare(&previous, &drawn::read(&dir.path().join("now"), 2).unwrap());
    let part = |number: &str, previous: Option<&str>, now: Option<&str>| Redrawn {
        number: number.to_owned(),
        previous: previous.map(str::to_owned),
        now: now.map(str::to_owned),
    };
    assert_eq!(
        redrawn,
        [
            part("3660", None, Some("3660a")),
            part("4150", Some("4150"), None),
            part("925pr0001", Some("3008"), Some("925")),
        ]
    );
    drawn::write(&redrawn, dir.path()).unwrap();
    let written: Vec<Redrawn> =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("redrawn.json")).unwrap()).unwrap();
    assert_eq!(written, redrawn);
}

#[test]
fn refuses_a_format_2_release_without_its_lookup() {
    let dir = tempfile::tempdir().unwrap();
    release(dir.path());
    std::fs::remove_file(dir.path().join("lookup.json")).unwrap();
    let error = format!("{:#}", drawn::read(dir.path(), 2).unwrap_err());
    assert!(error.contains("lookup.json"), "{error}");
}
