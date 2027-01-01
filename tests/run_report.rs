//! RUN-3, PTP-4, CHK-12 to CHK-14, TCK-3, TRL-5, FND-8: the run report gives the sources, the counts, every
//! failed part, what each check found against the release before, what became of the tubes, the largest
//! files, how much the release grew, and how the run went.

use std::path::{Path, PathBuf};

use brick_part_data::checks::overlap::{self, NoShape, Report};
use brick_part_data::checks::report::{
    self, Before, Failed, Largest, NewParts, OffPoint, Run, Sizes, Tubes, peak_memory, processor,
};
use brick_part_data::checks::sample::Candidates;
use brick_part_data::package::index::Previous;
use brick_part_data::tables::names::Item;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests run no command and unpack no archive")]
mod common;
use common::{Entry, json, overlap, write_files, write_zip};

fn pins() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pins.json");
    json(&path)
}

fn run() -> Run {
    Run {
        seconds: 61.5,
        processor: Some("A processor".to_owned()),
        threads: 4,
        peak_memory_bytes: Some(1024),
    }
}

/// The archive the build in `dir` wrote.
fn archive(dir: &Path) -> PathBuf {
    dir.join("release/part-data-1.1.0.zip")
}

/// What the check of fit points found.
const FITS: &str = r#"{ "placed": { "tire": 2, "wheel": 4 }, "without": { "glass": 1 }, "pairs": 3, "checked": 5,
    "filled": 8, "out_of_place": [ { "assembly": "15038c01", "parts": ["15038", "44771"], "is_at": [0.0, 0.0, 3.0],
    "put_at": [0.0, 0.0, 0.0], "turned": 0.0 } ], "alone": [ { "part": "7860", "kind": "tire", "group": "rim1_1" } ],
    "other_groups": [], "unlisted": {}, "together": [] }"#;

/// What the build's search file holds: two parts to pick, three numbers and five numbers of prints.
const SEARCH: &str = r#"{ "parts": { "3001": "Brick 2 x 4", "3002": "Brick 2 x 3" },
    "numbers": { "3001old": ["3001"], "3002a": ["3002", "3001"], "3002b": ["3002"] },
    "without_print": { "3001": ["3001pr0001", "3001pr0002"],
                       "3002": ["3002pr0001", "3002pr0002", "3002pr0003"] } }"#;

/// A build of three parts: 3001, printed and converted as its own shape, with every output; 3002 too
/// big for a grid and given no connection points; 3003, obsolete, whose shape failed; with what every
/// step and check wrote, its lookup of 20 names and its archive of three files.
fn build(dir: &Path) {
    let index = json!({ "format_version": 1, "version": "1.1.0", "sources": pins(), "parts": [
        { "name": "3001", "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
          "grid": { "file": "grids/3001.grid" } },
        { "name": "3002", "shape": { "file": "shapes/3002.glb" },
          "missing": { "connections": "the Shadow Library gives it no connection points",
                       "grid": "its grid would have 200000000 cubes, more than the 120000000 allowed" } },
        { "name": "3003", "missing": { "shape": "a reference loop", "connections": "a reference loop",
                                       "grid": "a reference loop" } },
    ] });
    let shapes = json!({ "parts": [
        { "name": "3001", "converted_by": "printed_only",
          "shape": { "step": 0.015_625, "zero_area": 2, "duplicates": 1 } },
        { "name": "3002", "shape": { "step": 0.031_25, "zero_area": 0, "duplicates": 3 } },
        { "name": "3003", "converted_by": "obsolete", "missing": "a reference loop" },
    ] });
    let grids = json!({ "parts": [
        { "name": "3001", "grid": { "suspect": true } }, { "name": "3002" }, { "name": "3003" },
    ] });
    let connections = json!({ "by_hand": { "given": ["3001"], "stale": { "3001": ["stud.dat"] },
                                           "lost": { "3998": ["3998.dat"] }, "unneeded": { "3999": ["ball"] } },
                              "parts": [
        { "name": "3001", "connections": { "updated_after_shadow": "2026-11",
          "off_part": [ { "point": 3, "reason": "more than 8 LDU from the part's surface" } ] } },
        { "name": "3002" }, { "name": "3003" },
    ], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } });
    let ball = |tilt: i32, uneven: i32, by_hand: bool| {
        json!({ "parts": ["3001", "3002"], "points": [tilt, uneven], "positions": [[0, 0, 0], [0, 0, 0]],
                "tilts": vec![tilt; 16], "uneven": uneven, "by_hand": by_hand })
    };
    let joints = json!({ "hinges": [
        { "parts": ["3001", "3002"], "points": [0, 0], "positions": [[0, 0, 0], [0, 0, 0]], "same": [[0, 90]],
          "opposite": "blocked" },
    ], "balls": [ ball(40, 11, false), ball(40, 10, false), ball(19, 0, false), ball(19, 11, true) ], "by_hand": { "checks": [], "corrected": [], "stale": { "a joint": ["stud.dat"] }, "lost": {} }, "seconds": 2.5 });
    let tables = json!({ "left_out": [ { "name": "4000", "reason": "its chain comes back on itself" } ],
                         "dropped": [],
                         "unused_corrections": { "32531": "its file is gone" } });
    let changes = json!({ "previous": "1.0.0", "added": ["3003"], "removed": [], "renamed": [],
                          "changed": [ { "name": "3001", "outputs": ["grid"] } ], "dropped_renames": [] });
    let references = json!({ "shapes": [
        { "part": "3001", "made_by": "the spikes' Python converter" },
        { "part": "3002", "made_by": "the converter at abc", "stale": ["stud.dat"], "problem": "CHK-2: moved" },
    ], "points": [], "placements": [] });
    let catalog = json!({ "parts": [ { "number": "3001", "file": "3001" }, { "number": "x" } ] });
    let names: serde_json::Map<String, Value> = (0..20).map(|n| (format!("30{n:02}"), "scg".into())).collect();
    write_files(
        dir,
        &[
            ("index.json", &index.to_string()),
            ("shapes.json", &shapes.to_string()),
            ("grids.json", &grids.to_string()),
            ("connections.json", &connections.to_string()),
            ("fits.json", FITS),
            ("joints.json", &joints.to_string()),
            ("joints/joints.json", "{}"),
            ("moved-stops.json", "null"),
            ("tables.json", &tables.to_string()),
            ("changes.json", &changes.to_string()),
            ("references.json", &references.to_string()),
            ("catalog.json", &catalog.to_string()),
            ("names.json", r#"{ "names": { "3001": { "end": "exact" } } }"#),
            ("shapes/3001.glb", "1234567890"),
            ("shapes/3002.glb", "12345678901234567890"),
            ("connections/3001.json", "{}"),
            ("grids/3001.grid", "12345"),
            (
                "prints.json",
                r#"{ "compared": 7, "outliers": [], "unresolved": { "3001p05": "a reference loop" },
                     "turns": [ { "print": "309p02", "plain": "309", "turned": 60.0, "unturned": 55.0,
                                  "wrong": false } ],
                     "unused_turns": { "30231p02": "the library has no such part" } }"#,
            ),
            (
                "redrawn.json",
                r#"[ { "number": "925pr0001", "previous": "3008", "now": "925" } ]"#,
            ),
            ("lookup.json", &json!({ "names": names }).to_string()),
            ("search.json", SEARCH),
            ("release/.keep", ""),
        ],
    );
    write_zip(
        &archive(dir),
        &[
            Entry::File("part-data-1.1.0/index.json", b"{}"),
            Entry::File("part-data-1.1.0/shapes/3001.glb", b"1234567890"),
            Entry::File("part-data-1.1.0/connections/3001.json", b"{}"),
        ],
    );
    let report = Report {
        percent: 50.0,
        checked: 4,
        overlapping: vec![
            overlap("10030-1.mpd", "3001", "3001"),
            overlap("10030-1.mpd", "3001", "3002"),
        ],
        no_shape: [("sticker".to_owned(), NoShape { names: 1, placed: 1 })].into(),
        ..Report::default()
    };
    overlap::write(&report, dir).unwrap();
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn previous() -> Previous {
    serde_json::from_value(json!({
        "format_version": 1, "version": "1.0.0", "sources": pins(), "parts": [],
        "checks": { "overlap": { "percent": 25.0, "checked": 4,
                                 "overlapping": [ { "model": "10030-1.mpd", "parts": ["3001", "3001"], "pairs": 1 } ] },
                    "coverage": { "percent": 40.0, "reached": 2, "parts": 5 },
                    "no_shape": { "sticker": { "names": 2, "placed": 3 } } }
    }))
    .unwrap()
}

#[test]
fn reports_the_counts_and_every_failed_part() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.version, "1.1.0");
    assert_eq!(report.previous.as_deref(), Some("1.0.0"));
    assert_eq!(report.sources.release, "sources-2026-12-15-1");
    assert_eq!(report.sources.ldraw, "2026-11");
    assert_eq!(
        report.sources.shadow,
        "commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of 2026-09-10, covering LDraw up to 2026-08"
    );
    assert_eq!(
        (
            report.counts.parts,
            report.counts.shapes,
            report.counts.connections,
            report.counts.grids
        ),
        (3, 2, 1, 1)
    );
    let failed = |part: &str, output: &str, reason: &str| Failed {
        part: part.to_owned(),
        output: output.to_owned(),
        reason: reason.to_owned(),
    };
    assert_eq!(
        report.failed,
        [
            failed(
                "3002",
                "grid",
                "its grid would have 200000000 cubes, more than the 120000000 allowed"
            ),
            failed("3003", "shape", "a reference loop"),
            failed("3003", "connections", "a reference loop"),
            failed("3003", "grid", "a reference loop"),
        ]
    );
}

#[test]
fn reports_what_each_check_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.suspect_grids, ["3001"]);
    assert_eq!(report.coarser_steps, [("3002".to_owned(), 0.031_25)].into());
    assert_eq!(
        report.dropped_triangles,
        [("duplicates".to_owned(), 4), ("zero_area".to_owned(), 2)].into()
    );
    assert_eq!(
        report.points_off_part,
        [OffPoint {
            part: "3001".to_owned(),
            point: 3,
            reason: "more than 8 LDU from the part's surface".to_owned()
        }]
    );
    assert_eq!(
        report.updated_after_shadow,
        [("3001".to_owned(), "2026-11".to_owned())].into()
    );
    assert_eq!(
        serde_json::to_value(&report).unwrap()["by_hand"],
        json!({ "given": ["3001"], "stale": { "3001": ["stud.dat"] }, "lost": { "3998": ["3998.dat"] },
                "unneeded": { "3999": ["ball"] } })
    );
    let joints = serde_json::to_value(&report.joints).unwrap();
    assert_eq!(
        joints["hinges"],
        json!({ "joints": 1, "ways": { "blocked": 1, "stops": 1 } })
    );
    assert_eq!(joints["balls"], json!({ "joints": 4, "ways": { "stops": 4 } }));
    let listed = |tilt: i32, uneven: i32, degrees: i32| json!([ { "parts": ["3001", "3002"], "points": [tilt, uneven], "degrees": degrees } ]);
    assert_eq!(joints["uneven"], listed(40, 11, 11));
    assert_eq!(joints["small"], listed(19, 0, 19));
    assert_eq!(joints["by_hand"]["stale"], json!({ "a joint": ["stud.dat"] }));
    assert_eq!((&joints["size"]["raw"], &joints["seconds"]), (&json!(2), &json!(2.5)));
    assert_eq!(
        joints["moved"],
        Value::Null,
        "no joints file before to compare them with"
    );
    assert_eq!(report.renames_left_out[0]["name"], "4000");
    assert_eq!(
        serde_json::to_value(&report).unwrap()["renames_unused_corrections"],
        json!({ "32531": "its file is gone" })
    );
    assert_eq!(report.prints.compared, 7);
    assert_eq!(report.prints.unresolved["3001p05"], "a reference loop");
    assert_eq!(report.prints.turns[0].print, "309p02");
    assert_eq!(report.prints.unused_turns["30231p02"], "the library has no such part");
    assert_eq!(report.changes["added"], 1);
    assert_eq!(report.changes["changed"], 1);
    assert_eq!(report.changes["removed"], 0);
    assert_eq!(report.references.made_by_python, [1, 2]);
    assert_eq!(
        report.references.report.stale_parts().into_iter().collect::<Vec<_>>(),
        ["3002"]
    );
}

#[test]
fn samples_points_placed_by_hand_when_new_or_changed_and_when_stale() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    let gather = || Candidates::gather(dir.path(), &report).unwrap();
    // Only its grid changed, so its points were looked at for the release before.
    assert_eq!(gather().by_hand, Vec::<String>::new());
    assert_eq!(gather().by_hand_stale, ["3001"]);
    for changes in [
        json!({ "previous": "1.0.0", "added": [], "changed": [ { "name": "3001", "outputs": ["connections"] } ] }),
        json!({ "previous": "1.0.0", "added": ["3001"], "changed": [] }),
        json!({ "previous": null, "added": [], "changed": [] }),
    ] {
        write_files(dir.path(), &[("changes.json", &changes.to_string())]);
        assert_eq!(gather().by_hand, ["3001"], "{changes}");
    }
}

#[test]
fn leaves_a_part_whose_only_points_by_hand_are_fit_points_to_the_pairs() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let mut report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    write_files(
        dir.path(),
        &[("changes.json", r#"{ "previous": null, "added": [], "changed": [] }"#)],
    );
    report.by_hand.given = names(&["3001", "3002"]);
    report.by_hand.only_fits = names(&["3002"]);
    let candidates = Candidates::gather(dir.path(), &report).unwrap();
    assert_eq!(candidates.by_hand, ["3001"]);
}

#[test]
fn samples_parts_with_tube_points_when_their_points_are_new_or_changed() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let connections = json!({ "by_hand": { "given": [], "stale": {}, "lost": {}, "unneeded": {} }, "parts": [
        { "name": "3001", "connections": { "points": 3 }, "tubes": { "points": 2, "repeats": 0, "dropped": 0 } },
        { "name": "3002", "connections": { "points": 4 }, "tubes": { "points": 4, "repeats": 0, "dropped": 0 } },
        { "name": "3003", "tubes": { "points": 0, "repeats": 0, "dropped": 1 } },
        { "name": "3004", "connections": { "points": 1 } },
    ], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } });
    write_files(dir.path(), &[("connections.json", &connections.to_string())]);
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    let gather = || {
        let candidates = Candidates::gather(dir.path(), &report).unwrap();
        (candidates.tubes, candidates.only_tubes)
    };
    // Only 3001's grid changed, and 3003, which was added, has no tube point.
    assert_eq!(gather(), (vec![], vec![]));
    let points = json!({ "name": "3001", "outputs": ["connections"] });
    for (changes, tubes, only_tubes) in [
        // 3002's points did not change.
        (
            json!({ "previous": "1.0.0", "added": ["3003", "3004"], "changed": [points] }),
            vec!["3001"],
            vec![],
        ),
        (
            json!({ "previous": "1.0.0", "added": ["3002"], "changed": [points] }),
            vec!["3001", "3002"],
            vec!["3002"],
        ),
        // With no release before, every part's points are new.
        (
            json!({ "previous": null, "added": [], "changed": [] }),
            vec!["3001", "3002"],
            vec!["3002"],
        ),
    ] {
        write_files(dir.path(), &[("changes.json", &changes.to_string())]);
        let (with, only) = gather();
        assert_eq!((with, only), (names(&tubes), names(&only_tubes)), "{changes}");
    }
}

#[test]
fn sets_the_coverage_and_the_overlaps_against_the_release_before() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.coverage.coverage.percent, 50.0);
    assert_eq!(report.coverage.previous_percent, Some(40.0));
    assert_eq!(report.redrawn[0].number, "925pr0001");
    assert_eq!(report.redrawn[0].now.as_deref(), Some("925"));
    assert_eq!(report.overlap.report.percent, 50.0);
    assert_eq!(report.overlap.previous_percent, Some(25.0));
    assert_eq!(report.overlap.new, [overlap("10030-1.mpd", "3001", "3002")]);
    let sticker = |names, placed| [("sticker".to_owned(), NoShape { names, placed })].into();
    assert_eq!(report.overlap.report.no_shape, sticker(1, 1));
    assert_eq!(report.overlap.previous_no_shape, Some(sticker(2, 3)));
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.overlap.previous_no_shape, None);
    assert_eq!(first.previous, None);
    assert_eq!(first.coverage.previous_percent, None);
    assert!(
        first.overlap.new.is_empty(),
        "the first release has nothing to set its overlaps against"
    );
}

#[test]
fn lists_the_largest_files_and_how_the_run_went() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    let largest = |file: &str, bytes: u64| Largest {
        file: file.to_owned(),
        bytes,
    };
    assert_eq!(
        report.largest,
        [
            largest("shapes/3002.glb", 20),
            largest("shapes/3001.glb", 10),
            largest("grids/3001.grid", 5),
            largest("connections/3001.json", 2),
        ]
    );
    assert_eq!(report.run, run());
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["run"],
        json!({ "seconds": 61.5, "processor": "A processor", "threads": 4, "peak_memory_bytes": 1024 })
    );
    assert_eq!(written["coverage"]["percent"], 50.0);
    assert_eq!(written["overlap"]["checked"], 4);
    assert_eq!(written["references"]["shapes"][1]["stale"], json!(["stud.dat"]));
}

#[test]
fn sets_the_lookup_the_archive_and_the_new_parts_against_the_release_before() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(
        dir.path(),
        &[
            ("before/part-data-1.0.0.zip", "12345"),
            ("before/run-report.json", r#"{ "run": { "seconds": 30.5 } }"#),
        ],
    );
    let before = report::before(&dir.path().join("before"), "1.0.0").unwrap();
    assert_eq!(
        before,
        Before {
            archive_bytes: Some(5),
            seconds: Some(30.5)
        }
    );
    let report = report::build(dir.path(), Some(&previous()), run(), &archive(dir.path()), before).unwrap();
    let growth = &report.growth;
    let Sizes { raw, gzip, brotli } = growth.lookup;
    assert_eq!(raw, 271);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    let Sizes { raw, gzip, brotli } = growth.search;
    let written = std::fs::metadata(dir.path().join("search.json")).unwrap().len();
    assert_eq!(raw, written);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    assert_eq!(
        growth.archive_bytes,
        std::fs::metadata(archive(dir.path())).unwrap().len()
    );
    assert_eq!(growth.previous_archive_bytes, Some(5));
    assert_eq!(growth.previous_seconds, Some(30.5));
    assert_eq!(
        growth.new_parts,
        [
            (
                Item::Obsolete,
                NewParts {
                    parts: 1,
                    with_connections: 0
                }
            ),
            (
                Item::PrintedOnly,
                NewParts {
                    parts: 1,
                    with_connections: 1
                }
            ),
        ]
        .into()
    );
    assert_eq!(growth.printed_only, ["3001"]);
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["growth"]["new_parts"],
        json!({ "obsolete": { "parts": 1, "with_connections": 0 },
                "printed_only": { "parts": 1, "with_connections": 1 } })
    );
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.growth.previous_archive_bytes, None);
    assert_eq!(first.growth.previous_seconds, None);
    let error = format!("{:#}", report::before(&dir.path().join("before"), "1.0.1").unwrap_err());
    assert!(error.contains("part-data-1.0.1.zip"), "{error}");
}

#[test]
fn counts_the_files_of_the_archive_the_names_of_the_lookup_and_what_the_search_file_holds() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!((report.counts.archive_files, report.counts.lookup_names), (3, 20));
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["counts"],
        json!({ "parts": 3, "shapes": 2, "connections": 1, "grids": 1, "archive_files": 3, "lookup_names": 20,
                "search_parts": 2, "search_numbers": 3, "search_without_print": 5 })
    );
}

#[test]
fn reports_what_became_of_the_tubes() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let finds = json!({ "new_files": ["stud4f6n"], "with_shadow_points": ["stud4"],
                        "coarse": { "3003": ["8/stud4"] } });
    let connections = json!({ "by_hand": { "given": [], "stale": {}, "lost": {}, "unneeded": {} }, "parts": [
        { "name": "3001", "connections": { "points": 3 },
          "tubes": { "points": 2, "repeats": 1, "repeats_by_hand": [[0, 8, 0]], "dropped": 0 } },
        { "name": "3002", "connections": { "points": 4 }, "tubes": { "points": 4, "repeats": 2, "dropped": 1 } },
        { "name": "3003", "tubes": { "points": 0, "repeats": 0, "dropped": 2 } },
    ], "tube_finds": finds });
    write_files(dir.path(), &[("connections.json", &connections.to_string())]);
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["tubes"],
        json!({ "points": 6, "parts": 2, "only_tubes": ["3002"], "repeats": 3, "repeats_by_hand": 1,
                "dropped": { "3002": 1, "3003": 2 }, "finds": finds, "other_points": null })
    );
}

#[test]
fn reports_no_tubes_of_a_build_that_has_none() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(report.tubes, Tubes::default());
    assert!(
        report.tubes.only_tubes.is_empty(),
        "a part with no tube point has not only tube points"
    );
}

#[test]
fn refuses_a_build_a_step_has_not_written_into() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    std::fs::remove_file(dir.path().join("references.json")).unwrap();
    let error = format!(
        "{:#}",
        report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap_err()
    );
    assert!(error.contains("references.json"), "{error}");
}

#[test]
fn reads_the_processor_and_the_peak_memory_from_proc() {
    let cpuinfo = "processor\t: 0\nvendor_id\t: Some\nmodel name\t: A 16-core processor\n\nprocessor\t: 1\n\
                   model name\t: A 16-core processor\n";
    assert_eq!(processor(cpuinfo).as_deref(), Some("A 16-core processor"));
    assert_eq!(processor("processor\t: 0\n"), None);
    let status = "Name:\tbrick-part-data\nVmPeak:\t  900000 kB\nVmHWM:\t  123456 kB\nVmRSS:\t   1000 kB\n";
    assert_eq!(peak_memory(status), Some(123_456 * 1024));
    assert_eq!(peak_memory("Name:\tx\n"), None);
    let run = Run::measure(std::time::Instant::now());
    assert!(run.threads >= 1);
    if cfg!(target_os = "linux") {
        assert!(run.processor.is_some() && run.peak_memory_bytes.is_some());
    }
}

#[test]
fn gives_what_the_check_of_fit_points_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    let report = serde_json::to_value(&report).unwrap();
    assert_eq!(report["fits"], serde_json::from_str::<Value>(FITS).unwrap());
}
