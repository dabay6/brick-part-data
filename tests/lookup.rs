//! NAM-1, LKP-1 to LKP-3, CHK-10 and CHK-11: the lookup gives every name a design can use its entry,
//! from where the name ends and what the index gives its part, on one line of JSON; and its check finds
//! a name it lacks or should not hold, an entry LKP-2 does not give, a name that leads nowhere, and a
//! part file away from the path the lookup derives.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use brick_part_data::checks::results::Checks;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::index::{Build, FORMAT_VERSION, GridOutput, Index, IndexPart, OutputFile};
use brick_part_data::package::lookup::{self, LOOKUP_FILE};
use brick_part_data::package::version::Version;
use brick_part_data::sources::pins::read_pins;
use brick_part_data::tables::names::{End, Placed, Reason};
use brick_part_data::tables::renames::{Rename, RenameKind};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn file(path: &str) -> OutputFile {
    OutputFile {
        file: path.to_owned(),
        sha256: "a".to_owned(),
        content_sha256: "b".to_owned(),
    }
}

/// A part with the outputs named among `shape`, `connections` and `grid`, each at its usual path.
fn part(name: &str, pick: bool, outputs: &[&str]) -> IndexPart {
    let has = |output: &str| outputs.contains(&output);
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick,
        description: String::new(),
        category: String::new(),
        credits: None,
        shape: has("shape").then(|| file(&format!("shapes/{name}.glb"))),
        connections: has("connections").then(|| file(&format!("connections/{name}.json"))),
        grid: has("grid").then(|| GridOutput {
            file: file(&format!("grids/{name}.grid")),
            suspect: false,
        }),
        missing: BTreeMap::new(),
    }
}

/// The index of a build of 3001, with every output; 3660a, obsolete, with no connection points; 3002,
/// with a shape only; and 9999, whose shape failed but whose connection points were kept.
fn index() -> Index {
    Index {
        format_version: FORMAT_VERSION,
        version: "2.0.0".to_owned(),
        build: Build::of_this_program(),
        sources: read_pins(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
        checks: Checks::default(),
        parts: vec![
            part("3001", true, &["shape", "connections", "grid"]),
            part("3002", true, &["shape"]),
            part("3660a", false, &["shape", "grid"]),
            part("9999", true, &["connections"]),
        ],
    }
}

fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

/// Where every name of the build ends: the four parts as themselves, a plain redirect, a moved and
/// turned one, a physical-color file, a print of 3001 and of 9999, a sticker and a helper fragment.
fn ends() -> BTreeMap<String, End> {
    let turned = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0];
    BTreeMap::from([
        ("3001".to_owned(), End::Exact),
        ("3002".to_owned(), End::Exact),
        ("3660a".to_owned(), End::Exact),
        ("9999".to_owned(), End::Exact),
        (
            "3660".to_owned(),
            End::Renamed(placed("3660a", [0.0; 3], IDENTITY, None)),
        ),
        (
            "3002old".to_owned(),
            End::Renamed(placed("3002", [0.0, 0.0, 20.0], turned, None)),
        ),
        (
            "3001red".to_owned(),
            End::Renamed(placed("3001", [0.0; 3], IDENTITY, Some(4))),
        ),
        (
            "3001p01".to_owned(),
            End::StandIn(placed("3001", [0.0; 3], IDENTITY, None)),
        ),
        (
            "9999p01".to_owned(),
            End::StandIn(placed("9999", [0.0; 3], IDENTITY, None)),
        ),
        (
            "4150c07".to_owned(),
            End::NoShape {
                reason: Reason::Sticker,
            },
        ),
        (
            "10040".to_owned(),
            End::NoShape {
                reason: Reason::NotConverted,
            },
        ),
    ])
}

fn all_names() -> BTreeSet<String> {
    ends().into_keys().collect()
}

fn version() -> Version {
    Version::parse("2.0.0").unwrap()
}

#[test]
fn gives_every_name_its_entry() {
    let lookup = lookup::build(&ends(), &index(), version());
    assert_eq!(lookup.format_version, FORMAT_VERSION);
    assert_eq!(lookup.version, "2.0.0");
    let entries: BTreeMap<String, Value> = [
        ("3001", json!("scg")),
        ("3002", json!("s")),
        ("3660a", json!("sg-")),
        ("9999", json!(["n", "failed"])),
        ("3660", json!(["r", "3660a"])),
        (
            "3002old",
            json!([
                "r",
                "3002",
                [0.0, 0.0, 20.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0]
            ]),
        ),
        (
            "3001red",
            json!([
                "r",
                "3001",
                [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                4
            ]),
        ),
        ("3001p01", json!(["p", "3001"])),
        ("9999p01", json!(["n", "failed"])),
        ("4150c07", json!(["n", "sticker"])),
        ("10040", json!(["n", "not-converted"])),
    ]
    .into_iter()
    .map(|(name, entry)| (name.to_owned(), entry))
    .collect();
    assert_eq!(lookup.names, entries);
}

#[test]
fn writes_the_lookup_on_one_line() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = lookup::build(&ends(), &index(), version());
    lookup::write(&lookup, dir.path()).unwrap();
    let text = fs::read_to_string(dir.path().join(LOOKUP_FILE)).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(
        text.starts_with(&format!(
            "{{\"format_version\":{FORMAT_VERSION},\"version\":\"2.0.0\",\"names\":{{\"10040\":[\"n\",\"not-converted\"],"
        )),
        "{text}"
    );
    let read: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(read["names"]["3001"], "scg");
}

#[test]
fn takes_the_names_from_the_parts_folder_and_the_renames() {
    let dir = tempfile::tempdir().unwrap();
    write_files(
        dir.path(),
        &[
            ("parts/3001.dat", "0 Brick  2 x  4\n"),
            ("parts/3001old.dat", "0 ~Moved to 3001\n"),
            ("parts/s/3001s01.dat", "0 ~Brick  2 x  4 without Front Face\n"),
            ("p/stud.dat", "0 Stud\n"),
        ],
    );
    let rename = |name: &str| Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: "3001".to_owned(),
        position: [0.0; 3],
        rotation: IDENTITY,
        color: None,
    };
    let names = lookup::names(
        &Library::open(dir.path()).unwrap(),
        &[rename("3001old"), rename("3001older")],
    );
    let expected: BTreeSet<String> = ["3001", "3001old", "3001older"].map(str::to_owned).into();
    assert_eq!(names, expected);
}

#[test]
fn finds_nothing_wrong_in_the_lookup_it_builds() {
    let lookup = lookup::build(&ends(), &index(), version());
    assert_eq!(lookup::check(&lookup, &all_names(), &index()), Vec::<String>::new());
}

#[test]
fn finds_a_name_missing_or_extra_an_entry_wrong_and_a_file_away_from_its_path() {
    let mut lookup = lookup::build(&ends(), &index(), version());
    lookup.names.remove("10040");
    for (name, entry) in [
        ("zzz", json!("s")),
        ("3001", json!("sg")),
        ("3001p01", json!(["x", "3001"])),
        ("3001red", json!(["r", "3001", [1, 2], 4])),
        ("3660", json!(["r", "3003"])),
        ("4150c07", json!(["n", "glued"])),
    ] {
        lookup.names.insert(name.to_owned(), entry);
    }
    let mut index = index();
    index.parts[1].shape = Some(file("shapes/other.glb"));
    assert_eq!(
        lookup::check(&lookup, &all_names(), &index),
        [
            "10040: not in the lookup",
            "3001: its entry is `sg`, but the index gives `scg`",
            "3001p01: [\"x\",\"3001\"] is not an entry LKP-2 gives",
            "3001red: its placement [1,2] is not 12 numbers",
            "3660: it leads to 3003, which is not drawn as itself",
            "4150c07: it has no shape, for \"glued\", which is not a reason NAM-2 gives",
            "zzz: in the lookup, but not a name a design can use",
            "zzz: its entry is `s`, but the index lists no shape for it",
            "3002: the index names shapes/other.glb, not shapes/3002.glb",
        ]
    );
}
