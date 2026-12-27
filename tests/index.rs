//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8, OUT-9, KND-4 and PKG-3: the index gives the format version, what built
//! it, and every part from the three lists, with whether a parts picker offers it, its credits, its
//! files and their checksums, whether its grid is suspect, and why it lacks any; a later build reads
//! an earlier index's lasting fields whatever else it holds, and takes only the version that follows it.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::results::{Checks, Coverage};
use brick_part_data::package::index::{self, FORMAT_VERSION, OutputFile};
use brick_part_data::package::version::Version;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{json, pins, write_files};

fn output(file: &str, sum: &str) -> Value {
    json!({ "file": file, "sha256": format!("{sum}-file"), "content_sha256": sum, "points": 4 })
}

/// The three lists of a build of 3001, which has every output, and 3002, which has a shape only.
fn lists(dir: &Path, grids: &Value) {
    let shapes = json!({ "parts": [
        { "name": "3002", "kind": "plain", "pick": false, "description": "Brick  2 x  3", "category": "Brick",
          "shape": { "file": "shapes/3002.glb", "sha256": "s2-file", "content_sha256": "s2", "step": 0.015_625,
                     "credits": { "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] } } },
        { "name": "3001", "kind": "assembly", "description": "Brick  2 x  4", "category": "Brick",
          "shape": { "file": "shapes/3001.glb", "sha256": "s1-file", "content_sha256": "s1",
                     "credits": { "CC BY 4.0": ["Alice"] } } },
    ] });
    let connections = json!({ "parts": [
        { "name": "3001", "connections": output("connections/3001.json", "c1") },
        { "name": "3002", "missing": "the Shadow Library gives it no connection points" },
    ] });
    for (name, list) in [
        ("shapes.json", shapes),
        ("connections.json", connections),
        ("grids.json", grids.clone()),
    ] {
        write_files(dir, &[(name, &list.to_string())]);
    }
}

fn checks() -> Checks {
    Checks {
        coverage: Coverage {
            percent: 50.0,
            reached: 1,
            parts: 2,
        },
        ..Checks::default()
    }
}

fn grids() -> Value {
    json!({ "parts": [
        { "name": "3001", "grid": output("grids/3001.grid", "g1") },
        { "name": "3002", "missing": "its grid has no solid cube" },
    ] })
}

#[test]
fn lists_every_part_with_its_files_credits_and_what_it_lacks() {
    let dir = tempfile::tempdir().unwrap();
    lists(dir.path(), &grids());
    let index = index::build(dir.path(), Version::parse("1.0.0").unwrap(), &pins(), checks()).unwrap();
    assert_eq!(index.format_version, FORMAT_VERSION);
    assert_eq!(index.version, "1.0.0");
    assert_eq!(index.sources, pins());
    let names: Vec<&str> = index.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(names, ["3001", "3002"]);
    index::write(&index, dir.path()).unwrap();
    let written = json(&dir.path().join("index.json"));
    assert_eq!(
        written["parts"][0],
        json!({ "name": "3001", "kind": "assembly", "pick": true, "description": "Brick  2 x  4",
                "category": "Brick", "credits": { "CC BY 4.0": ["Alice"] },
                "shape": { "file": "shapes/3001.glb", "sha256": "s1-file", "content_sha256": "s1" },
                "connections": { "file": "connections/3001.json", "sha256": "c1-file", "content_sha256": "c1" },
                "grid": { "file": "grids/3001.grid", "sha256": "g1-file", "content_sha256": "g1",
                          "suspect": false } })
    );
    assert!(written["parts"][1].get("grid").is_none());
    assert_eq!(written["parts"][1]["pick"], false);
    assert_eq!(
        written["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points",
                "grid": "its grid has no solid cube" })
    );
    assert_eq!(
        written["parts"][1]["credits"],
        json!({ "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] })
    );
    assert_eq!(written["format_version"], 2);
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
    assert_eq!(
        written["checks"],
        json!({ "overlap": { "percent": 0.0, "checked": 0, "overlapping": [] },
                "coverage": { "percent": 50.0, "reached": 1, "parts": 2 } })
    );
    let previous = index::read_previous(&dir.path().join("index.json")).unwrap();
    assert_eq!(previous.checks, checks());
}

#[test]
fn marks_every_grid_as_suspect_or_not_as_the_grids_list_has_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut thin = output("grids/3002.grid", "g2");
    thin["suspect"] = true.into();
    let grids = json!({ "parts": [
        { "name": "3001", "grid": output("grids/3001.grid", "g1") },
        { "name": "3002", "grid": thin },
    ] });
    lists(dir.path(), &grids);
    let index = index::build(dir.path(), Version::parse("1.0.1").unwrap(), &pins(), checks()).unwrap();
    index::write(&index, dir.path()).unwrap();
    let written = json(&dir.path().join("index.json"));
    assert_eq!(written["format_version"], 2);
    assert_eq!(written["parts"][0]["grid"]["suspect"], false);
    assert_eq!(
        written["parts"][1]["grid"],
        json!({ "file": "grids/3002.grid", "sha256": "g2-file", "content_sha256": "g2", "suspect": true })
    );
}

#[test]
fn records_the_commit_and_toolchain_the_program_was_built_from() {
    let build = index::Build::of_this_program();
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert_eq!(
        build.commit.as_deref(),
        Some(String::from_utf8_lossy(&head.stdout).trim())
    );
    assert!(build.dirty.is_some());
    let pinned = include_str!("../rust-toolchain.toml")
        .lines()
        .find_map(|line| line.strip_prefix("channel = \"")?.strip_suffix('"'))
        .unwrap();
    assert!(build.toolchain.unwrap().starts_with(&format!("rustc {pinned} ")));
}

#[test]
fn records_whether_the_working_tree_has_uncommitted_changes() {
    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert_eq!(
        index::Build::of_this_program().dirty,
        Some(!status.stdout.is_empty()),
        "a change outside src/ must reach the build's record too"
    );
}

#[test]
fn refuses_lists_that_do_not_hold_the_same_parts() {
    let dir = tempfile::tempdir().unwrap();
    let version = Version::parse("1.0.0").unwrap();
    lists(
        dir.path(),
        &json!({ "parts": [ { "name": "3001", "missing": "none" } ] }),
    );
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "3002 is in shapes.json but not in grids.json");
    let mut more = grids();
    more["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "name": "3003", "missing": "none" }));
    lists(dir.path(), &more);
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "3003 is in grids.json but not in shapes.json");
    let mut twice = grids();
    twice["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "name": "3001", "missing": "none" }));
    lists(dir.path(), &twice);
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "grids.json lists 3001 twice");
}

#[test]
fn reads_the_lasting_fields_of_an_earlier_index_whatever_else_it_holds() {
    let dir = tempfile::tempdir().unwrap();
    let mut earlier = serde_json::to_value(pins()).unwrap();
    let checks = json!({ "overlap": { "percent": 1.0, "checked": 100,
                                       "overlapping": [ { "model": "m.mpd", "parts": ["3001", "3003"], "pairs": 1 } ] },
                         "coverage": { "percent": 50.0, "reached": 1, "parts": 2 } });
    let index = json!({ "format_version": 1, "version": "1.2.0", "sources": earlier.clone(), "added_later": true,
                        "checks": checks,
                        "parts": [ { "name": "3001", "shape": { "file": "a.glb", "content_sha256": "s1", "new": 1 },
                                     "grid": { "content_sha256": "g1", "suspect": true } } ] });
    write_files(dir.path(), &[("index.json", &index.to_string())]);
    let previous = index::read_previous(&dir.path().join("index.json")).unwrap();
    assert_eq!(previous.version, "1.2.0");
    assert_eq!(previous.parts[0].shape.as_deref(), Some("s1"));
    assert_eq!(previous.parts[0].connections, None);
    assert_eq!(previous.parts[0].grid.as_deref(), Some("g1"));
    assert_eq!(previous.checks.overlap.overlapping[0].parts, ["3001", "3003"]);
    assert_eq!(previous.checks.coverage.reached, 1);
    assert_eq!(previous.checks.no_shape, None, "a release before the count has none");
    assert!(!previous.sources_differ(&pins()).unwrap());
    earlier["rebrickable"]["version"] = "2027-01-01".into();
    let changed = index::Previous {
        sources: earlier,
        ..previous
    };
    assert!(changed.sources_differ(&pins()).unwrap());
    write_files(dir.path(), &[("index.json", r#"{ "version": "1.2.0", "parts": [] }"#)]);
    assert!(index::read_previous(&dir.path().join("index.json")).is_err());
}

/// The index of release `version`, built from the pins the tests use, as a later build reads it.
fn earlier(version: &str) -> index::Previous {
    index::Previous {
        format_version: FORMAT_VERSION,
        version: version.to_owned(),
        sources: serde_json::to_value(pins()).unwrap(),
        checks: checks(),
        parts: Vec::new(),
    }
}

#[test]
fn a_release_version_follows_the_release_before_it() {
    let (first, patch, minor) = (
        format!("{FORMAT_VERSION}.0.0"),
        format!("{FORMAT_VERSION}.0.1"),
        format!("{FORMAT_VERSION}.1.0"),
    );
    let pins = pins();
    let accepted = |version: &str, previous: Option<&index::Previous>| {
        index::release_version(version, &pins, previous).map(|version| version.to_string())
    };
    assert_eq!(accepted(&first, None).unwrap(), first);

    let same = earlier(&first);
    assert_eq!(accepted(&patch, Some(&same)).unwrap(), patch);
    assert!(
        accepted(&minor, Some(&same)).is_err(),
        "the pins are the same, so only PATCH goes up"
    );

    let changed = index::Previous {
        sources: json!({}),
        ..same
    };
    assert_eq!(accepted(&minor, Some(&changed)).unwrap(), minor);

    let unreadable = accepted(&patch, Some(&earlier("2.0"))).unwrap_err().to_string();
    assert_eq!(unreadable, "`2.0` is not a version MAJOR.MINOR.PATCH in digits");
}

#[test]
fn an_output_file_keeps_its_path_and_both_checksums() {
    let file: OutputFile = serde_json::from_value(output("grids/3001.grid", "g1")).unwrap();
    assert_eq!(file.file, "grids/3001.grid");
    assert_eq!(file.sha256, "g1-file");
    assert_eq!(file.content_sha256, "g1");
}
