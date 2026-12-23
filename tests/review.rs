//! CHK-9, CHK-13, RUN-5 and TUB-5: the review page is one HTML file holding each sampled part's shape,
//! connection points and grid, the own shape of a print that does not sit on its plain part, the
//! color table, each sampled joint with both its parts' shapes and its poses (VER-4), the files the draft
//! release must hold, what the build found that its rules for tubes do not cover, and the viewer, with all
//! text from the sources escaped.

use std::fs;
use std::io::Read;
use std::path::Path;

use brick_part_data::checks::joints::{Drawn, Pose};
use brick_part_data::checks::review::{self, REVIEW_FILE, base64, gzip, page, script_json};
use brick_part_data::checks::sample::Sampled;
use flate2::read::GzDecoder;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A build of two parts: 3001 with a shape, connection points and a grid, and 3002, whose description
/// holds markup, with a shape only; and of two prints that do not sit on 3001,
/// one apart from it and with no shape of its own. Its rules for tubes cover all it found.
fn build(dir: &Path) {
    let index = json!({ "parts": [
        { "name": "3001", "description": "Brick  2 x  4", "category": "Brick",
          "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
          "grid": { "file": "grids/3001.grid" } },
        { "name": "3002", "description": "Brick </script><b>&", "category": "Brick",
          "shape": { "file": "shapes/3002.glb" },
          "missing": { "grid": "its grid has no solid cube" } },
    ] });
    let points = json!({ "points": [
        { "type": "cyl", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
          "values": { "gender": "M" } },
    ] });
    let colors = json!({ "colors": [ { "code": 4, "name": "Red", "value": "#B40000", "edge": "#333333",
                                       "alpha": 255, "finish": "solid" } ] });
    let outliers = json!({ "compared": 1, "unresolved": {}, "turns": [], "unused_turns": {}, "outliers": [
        { "print": "3001p01", "plain": "3001", "beyond": 12.25, "apart": false, "description": "Brick with Pattern",
          "category": "Brick", "shape": "prints/shapes/3001p01.glb", "missing": null },
        { "print": "3001p02", "plain": "3001", "beyond": 2.0, "apart": true, "description": "Brick with Pattern",
          "category": "Brick", "shape": null, "missing": "it has no triangles" },
    ] });
    write_files(
        dir,
        &[
            ("prints.json", &outliers.to_string()),
            ("prints/shapes/3001p01.glb", "glTF3"),
            ("index.json", &index.to_string()),
            ("colors.json", &colors.to_string()),
            ("shapes/3001.glb", "glTF"),
            ("shapes/3002.glb", "glTF2"),
            ("connections/3001.json", &points.to_string()),
            (
                "connections.json",
                r#"{ "parts": [], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } }"#,
            ),
            ("grids/3001.grid", "cubes"),
            ("SHA256SUMS", "5e1f  part-data-1.0.0.zip\n"),
        ],
    );
}

fn sampled(name: &str, why: &str) -> Sampled {
    Sampled {
        name: name.to_owned(),
        why: vec![why.to_owned()],
    }
}

/// The JSON a page holds.
fn data(page: &str) -> Value {
    let (_, rest) = page
        .split_once("<script type=\"application/json\" id=\"data\">")
        .unwrap();
    let (json, _) = rest.split_once("</script>").unwrap();
    serde_json::from_str(json).unwrap()
}

#[test]
fn writes_each_sampled_part_with_its_files_and_the_colors() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let sample = [
        sampled("3001", "picked at random"),
        sampled("3002", "its grid is suspect"),
    ];
    let path = review::write(dir.path(), "1.0.0", &sample, &[], "viewer();", dir.path()).unwrap();
    assert_eq!(path, dir.path().join(REVIEW_FILE));
    let page = fs::read_to_string(&path).unwrap();
    assert!(page.starts_with("<!DOCTYPE html>\n"));
    assert!(page.contains("<script>\nviewer();\n</script>"));
    let data = data(&page);
    assert_eq!(data["version"], "1.0.0");
    assert_eq!(
        data["assets"],
        json!([
            { "name": "part-data-1.0.0.zip", "sha256": "5e1f" },
            { "name": "SHA256SUMS", "sha256": null },
            { "name": "run-report.json", "sha256": null },
            { "name": "review.html", "sha256": null },
        ])
    );
    assert_eq!(data["colors"][0]["code"], 4);
    assert_eq!(
        data["parts"][0],
        json!({ "name": "3001", "description": "Brick  2 x  4", "category": "Brick",
                "why": ["picked at random"], "missing": {},
                "shape": base64(&gzip(b"glTF")), "grid": base64(&gzip(b"cubes")),
                "points": [ { "type": "cyl", "position": [0.0, 0.0, 0.0],
                              "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                              "values": { "gender": "M" } } ] })
    );
    assert_eq!(data["parts"][1]["points"], Value::Null);
    assert_eq!(data["parts"][1]["grid"], Value::Null);
    assert_eq!(data["parts"][1]["missing"]["grid"], "its grid has no solid cube");
}

#[test]
fn carries_what_the_build_found_that_its_rules_for_tubes_do_not_cover() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let write = || review::write(dir.path(), "1.0.0", &[], &[], "viewer();", dir.path());
    let nothing = json!({ "new_files": [], "with_shadow_points": [], "coarse": {} });
    assert_eq!(
        data(&fs::read_to_string(write().unwrap()).unwrap())["tube_finds"],
        nothing
    );
    let finds = json!({ "new_files": ["stud4f6n"], "with_shadow_points": ["stud4"],
                        "coarse": { "3001": ["8/stud4"] } });
    let list = json!({ "parts": [], "tube_finds": finds });
    write_files(dir.path(), &[("connections.json", &list.to_string())]);
    assert_eq!(
        data(&fs::read_to_string(write().unwrap()).unwrap())["tube_finds"],
        finds
    );
    fs::remove_file(dir.path().join("connections.json")).unwrap();
    let error = format!("{:#}", write().unwrap_err());
    assert!(error.contains("connections.json"), "{error}");
}

#[test]
fn shows_a_print_that_does_not_sit_on_its_plain_part_with_its_own_shape() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[sampled("3001p01", "a print")],
        &[],
        "",
        dir.path(),
    )
    .unwrap();
    let why = "it is drawn as its plain part, 3001, which it reaches 12.2 LDU beyond";
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["parts"][0],
        json!({ "name": "3001p01", "description": "Brick with Pattern", "category": "Brick", "why": ["a print"],
                "missing": { "connections": why, "grid": why },
                "shape": base64(&gzip(b"glTF3")), "points": null, "grid": null })
    );
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[sampled("3001p02", "a print")],
        &[],
        "",
        dir.path(),
    )
    .unwrap();
    let why = "it is drawn as its plain part, 3001, which it reaches 2.0 LDU beyond and lies apart from";
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["parts"][0]["missing"],
        json!({ "connections": why, "grid": why, "shape": "it has no triangles" })
    );
}

#[test]
fn writes_each_sampled_joint_with_its_poses_and_each_shape_once() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let joint = |second: &str| Drawn {
        parts: ["3001".to_owned(), second.to_owned()],
        about: "Free: same: 0 to 90.".to_owned(),
        why: "picked at random".to_owned(),
        poses: vec![Pose {
            label: "same, 0°".to_owned(),
            position: [0.0, 1.0, 0.0],
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }],
        see_through: second == "3001",
    };
    let path = review::write(
        dir.path(),
        "1.0.0",
        &[],
        &[joint("3002"), joint("3001")],
        "",
        dir.path(),
    )
    .unwrap();
    let data = data(&fs::read_to_string(path).unwrap());
    assert_eq!(
        data["joints"][0],
        json!({ "parts": ["3001", "3002"], "about": "Free: same: 0 to 90.", "why": "picked at random",
                  "poses": [ { "label": "same, 0°", "position": [0.0, 1.0, 0.0],
                               "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } ] })
    );
    assert_eq!(data["joints"][1]["see_through"], true);
    assert_eq!(
        data["joint_shapes"],
        json!({ "3001": base64(&gzip(b"glTF")), "3002": base64(&gzip(b"glTF2")) }),
        "each shape once, however many joints draw it"
    );
    let error = review::write(dir.path(), "1.0.0", &[], &[joint("3001p02")], "", dir.path()).unwrap_err();
    assert_eq!(error.to_string(), "3001p02 is in a sampled joint, but has no shape");
}

#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let path = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap();
    let page = fs::read_to_string(path).unwrap();
    assert!(page.contains(r#""description":"Brick \u003c/script\u003e\u003cb\u003e\u0026""#));
    assert!(!page.contains("</script><b>"));
    assert_eq!(data(&page)["parts"][0]["description"], "Brick </script><b>&");
    assert_eq!(script_json("\"a\u{2028}b\u{2029}\""), r#""a\u2028b\u2029""#);
}

#[test]
fn refuses_a_part_in_neither_the_index_nor_the_report_on_the_prints() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let error = review::write(dir.path(), "1.0.0", &[sampled("9999", "")], &[], "", dir.path()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the sampled part 9999 is in neither the index nor the report on the prints"
    );
}

#[test]
fn refuses_a_connections_file_with_no_points() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(dir.path(), &[("connections/3001.json", "[]")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3001", "")], &[], "", dir.path()).unwrap_err();
    assert_eq!(error.to_string(), "connections/3001.json holds no points");
}

#[test]
fn refuses_a_color_table_with_no_colors() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(dir.path(), &[("colors.json", "[]")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap_err();
    assert_eq!(error.to_string(), "colors.json holds no colors");
}

#[test]
fn refuses_a_sums_file_that_is_not_checksums_and_names() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(dir.path(), &[("SHA256SUMS", "nonsense\n")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], &[], "", dir.path()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "SHA256SUMS holds a line that is not a checksum and a name: nonsense"
    );
}

#[test]
fn refuses_a_viewer_that_could_end_its_script_early() {
    for viewer in ["a = '</SCRIPT>';", "a = '<!--';"] {
        assert!(page("{}", viewer).is_err(), "{viewer}");
    }
    assert!(page("{}", "a = '<\\/script>';").is_ok());
}

#[test]
fn gzips_what_gunzip_gives_back() {
    let bytes: Vec<u8> = (0..10_000_u32).map(|at| u8::try_from(at % 7).unwrap()).collect();
    let packed = gzip(&bytes);
    assert!(packed.len() < bytes.len() / 10);
    let mut unpacked = Vec::new();
    GzDecoder::new(packed.as_slice()).read_to_end(&mut unpacked).unwrap();
    assert_eq!(unpacked, bytes);
}

#[test]
fn writes_base64_with_padding() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (b"fo", "Zm8="),
        (b"foo", "Zm9v"),
        (b"foobar", "Zm9vYmFy"),
        (&[0xfb, 0xff], "+/8="),
    ] {
        assert_eq!(base64(bytes), text);
    }
}
