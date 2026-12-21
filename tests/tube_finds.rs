//! TUB-4 and TUB-5 from the command line: the connections command reports a file of `p/` described as a
//! stud tube that neither list covers, a tube file whose Shadow Library file gives a point, and a part
//! that reaches a tube file's coarser copy; and none of them fails it.

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, command, json, ldraw_file, succeeds, write_files};

/// The files of `p/` that are no tube files, by name (TUB-4).
const NOT_TUBES: [&str; 17] = [
    "stud3", "stud3a", "stud4s", "stud4s2", "stud2s", "stud2s2", "stud4o", "stud4od", "stud4oda", "stud16", "stud16a",
    "stud16od", "stud18a", "stud21a", "stud22a", "stud23", "stud23d",
];
/// Names of the kinds TUB-4 leaves out by how they start: groups, joints to a fillet, and partial tubes.
const NOT_TUBES_BY_START: [&str; 7] = [
    "stug4-2x2",
    "stug3-1x3",
    "st4jfil2",
    "3-4stud4",
    "2-4stud4",
    "1-4stud4f1w",
    "1-16stud4",
];
/// The fourteen tube files (TUB-3).
const TUBE_FILES: [&str; 14] = [
    "stud4", "stud4a", "stud4h", "stud4f1n", "stud4f1s", "stud4f1w", "stud4f2n", "stud4f2s", "stud4f2w", "stud4f3n",
    "stud4f3s", "stud4f4n", "stud4f4s", "stud4f5n",
];

/// A library whose `p/` holds every file the two lists cover, each described as a stud tube, with the
/// tube files' coarser copies in `p/8`; one part with a tube; and a Shadow Library whose file for the tube
/// file gives no point, as today's does.
fn sources(dir: &Path) {
    let tube = ldraw_file("Stud Tube Open", "2026-08", "");
    for name in TUBE_FILES.iter().chain(&NOT_TUBES).chain(&NOT_TUBES_BY_START) {
        write_files(dir, &[(&format!("ldraw/p/{name}.dat"), &tube)]);
    }
    write_files(
        dir,
        &[
            ("ldraw/p/8/stud4.dat", &tube),
            ("ldraw/p/8/stud4a.dat", &tube),
            ("ldraw/p/48/stud4.dat", &tube),
            (
                "ldraw/p/stu24.dat",
                &ldraw_file(
                    "~Moved to 8\\stud4",
                    "2026-08",
                    "1 16 0 0 0 1 0 0 0 1 0 0 0 1 8\\stud4.dat\n",
                ),
            ),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            (
                "ldraw/parts/plate.dat",
                &ldraw_file("Plate", "2026-08", "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stud4.dat\n"),
            ),
            // A part may be described as it likes: only files of `p/` are looked at.
            (
                "ldraw/parts/named.dat",
                &ldraw_file("Stud Tube Of A Part's Own", "2026-08", ""),
            ),
            (
                "shadow/p/stud4.dat",
                "0 LDCad shadow info\n0 //!LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4]\n",
            ),
            ("shadow/parts/.keep", ""),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

/// Runs the connections command in `dir`, which must succeed, and gives what it found and what it said.
fn finds(dir: &Path) -> (Value, Vec<String>) {
    let output: Output = command(dir, "4", &CONNECTIONS);
    succeeds(&output);
    let said = String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    (json(&dir.join("out/connections.json"))["tube_finds"].take(), said)
}

#[test]
fn reports_nothing_of_a_library_whose_stud_tubes_the_two_lists_cover() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let (found, said) = finds(dir.path());
    assert_eq!(
        found,
        json!({ "new_files": [], "with_shadow_points": [], "coarse": {} })
    );
    assert_eq!(said, [""; 0]);
}

#[test]
fn reports_a_file_of_p_described_as_a_stud_tube_that_neither_list_covers() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "ldraw/p/stud4f6n.dat",
                &ldraw_file("Stud Tube Open With Fillet 6 Narrow", "2026-08", ""),
            ),
            (
                "ldraw/p/stud30.dat",
                &ldraw_file("Stud Tube Of A New Kind", "2026-08", ""),
            ),
            // Not described as one, and not directly in `p/`: neither is reported.
            ("ldraw/p/stud31.dat", &ldraw_file("Half Stud Tube", "2026-08", "")),
            (
                "ldraw/p/8/stud32.dat",
                &ldraw_file("Stud Tube Drawn Coarser", "2026-08", ""),
            ),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(found["new_files"], json!(["stud30", "stud4f6n"]));
    assert_eq!(found["with_shadow_points"], json!([]));
    assert_eq!(
        said,
        [
            "stud30: a file of p/ described as a stud tube that is on neither list of the converter's: no \
             part gets a tube point from it",
            "stud4f6n: a file of p/ described as a stud tube that is on neither list of the converter's: no \
             part gets a tube point from it",
        ]
    );
}

#[test]
fn reports_a_tube_file_whose_shadow_library_file_gives_a_point() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "shadow/p/stud4.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4]\n",
            ),
            // Only clears and gives nothing; and one that is no tube file.
            ("shadow/p/stud4a.dat", "0 !LDCAD SNAP_CLEAR\n"),
            ("shadow/p/stud3.dat", "0 !LDCAD SNAP_CYL [gender=F]\n"),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(found["with_shadow_points"], json!(["stud4"]));
    assert_eq!(found["new_files"], json!([]));
    assert_eq!(
        said,
        [
            "stud4: the Shadow Library has come to give this tube file a point of its own: a part that uses it \
          gets that point and the tube point"
        ]
    );
    // The part still gets both, and the build goes on.
    let plate = json(&dir.path().join("out/connections/plate.json"));
    let kinds: Vec<&str> = plate["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|point| point["type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["cyl", "tube"]);
}

#[test]
fn reports_a_part_that_reaches_a_tube_files_coarser_copy() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "ldraw/parts/coarse.dat",
                &ldraw_file(
                    "Coarse",
                    "2026-08",
                    "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 8\\stud4a.dat\n1 16 0 4 0 1 0 0 0 -1 0 0 0 1 48\\stud4.dat\n",
                ),
            ),
            // By the old name that stands for the coarser copy, and through a part that does.
            (
                "ldraw/parts/moved.dat",
                &ldraw_file("Moved", "2026-08", "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stu24.dat\n"),
            ),
            (
                "ldraw/parts/holds.dat",
                &ldraw_file("Holds", "2026-08", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 moved.dat\n"),
            ),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(
        found["coarse"],
        json!({ "coarse": ["48/stud4", "8/stud4a"], "holds": ["8/stud4"], "moved": ["8/stud4"] })
    );
    assert_eq!(
        said,
        [
            "coarse: reaches 48/stud4, 8/stud4a, a tube file drawn coarser or finer, which gives no tube point",
            "holds: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point",
            "moved: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point",
        ]
    );
    // None has a tube point, so none has a file.
    let list = json(&dir.path().join("out/connections.json"));
    for part in list["parts"].as_array().unwrap() {
        if part["name"] != "plate" {
            assert!(part.get("connections").is_none(), "{part}");
        }
    }
}
