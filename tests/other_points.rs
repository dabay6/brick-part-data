//! TCK-4: the run report counts the parts whose points other than tube points are not those of the release
//! before, in content or in order, and names the first 50.

use std::path::Path;

use brick_part_data::checks::report::{OtherPoints, other_points};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests run no command and write no zip archive")]
mod common;
use common::write_files;

fn point(kind: &str, x: i32) -> Value {
    json!({ "type": kind, "position": [x, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} })
}

/// A release's folder, or a build's: its index, and the connection file of each part given points.
fn release(dir: &Path, parts: &[(&str, Option<Vec<Value>>)]) {
    let mut listed = Vec::new();
    for (name, points) in parts {
        let file = format!("connections/{name}.json");
        if let Some(points) = points {
            let text = json!({ "format_version": 2, "points": points }).to_string();
            write_files(dir, &[(&file, &text)]);
            listed.push(json!({ "name": name, "connections": { "file": file } }));
        } else {
            listed.push(json!({ "name": name, "missing": { "connections": "none" } }));
        }
    }
    let index = json!({ "format_version": 2, "version": "2.0.1", "parts": listed });
    write_files(dir, &[("index.json", &index.to_string())]);
}

#[test]
fn counts_a_part_whose_other_points_changed_moved_came_or_went() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    let (a, b) = (point("cyl", 0), point("cyl", 20));
    release(
        &before,
        &[
            ("changed", Some(vec![a.clone(), b.clone()])),
            ("lost", Some(vec![a.clone()])),
            ("moved", Some(vec![a.clone(), b.clone()])),
            ("neither", None),
            ("same", Some(vec![a.clone(), b.clone()])),
            ("tubes-gone", Some(vec![a.clone(), point("tube", 0)])),
        ],
    );
    release(
        &build,
        &[
            ("changed", Some(vec![a.clone(), point("cyl", 21)])),
            ("gained", Some(vec![point("tube", 0), a.clone()])),
            ("lost", None),
            ("moved", Some(vec![b.clone(), a.clone(), point("tube", 0)])),
            ("neither", None),
            // The same points in the same order, with tube points after them and among them.
            (
                "same",
                Some(vec![a.clone(), point("tube", 0), b.clone(), point("tube", 20)]),
            ),
            ("tubes-gone", Some(vec![a.clone()])),
            // A file gained with tube points only is the tubes' doing (GTH-8).
            ("tubes-only", Some(vec![point("tube", 0), point("tube", 20)])),
        ],
    );
    assert_eq!(
        other_points(&build, &before).unwrap(),
        OtherPoints {
            parts: 4,
            first: ["changed", "gained", "lost", "moved"].map(str::to_owned).to_vec(),
        }
    );
    assert_eq!(other_points(&build, &build).unwrap(), OtherPoints::default());
}

#[test]
fn names_the_first_fifty_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    let names: Vec<String> = (0..60).map(|n| format!("30{n:02}")).collect();
    let with: Vec<(&str, Option<Vec<Value>>)> = names
        .iter()
        .map(|name| (name.as_str(), Some(vec![point("cyl", 0)])))
        .collect();
    let without: Vec<(&str, Option<Vec<Value>>)> = names.iter().map(|name| (name.as_str(), None)).collect();
    release(&before, &with);
    release(&build, &without);
    let other = other_points(&build, &before).unwrap();
    assert_eq!(other.parts, 60);
    assert_eq!(other.first, names[..50]);
}

#[test]
fn fails_when_a_connection_file_an_index_names_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    release(&before, &[("3001", Some(vec![point("cyl", 0)]))]);
    release(&build, &[("3001", Some(vec![point("cyl", 0)]))]);
    std::fs::remove_file(before.join("connections/3001.json")).unwrap();
    let error = format!("{:#}", other_points(&build, &before).unwrap_err());
    assert!(error.contains("before/connections/3001.json"), "{error}");
}
