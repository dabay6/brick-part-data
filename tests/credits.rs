//! LIC-2, LIC-3 and LIC-4: the credits name each source with its version, link and license and the
//! files each license covers, list every author of every LDraw file used, and carry the trademark
//! statement; the license texts come from the sources; the readme says what is where, how a reader
//! treats what it does not know, how it opens a design through the lookup, how it searches for a part, and
//! what a suspect grid is (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FND-12, FND-13).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::checks::results::Checks;
use brick_part_data::connections::by_hand::{JointKind, Without};
use brick_part_data::connections::fits::Fits;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::credits;
use brick_part_data::package::index::{Build, Index, IndexPart};
use brick_part_data::package::version::Version;
use brick_part_data::tables::renames::{Rename, RenameKind};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{names, pins, write_files};

/// A library with a redirect by Carol and the colors' file by LDraw.org, and a Shadow Library.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3001old.dat",
                "0 ~Moved to 3001\n0 Author: Carol\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
                 0 !LICENSE Licensed under CC BY 2.0 and CC BY 4.0 : see CAreadme.txt\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
            ),
            ("ldraw/parts/3001.dat", "0 Brick  2 x  4\n0 Author: Alice\n"),
            (
                "ldraw/LDConfig.ldr",
                "0 LDraw.org Configuration File\n0 Author: LDraw.org\n",
            ),
            ("ldraw/CAlicense4.txt", "Attribution 4.0 International\n"),
            ("ldraw/calicense.TXT", "Attribution 2.0\n"),
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
        ],
    );
}

fn index() -> Index {
    let part = |name: &str, credits: Option<BTreeMap<String, BTreeSet<String>>>| IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick: true,
        description: String::new(),
        category: String::new(),
        credits,
        shape: None,
        connections: None,
        grid: None,
        missing: BTreeMap::new(),
    };
    Index {
        format_version: 1,
        version: "1.0.0".to_owned(),
        build: Build::of_this_program(),
        sources: pins(),
        checks: Checks::default(),
        parts: vec![
            part(
                "3001",
                Some(BTreeMap::from([("CC BY 4.0".to_owned(), names(&["Alice", "Bob"]))])),
            ),
            part(
                "3002",
                Some(BTreeMap::from([
                    ("CC BY 2.0".to_owned(), names(&["Bob"])),
                    ("CC BY 4.0".to_owned(), names(&["Bob"])),
                ])),
            ),
            part("3003", None),
        ],
    }
}

fn rename(name: &str) -> Rename {
    Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: "3001".to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    }
}

#[test]
fn credits_every_author_of_the_shapes_the_rename_files_and_the_colors() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let ldraw = dir.path().join("ldraw");
    let library = Library::open(&ldraw).unwrap();
    let renames = [rename("3001old"), rename("gone")];
    let authors = credits::authors(&index(), &library, &renames, &ldraw).unwrap();
    assert_eq!(
        authors,
        BTreeMap::from([
            ("CC BY 2.0".to_owned(), names(&["Bob", "Carol"])),
            ("CC BY 4.0".to_owned(), names(&["Alice", "Bob", "Carol", "LDraw.org"])),
        ])
    );
}

#[test]
fn the_credits_name_each_source_its_license_what_it_covers_and_every_author() {
    let authors = BTreeMap::from([
        ("CC BY 2.0".to_owned(), names(&["Bob"])),
        ("CC BY 4.0".to_owned(), names(&["Alice", "Bob"])),
    ]);
    let text = credits::credits(&pins(), &authors);
    for expected in [
        "The LDraw Parts Library, https://library.ldraw.org, up to update 2026-11.",
        "These licenses cover `shapes/`, `grids/`, `colors.json`,",
        "`renames.json`, `lookup.json`, `changes.json` and `index.json`, and the parts' names, their descriptions and the replaced numbers in `search.json`.",
        "https://github.com/RolandMelkert/LDCadShadowLibrary, commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of",
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
        "The tube points in `connections/` are worked out from the LDraw library's files, whose authors are named below, and are offered under CC BY-SA 4.0 with the rest of the folder.",
        "downloaded on 2026-12-15: the",
        "mappings in `catalog.json`, and the other numbers in `search.json`. The data is sourced from Rebrickable",
        "LEGO is a trademark of the LEGO Group, which does not sponsor, authorize or endorse this data.",
        "### CC BY 2.0\n\n- Bob\n\n### CC BY 4.0\n\n- Alice\n- Bob\n",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}

#[test]
fn the_readme_says_how_exact_a_point_is_and_that_its_place_is_good_for_one_release() {
    let readme = credits::readme(Version::parse("2.0.4").unwrap(), &Fits::default());
    for expected in [
        "## Reading a connection point\n",
        // How a reader makes the directions exact.
        "they can be slightly off one unit long or off square, since LDraw writes a turn\nwith rounded numbers, and a few are off square by several degrees.",
        "keep y, make x square to it, and take z square to both, on the side it already is.",
        // When a length means something.
        "The length of y then multiplies the lengths in `secs`, and the length x and z share multiplies the radii\nthere",
        "Take those lengths\nbefore making the directions one unit long.",
        // The place in the list.
        "A point's place in its part's list is good for one release: do not carry it over from another.",
        "The first\nrelease after 2.0.3 gave some parts points they had lacked, which moved others to later places",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(readme.find("## What is where").unwrap() < readme.find("## Reading a connection point").unwrap());
    assert!(readme.find("## Reading a connection point").unwrap() < readme.find("## Hinges").unwrap());
}

#[test]
fn the_readme_says_which_old_names_are_placed_otherwise_than_ldraw_places_them() {
    let readme = credits::readme(Version::parse("2.0.8").unwrap(), &Fits::default());
    let expected = "Two,\n  `32531` and `32532`, are not placed as LDraw's own files say when those turn the brick a \
                    quarter turn:\n  the brick each name stood for was not turned.";
    assert!(readme.contains(expected), "{expected}\n---\n{readme}");
}

#[test]
fn the_readme_says_how_a_reader_searches_for_a_part() {
    let readme = credits::readme(Version::parse("2.0.7").unwrap(), &Fits::default());
    for expected in [
        "## Searching for a part\n\nA program in which a person searches for a part to place reads `search.json`.",
        "It needs `index.json` only for\na part's category and credits.",
        // What the three maps hold.
        "- `parts`: the name of every part to offer, with its description.",
        "- `numbers`: each number that leads to parts of other names, with the list of those parts.",
        "both\n  are listed, Rebrickable's first.",
        "- `without_print`: the name of a plain part, with the list of Rebrickable's numbers for its prints",
        // How a number is found, and in which order.
        "To find one, write what the person typed in lower case. Take the parts whose\nlist in `without_print` holds it, then those `numbers` gives for it, then the part of that name in `parts`,\neach part once.",
        "Show a part that came from `without_print` as lacking its print.",
        // How words are.
        "To find words, look for them in the descriptions, ignoring case.",
        "Release 2.0.6 and those before it have no `search.json`.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(!readme.contains("parts pickers"), "{readme}");
    assert!(readme.find("## Opening a design").unwrap() < readme.find("## Searching for a part").unwrap());
    assert!(readme.find("## Searching for a part").unwrap() < readme.find("## What is where").unwrap());
}

#[test]
fn the_readme_says_how_a_shaft_a_hole_and_a_clip_are_read() {
    let readme = credits::readme(Version::parse("2.0.5").unwrap(), &Fits::default());
    for expected in [
        // What the points are, and their lines.
        "what is said above of the lengths in `secs` holds for that `length` too.",
        "- It runs toward the point's -y, through the sections in the order of `secs`.",
        "- It starts at `position`, or has its middle there when `center` is `true`. A `center` left out is `false`.",
        // Whose rules these are, and what is left out.
        "LDCad's page on them\nis https://www.melkert.net/LDCad/tech/meta.",
        "What this readme says the designer does is not on that page: it is how\none brick designer that reads these releases joins parts, and a reader can choose otherwise.",
        "This readme does not say which shafts fit which holes and\nclips: how wide, how deep or how far askew.",
        // The words that a point can have.
        "designer joins a shaft to a hole or a clip only when both have the same one, or neither has any.",
        "so the designer lets a joined pair\n  slide when either of the two says `true`.",
        "The designer also takes a clip to slide unless it says `false`, which\n  differs from LDCad's page, since a bar can be held anywhere along its length.",
        "Joining does not need it. The designer uses a few to choose what it offers while a part is being placed",
        "- `mirror` matters only to the converter that makes these files.",
        "The designer does\n  not read it.",
        // Which ends are closed, and how a stud goes in.
        "`caps` says which ends of a `cyl` point's line are closed, as LDCad's page has it. End A is where the line starts,\nand end B is the far one:",
        "- `none`: both are open.\n- `one`: B is closed on a hole, and A on a shaft.\n- `two`: both are closed.\n- `A` or `B`: that one is closed.",
        "Which end of a hole a shaft goes in at, and which way round, is not on LDCad's page, and was read off the points.",
        "In a hole whose `caps` is `A` the mouth is end B: the stud's foot is\nthere, and the two lines run opposite ways.",
        // One bore listed twice.
        "The designer takes two mouths at one place that face the same way as one, for one stud, and lets a shaft in when\nany of the holes does.",
        // A stud's hollow.
        "A stud's hollow takes a bar, and is written in one of two ways. This is not on LDCad's page, and was read off the\npoints. The designer takes both as a hole like any other:",
        "- As a hole of its own, `R 4 4`, that starts at the top of the stud and runs down into it, as on Technic brick\n  `3700`.",
        "- As the narrow last section of a hole open at both ends that comes up through the part: `R 4 8`, after `R 6 20`,\n  on `3062b`. A bar enters it from the top, at the hole's end B.",
        "An `id` does not tell it: `studO` is on most hollows, and also on the studs round them.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(
        readme.find("## Reading a connection point").unwrap() < readme.find("`caps` says which ends").unwrap()
            && readme.find("`caps` says which ends").unwrap() < readme.find("## Hinges").unwrap()
    );
}

#[test]
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
    let readme = credits::readme(Version::parse("2.0.2").unwrap(), &Fits::default());
    for expected in [
        "## Tubes\n",
        // What a tube is, where its point stands and which way a stud enters.
        "A stud also fits inside a tube, half a stud off the studs' own grid.",
        "- `position` is the tube's mouth, the middle of its open end.",
        "- A stud enters along minus Y of the `orientation`: the matrix's second column, turned round, points\n  from the mouth into the tube. A reader makes that direction one unit long.",
        // Its length.
        "- The length of that column, times 4 LDU, is the length of the tube as its tube file draws it: 4 for a\n  plate's and 20 for a brick's, and less than a stud's 4 for a few. A tube under a sloped ceiling is longer\n  than that on its high side.",
        "- `values` is empty.",
        // The project's own type, and when to take one.
        "`tube` is this project's own type. The LDCad Shadow Library leaves tubes out on purpose: a reader that took\nthem all the time would snap parts half a stud off. So a reader should take a tube point only when the\nperson asks for it.",
        "A stud seated in a tube is a join like any other.",
        // No promise that a stud fits.
        "A tube point does not promise that the tube is empty or that a real stud fits: another piece of an assembly\nmay sit in it, and the part's solid grid shows that.",
        // The tubes of a part, and the sockets at the same mouth.
        "The tubes of a part are its tube points. Some of them stand where the part also has an ordinary socket at the\nsame mouth, facing the same way: a point of type `cyl` whose `gender` is `F` and whose first section is round\nand 6 LDU in radius. A reader should take such a pair as one place:",
        "- When the part has another ordinary socket beside it, the place is a tube's, and a reader takes it only when\n  the person asks for tubes.",
        "A socket is beside it when its mouth is less than 20 LDU away, it faces the\n  same way, and it has no tube point at its own mouth.",
        "- With none beside it, the place is the socket's, and a reader takes it without being asked.",
        // A socket closed where its line starts, as the wing plates have them.
        "But when its `caps` is `A`, both are turned round: its mouth is the far end of its line, and a\nstud enters along plus Y.",
        "on part `54383` the socket that starts at `[10, 4, -20]` and the tube point at\n`[10, 8, -20]` have one mouth and face the same way.",
        // A tube drawn another way.
        "A tube a part draws without one of those files has a point\nwhen it was placed by hand, marked `added`, and may be missing otherwise.",
        // The order.
        "In a part's file the tube points follow the Shadow Library's points and those placed by hand, so adding them\nmoved no point",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(!readme.contains("650"), "a number each release would change");
    let (tubes, grids) = (
        readme.find("## Tubes").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
    assert!(readme.find("## Balls").unwrap() < tubes && tubes < grids);
}

#[test]
fn the_readme_says_how_a_tire_joins_its_wheel_and_glass_its_frame() {
    let without = |part: &str, kind| Without {
        part: part.to_owned(),
        kind,
        why: "Nothing fits it.".to_owned(),
    };
    let mut fits = Fits {
        library_groups: ["rim42_31".to_owned(), "rim8_6".to_owned()].into(),
        ..Fits::default()
    };
    let readme = |fits: &Fits| credits::readme(Version::parse("2.0.4").unwrap(), fits);
    let text = readme(&fits);
    for expected in [
        "## Tires on wheels and glass in frames\n",
        "- it has `added`, or its `group` is one of these groups of the LDCad Shadow Library's:\n\n  - `rim42_31`\n  - `rim8_6`\n\n",
        "Two fit points join when their `group` is the same and their `gender` opposite",
        "group's name can change in a later release, so a reader compares the names and keeps none of its own.",
        "two y directions along one line, the axle. Any turn\n  about it is right, and so is either way round.",
        "- For `box`, put the two positions at one place and all three directions the same way.",
        "One with `filled` set to `true` takes none",
        "`filled` itself moved no point.",
        "take one partner between them. Wheel `6014a` has two such points.",
        "The `rim8_6` point of wheel `2927` is a mistake of its too: no tire goes on that wheel.",
        "A frame such as `60593` also has a hinge point, for glass that opens.",
        "may have a tire a few LDU from its place.",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
    assert!(!text.contains("were looked at"), "nothing was left without a point");
    let (tubes, own, grids) = (
        text.find("## Tubes").unwrap(),
        text.find("## Tires on wheels").unwrap(),
        text.find("## Suspect grids").unwrap(),
    );
    assert!(tubes < own && own < grids);
    fits.without = vec![
        without("2997", JointKind::Tire),
        without("7860", JointKind::Tire),
        without("2918", JointKind::Glass),
    ];
    let text = readme(&fits);
    for expected in [
        "These tires were looked at and have no fit point, since nothing was found that they go on or in: `2997`, `7860`.",
        "These glass parts were looked at and have no fit point, since nothing was found that they go on or in: `2918`.",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}

#[test]
fn the_readme_says_how_other_made_to_fit_points_join() {
    let readme = credits::readme(Version::parse("2.0.5").unwrap(), &Fits::default());
    for expected in [
        // Which points, and whose rules these are.
        "## Other made-to-fit points\n",
        "This part is about the points of type `gen` that are neither balls with a `placement` of `free` nor fit points.",
        "LDCad's page says only that\nsuch points match by `group` alone, and that `bounding` helps to choose between pairs that are close together.",
        "The\nrest of this is what the designer does (see above), but for two pieces of advice, which are this project's own.",
        // Which two join.
        "- Two such points join when one's `gender` is `M` and the other's `F`, and they have the same `group`, or neither\n  has one. One with a `group` and one without never join.",
        "A few groups have points of one `gender` only, and\n  those join nothing.",
        "joins only a socket, which is `sph` too, and only one with the\n  same `bounding`.",
        "This holds too when just one of the\n  two is `free`.",
        "join whatever their `bounding`, since parts that fit can differ in\n  it: window `60592` and its lattice pane `38320` do, by half an LDU.",
        "Without a `group`, they join only when their\n  `bounding` is the same.",
        // How the two are placed.
        "- Put the positions of points of other shapes at one place and their y directions the same way. Their x directions\n  are the same way too, or opposite. When either `bounding` starts with `cyl`, any turn about y is right.",
        // Points that are taken, and groups that let too much through.
        "- A point takes one partner at a time. `filled` is set only on fit points, so an assembly can list other points\n  that are taken and do not say so. This project's advice: look for a partner in the same part that is in place\n  already, and take both as used.",
        "This project's advice: with a choice of partners, take one with the\n  same `bounding` first.",
        // Where the part on balls sends a reader.
        "balls that are not `free` included. The part on other made-to-fit points, below, says how for\nthose balls and for the other points of type `gen` that are not fit points.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(!readme.contains("is not said here"), "it is said now");
    let (fits, own, grids) = (
        readme.find("## Tires on wheels").unwrap(),
        readme.find("## Other made-to-fit points").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
    assert!(fits < own && own < grids);
}

#[test]
fn copies_the_license_texts_from_the_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let out = dir.path().join("out");
    credits::write_licenses(&dir.path().join("ldraw"), &dir.path().join("shadow"), &out).unwrap();
    let read = |name: &str| fs::read_to_string(out.join("licenses").join(name)).unwrap();
    assert_eq!(read("CC-BY-4.0.txt"), "Attribution 4.0 International\n");
    assert_eq!(read("CC-BY-2.0.txt"), "Attribution 2.0\n");
    assert_eq!(read("CC-BY-SA-4.0.md"), "Attribution-ShareAlike 4.0 International\n");
    fs::remove_file(dir.path().join("shadow/LICENSE.md")).unwrap();
    let error = credits::write_licenses(&dir.path().join("ldraw"), &dir.path().join("shadow"), &out).unwrap_err();
    assert!(error.to_string().ends_with("has no LICENSE.md"), "{error}");
}

#[test]
fn the_readme_says_what_is_where_and_which_license_covers_it() {
    let dir = tempfile::tempdir().unwrap();
    credits::write(
        dir.path(),
        Version::parse("1.2.3").unwrap(),
        &pins(),
        &BTreeMap::new(),
        &Fits::default(),
    )
    .unwrap();
    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    for expected in [
        "# Part data 1.2.3\n",
        "This is format version 2. A reader ignores fields it does not know, in the index and\n\
         in every other JSON file of the release, and connection points of types it does not know, and\n\
         refuses only a `format_version` it does not know.",
        "## Opening a design\n\nA reader opening a design file goes through `lookup.json`,",
        "write it in lower case, read `\\` as `/`, and remove a trailing\n`.dat`.",
        "- A string, for a part drawn as itself: `s`, as it has a shape, then `c` if it has connection",
        "- `[\"r\", part]`, for an old name drawn as another part, and `[\"p\", part]`, for a printed part",
        "- `[\"n\", reason]`, for a name with no shape: `sticker`, `flexible-section` (a piece of a bendable",
        "A reader shows as having no shape a name the lookup does not hold, which this release does not know",
        "It takes a part's file paths only from\nthe entry of a name the lookup holds, never by building a path from a name in a design file.",
        "cache them by the release's `version`.",
        "With `shown_plain`, that name is\nthe plain part of a printed part, which a reader shows as a stand-in.",
        "- `lookup.json`: every name a design can use, and what it draws (see above).",
        "- `search.json`: every part to offer in a search with its description, and the numbers that lead to it",
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
        "## Hinges and where they stop\n",
        "- the same `seq`, one with `genderofs` `M` and the other with `F`; or\n",
        "## Balls and how far they tilt\n",
        "A reader still pairs points of every\nother type itself, balls that are not `free` included.",
        "every part that has such a point as having changed connection points, but no point moved.",
        "Direction 0 tilts the ball's `out` toward the socket's `up`, and the others follow every 22.5 degrees,\nby the right-hand rule about the socket's `out`.",
        "take the tilt by straight\ninterpolation",
        "The angle is the turn about the first\nhalf's y direction, by the right-hand rule, from its x direction to the second half's.",
        "mean\nthe same: no known stop, so it turns freely.",
        "A joint that a design places outside every free range is not to be moved or refused, only left without a\nstop.",
        "They come from drawn shapes, not\nfrom real parts, so they can be a few degrees off. A release has no friction and no click steps.",
        "- `joints/`: CC BY-SA 4.0 too",
        "## Suspect grids\n",
        "`suspect` is `true` when the grid's solid cubes fill less\nthan 2% of the grid's own box",
        "`false` means only that this test did not\ntrip, not that the grid is right",
        "- `shapes/<part>.glb`:",
        "the release's `run-report.json`, beside the archive, lists them.",
        "- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.",
        "A point with\n  `added` set to `true` was placed by hand by brick-part-data, whatever its type; a point of type `tube`\n  without it was worked out by brick-part-data from the LDraw files (see below); every other point is the\n  LDCad Shadow Library's.",
        "The tube points are worked out from the LDraw library's files, and are offered under that license with\n  the rest of the folder.",
        "- `catalog.json`: data sourced from Rebrickable",
        "- `search.json`: the parts' names, their descriptions and the replaced numbers come from LDraw files, and are\n  under those files' licenses, as `index.json` is; the other numbers are sourced from Rebrickable, under its\n  terms.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(dir.path().join("CREDITS.md").is_file());
}
