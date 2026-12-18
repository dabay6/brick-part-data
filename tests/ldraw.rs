//! CNV-2, CNV-3, KND-2, KND-2a, KND-3 and KND-5: reading LDraw files, finding them whatever their case
//! or separator, telling what kind each is and which are always converted, telling an obsolete file,
//! and cutting a print's code from its name.

use brick_part_data::ldraw::classify::{Kind, is_obsolete, plain_name};
use brick_part_data::ldraw::file::{Header, LdrawFile, Line};
use brick_part_data::ldraw::library::{Library, part_name};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const BRICK: &str = "0 Brick  2 x  4\r\n\
    0 Name: 3001.dat\r\n\
    0 Author: James Jessiman\r\n\
    0 !LDRAW_ORG Part UPDATE 2004-03\r\n\
    0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\r\n\
    0 BFC CERTIFY CCW\r\n\
    1 16 0 4 0 1 0 0 0 -5 0 0 0 1 S\\3001S01.DAT\r\n\
    0 !CATEGORY Not read here, past the header\r\n";

#[test]
fn reads_the_header_up_to_the_first_line_that_draws() {
    let header = Header::read(BRICK);
    assert_eq!(header.description, "Brick  2 x  4");
    assert_eq!(header.file_type, "Part");
    assert_eq!(header.update, Some((2004, 3)));
    assert_eq!(header.author, "James Jessiman");
    assert_eq!(header.license, "Licensed under CC BY 4.0 : see CAreadme.txt");
    assert_eq!(header.category, None);
    assert_eq!(header.category(), "Brick");
}

#[test]
fn takes_a_helper_files_category_without_its_tilde() {
    let header = Header::read("0 ~Slope Brick 45  2 x  2 Inverted (Obsolete)\n0 !LDRAW_ORG Part UPDATE 2025-03\n");
    assert_eq!(header.category(), "Slope");
    let header = Header::read("0 ~Winch  2 x  4 x  2 Base\n0 !LDRAW_ORG Part\n0 !CATEGORY ~Winch\n");
    assert_eq!(header.category(), "~Winch", "a category line is kept as it is");
}

#[test]
fn reads_a_category_line_and_an_original_tag() {
    let header = Header::read("0 Plate  1 x  2\n0 !LDRAW_ORG Part ORIGINAL\n0 !CATEGORY Technic\n");
    assert_eq!(header.file_type, "Part");
    assert_eq!(header.update, None);
    assert_eq!(header.category(), "Technic");
}

#[test]
fn parses_the_lines_that_draw() {
    let file = LdrawFile::parse(
        "0 Test\n\
         0 BFC INVERTNEXT\n\
         1 4 1 2 3 1 0 0 0 1 0 0 0 1 s\\sub part.dat\n\
         2 24 0 0 0 1 1 1\n\
         3 0x2FF0000 0 0 0 1 0 0 0 1 0\n\
         4 16 0 0 0 1 0 0 1 1 0 0 1 0\n\
         5 24 0 0 0 1 0 0 0 1 0 0 0 1\n\
         0 BFC CERTIFY CW\n",
    )
    .unwrap();
    assert_eq!(
        file.lines,
        [
            Line::Bfc {
                clockwise: None,
                invert_next: true
            },
            Line::Reference {
                color: 4,
                position: [1.0, 2.0, 3.0],
                rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                file: "s\\sub part.dat".to_owned(),
            },
            Line::Edge {
                color: 24,
                ends: [[0.0; 3], [1.0; 3]]
            },
            Line::Face {
                color: 0x2FF_0000,
                corners: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
            },
            Line::Face {
                color: 16,
                corners: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
            },
            Line::Bfc {
                clockwise: Some(true),
                invert_next: false
            },
        ]
    );
}

#[test]
fn refuses_a_malformed_line_and_names_it() {
    let short = LdrawFile::parse("0 Test\n3 16 0 0 0 1 0 0\n").unwrap_err();
    assert!(format!("{short:#}").contains("line 2"), "{short:#}");
    let infinite = LdrawFile::parse("3 16 0 0 0 1 0 0 inf 1 0\n").unwrap_err();
    assert!(format!("{infinite:#}").contains("not a finite number"), "{infinite:#}");
    let unknown = LdrawFile::parse("7 16 0 0 0\n").unwrap_err();
    assert!(format!("{unknown:#}").contains("not an LDraw line type"), "{unknown:#}");
}

#[test]
fn finds_files_whatever_their_case_and_separator() {
    let dir = tempfile::tempdir().unwrap();
    write_files(
        dir.path(),
        &[
            ("PARTS/3001.DAT", BRICK),
            ("PARTS/S/3001S01.DAT", "0 Subpart\n"),
            ("Parts/stud.dat", "0 A part that shadows the primitive\n"),
            ("p/STUD.DAT", "0 Stud\n"),
            ("p/48/4-4cyli.dat", "0 Cylinder\n"),
            ("parts/readme.txt", "not a part\n"),
        ],
    );
    let library = Library::open(dir.path()).unwrap();
    assert_eq!(Library::key(" S\\3001S01.DAT "), "s/3001s01.dat");
    assert!(library.contains(&Library::key("s\\3001s01.dat")));
    assert!(library.contains(&Library::key("48\\4-4CYLI.DAT")));
    assert!(library.is_primitive("48/4-4cyli.dat"));
    assert!(!library.is_primitive("stud.dat"), "parts/ is searched before p/");
    assert_eq!(library.parts(), ["3001.dat", "stud.dat"]);
    assert_eq!(library.read("3001.dat").unwrap().header.description, "Brick  2 x  4");
    assert_eq!(part_name("3062b.dat"), "3062b");
}

#[test]
fn refuses_a_folder_with_no_parts_folder() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("p/stud.dat", "0 Stud\n")]);
    assert!(Library::open(dir.path()).is_err());
}

// LDraw's own descriptions and types, in its British spelling.
// cspell:disable
/// A file of each kind CNV-2 and KND-2 name, with its description and type as LDraw's library has
/// them: among them, files the new order makes a print or a sticker though they start with `~`, and
/// descriptions KND-2a's words must and must not catch.
const KNOWN: [(&str, &str, &str, Kind); 22] = [
    ("3001", "Brick  2 x  4", "Part UPDATE 2026-11", Kind::Plain),
    (
        "3062b",
        "Brick  1 x  1 Round with Hollow Stud",
        "Part UPDATE 2022-02",
        Kind::Plain,
    ),
    (
        "73983",
        "Hinge Plate  1 x  4 (Complete)",
        "Shortcut UPDATE 2024-04",
        Kind::Assembly,
    ),
    (
        "3001p11",
        "Brick  2 x  4 with Yellow Car Grille Pattern",
        "Part UPDATE 2014-01",
        Kind::Printed,
    ),
    (
        "3626bp01",
        "Minifig Head with Standard Grin Pattern (Blocked Hollow Stud)",
        "Part UPDATE 2022-05",
        Kind::Printed,
    ),
    (
        "003238a",
        "Sticker Minifig Shield Triangular with Crown on Dark Pink Background",
        "Part UPDATE 2020-03",
        Kind::Sticker,
    ),
    (
        "10040",
        "~Motor Pull Back  8 x  4 x  0.667 - Top",
        "Part UPDATE 2024-11",
        Kind::Helper,
    ),
    (
        "3660a",
        "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
        "Part UPDATE 2025-03",
        Kind::Helper,
    ),
    (
        "20460p00",
        "~Minifig Leg Left with White Lower Leg Pattern (Obsolete)",
        "Part UPDATE 2023-03",
        Kind::Printed,
    ),
    (
        "4150c07",
        "~Tile  2 x  2 Round with Lifepreserver Sticker (Shortcut) (Obsolete)",
        "Shortcut UPDATE 2025-09",
        Kind::Sticker,
    ),
    (
        "92241",
        "Figure Friends Girl Torso without Pattern",
        "Part UPDATE 2012-03",
        Kind::Plain,
    ),
    (
        "u586",
        "~Figure Fabuland Bird Head without Pattern",
        "Part UPDATE 2024-02",
        Kind::Helper,
    ),
    (
        "60601p04",
        "Glass for Window  1 x  2 x  2 without Sill with Woman Playing Piano Pattern",
        "Part UPDATE 2022-04",
        Kind::Printed,
    ),
    (
        "809",
        "Baseplate 24 x 40 with Rounded Corners, Driveways and Set EU360/US580 Dot Pattern",
        "Part UPDATE 2015-01",
        Kind::Printed,
    ),
    ("100", "~Moved to 3665", "Part UPDATE 1998-06", Kind::Redirect),
    (
        "003437b",
        "=Sticker  2.6 x  5.5 with Black \"International TRANSPORT\" on Yellow",
        "Part Alias UPDATE 2020-01",
        Kind::Alias,
    ),
    (
        "55167",
        "=Plane Aft Section  8 x 16 x  7 with Light Bluish Grey Bottom and Blue Stripes Pattern",
        "Shortcut Alias UPDATE 2016-01",
        Kind::Alias,
    ),
    (
        "23065",
        "~_Ball 52mm Diameter Dark Grey (Obsolete)",
        "Part Physical_Colour UPDATE 2025-09",
        Kind::PhysicalColor,
    ),
    (
        "23167",
        "~_Electric Technic Micro-Scout Grey/Black (Obsolete)",
        "Shortcut Physical_Colour UPDATE 2019-02",
        Kind::PhysicalColor,
    ),
    (
        "14301k01",
        "~Hose Flexible 11.5L End Segment",
        "Part Flexible_Section UPDATE 2018-02",
        Kind::FlexibleSection,
    ),
    (
        "s/3001s01",
        "~Brick  2 x  4 without Front and Back Faces",
        "Subpart UPDATE 2004-03",
        Kind::Other,
    ),
    ("stud", "Stud", "Primitive UPDATE 2012-01", Kind::Other),
];
// cspell:enable

#[test]
fn classes_known_files_of_each_kind() {
    for (name, description, file_type, kind) in KNOWN {
        let header = Header::read(&format!(
            "0 {description}\n0 Name: {name}.dat\n0 !LDRAW_ORG {file_type}\n"
        ));
        assert_eq!(Kind::of(&header), kind, "{name}");
        assert_eq!(
            kind.is_converted(),
            matches!(kind, Kind::Plain | Kind::Assembly),
            "{name}"
        );
    }
}

#[test]
fn tells_an_obsolete_file_by_its_description() {
    assert!(is_obsolete(
        "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)"
    ));
    assert!(is_obsolete("~Technic Axle  4 (obsolete)"));
    assert!(!is_obsolete("~Winch  2 x  4 x  2 Base"));
    assert!(!is_obsolete("Obsolete Brick"));
}

#[test]
fn cuts_the_print_code_from_a_name_and_keeps_the_assembly_suffix() {
    for (name, plain) in [
        ("3001p01", Some("3001")),
        ("973p1a", Some("973")),
        ("3626bp01", Some("3626b")),
        ("73200bpx1", Some("73200b")),
        ("98138pn5", Some("98138")),
        ("4493pw1", Some("4493")),
        ("u9496p01c01", Some("u9496c01")),
        ("809", None),
        ("3001", None),
        ("u9496c01", None),
        ("p01", None),
        ("3001p1", None),
        ("3001p12345", None),
    ] {
        assert_eq!(plain_name(name).as_deref(), plain, "{name}");
    }
}
