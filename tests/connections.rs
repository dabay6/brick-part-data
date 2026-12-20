//! OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, PNT-4 and RUN-2: the connections command writes every part's points
//! in a folder of their own, each identical point once, and lists every part with its file, its
//! checks, or why it has none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// An LDraw library and a Shadow Library in `dir`, and a pins file whose Shadow Library covers
/// LDraw's update 2026-08.
fn sources(dir: &Path) {
    let part = |description: &str, update: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE {update}\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    let brick = format!("1 16 0 0 0 {IDENTITY} s/brick.dat\n1 16 0 0 0 {IDENTITY} box.dat\n");
    let sockets = "0 !LDCAD SNAP_CYL [gender=F] [secs=R 6 20] [pos=0 24 0] [grid=C 2 1 20 0]\n";
    write_files(
        dir,
        &[
            ("ldraw/parts/3003.dat", &part("Brick  2 x  2", "2026-08", &brick)),
            ("ldraw/parts/3004.dat", &part("Brick  1 x  2", "2026-10", &brick)),
            ("ldraw/parts/3005.dat", &part("Brick  1 x  1", "2026-08", &brick)),
            ("ldraw/parts/3006.dat", &part("Brick  1 x  1 Plain", "2026-08", &brick)),
            ("ldraw/parts/3007.dat", &part("Brick  2 x  8", "2026-08", &brick)),
            ("ldraw/parts/s/brick.dat", &part("~Brick", "2026-08", "")),
            (
                "ldraw/p/box.dat",
                &part(
                    "Box",
                    "2026-08",
                    "4 16 -20 0 -20 20 0 -20 20 0 20 -20 0 20\n4 16 -20 24 -20 20 24 -20 20 24 20 -20 24 20\n",
                ),
            ),
            ("shadow/parts/s/brick.dat", sockets),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_INCL [ref=s\\brick.dat]\n"),
            ("shadow/parts/3004.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
            ("shadow/parts/3005.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 -30 0]\n"),
            ("shadow/parts/3006.dat", "0 !LDCAD SNAP_CLEAR\n"),
            ("shadow/parts/3007.dat", "0 !LDCAD SNAP_CYL [pos=0 0]\n"),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    let pins = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap();
    let mut pins: Value = serde_json::from_str(&pins).unwrap();
    pins["shadow"]["covers"] = "2026-08".into();
    fs::write(dir.join("pins.json"), pins.to_string()).unwrap();
}

fn run(dir: &Path, out: &str, threads: &str, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["connections", "--ldraw", &path("ldraw"), "--shadow", &path("shadow")])
        .args([
            "--pins",
            &path("pins.json"),
            "--by-hand",
            &path("by-hand"),
            "--out",
            &path(out),
        ])
        .args(extra)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("connections.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

#[test]
fn writes_each_parts_points_once_in_their_own_folder_and_lists_every_part() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), "out", "4", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0 parts given points by hand: 0 stale; 0 lost and 0 no longer needed\n\
         3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "3007: no connection points: reading the Shadow Library's 3007.dat: line 1: `pos` needs 3 numbers, `0 0` has 2"
        ]
    );

    let out = dir.path().join("out");
    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|part| part["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3003", "3004", "3005", "3006", "3007"]);

    // The sockets come twice, through the LDraw reference and the include, and are written once.
    let brick = &part(&parts, "3003")["connections"];
    assert_eq!(brick["file"], "connections/3003.json");
    assert_eq!(brick["points"], 2);
    let text = fs::read(out.join("connections/3003.json")).unwrap();
    assert_eq!(brick["sha256"], brick_part_data::sources::pins::sha256_bytes(&text));
    let file: Value = serde_json::from_slice(&text).unwrap();
    assert_eq!(
        file["points"][0],
        serde_json::json!({
            "type": "cyl",
            "position": [-10.0, 24.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            "values": { "gender": "F", "secs": "R 6 20" },
        })
    );
    assert!(brick.get("off_part").is_none() && brick.get("updated_after_shadow").is_none());

    assert_eq!(part(&parts, "3004")["connections"]["updated_after_shadow"], "2026-10");
    // 3005's own point comes after the two sockets it inherits.
    assert_eq!(
        part(&parts, "3005")["connections"]["off_part"],
        serde_json::json!([{ "point": 2, "reason": "outside the part's bounding box grown by 1 LDU" }])
    );
    assert_eq!(
        part(&parts, "3006")["missing"],
        "the Shadow Library gives it no connection points"
    );
    assert!(part(&parts, "3006").get("connections").is_none());

    let mut files: Vec<String> = fs::read_dir(out.join("connections"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(
        files,
        ["3003.json", "3004.json", "3005.json"],
        "the folder holds only point files"
    );
}

#[test]
fn adds_the_points_placed_by_hand_and_lists_what_became_of_them() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let finger = serde_json::json!({
        "type": "fgr", "position": [20.0, 12.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        "values": { "genderofs": "M", "mirror": "cor", "seq": "8" },
    });
    let entry = |part: &str| serde_json::json!({ "part": part, "note": "Measured.", "points": [finger] });
    let points = serde_json::json!({ "parts": [entry("3006"), entry("3999")], "without": [] });
    // 3999 is gone from the library, and 3006 changed since its files were recorded.
    let recorded = r#"{ "3006": { "3006.dat": "0" }, "3999": { "3999.dat": "0" } }"#;
    write_files(
        dir.path(),
        &[
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/sources.json", recorded),
        ],
    );
    // Naming another part does not make 3006 one the build does not convert.
    for extra in [&["--part", "3005"][..], &[]] {
        let output = run(dir.path(), "out", "2", extra);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("1 parts given points by hand: 1 stale; 1 lost and 0 no longer needed\n"),
            "{stdout}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("3006: points placed by hand, stale: files changed since: 3006.dat\n"),
            "{stderr}"
        );
        assert!(
            stderr.contains("3999: points placed by hand, lost: not converted, and files changed since: 3999.dat\n"),
            "{stderr}"
        );
    }
    let out = dir.path().join("out");
    let list: Value = serde_json::from_str(&fs::read_to_string(out.join("connections.json")).unwrap()).unwrap();
    assert_eq!(
        list["by_hand"],
        serde_json::json!({ "given": ["3006"], "stale": { "3006": ["3006.dat"] },
                            "lost": { "3999": ["3999.dat"] }, "unneeded": {} })
    );
    let file: Value = serde_json::from_str(&fs::read_to_string(out.join("connections/3006.json")).unwrap()).unwrap();
    assert_eq!(file["points"].as_array().unwrap().len(), 1);
    assert_eq!(file["points"][0]["added"], true);
}

#[test]
fn converts_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), "out", "1", &["--part", "3004"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&dir.path().join("out"));
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["name"], "3004");
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        assert!(run(dir.path(), out, threads, &[]).status.success());
    }
    let checksums = |out: &str| {
        list(&dir.path().join(out))
            .iter()
            .map(|part| part["connections"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
    assert!(checksums("first")[0].is_string());
}
