//! NAM-1 to NAM-3, KND-1, KND-4, KND-6, PTP-1, PTP-2 and CHK-16: which files are selected for
//! conversion, and where every name a design can use ends: at a part drawn as itself, at a part drawn
//! in its place as a rename or as the plain part of a print, placed and colored as its chain says, or
//! at no shape with a reason. TRN-1 and TRN-2: a print the list turns has its plain part placed turned.
//! CLR-1 and CLR-2: a print takes no color from its plain name, only from a rename that leads to it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::tables::names::{self, Counts, End, Item, Names, Reason, Selected};
use brick_part_data::tables::renames::{self, Rename, RenameKind};
use serde_json::json;

#[expect(
    dead_code,
    reason = "these tests write folders of files, never a zip archive or a gzip file"
)]
mod common;
use common::{json, placed, write_files};

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y, as LDraw writes it: `0 0 1 0 1 0 -1 0 0`.
const QUARTER: [f64; 9] = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0];
/// Two quarter turns about y.
const HALF: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
const ORIGIN: [f64; 3] = [0.0; 3];

fn file(description: &str, file_type: &str, body: &str) -> String {
    format!("0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-08\n{body}")
}

/// A file that places `to` once, at `at`, turned by `turn`, in `color`: a rename's one reference.
fn places(color: u32, at: &str, turn: &str, to: &str) -> String {
    format!("1 {color} {at} {turn} {to}\n")
}

// LDraw's own descriptions, in its British spelling.
// cspell:disable
const UNTURNED: &str = "1 0 0 0 1 0 0 0 1";
const TURNED: &str = "0 0 1 0 1 0 -1 0 0";
const FACE: &str = "4 16 0 0 0 1 0 0 1 1 0 0 1 0\n";

/// Plain parts and assemblies, obsolete and other helper files, a sticker and a flexible section.
fn parts() -> Vec<(&'static str, String)> {
    vec![
        ("3001", file("Brick  2 x  4", "Part", FACE)),
        (
            "3660a",
            file(
                "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
                "Part",
                FACE,
            ),
        ),
        ("3750", file("~Winch  2 x  4 x  2 Base", "Part", FACE)),
        ("10040", file("~Motor Pull Back  8 x  4 x  0.667 - Top", "Part", FACE)),
        ("20460", file("~Minifig Leg Left Dual Mould (Obsolete)", "Part", FACE)),
        (
            "4150c07",
            file(
                "~Tile  2 x  2 Round with Lifepreserver Sticker (Shortcut) (Obsolete)",
                "Shortcut",
                FACE,
            ),
        ),
        ("92241", file("Figure Friends Girl Torso without Pattern", "Part", FACE)),
        (
            "u9496c01",
            file("Sail 15 x 22 Triangular with  8 Holes (Formed Shape 1)", "Part", FACE),
        ),
        ("73200", file("Minifig Hips and Legs", "Shortcut", FACE)),
        ("4493", file("~Animal Horse Body Left", "Part", FACE)),
        (
            "14301k01",
            file("~Hose Flexible 11.5L End Segment", "Part Flexible_Section", FACE),
        ),
    ]
}

/// Printed files: with a plain part, through a rename or not; with none; and helper prints.
fn prints() -> Vec<(&'static str, String)> {
    vec![
        (
            "3001p01",
            file("Brick  2 x  4 with Three Black Rectangles Pattern", "Part", FACE),
        ),
        (
            "20460p00",
            file(
                "~Minifig Leg Left with White Lower Leg Pattern (Obsolete)",
                "Part",
                FACE,
            ),
        ),
        (
            "809",
            file(
                "Baseplate 24 x 40 with Rounded Corners, Driveways and Set EU360/US580 Dot Pattern",
                "Part",
                FACE,
            ),
        ),
        (
            "809p01",
            file("Baseplate 24 x 40 with Dot Pattern and Road Pattern", "Part", FACE),
        ),
        (
            "u572p01",
            file(
                "Sheet Cardboard 60 x 68 Baseplate with Wild West Scene Pattern",
                "Part",
                FACE,
            ),
        ),
        (
            "u9496p01c01",
            file(
                "Sail 15 x 22 Triangular with 8 Holes with Thick Stripes on White Background Pattern (Formed Shape 1)",
                "Part",
                FACE,
            ),
        ),
        (
            "73200bpx1",
            file("Minifig Hips and Legs with Black Belt Pattern", "Shortcut", FACE),
        ),
        (
            "4493pw1",
            file(
                "~Animal Horse Body Left with Green Blanket and Red Hand Pattern",
                "Part",
                FACE,
            ),
        ),
    ]
}

/// Redirects, an alias and a physical-color file, two that loop, leading to parts and to prints.
fn renamed() -> Vec<(&'static str, String)> {
    vec![
        (
            "3001p01red",
            file(
                "Brick  2 x  4 with Three Black Rectangles Pattern Red",
                "Part Physical_Colour",
                &places(4, "0 0 0", UNTURNED, "3001p01.dat"),
            ),
        ),
        (
            "4000",
            file(
                "~Moved to 3001p01",
                "Part",
                &places(16, "0 -8 0", UNTURNED, "3001p01.dat"),
            ),
        ),
        (
            "3660",
            file("~Moved to 3660a", "Part", &places(16, "0 0 0", UNTURNED, "3660a.dat")),
        ),
        (
            "103a",
            file("~Moved to 3750", "Part", &places(16, "0 0 0", UNTURNED, "3750.dat")),
        ),
        (
            "73200b",
            file(
                "=Minifig Hips and Legs (Standing)",
                "Shortcut Alias",
                &places(16, "0 0 10", TURNED, "73200.dat"),
            ),
        ),
        (
            "73200bpx1old",
            file(
                "~Moved to 73200bpx1",
                "Part",
                &places(16, "5 0 0", TURNED, "73200bpx1.dat"),
            ),
        ),
        (
            "loop1",
            file("~Moved to loop2", "Part", &places(16, "0 0 0", UNTURNED, "loop2.dat")),
        ),
        (
            "loop2",
            file("~Moved to loop1", "Part", &places(16, "0 0 0", UNTURNED, "loop1.dat")),
        ),
    ]
}

/// The plain legs; the yellow legs, which place them moved and turned; a print named after the yellow
/// legs; and that print in red.
fn legs() -> [(&'static str, String); 4] {
    [
        ("3815c01", file("~Minifig Hips and Legs (Obsolete)", "Shortcut", FACE)),
        (
            "73200",
            file(
                "~_Minifig Hips and Legs (Complete) Yellow (Obsolete)",
                "Shortcut Physical_Colour",
                &places(14, "10 -8 20", TURNED, "3815c01.dat"),
            ),
        ),
        (
            "73200p40",
            file(
                "~Minifig Hips and Legs with Pouch and Amulet Pattern (Obsolete)",
                "Shortcut",
                FACE,
            ),
        ),
        (
            "4000",
            file(
                "Minifig Hips and Legs with Pouch and Amulet Pattern Red",
                "Shortcut Physical_Colour",
                &places(4, "0 0 0", UNTURNED, "73200p40.dat"),
            ),
        ),
    ]
}
// cspell:enable

/// An LDraw library in `dir` holding a case of each kind of name, with LDraw's own descriptions, and
/// a subpart, which is no name.
fn library(dir: &Path) -> Library {
    let files: Vec<(String, String)> = [parts(), prints(), renamed()]
        .into_iter()
        .flatten()
        .map(|(name, text)| (format!("ldraw/parts/{name}.dat"), text))
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    write_files(
        dir,
        &[(
            "ldraw/parts/s/3001s01.dat",
            &file("~Brick  2 x  4 Side", "Subpart", FACE),
        )],
    );
    Library::open(&dir.join("ldraw")).unwrap()
}

/// The name endings of the library in `dir`, with the renames table built from it and a previous
/// release's table that holds `3660old`, a redirect to `3660` whose file LDraw has deleted.
fn worked_out(dir: &Path) -> Names {
    let library = library(dir);
    let previous = [Rename {
        name: "3660old".to_owned(),
        kind: RenameKind::Redirect,
        to: "3660".to_owned(),
        position: ORIGIN,
        rotation: IDENTITY,
        color: None,
    }];
    let table = renames::build(&library, &previous).unwrap();
    names::work_out(&library, &table.renames).unwrap()
}

fn no_shape(reason: Reason) -> End {
    End::NoShape { reason }
}

#[test]
fn selects_plain_parts_obsolete_and_rename_target_helpers_and_printed_only_parts() {
    let dir = tempfile::tempdir().unwrap();
    let names = worked_out(dir.path());
    let selected: Vec<(&str, Option<Item>, bool)> = names
        .selected
        .iter()
        .map(|part| (part.key.as_str(), part.by, part.pick()))
        .collect();
    assert_eq!(
        selected,
        [
            ("20460.dat", Some(Item::Obsolete), false),
            ("3001.dat", None, true),
            ("3660a.dat", Some(Item::Obsolete), false),
            ("3750.dat", Some(Item::RenameTarget), false),
            ("73200.dat", None, true),
            ("809.dat", Some(Item::PrintedOnly), true),
            ("809p01.dat", Some(Item::PrintedOnly), true),
            ("92241.dat", None, true),
            ("u572p01.dat", Some(Item::PrintedOnly), true),
            ("u9496c01.dat", None, true),
        ]
    );
    let obsolete_print = Selected {
        key: "x.dat".to_owned(),
        by: Some(Item::Obsolete),
    };
    assert!(!obsolete_print.pick());
}

#[test]
fn ends_every_name_at_a_shape_a_stand_in_or_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let ends = worked_out(dir.path()).ends;
    let expected = BTreeMap::from([
        ("10040", no_shape(Reason::NotConverted)),
        ("103a", End::Renamed(placed("3750", ORIGIN, IDENTITY, None))),
        ("14301k01", no_shape(Reason::FlexibleSection)),
        ("20460", End::Exact),
        ("20460p00", End::StandIn(placed("20460", ORIGIN, IDENTITY, None))),
        ("3001", End::Exact),
        ("3001p01", End::StandIn(placed("3001", ORIGIN, IDENTITY, None))),
        ("3001p01red", End::StandIn(placed("3001", ORIGIN, IDENTITY, Some(4)))),
        ("3660", End::Renamed(placed("3660a", ORIGIN, IDENTITY, None))),
        ("3660a", End::Exact),
        ("3660old", End::Renamed(placed("3660a", ORIGIN, IDENTITY, None))),
        ("3750", End::Exact),
        ("4000", End::StandIn(placed("3001", [0.0, -8.0, 0.0], IDENTITY, None))),
        ("4150c07", no_shape(Reason::Sticker)),
        ("4493", no_shape(Reason::NotConverted)),
        ("4493pw1", no_shape(Reason::NotConverted)),
        ("73200", End::Exact),
        ("73200b", End::Renamed(placed("73200", [0.0, 0.0, 10.0], QUARTER, None))),
        (
            "73200bpx1",
            End::StandIn(placed("73200", [0.0, 0.0, 10.0], QUARTER, None)),
        ),
        (
            "73200bpx1old",
            End::StandIn(placed("73200", [15.0, 0.0, 0.0], HALF, None)),
        ),
        ("809", End::Exact),
        ("809p01", End::Exact),
        ("92241", End::Exact),
        ("loop1", no_shape(Reason::NotConverted)),
        ("loop2", no_shape(Reason::NotConverted)),
        ("u572p01", End::Exact),
        ("u9496c01", End::Exact),
        ("u9496p01c01", End::StandIn(placed("u9496c01", ORIGIN, IDENTITY, None))),
    ]);
    let expected: BTreeMap<String, End> = expected.into_iter().map(|(name, end)| (name.to_owned(), end)).collect();
    assert_eq!(ends, expected);
    assert!(!ends.contains_key("s/3001s01"), "a subpart is not a name");
    assert_eq!(
        names::count(&ends),
        Counts {
            exact: 10,
            renamed: 4,
            stand_in: 7,
            no_shape: 7,
        }
    );
}

/// The entry of `print` in the ends of a library that holds only `files`.
fn end_in(files: &[(&str, String)], print: &str) -> End {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<(String, &str)> = files
        .iter()
        .map(|(name, text)| (format!("ldraw/parts/{name}.dat"), text.as_str()))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(path, text)| (path.as_str(), *text)).collect();
    write_files(dir.path(), &files);
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let table = renames::build(&library, &[]).unwrap();
    names::work_out(&library, &table.renames).unwrap().ends[print].clone()
}

#[test]
fn turns_the_plain_part_of_each_listed_print_and_of_no_other() {
    let plain = || file("Tile", "Part", FACE);
    let print = || file("Tile with Pattern", "Part", FACE);
    let half_about_z = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, listed, other, rotation) in [
        ("30230", "30230p02", "30230p01", half_about_z),
        ("30231", "30231p02", "30231p01", half_about_z),
        (
            "309",
            "309p02",
            "309p01",
            [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0],
        ),
        ("98127", "98127pd7f", "98127pd7", HALF),
    ] {
        let files = [(part, plain()), (listed, print()), (other, print())];
        assert_eq!(
            end_in(&files, listed),
            End::StandIn(placed(part, ORIGIN, rotation, None)),
            "{listed}"
        );
        assert_eq!(
            end_in(&files, other),
            End::StandIn(placed(part, ORIGIN, IDENTITY, None)),
            "{other}"
        );
    }
}

#[test]
fn turns_a_listed_print_outside_the_rename_its_plain_part_goes_through() {
    let files = [
        ("30231a", file("Wing", "Part", FACE)),
        (
            "30231",
            file(
                "~Moved to 30231a",
                "Part",
                &places(16, "10 -8 20", TURNED, "30231a.dat"),
            ),
        ),
        ("30231p02", file("Wing with Pattern", "Part", FACE)),
    ];
    assert_eq!(
        end_in(&files, "30231p02"),
        End::StandIn(placed(
            "30231a",
            [-10.0, 8.0, 20.0],
            [0.0, 0.0, -1.0, 0.0, -1.0, 0.0, -1.0, 0.0, 0.0],
            None
        ))
    );
}

#[test]
fn turns_a_listed_print_inside_the_rename_that_leads_to_it() {
    let files = [
        ("30231", file("Wing", "Part", FACE)),
        ("30231p02", file("Wing with Pattern", "Part", FACE)),
        (
            "4000",
            file(
                "~Moved to 30231p02",
                "Part",
                &places(16, "10 -8 20", TURNED, "30231p02.dat"),
            ),
        ),
    ];
    assert_eq!(
        end_in(&files, "4000"),
        End::StandIn(placed(
            "30231",
            [10.0, -8.0, 20.0],
            [0.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 0.0],
            None
        ))
    );
}

#[test]
fn leaves_the_color_of_its_plain_name_out_of_a_print() {
    let at = |color| placed("3815c01", [10.0, -8.0, 20.0], QUARTER, color);
    assert_eq!(end_in(&legs(), "73200p40"), End::StandIn(at(None)));
    assert_eq!(end_in(&legs(), "73200"), End::Renamed(at(Some(14))));
}

#[test]
fn draws_a_print_in_the_color_of_the_rename_that_leads_to_it() {
    assert_eq!(
        end_in(&legs(), "4000"),
        End::StandIn(placed("3815c01", [10.0, -8.0, 20.0], QUARTER, Some(4)))
    );
}

#[test]
fn ends_at_failed_every_name_whose_part_has_no_shape() {
    let dir = tempfile::tempdir().unwrap();
    let names = worked_out(dir.path());
    let published: BTreeSet<String> = names
        .selected
        .iter()
        .map(|part| part.key.trim_end_matches(".dat").to_owned())
        .filter(|name| name != "3660a" && name != "20460")
        .collect();
    let ends = names.after_shapes(&published);
    for name in ["3660", "3660a", "3660old", "20460", "20460p00"] {
        assert_eq!(ends[name], no_shape(Reason::Failed), "{name}");
    }
    assert_eq!(ends["3001p01"], names.ends["3001p01"]);
    assert_eq!(ends["4150c07"], no_shape(Reason::Sticker));
    assert_eq!(ends.len(), names.ends.len());
}

#[test]
fn writes_and_reads_the_name_endings() {
    let dir = tempfile::tempdir().unwrap();
    let ends = worked_out(dir.path()).ends;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    names::write(&ends, &out).unwrap();
    let path = out.join(names::NAMES_FILE);
    assert_eq!(names::read(&path).unwrap(), ends);
    let written = json(&path);
    assert_eq!(written["names"]["3660a"], json!({ "end": "exact" }));
    assert_eq!(
        written["names"]["3001p01red"],
        json!({ "end": "stand_in", "part": "3001", "position": [0.0, 0.0, 0.0],
                "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "color": 4 })
    );
    assert_eq!(
        written["names"]["14301k01"],
        json!({ "end": "no_shape", "reason": "flexible-section" })
    );
}
