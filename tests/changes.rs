//! PKG-4, PTP-4 and OUT-9: the change list names the parts added, removed and renamed since the
//! release before, the parts whose outputs changed by content checksum, and the carried renames
//! dropped, and counts the catalog's part numbers that draw another part; a grid's suspect mark alone
//! lists no part as changed; the first release lists nothing.

use std::collections::BTreeMap;
use std::path::Path;

use brick_part_data::checks::results::Checks;
use brick_part_data::package::changes::{self, CatalogChange, Changed};
use brick_part_data::package::index::{Build, GridOutput, Index, IndexPart, OutputFile, Previous};
use brick_part_data::sources::pins::read_pins;
use brick_part_data::tables::renames::{Rename, RenameKind};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn output(sum: &str) -> OutputFile {
    OutputFile {
        file: format!("{sum}.file"),
        sha256: format!("{sum}-of-the-bytes"),
        content_sha256: sum.to_owned(),
    }
}

fn part(name: &str, shape: &str, connections: Option<&str>, grid: &str) -> IndexPart {
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick: true,
        description: String::new(),
        category: String::new(),
        credits: None,
        shape: Some(output(shape)),
        connections: connections.map(output),
        grid: Some(GridOutput {
            file: output(grid),
            suspect: false,
        }),
        missing: BTreeMap::new(),
    }
}

/// This release: 3001 unchanged, 3002 with a new grid, 3003 with connection points it lacked, and
/// 3005 new.
fn index() -> Index {
    Index {
        format_version: 1,
        version: "1.1.0".to_owned(),
        build: Build::of_this_program(),
        sources: read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
        checks: Checks::default(),
        parts: vec![
            part("3001", "s1", Some("c1"), "g1"),
            part("3002", "s2", None, "g2-new"),
            part("3003", "s3", Some("c3"), "g3"),
            part("3005", "s5", None, "g5"),
        ],
    }
}

/// The release before: 4000, now a rename, and 4001, gone, besides the parts this one keeps.
fn previous() -> Previous {
    serde_json::from_value(json!({
        "format_version": 1, "version": "1.0.0", "sources": {},
        "checks": serde_json::to_value(Checks::default()).unwrap(),
        "parts": [
            { "name": "3001", "shape": { "content_sha256": "s1" }, "connections": { "content_sha256": "c1" },
              "grid": { "content_sha256": "g1" } },
            { "name": "3002", "shape": { "content_sha256": "s2" }, "grid": { "content_sha256": "g2" } },
            { "name": "3003", "shape": { "content_sha256": "s3" }, "grid": { "content_sha256": "g3" } },
            { "name": "4000", "shape": { "content_sha256": "s4" } },
            { "name": "4001", "shape": { "content_sha256": "s6" } },
        ]
    }))
    .unwrap()
}

fn rename(name: &str, to: &str) -> Rename {
    Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: to.to_owned(),
        position: [0.0, -8.0, 0.0],
        rotation: [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
        color: None,
    }
}

#[test]
fn lists_parts_added_removed_renamed_and_changed_since_the_release_before() {
    let renames = [rename("3001old", "3001"), rename("4000", "3001")];
    let dropped = [rename("4002", "4003")];
    let changes = changes::compare(Some(&previous()), &index(), &renames, &dropped, 2);
    assert_eq!(changes.previous.as_deref(), Some("1.0.0"));
    assert_eq!(changes.added, ["3005"]);
    assert_eq!(changes.removed, ["4001"]);
    assert_eq!(changes.renamed, [rename("4000", "3001")]);
    assert_eq!(
        changes.changed,
        [
            Changed {
                name: "3002".to_owned(),
                outputs: vec!["grid".to_owned()]
            },
            Changed {
                name: "3003".to_owned(),
                outputs: vec!["connections".to_owned()]
            },
        ]
    );
    assert_eq!(changes.dropped_renames, dropped);
    assert_eq!(
        changes.catalog,
        Some(CatalogChange {
            redrawn: 2,
            listed_in: "run-report.json".to_owned()
        })
    );
}

#[test]
fn lists_no_part_as_changed_for_its_suspect_mark_alone() {
    let mut marked = index();
    for grid in marked.parts.iter_mut().filter_map(|part| part.grid.as_mut()) {
        grid.suspect = true;
    }
    assert_eq!(
        changes::compare(Some(&previous()), &marked, &[], &[], 0),
        changes::compare(Some(&previous()), &index(), &[], &[], 0)
    );
}

#[test]
fn the_first_release_lists_nothing() {
    let changes = changes::compare(None, &index(), &[rename("4000", "3001")], &[], 0);
    assert_eq!(changes, changes::Changes::default());
    let dir = tempfile::tempdir().unwrap();
    changes::write(&changes, dir.path()).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("changes.json")).unwrap()).unwrap();
    assert_eq!(
        written,
        json!({ "previous": null, "added": [], "removed": [], "renamed": [], "changed": [], "dropped_renames": [],
                "catalog": null, "joints": null })
    );
}

#[test]
fn reads_the_renames_the_tables_command_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let report = json!({ "left_out": [ { "name": "9999", "reason": "it places 2 files, not one" } ],
                         "dropped": [ rename("4002", "4003") ] });
    write_files(dir.path(), &[("tables.json", &report.to_string())]);
    assert_eq!(
        changes::read_dropped(&dir.path().join("tables.json")).unwrap(),
        [rename("4002", "4003")]
    );
    write_files(dir.path(), &[("tables.json", "{}")]);
    assert!(changes::read_dropped(&dir.path().join("tables.json")).is_err());
}
