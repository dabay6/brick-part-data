# Part-data converter, plan 2 of 7: resolving LDraw parts into shapes: implementation plan

<!-- The words this plan's tasks add to the project's word list, for this file before they run. -->
<!-- cspell:words meshopt meshoptimizer cyli invertnext jessiman rrggbb powi dedup -->
<!-- cspell:ignoreRegExp /Physical_Colour/g -->

**Goal:** Convert every plain part and plain assembly in the LDraw library into a meshopt-compressed GLB shape, read each one back and check it against the triangles its LDraw files resolve to, and list every part with its shape's checksums and credits, or why it has none.

**Architecture:** Two new areas of the library crate, each a module with its children, both under the one `brick-part-data` program plan 1 started. `ldraw` reads the unpacked library: `library` finds files whatever their case or separator, `file` parses a file's header and drawing lines, `classify` says which files are converted, and `resolve` follows references into triangles and edge lines with their credits, keeping primitives in one cache all threads share. `shapes` turns a resolved part into a shape: `mesh` quantizes it to 16-bit positions with smooth normals and gives its content checksum, `glb` writes and reads the GLB, `check` runs CHK-1 and CHK-3 on what `glb` read back, and `convert` does this for every part on every core and writes the list. A new `shapes` command runs it locally or in a workflow (RUN-1). The index, color table and release package come in plan 6; they read the list this plan writes.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** CNV-1, CNV-1a, CNV-2, CNV-3, CNV-4, CNV-5, OUT-2a, OUT-3, CHK-1, CHK-3, LIC-2a

Plan 2 of 7 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 publishing. OUT-2a is implemented here for shapes; plans 3 and 4 add the connection-point and grid checksums. CHK-2 and CHK-2a, the reference meshes, move to plan 6 (owner's call): plan 6 makes the references from the spikes' Python converter before its own checks run, and remakes them from this converter's output when a source changes, as CHK-2a says. RUN-1 and RUN-2 are met here for shapes (a `shapes` command, and a part whose shape fails is listed with the reason); plan 6 finishes them with the index and run report. The converter is written fresh: the Rust spike is a reference for its approach and numbers only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1).
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written; LDraw's own words (its `Physical_Colour` type and its part descriptions) are quoted as they are.
- A file in `parts/` is converted when its whole `!LDRAW_ORG` type, the words before any update tag, is exactly `Part` or `Shortcut`, and its description neither starts with `~` nor contains "Sticker" or "Pattern", case ignored (CNV-2).
- File names are matched without regard to case, with `\` and `/` the same, on every operating system (CNV-3).
- A reference loop stops that branch, and the part is listed as failed with the loop's file names (CNV-4).
- Studs are drawn from the files the parts name, never the logo variants (CNV-5).
- A shape is one GLB using `EXT_meshopt_compression` and `KHR_mesh_quantization`, both required; signed 16-bit positions on a 1/64 LDU grid around the bounding box's center, or the smallest power-of-two step that fits; the offset and step are the node's translation and scale; triangles grouped by color, main color 16 its own group; edge lines kept, conditional lines dropped; BFC winding; smooth shading across shallow folds with no edge line; the authors and licenses in the copyright field (OUT-3, LIC-2a).
- A content checksum is the SHA-256 of a canonical form: each triangle as its corners in whole 1/64 LDU, smallest corner first with its winding kept, with its color; each edge line's smaller end first, with its color; each list sorted (OUT-2a).
- CHK-1: every triangle kept is in the GLB, each corner within half the step plus 0.001 LDU of the resolved corner; triangles of zero area and exact duplicates are dropped by design and counted; nothing else is missing. CHK-3: the mesh is non-empty, its coordinates finite, every index in range.
- A part that fails its shape is still listed, with the reason (RUN-2); a failed check withholds the shape.
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- Plan 2 carries the shapes core: CNV-*, OUT-3, the shape checksum of OUT-2a, CHK-1, CHK-3 and LIC-2a. The color table (OUT-6), the index (OUT-1, OUT-2) and CHK-2 come in plan 6. Owner's call.
- The command writes `<out>/shapes/<name>.glb` and `<out>/shapes.json`, a list of every converted part with its kind, description, category, and either its shape (file, SHA-256, content checksum, step, triangle counts, credits) or why it has none. Plan 6 builds the index from it. Session's call.
- Parsing is strict: a drawing line of type 1 to 5 with too few fields, a number that does not read or is not finite, or an unknown line type fails the file, and so the part, with the line's number. A reference to a file the library lacks fails the part too, naming the chain that reached it. A part with a guessed shape would break the "looks misshapen" anti-goal; a failed one is listed. Session's call.
- Edge lines in color 24 (the edge color) stay 24 when the file they are in is placed in another color: LDraw has no number for "the edge color of red", and the reader draws 24 as the edge color of the part's main color. Session's call.
- Smooth shading: two faces sharing a triangle edge are shaded together when they meet at under 35 degrees and no edge line joins the same two points; each corner's normal is the area-weighted mean of the faces it is shaded with. 35 degrees rounds LDraw's 16-sided cylinders (22.5 degrees between faces) and keeps 45-degree chamfers sharp. An edge line that only partly covers a triangle edge does not harden it. Builder's call (spec: Left to the builder).
- Every material is `doubleSided`, so a face from a file that is not BFC-certified never disappears from the back; certified faces still wind front-facing, which keeps the smooth normals consistent. Session's call.
- One resolver cache, shared by all threads, holds only primitives (files in `p/`), which most parts reach; parts and subparts are resolved each time they are reached. On the LDraw library the spikes used, all 7,821 converted parts took 12 s and peaked at 747 MB on 16 threads, against the spike's 12 GB for meshes and grids together; plan 7 measures it on the runner (RUN-7). Session's call.
- meshopt is told to write vertex codec version 0, the only one `EXT_meshopt_compression` allows: the bundled meshoptimizer 1.3 writes version 1 by default. The index codec's default, version 1, is allowed. Session's call, from reading the crate.
- Vertices are ordered by first use, triangles then edge lines, as meshopt's fetch optimization orders them, written here rather than called: the crate's `optimize_vertex_fetch_remap` cuts its table to the vertices triangles use, which loses the vertices only edge lines use. Session's call.
- Index buffers are 16-bit up to 65,535 vertices, 32-bit above. Session's call.
- The offset is on the step's grid, so every stored position decodes to an exact multiple of the step in the part's coordinates. A vertex only edge lines use gets the normal (0, -1, 0), LDraw's up, since glTF asks for unit normals. Session's call.
- The content checksum is always taken at 1/64 LDU from the resolved triangles, whatever step the GLB uses, and hashes a text line per triangle and per edge line. Session's call.
- CHK-1's tolerance is checked on each axis. Session's call.
- The category is the `!CATEGORY` line, or the description's first word as written. Session's call.
- Licenses are credited as `CC BY 4.0`, `CC BY 2.0` (which LDraw writes as "CCAL version 2.0"), or the line's text; the GLB's copyright names the LDraw Parts Library with its link, then each license with its authors. Session's call.
- `sources::pins` gains `sha256_bytes` beside `sha256_file`, reusing its hex writer. Session's call.
- `tests/common/mod.rs` gains `write_files`; the tests that write only zip archives say so with `#[expect(dead_code, ...)]`, as `tests/cli.rs` already does. Session's call.
- cspell ignores LDraw's `Physical_Colour` type by pattern, and the known-files test keeps LDraw's descriptions, in their British spelling, inside a `cspell:disable` block. Session's call.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates, and the whole library converted with no part failing CHK-1 or CHK-3, the same list on 1 and 16 threads, and five shapes (3001, 3003, 3701, 2780, 32000) read back by three.js with meshopt's decoder at their LDU sizes.

## Review focus

- **How shapes look.** No test can see shading: the angle, T-junctions in LDraw's meshes that break smooth groups, and faces from uncertified files. Task 6 is the owner's look; plan 6's review page samples more.
- **The real library's odd files.** Tests use small made-up files. The strict parser could fail a real part on a line no test has; the planning run failed none, and Task 6's run on the pinned sources shows the count.
- **Edge color 24 in assemblies.** An assembly that places a black tire on a red wheel draws the tire's edges in the edge color of the main color, not black's. Seen only by eye.
- **Classification count.** The exact-type rule converts 6,286 plain parts and 1,535 assemblies on the spikes' library, 28 plain parts fewer than the spike's rule; the difference is in the type words. Task 6's list shows the real counts.
- **Memory and time on the runner.** 747 MB and 12 s on 16 local threads; plan 7 measures the hosted runner.
### Task 1: Read LDraw files and find them in the library

**Implements:** CNV-1a, CNV-2, CNV-3

**Test:** `cargo test --locked --test ldraw`

**Files:** `tests/common/mod.rs`, `tests/archive.rs`, `tests/pins.rs`, `tests/ldraw.rs`, `src/lib.rs`, `src/ldraw.rs`, `src/ldraw/file.rs`, `src/ldraw/library.rs`, `src/ldraw/classify.rs`, `cspell.json`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: the crate from plan 1.
- Produces: the module `ldraw`, and in it `file::{Point, Color, MAIN_COLOR, Header, Line, LdrawFile}` (`Header::read(&str)`, `Header::category()`, `LdrawFile::parse(&str) -> Result<LdrawFile>`), `library::Library` (`open(&Path) -> Result<Library>`, `key(&str) -> String`, `parts()`, `contains`, `is_primitive`, `text(&str) -> Result<String>`, `read(&str) -> Result<LdrawFile>`) with `library::part_name(&str) -> &str`, and `classify::Kind` (`of(&Header)`, `is_converted()`). The shared test helper `write_files(&Path, &[(&str, &str)])`.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/common/mod.rs
<<<<<<< find
//! What the integration tests share: writing a zip archive to test against.
=======
//! What the integration tests share: writing a zip archive, or a folder of files, to test against.
>>>>>>> replace
<<<<<<< find
    writer.finish().unwrap();
}
=======
    writer.finish().unwrap();
}

/// Writes each file, by its path under `root` and its text, making the folders it needs.
pub fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}
>>>>>>> replace
```

```rust edit path=tests/archive.rs
<<<<<<< find
mod common;
=======
#[expect(dead_code, reason = "these tests write zip archives, never a folder of files")]
mod common;
>>>>>>> replace
```

```rust edit path=tests/pins.rs
<<<<<<< find
mod common;
=======
#[expect(dead_code, reason = "these tests write zip archives, never a folder of files")]
mod common;
>>>>>>> replace
```

```rust path=tests/ldraw.rs
//! CNV-2 and CNV-3: reading LDraw files, finding them whatever their case or separator, and telling
//! which are converted.

use brick_part_data::ldraw::classify::Kind;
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
/// A file of each kind CNV-2 names, with its description and type as LDraw's library has them.
const KNOWN: [(&str, &str, &str, Kind); 15] = [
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
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test ldraw
```

Expected: fails to build: `brick_part_data` has no module `ldraw`.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod sources;
=======
pub mod ldraw;
pub mod sources;
>>>>>>> replace
```

```rust path=src/ldraw.rs
//! The LDraw parts library: finding its files, reading them, telling which parts are converted, and
//! resolving a part into the triangles and lines it draws (CNV-2 to CNV-5, LIC-2a).

pub mod classify;
pub mod file;
pub mod library;
```

```rust path=src/ldraw/file.rs
//! One LDraw file: its header and the lines that draw it. Everything read is untrusted data.

use anyhow::{Context, Result, bail};

/// A point in LDraw units (LDU), in a file's own coordinates.
pub type Point = [f64; 3];

/// An LDraw color number: a code from the color table, or a direct color `0x2RRGGBB` read as its
/// number.
pub type Color = u32;

/// LDraw's main color: the color the part is placed in.
pub const MAIN_COLOR: Color = 16;

/// A file's header: the description and the meta lines before the first line that draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Header {
    /// The first line's text, without its `0`.
    pub description: String,
    /// The `!LDRAW_ORG` type: its words before any update tag, such as `Part` or `Shortcut Alias`.
    pub file_type: String,
    /// The LDraw update the file was last changed in, from `UPDATE YYYY-RR`, as year and number.
    pub update: Option<(u16, u16)>,
    /// The `Author:` line's text.
    pub author: String,
    /// The `!LICENSE` line's text.
    pub license: String,
    /// The `!CATEGORY` line's text, when the file has one.
    pub category: Option<String>,
}

impl Header {
    /// Reads the header of a file's text. A header never fails to read: a missing field is empty.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let mut header = Self::default();
        for (number, line) in lines(text).enumerate() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("0") => {}
                Some(_) => break,
                None => continue,
            }
            let rest = line[1..].trim();
            if number == 0 {
                rest.clone_into(&mut header.description);
            } else if let Some(author) = rest.strip_prefix("Author:") {
                author.trim().clone_into(&mut header.author);
            } else if let Some(license) = rest.strip_prefix("!LICENSE") {
                license.trim().clone_into(&mut header.license);
            } else if let Some(category) = rest.strip_prefix("!CATEGORY") {
                header.category = Some(category.trim().to_owned());
            } else if let Some(org) = rest.strip_prefix("!LDRAW_ORG") {
                let mut words = org.split_whitespace();
                let mut file_type = Vec::new();
                while let Some(word) = words.next() {
                    if word == "UPDATE" {
                        header.update = words.next().and_then(update);
                        break;
                    }
                    if word == "ORIGINAL" {
                        break;
                    }
                    file_type.push(word);
                }
                header.file_type = file_type.join(" ");
            }
        }
        header
    }

    /// The part's category: the `!CATEGORY` line, or the description's first word when there is none.
    #[must_use]
    pub fn category(&self) -> &str {
        match &self.category {
            Some(category) => category,
            None => self.description.split_whitespace().next().unwrap_or_default(),
        }
    }
}

/// A `YYYY-RR` update name as year and number.
fn update(text: &str) -> Option<(u16, u16)> {
    let (year, number) = text.split_once('-')?;
    Some((year.parse().ok()?, number.parse().ok()?))
}

/// One line of a file that matters for its shape. Comments, other meta lines and conditional lines
/// (type 5) are left out.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// A `0 BFC` line: the winding it sets, if any, and whether it inverts the next reference.
    Bfc {
        /// `Some(true)` for `CW`, `Some(false)` for `CCW`, `None` when the line names neither.
        clockwise: Option<bool>,
        /// Whether the line says `INVERTNEXT`.
        invert_next: bool,
    },
    /// A type 1 line: another file, placed by a position and a rotation.
    Reference {
        /// The color the file is drawn in; `MAIN_COLOR` passes the parent's on.
        color: Color,
        /// The file's origin in this file's coordinates.
        position: Point,
        /// The rotation, row by row: `a b c d e f g h i`.
        rotation: [f64; 9],
        /// The file's name as written.
        file: String,
    },
    /// A type 2 line: an edge line.
    Edge {
        /// The line's color.
        color: Color,
        /// Its two ends.
        ends: [Point; 2],
    },
    /// A type 3 or type 4 line: a triangle or a four-sided face, its corners in the file's order.
    Face {
        /// The face's color.
        color: Color,
        /// Three or four corners.
        corners: Vec<Point>,
    },
}

/// A parsed file: its header and the lines that matter for its shape.
#[derive(Clone, Debug, PartialEq)]
pub struct LdrawFile {
    /// The file's header.
    pub header: Header,
    /// Its lines, in order.
    pub lines: Vec<Line>,
}

impl LdrawFile {
    /// Parses a file's text.
    ///
    /// # Errors
    ///
    /// Fails on a line of type 1 to 5 with too few numbers, a number that does not read or is not
    /// finite, or a line of any other type, naming the line's number.
    pub fn parse(text: &str) -> Result<Self> {
        let mut parsed = Vec::new();
        for (index, line) in lines(text).enumerate() {
            if let Some(line) = parse_line(line).with_context(|| format!("line {}", index + 1))? {
                parsed.push(line);
            }
        }
        Ok(Self {
            header: Header::read(text),
            lines: parsed,
        })
    }
}

/// A file's lines, each trimmed. A `\r` before a line end is dropped with the rest of the spaces.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').map(str::trim)
}

fn parse_line(line: &str) -> Result<Option<Line>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some(&kind) = words.first() else {
        return Ok(None);
    };
    let need = |count: usize| {
        if words.len() < count {
            bail!("a type {kind} line needs {count} fields, this one has {}", words.len());
        }
        Ok(())
    };
    Ok(match kind {
        "0" => bfc(&words[1..]),
        "1" => {
            need(15)?;
            let numbers = numbers::<12>(&words[2..14])?;
            let mut rotation = [0.0; 9];
            rotation.copy_from_slice(&numbers[3..]);
            Some(Line::Reference {
                color: color(words[1])?,
                position: [numbers[0], numbers[1], numbers[2]],
                rotation,
                file: words[14..].join(" "),
            })
        }
        "2" => {
            need(8)?;
            let n = numbers::<6>(&words[2..8])?;
            Some(Line::Edge {
                color: color(words[1])?,
                ends: [[n[0], n[1], n[2]], [n[3], n[4], n[5]]],
            })
        }
        "3" | "4" => {
            let count = if kind == "3" { 3 } else { 4 };
            need(2 + 3 * count)?;
            let mut corners = Vec::with_capacity(count);
            for corner in 0..count {
                corners.push(numbers::<3>(&words[2 + 3 * corner..5 + 3 * corner])?);
            }
            Some(Line::Face {
                color: color(words[1])?,
                corners,
            })
        }
        "5" => {
            need(14)?;
            numbers::<12>(&words[2..14])?;
            color(words[1])?;
            None
        }
        _ => bail!("`{kind}` is not an LDraw line type"),
    })
}

/// A `0 BFC` line's winding and `INVERTNEXT`, or `None` for any other meta line.
fn bfc(words: &[&str]) -> Option<Line> {
    if words.first() != Some(&"BFC") {
        return None;
    }
    let mut clockwise = None;
    let mut invert_next = false;
    for word in &words[1..] {
        match word.to_ascii_uppercase().as_str() {
            "CW" => clockwise = Some(true),
            "CCW" => clockwise = Some(false),
            "INVERTNEXT" => invert_next = true,
            _ => {}
        }
    }
    Some(Line::Bfc { clockwise, invert_next })
}

fn color(word: &str) -> Result<Color> {
    let parsed = match word.strip_prefix("0x").or_else(|| word.strip_prefix("0X")) {
        Some(hex) => Color::from_str_radix(hex, 16),
        None => word.parse(),
    };
    parsed.with_context(|| format!("`{word}` is not a color number"))
}

fn numbers<const N: usize>(words: &[&str]) -> Result<[f64; N]> {
    let mut out = [0.0; N];
    for (slot, word) in out.iter_mut().zip(words) {
        let value: f64 = word.parse().with_context(|| format!("`{word}` is not a number"))?;
        if !value.is_finite() {
            bail!("`{word}` is not a finite number");
        }
        *slot = value;
    }
    Ok(out)
}
```

```rust path=src/ldraw/library.rs
//! Finding files in an unpacked LDraw library. Names are matched without regard to case, and `\` and
//! `/` are the same, as LDraw requires, on every operating system (CNV-3).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::ldraw::file::LdrawFile;

/// The files of an unpacked LDraw library, by key: a file's path under `parts/` or `p/`, in lower
/// case, with `/` between folders, such as `3001.dat`, `s/3001s01.dat` or `48/4-4cyli.dat`.
#[derive(Clone, Debug)]
pub struct Library {
    files: HashMap<String, Found>,
    parts: Vec<String>,
}

#[derive(Clone, Debug)]
struct Found {
    path: PathBuf,
    primitive: bool,
}

impl Library {
    /// Indexes the library whose `parts/` and `p/` folders are in `root`, the archive's `ldraw`
    /// folder. A key found in both folders is the one in `parts/`, as LDraw's search order says.
    ///
    /// # Errors
    ///
    /// Fails when `root` has no `parts` folder, or a folder cannot be read.
    pub fn open(root: &Path) -> Result<Self> {
        let mut library = Self {
            files: HashMap::new(),
            parts: Vec::new(),
        };
        let mut found_parts = false;
        let mut folders: Vec<(String, PathBuf)> = Vec::new();
        for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push((entry.file_name().to_string_lossy().to_lowercase(), entry.path()));
            }
        }
        folders.sort();
        for (name, path) in &folders {
            if name == "parts" {
                found_parts = true;
                library.walk(path, "", false)?;
            }
        }
        for (name, path) in &folders {
            if name == "p" {
                library.walk(path, "", true)?;
            }
        }
        if !found_parts {
            bail!("{} has no parts folder", root.display());
        }
        library.parts.sort();
        Ok(library)
    }

    fn walk(&mut self, dir: &Path, prefix: &str, primitive: bool) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .with_context(|| format!("reading {}", dir.display()))?
            .collect::<std::io::Result<_>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                self.walk(&path, &format!("{prefix}{name}/"), primitive)?;
            } else if Path::new(&name).extension().is_some_and(|extension| extension == "dat") {
                let key = format!("{prefix}{name}");
                if self.files.contains_key(&key) {
                    continue;
                }
                if !primitive && prefix.is_empty() {
                    self.parts.push(key.clone());
                }
                self.files.insert(key, Found { path, primitive });
            }
        }
        Ok(())
    }

    /// The key a reference names: trimmed, lower case, `\` written as `/`.
    #[must_use]
    pub fn key(reference: &str) -> String {
        reference.trim().to_lowercase().replace('\\', "/")
    }

    /// The keys of the files directly in `parts/`, sorted: the files that may be parts.
    #[must_use]
    pub fn parts(&self) -> &[String] {
        &self.parts
    }

    /// Whether the library holds a file under this key.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.files.contains_key(key)
    }

    /// Whether the file is a primitive, from `p/`.
    #[must_use]
    pub fn is_primitive(&self, key: &str) -> bool {
        self.files.get(key).is_some_and(|found| found.primitive)
    }

    /// The text of the file under this key. Bytes that are not UTF-8 are replaced.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn text(&self, key: &str) -> Result<String> {
        let Some(found) = self.files.get(key) else {
            bail!("{key} is not in the library");
        };
        let bytes = fs::read(&found.path).with_context(|| format!("reading {}", found.path.display()))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The parsed file under this key.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or parsed.
    pub fn read(&self, key: &str) -> Result<LdrawFile> {
        LdrawFile::parse(&self.text(key)?).with_context(|| format!("reading {key}"))
    }
}

/// A part's name: its key without `.dat`, such as `3001` or `3062b` (OUT-2).
#[must_use]
pub fn part_name(key: &str) -> &str {
    key.strip_suffix(".dat").unwrap_or(key)
}
```

```rust path=src/ldraw/classify.rs
//! Which files are converted: plain parts and plain assemblies, by their header (CNV-2).

use crate::ldraw::file::Header;

/// What kind of file a file in `parts/` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A plain part: type `Part`, converted.
    Plain,
    /// A plain assembly: type `Shortcut`, converted.
    Assembly,
    /// A printed part: its description contains "Pattern".
    Printed,
    /// A sticker: its description contains "Sticker".
    Sticker,
    /// A helper file: its description starts with `~`.
    Helper,
    /// A redirect: its description starts with `~Moved to`.
    Redirect,
    /// `Part Alias` or `Shortcut Alias`: the same part under a second number.
    Alias,
    /// `Part Physical_Colour` or `Shortcut Physical_Colour`: a part fixed in one color.
    PhysicalColor,
    /// `Part Flexible_Section`: a piece of a bendable part.
    FlexibleSection,
    /// Any other type, or none.
    Other,
}

impl Kind {
    /// The kind of a file, from its header: its whole `!LDRAW_ORG` type, then its description, case
    /// ignored for "Sticker" and "Pattern".
    #[must_use]
    pub fn of(header: &Header) -> Self {
        let description = header.description.as_str();
        let lower = description.to_lowercase();
        match header.file_type.as_str() {
            "Part" | "Shortcut" if description.starts_with("~Moved to") => Self::Redirect,
            "Part" | "Shortcut" if description.starts_with('~') => Self::Helper,
            "Part" | "Shortcut" if lower.contains("sticker") => Self::Sticker,
            "Part" | "Shortcut" if lower.contains("pattern") => Self::Printed,
            "Part" => Self::Plain,
            "Shortcut" => Self::Assembly,
            "Part Alias" | "Shortcut Alias" => Self::Alias,
            "Part Physical_Colour" | "Shortcut Physical_Colour" => Self::PhysicalColor,
            "Part Flexible_Section" => Self::FlexibleSection,
            _ => Self::Other,
        }
    }

    /// Whether files of this kind are converted: plain parts and plain assemblies.
    #[must_use]
    pub fn is_converted(self) -> bool {
        matches!(self, Self::Plain | Self::Assembly)
    }
}
```

```json edit path=cspell.json
<<<<<<< find
  "flagWords": [
=======
  "ignoreRegExpList": [
    "/Physical_Colour/g"
  ],
  "flagWords": [
>>>>>>> replace
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
clippy
dabay
eprintln
=======
clippy
cyli
dabay
dedup
eprintln
>>>>>>> replace
<<<<<<< find
idents
ldcad
=======
idents
invertnext
jessiman
ldcad
>>>>>>> replace
<<<<<<< find
melkert
println
=======
melkert
powi
println
>>>>>>> replace
<<<<<<< find
rebrickable
rustup
=======
rebrickable
rrggbb
rustup
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test ldraw
```

Expected: 7 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes; cspell finds no issue.

- [ ] **Step 6: Commit**

```sh
git add tests/common/mod.rs tests/archive.rs tests/pins.rs tests/ldraw.rs src/lib.rs src/ldraw.rs src/ldraw cspell.json .cspell/brick-part-data.txt
git commit -m "feat(ldraw): read LDraw files and tell which parts are converted"
```

Expected: one commit.

### Task 2: Resolve a part through its references

**Implements:** CNV-3, CNV-4, CNV-5, LIC-2a

**Test:** `cargo test --locked --test resolve`

**Files:** `tests/resolve.rs`, `src/ldraw.rs`, `src/ldraw/resolve.rs`

**Interfaces:**
- Consumes: `Library`, `LdrawFile`, `Line`, `Color`, `MAIN_COLOR` and `Point` from Task 1.
- Produces: `ldraw::resolve::{Triangle, Edge, Credits, Resolved, Resolver, license_name}`: `Resolver::new(&Library)` and `Resolver::resolve(&str) -> Result<Arc<Resolved>>`, which fails on a loop or a missing file, naming the files. `Resolver` is `Sync`, its primitive cache shared.

- [ ] **Step 1: Write the failing test**

```rust path=tests/resolve.rs
//! CNV-3 to CNV-5 and LIC-2a: resolving a part through its references, with their positions,
//! rotations, colors and winding, stopping at a loop, and gathering every file's authors and licenses.

use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::ldraw::resolve::{Resolver, Triangle, license_name};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

fn library(dir: &Path, files: &[(&str, &str)]) -> Library {
    write_files(dir, files);
    Library::open(dir).unwrap()
}

fn header(author: &str, license: &str) -> String {
    format!("0 Test\n0 Author: {author}\n0 !LDRAW_ORG Part\n0 !LICENSE {license}\n0 BFC CERTIFY CCW\n")
}

#[test]
fn places_a_reference_by_its_position_rotation_and_color() {
    let dir = tempfile::tempdir().unwrap();
    let sub = format!("{}3 16 1 0 0 0 1 0 0 0 1\n3 1 1 0 0 0 1 0 0 0 1\n", header("B", "x"));
    // A quarter turn about y, then moved 10 along x.
    let part = format!("{}1 4 10 0 0 0 0 1 0 1 0 -1 0 0 S\\SUB.DAT\n", header("A", "x"));
    let library = library(dir.path(), &[("parts/part.dat", &part), ("parts/s/sub.dat", &sub)]);
    let resolved = Resolver::new(&library).resolve("part.dat").unwrap();
    let corners = [[10.0, 0.0, -1.0], [10.0, 1.0, 0.0], [11.0, 0.0, 0.0]];
    assert_eq!(
        resolved.triangles,
        [Triangle { color: 4, corners }, Triangle { color: 1, corners }]
    );
}

#[test]
fn splits_four_sided_faces_and_keeps_edge_lines() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!(
        "{}4 16 0 0 0 1 0 0 1 1 0 0 1 0\n2 24 0 0 0 1 0 0\n5 24 0 0 0 1 0 0 0 1 0 0 0 1\n",
        header("A", "x")
    );
    let library = library(dir.path(), &[("parts/part.dat", &part)]);
    let resolved = Resolver::new(&library).resolve("part.dat").unwrap();
    let corners: Vec<[[f64; 3]; 3]> = resolved.triangles.iter().map(|t| t.corners).collect();
    assert_eq!(
        corners,
        [
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        ]
    );
    assert_eq!(resolved.edges.len(), 1, "the conditional line is dropped");
    assert_eq!(resolved.edges[0].color, 24);
}

#[test]
fn follows_the_winding_rules() {
    let dir = tempfile::tempdir().unwrap();
    let face = "3 16 0 0 0 1 0 0 0 1 0\n";
    let clockwise = format!("0 Clockwise\n0 BFC CERTIFY CW\n{face}");
    let plain = format!("0 Plain\n0 BFC CERTIFY CCW\n{face}");
    let part = format!(
        "{}1 16 0 0 0 {IDENTITY} s/cw.dat\n\
         0 BFC INVERTNEXT\n1 16 0 0 0 {IDENTITY} s/ccw.dat\n\
         1 16 0 0 0 -1 0 0 0 1 0 0 0 1 s/ccw.dat\n\
         0 BFC INVERTNEXT\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 s/ccw.dat\n\
         1 16 0 0 0 {IDENTITY} s/ccw.dat\n",
        header("A", "x")
    );
    let library = library(
        dir.path(),
        &[
            ("parts/part.dat", &part),
            ("parts/s/cw.dat", &clockwise),
            ("parts/s/ccw.dat", &plain),
        ],
    );
    let resolved = Resolver::new(&library).resolve("part.dat").unwrap();
    let corners: Vec<[[f64; 3]; 3]> = resolved.triangles.iter().map(|t| t.corners).collect();
    let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let mirrored = [-1.0, 0.0, 0.0];
    assert_eq!(
        corners,
        [
            [c, b, a],                      // written clockwise: reversed
            [c, b, a],                      // INVERTNEXT: reversed
            [[0.0, 1.0, 0.0], mirrored, a], // a mirroring rotation: reversed
            [a, mirrored, [0.0, 1.0, 0.0]], // mirrored and inverted: as written
            [a, b, c],                      // INVERTNEXT applies to one reference only
        ]
    );
}

#[test]
fn stops_at_a_reference_loop_and_names_its_files() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(
        dir.path(),
        &[
            (
                "parts/loop.dat",
                &format!("{}1 16 0 0 0 {IDENTITY} s\\a.dat\n", header("A", "x")),
            ),
            ("parts/s/a.dat", &format!("0 A\n1 16 0 0 0 {IDENTITY} S\\B.dat\n")),
            ("parts/s/b.dat", &format!("0 B\n1 16 0 0 0 {IDENTITY} s/a.dat\n")),
        ],
    );
    let error = Resolver::new(&library).resolve("loop.dat").unwrap_err();
    assert_eq!(error.to_string(), "a reference loop: s/a.dat -> s/b.dat -> s/a.dat");
}

#[test]
fn names_a_missing_file_and_how_it_was_reached() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(
        dir.path(),
        &[
            (
                "parts/part.dat",
                &format!("{}1 16 0 0 0 {IDENTITY} s\\a.dat\n", header("A", "x")),
            ),
            ("parts/s/a.dat", &format!("0 A\n1 16 0 0 0 {IDENTITY} gone.dat\n")),
        ],
    );
    let error = Resolver::new(&library).resolve("part.dat").unwrap_err();
    assert_eq!(
        error.to_string(),
        "gone.dat is not in the library, reached through part.dat -> s/a.dat"
    );
}

#[test]
fn draws_studs_from_the_files_named_with_no_logo() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(
        dir.path(),
        &[
            (
                "parts/part.dat",
                &format!("{}1 16 0 0 0 {IDENTITY} stud.dat\n", header("A", "x")),
            ),
            ("p/stud.dat", "0 Stud\n3 16 0 0 0 1 0 0 0 1 0\n"),
            (
                "p/stud-logo4.dat",
                "0 Stud with Logo\n3 16 5 5 5 6 5 5 5 6 5\n3 16 7 7 7 8 7 7 7 8 7\n",
            ),
            ("p/logo4.dat", "0 Logo\n3 16 5 5 5 6 5 5 5 6 5\n"),
        ],
    );
    let resolved = Resolver::new(&library).resolve("part.dat").unwrap();
    assert_eq!(resolved.triangles.len(), 1);
    assert_eq!(resolved.triangles[0].corners[1], [1.0, 0.0, 0.0]);
}

#[test]
fn credits_the_authors_of_every_file_under_each_license() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!(
        "{}1 16 0 0 0 {IDENTITY} stud.dat\n1 16 0 0 0 {IDENTITY} s/sub.dat\n",
        header("Alice [alice]", "Licensed under CC BY 4.0 : see CAreadme.txt")
    );
    let library = library(
        dir.path(),
        &[
            ("parts/part.dat", &part),
            (
                "parts/s/sub.dat",
                &header("Bob", "Licensed under CC BY 4.0 : see CAreadme.txt"),
            ),
            (
                "p/stud.dat",
                &header(
                    "James Jessiman",
                    "Redistributable under CCAL version 2.0 : see CAreadme.txt",
                ),
            ),
        ],
    );
    let resolver = Resolver::new(&library);
    let credits = &resolver.resolve("part.dat").unwrap().credits;
    let names = |license: &str| credits[license].iter().cloned().collect::<Vec<_>>();
    assert_eq!(credits.len(), 2);
    assert_eq!(names("CC BY 4.0"), ["Alice [alice]", "Bob"]);
    assert_eq!(names("CC BY 2.0"), ["James Jessiman"]);
    assert_eq!(
        resolver.resolve("part.dat").unwrap().credits,
        *credits,
        "the cached primitive keeps its credits"
    );
}

#[test]
fn names_each_license_as_it_is_credited() {
    assert_eq!(license_name("Licensed under CC BY 4.0 : see CAreadme.txt"), "CC BY 4.0");
    assert_eq!(
        license_name("Redistributable under CCAL version 2.0 : see CAreadme.txt"),
        "CC BY 2.0"
    );
    assert_eq!(license_name("Licensed under CC BY 2.0 : see CAreadme.txt"), "CC BY 2.0");
    assert_eq!(license_name(""), "no license stated");
    assert_eq!(license_name("Not redistributable"), "Not redistributable");
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test resolve
```

Expected: fails to build: `brick_part_data::ldraw` has no module `resolve`.

- [ ] **Step 3: Write the code**

```rust edit path=src/ldraw.rs
<<<<<<< find
pub mod library;
=======
pub mod library;
pub mod resolve;
>>>>>>> replace
```

```rust path=src/ldraw/resolve.rs
//! Resolving a part: following its references to other files, applying each one's position,
//! rotation, color and winding, until only triangles and edge lines are left (CNV-3 to CNV-5). It
//! also gathers the authors and licenses of every file it reaches (LIC-2a).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock};

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Line, MAIN_COLOR, Point};
use crate::ldraw::library::Library;

/// A triangle in its color, corners in front-facing (counter-clockwise) order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    /// The triangle's LDraw color.
    pub color: Color,
    /// Its corners.
    pub corners: [Point; 3],
}

/// An edge line in its color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// The line's LDraw color.
    pub color: Color,
    /// Its two ends.
    pub ends: [Point; 2],
}

/// The authors of every file a part reaches, under each license those files carry. The license is
/// `CC BY 4.0` or `CC BY 2.0` when the file's `!LICENSE` line names one, its text otherwise.
pub type Credits = BTreeMap<String, BTreeSet<String>>;

/// A resolved file: every triangle and edge line it draws, in its own coordinates, and its credits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    /// Its triangles, four-sided faces split in two.
    pub triangles: Vec<Triangle>,
    /// Its edge lines. Conditional lines are dropped (OUT-3).
    pub edges: Vec<Edge>,
    /// The authors and licenses of every file reached.
    pub credits: Credits,
}

/// Resolves parts of one library. Primitives, the files in `p/` that many parts reach, are resolved
/// once and kept, in one cache all threads share.
#[derive(Debug)]
pub struct Resolver<'a> {
    library: &'a Library,
    cache: RwLock<HashMap<String, Arc<Resolved>>>,
}

impl<'a> Resolver<'a> {
    /// A resolver for `library`, its cache empty.
    #[must_use]
    pub fn new(library: &'a Library) -> Self {
        Self {
            library,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Resolves the file under `key`, in its own coordinates.
    ///
    /// # Errors
    ///
    /// Fails when a file it reaches is missing or does not parse, or the references loop back on
    /// themselves, naming the files of the loop (CNV-4).
    pub fn resolve(&self, key: &str) -> Result<Arc<Resolved>> {
        self.resolve_in(key, &mut Vec::new())
    }

    fn resolve_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Arc<Resolved>> {
        if let Some(hit) = self.cache.read().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Ok(Arc::clone(hit));
        }
        if let Some(start) = chain.iter().position(|seen| seen == key) {
            bail!("a reference loop: {} -> {key}", chain[start..].join(" -> "));
        }
        if !self.library.contains(key) {
            if chain.is_empty() {
                bail!("{key} is not in the library");
            }
            bail!("{key} is not in the library, reached through {}", chain.join(" -> "));
        }
        let file = self.library.read(key)?;
        let mut out = Resolved::default();
        out.credits
            .entry(license_name(&file.header.license))
            .or_default()
            .extend((!file.header.author.is_empty()).then(|| file.header.author.clone()));
        chain.push(key.to_owned());
        let mut clockwise = false;
        let mut invert_next = false;
        for line in &file.lines {
            match line {
                Line::Bfc {
                    clockwise: winding,
                    invert_next: invert,
                } => {
                    clockwise = winding.unwrap_or(clockwise);
                    invert_next |= invert;
                    continue;
                }
                Line::Reference {
                    color,
                    position,
                    rotation,
                    file,
                } => {
                    let child = self.resolve_in(&Library::key(file), chain)?;
                    let flip = invert_next != (determinant(rotation) < 0.0);
                    let place = |point: &Point| moved(point, rotation, position);
                    out.triangles.extend(child.triangles.iter().map(|triangle| {
                        let [a, b, c] = triangle.corners.each_ref().map(place);
                        Triangle {
                            color: inherit(triangle.color, *color),
                            corners: if flip { [c, b, a] } else { [a, b, c] },
                        }
                    }));
                    out.edges.extend(child.edges.iter().map(|edge| Edge {
                        color: inherit(edge.color, *color),
                        ends: edge.ends.each_ref().map(place),
                    }));
                    for (license, authors) in &child.credits {
                        out.credits
                            .entry(license.clone())
                            .or_default()
                            .extend(authors.iter().cloned());
                    }
                }
                Line::Edge { color, ends } => out.edges.push(Edge {
                    color: *color,
                    ends: *ends,
                }),
                Line::Face { color, corners } => {
                    let mut corners = corners.clone();
                    if clockwise {
                        corners.reverse();
                    }
                    out.triangles.push(Triangle {
                        color: *color,
                        corners: [corners[0], corners[1], corners[2]],
                    });
                    if let Some(&fourth) = corners.get(3) {
                        out.triangles.push(Triangle {
                            color: *color,
                            corners: [corners[0], corners[2], fourth],
                        });
                    }
                }
            }
            invert_next = false;
        }
        chain.pop();
        let out = Arc::new(out);
        if self.library.is_primitive(key) {
            self.cache
                .write()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(key.to_owned(), Arc::clone(&out));
        }
        Ok(out)
    }
}

/// The name a `!LICENSE` line's license is credited under. LDraw writes CC BY 2.0 as "CCAL version
/// 2.0".
#[must_use]
pub fn license_name(text: &str) -> String {
    if text.contains("CC BY 4.0") {
        "CC BY 4.0".to_owned()
    } else if text.contains("CC BY 2.0") || text.contains("CCAL version 2.0") {
        "CC BY 2.0".to_owned()
    } else if text.is_empty() {
        "no license stated".to_owned()
    } else {
        text.to_owned()
    }
}

/// A child's color in its parent: the main color takes the reference's color.
fn inherit(child: Color, reference: Color) -> Color {
    if child == MAIN_COLOR { reference } else { child }
}

fn moved(point: &Point, rotation: &[f64; 9], position: &Point) -> Point {
    let row = |r: usize| rotation[3 * r] * point[0] + rotation[3 * r + 1] * point[1] + rotation[3 * r + 2] * point[2];
    [row(0) + position[0], row(1) + position[1], row(2) + position[2]]
}

fn determinant(r: &[f64; 9]) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test resolve
```

Expected: 8 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/resolve.rs src/ldraw.rs src/ldraw/resolve.rs
git commit -m "feat(ldraw): resolve parts with their winding, colors and credits"
```

Expected: one commit.

### Task 3: Build the quantized mesh and its content checksum

**Implements:** OUT-2a, OUT-3

**Test:** `cargo test --locked --test mesh`

**Files:** `tests/mesh.rs`, `src/lib.rs`, `src/shapes.rs`, `src/shapes/mesh.rs`, `src/sources/pins.rs`

**Interfaces:**
- Consumes: `Resolved`, `Triangle`, `Edge` from Task 2.
- Produces: the module `shapes`, and in it `mesh::{SMOOTH_ANGLE_DEGREES, GridPoint, Canonical, Mesh, content_checksum}`: `Mesh::build(&Resolved) -> Result<Mesh>`, `Mesh::step()`, `Canonical::new(&Resolved, shift)`, `content_checksum(&Resolved) -> String`; and the crate-only helpers `steps_per_ldu`, `grid`, `area_vector`, `first_corner` and `rotate` that Task 4's check uses. `sources::pins::sha256_bytes(&[u8]) -> String`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/mesh.rs
//! OUT-3 and OUT-2a: the quantized mesh a shape's GLB holds, and its content checksum.

use brick_part_data::ldraw::file::Point;
use brick_part_data::ldraw::resolve::{Edge, Resolved, Triangle};
use brick_part_data::shapes::mesh::{Mesh, content_checksum};

fn triangle(color: u32, corners: [Point; 3]) -> Triangle {
    Triangle { color, corners }
}

fn part(triangles: Vec<Triangle>, edges: Vec<Edge>) -> Resolved {
    Resolved {
        triangles,
        edges,
        ..Resolved::default()
    }
}

/// Each corner of each triangle as the mesh stores it, back in LDU.
fn corners(mesh: &Mesh) -> Vec<(u32, [Point; 3])> {
    let step = mesh.step();
    let at = |index: u32| {
        let position = mesh.positions[usize::try_from(index).unwrap()];
        [0, 1, 2].map(|axis| (f64::from(i32::try_from(mesh.offset[axis]).unwrap()) + f64::from(position[axis])) * step)
    };
    mesh.faces
        .iter()
        .flat_map(|(color, faces)| faces.iter().map(move |face| (*color, face.map(at))))
        .collect()
}

#[test]
fn stores_positions_around_the_center_at_a_64th_of_an_ldu() {
    let resolved = part(
        vec![triangle(
            16,
            [[100.0, 0.0, 0.0], [120.0, 0.0, 0.0], [100.0, -24.0, 0.5]],
        )],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.shift, 0);
    assert_eq!(mesh.step(), 1.0 / 64.0);
    assert_eq!(mesh.offset, [110 * 64, -12 * 64, 16]);
    assert_eq!(
        corners(&mesh),
        [(16, [[100.0, -24.0, 0.5], [100.0, 0.0, 0.0], [120.0, 0.0, 0.0]])]
    );
}

#[test]
fn uses_a_coarser_step_for_a_part_too_big_for_16_bits() {
    let resolved = part(
        vec![triangle(16, [[0.0, 0.0, 0.0], [1100.0, 0.0, 0.0], [0.0, 1.0, 0.0]])],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(
        mesh.step(),
        1.0 / 32.0,
        "550 LDU either side of the center is past 32767 / 64"
    );
    assert!(mesh.positions.iter().all(|p| p[0].unsigned_abs() <= 32767));
}

#[test]
fn drops_triangles_of_no_area_and_exact_duplicates_and_counts_them() {
    let corners_a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let resolved = part(
        vec![
            triangle(16, corners_a),
            triangle(16, [corners_a[1], corners_a[2], corners_a[0]]),
            triangle(4, corners_a),
            triangle(16, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]),
            triangle(16, [[0.0, 0.0, 0.0], [0.001, 0.0, 0.0], [0.0, 1.0, 0.0]]),
        ],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.zero_area, 2);
    assert_eq!(mesh.duplicates, 1);
    let colors: Vec<(u32, usize)> = mesh.faces.iter().map(|(color, faces)| (*color, faces.len())).collect();
    assert_eq!(
        colors,
        [(4, 1), (16, 1)],
        "grouped by color, the main color its own group"
    );
}

#[test]
fn refuses_a_part_with_nothing_to_draw() {
    assert!(Mesh::build(&part(vec![], vec![])).is_err());
    assert!(Mesh::build(&part(vec![triangle(16, [[0.0; 3], [1.0; 3], [2.0; 3]])], vec![])).is_err());
}

/// Two triangles sharing the edge from the origin to (0, 0, 10), the second turned by `degrees`
/// about it.
fn hinge(degrees: f64, edges: Vec<Edge>) -> Mesh {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let resolved = part(
        vec![
            triangle(16, [[0.0, 0.0, 0.0], [0.0, 0.0, 10.0], [-10.0, 0.0, 5.0]]),
            triangle(16, [[0.0, 0.0, 10.0], [0.0, 0.0, 0.0], [10.0 * cos, 10.0 * sin, 5.0]]),
        ],
        edges,
    );
    Mesh::build(&resolved).unwrap()
}

#[test]
fn shades_smoothly_across_a_shallow_fold_with_no_edge_line() {
    assert_eq!(
        hinge(10.0, vec![]).positions.len(),
        4,
        "the shared corners share one normal"
    );
    assert_eq!(
        hinge(60.0, vec![]).positions.len(),
        6,
        "a steep fold keeps a normal a face"
    );
    let line = Edge {
        color: 24,
        ends: [[0.0, 0.0, 0.0], [0.0, 0.0, 10.0]],
    };
    let hard = hinge(10.0, vec![line]);
    assert_eq!(hard.positions.len(), 6, "an edge line keeps the fold sharp");
    let [(color, lines)] = hard.lines.as_slice() else {
        panic!("one color of edge lines");
    };
    assert_eq!((*color, lines.len()), (24, 1));
    let ends = lines[0].map(|index| hard.positions[usize::try_from(index).unwrap()][2]);
    assert_eq!(
        ends.map(i16::unsigned_abs),
        [320, 320],
        "the line joins the hinge's ends, 5 LDU either side"
    );
}

#[test]
fn keeps_an_edge_line_whose_ends_no_triangle_has() {
    let resolved = part(
        vec![triangle(16, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])],
        vec![
            Edge {
                color: 24,
                ends: [[5.0, 5.0, 5.0], [0.0, 0.0, 0.0]],
            },
            Edge {
                color: 24,
                ends: [[0.0, 0.0, 0.0], [5.0, 5.0, 5.0]],
            },
            Edge {
                color: 0,
                ends: [[1.0, 1.0, 1.0], [1.0, 1.0, 1.0]],
            },
        ],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.positions.len(), 4);
    assert_eq!(mesh.normals[3], [0, -127, 0]);
    assert_eq!(
        mesh.lines,
        [(24, vec![[0, 3]])],
        "the duplicate and the line of no length are dropped"
    );
}

#[test]
fn checksums_content_not_order_or_rounding() {
    let a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let b = [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]];
    let line = Edge {
        color: 24,
        ends: [[0.0; 3], [1.0; 3]],
    };
    let turned = Edge {
        color: 24,
        ends: [[1.0; 3], [0.0; 3]],
    };
    let first = part(vec![triangle(16, a), triangle(4, b)], vec![line]);
    let reordered = part(
        vec![triangle(4, [b[2], b[0], b[1]]), triangle(16, a), triangle(16, a)],
        vec![turned, line],
    );
    let nudged = part(
        vec![triangle(16, [[0.001, 0.0, 0.0], a[1], a[2]]), triangle(4, b)],
        vec![line],
    );
    let recolored = part(vec![triangle(16, a), triangle(1, b)], vec![line]);
    let rewound = part(vec![triangle(16, [a[0], a[2], a[1]]), triangle(4, b)], vec![line]);
    let checksum = content_checksum(&first);
    assert_eq!(checksum.len(), 64);
    assert_eq!(content_checksum(&reordered), checksum);
    assert_eq!(content_checksum(&nudged), checksum);
    assert_ne!(content_checksum(&recolored), checksum);
    assert_ne!(content_checksum(&rewound), checksum);
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test mesh
```

Expected: fails to build: `brick_part_data` has no module `shapes`.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod ldraw;
=======
pub mod ldraw;
pub mod shapes;
>>>>>>> replace
```

```rust path=src/shapes.rs
//! Shapes: each converted part as one GLB file, checked against the triangles it was made from
//! (OUT-3, OUT-2a, CHK-1, CHK-3).

pub mod mesh;
```

```rust path=src/shapes/mesh.rs
//! The quantized mesh a shape's GLB holds (OUT-3), and the shape's content checksum (OUT-2a).

use std::fmt::Write as _;

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Resolved;
use crate::sources::pins::sha256_bytes;

/// Faces that meet at less than this angle, in degrees, and share no edge line are shaded smoothly
/// across their shared edge. Above the 22.5 degrees between the faces of LDraw's 16-sided cylinders,
/// below the 45 degrees of a chamfer.
pub const SMOOTH_ANGLE_DEGREES: f64 = 35.0;

/// The most a stored position may be from the offset, in steps: a signed 16-bit number.
const REACH: i64 = 32767;

/// A point on a step's grid, in whole steps from the part's origin.
pub type GridPoint = [i64; 3];

/// A part's triangles and edge lines on one grid, in a canonical form: each triangle rotated so its
/// smallest corner comes first, keeping its winding, each edge line's smaller end first, each list
/// sorted, with triangles of zero area, edge lines of zero length and exact duplicates dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Canonical {
    /// The triangles kept, with their colors.
    pub triangles: Vec<(Color, [GridPoint; 3])>,
    /// The edge lines kept, with their colors.
    pub edges: Vec<(Color, [GridPoint; 2])>,
    /// How many triangles were dropped for having no area on the grid.
    pub zero_area: usize,
    /// How many triangles were dropped as exact duplicates of one kept.
    pub duplicates: usize,
}

impl Canonical {
    /// Quantizes `resolved` to the grid whose step is `2^shift / 64` LDU.
    #[must_use]
    pub fn new(resolved: &Resolved, shift: i32) -> Self {
        let scale = steps_per_ldu(shift);
        let mut zero_area = 0;
        let mut triangles = Vec::with_capacity(resolved.triangles.len());
        for triangle in &resolved.triangles {
            let corners = triangle.corners.each_ref().map(|corner| grid(corner, scale));
            if area_vector(&corners) == [0; 3] {
                zero_area += 1;
            } else {
                triangles.push((triangle.color, smallest_first(corners)));
            }
        }
        let before = triangles.len();
        triangles.sort_unstable();
        triangles.dedup();
        let duplicates = before - triangles.len();
        let mut edges: Vec<(Color, [GridPoint; 2])> = resolved
            .edges
            .iter()
            .filter_map(|edge| {
                let [a, b] = edge.ends.each_ref().map(|end| grid(end, scale));
                (a != b).then(|| (edge.color, if a < b { [a, b] } else { [b, a] }))
            })
            .collect();
        edges.sort_unstable();
        edges.dedup();
        Self {
            triangles,
            edges,
            zero_area,
            duplicates,
        }
    }
}

/// The content checksum of a shape (OUT-2a): the SHA-256 of its canonical form on the 1/64 LDU grid,
/// one line a triangle (`t`, the color, the corners) and one line an edge line (`e`, the color, the
/// ends), whatever step its GLB stores.
#[must_use]
pub fn content_checksum(resolved: &Resolved) -> String {
    let canonical = Canonical::new(resolved, 0);
    let mut text = String::new();
    for (color, corners) in &canonical.triangles {
        let _ = write!(text, "t {color}");
        for [x, y, z] in corners {
            let _ = write!(text, " {x} {y} {z}");
        }
        text.push('\n');
    }
    for (color, ends) in &canonical.edges {
        let _ = write!(text, "e {color}");
        for [x, y, z] in ends {
            let _ = write!(text, " {x} {y} {z}");
        }
        text.push('\n');
    }
    sha256_bytes(text.as_bytes())
}

/// A shape as its GLB stores it: 16-bit positions around an offset, 8-bit normals, and triangles and
/// edge lines grouped by color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mesh {
    /// The step is `2^shift / 64` LDU: 0 for the finest, 1/64 LDU.
    pub shift: i32,
    /// The offset added to every position, in steps: the bounding box's center on the grid.
    pub offset: GridPoint,
    /// Each vertex's position, in steps from the offset.
    pub positions: Vec<[i16; 3]>,
    /// Each vertex's normal, as signed bytes, 127 for 1. A vertex only edge lines use points up.
    pub normals: Vec<[i8; 3]>,
    /// The triangles of each color, by color, as vertex indices.
    pub faces: Vec<(Color, Vec<[u32; 3]>)>,
    /// The edge lines of each color, by color, as vertex indices.
    pub lines: Vec<(Color, Vec<[u32; 2]>)>,
    /// How many triangles were dropped for having no area at this step.
    pub zero_area: usize,
    /// How many triangles were dropped as exact duplicates.
    pub duplicates: usize,
}

impl Mesh {
    /// The step between stored positions, in LDU.
    #[must_use]
    pub fn step(&self) -> f64 {
        1.0 / steps_per_ldu(self.shift)
    }

    /// Builds the mesh of a resolved part, at the finest step that fits 16 bits.
    ///
    /// # Errors
    ///
    /// Fails when the part has no triangle, none with an area, or a point that is not finite, or is
    /// too large for any step.
    ///
    /// # Panics
    ///
    /// Never on any input: it would mean a corner missing from the mesh's own list of corners, or a
    /// point outside 16 bits at the step chosen to hold every point.
    pub fn build(resolved: &Resolved) -> Result<Self> {
        if resolved.triangles.is_empty() {
            bail!("the part draws no triangles");
        }
        let (shift, offset) = fit(resolved)?;
        let canonical = Canonical::new(resolved, shift);
        if canonical.triangles.is_empty() {
            bail!("every triangle of the part has zero area");
        }
        let triangles = &canonical.triangles;

        let mut spots: Vec<GridPoint> = triangles.iter().flat_map(|(_, corners)| *corners).collect();
        spots.sort_unstable();
        spots.dedup();
        let spot = |point: &GridPoint| spots.binary_search(point).ok();
        let spot_of: Vec<usize> = triangles
            .iter()
            .flat_map(|(_, corners)| corners.map(|corner| spot(&corner).expect("every corner is a spot")))
            .collect();

        let normals = vertex_normals(triangles, &canonical.edges, &spot_of, &spot);
        let mut vertex_keys: Vec<(usize, [i8; 3])> = spot_of.iter().copied().zip(normals.iter().copied()).collect();
        let corner_keys = vertex_keys.clone();
        vertex_keys.sort_unstable();
        vertex_keys.dedup();
        let index = |key: &(usize, [i8; 3])| -> u32 {
            to_u32(vertex_keys.binary_search(key).expect("every corner's key is a vertex"))
        };

        let mut faces: Vec<(Color, Vec<[u32; 3]>)> = Vec::new();
        for (position, (color, _)) in triangles.iter().enumerate() {
            let corners = [0, 1, 2].map(|k| index(&corner_keys[3 * position + k]));
            match faces.last_mut() {
                Some((group_color, group)) if group_color == color => group.push(corners),
                _ => faces.push((*color, vec![corners])),
            }
        }

        let mut extra: Vec<GridPoint> = canonical
            .edges
            .iter()
            .flat_map(|(_, ends)| *ends)
            .filter(|end| spot(end).is_none())
            .collect();
        extra.sort_unstable();
        extra.dedup();
        let base = vertex_keys.len();
        let end_vertex = |end: &GridPoint| -> u32 {
            match spot(end) {
                Some(at) => to_u32(vertex_keys.partition_point(|key| key.0 < at)),
                None => to_u32(
                    base + extra
                        .binary_search(end)
                        .expect("every end off the triangles is an extra"),
                ),
            }
        };
        let mut lines: Vec<(Color, Vec<[u32; 2]>)> = Vec::new();
        for (color, ends) in &canonical.edges {
            let pair = ends.each_ref().map(end_vertex);
            match lines.last_mut() {
                Some((group_color, group)) if group_color == color => group.push(pair),
                _ => lines.push((*color, vec![pair])),
            }
        }

        let relative = |point: &GridPoint| -> [i16; 3] {
            [0, 1, 2].map(|axis| {
                i16::try_from(point[axis] - offset[axis]).expect("the step was chosen so every point fits 16 bits")
            })
        };
        let mut positions: Vec<[i16; 3]> = vertex_keys.iter().map(|(at, _)| relative(&spots[*at])).collect();
        let mut vertex_normals: Vec<[i8; 3]> = vertex_keys.iter().map(|(_, normal)| *normal).collect();
        positions.extend(extra.iter().map(relative));
        vertex_normals.extend(extra.iter().map(|_| [0, -127, 0]));

        Ok(Self {
            shift,
            offset,
            positions,
            normals: vertex_normals,
            faces,
            lines,
            zero_area: canonical.zero_area,
            duplicates: canonical.duplicates,
        })
    }
}

/// The finest step whose grid holds every point within 16 bits of the bounding box's center, and that
/// center on the grid.
fn fit(resolved: &Resolved) -> Result<(i32, GridPoint)> {
    let points = || {
        resolved
            .triangles
            .iter()
            .flat_map(|triangle| triangle.corners.iter())
            .chain(resolved.edges.iter().flat_map(|edge| edge.ends.iter()))
    };
    if points().flatten().any(|value| !value.is_finite()) {
        bail!("the part has a point that is not finite");
    }
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for point in points() {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    let center: Point = [0, 1, 2].map(|axis| f64::midpoint(low[axis], high[axis]));
    for shift in 0..=40 {
        let scale = steps_per_ldu(shift);
        let offset = grid(&center, scale);
        let fits = points().all(|point| {
            let at = grid(point, scale);
            (0..3).all(|axis| (at[axis] - offset[axis]).abs() <= REACH)
        });
        if fits {
            return Ok((shift, offset));
        }
    }
    bail!("the part is too large for 16-bit positions at any step")
}

/// Each corner's normal: the area-weighted mean of the faces it is shaded smoothly with. Two faces
/// are shaded smoothly across an edge they share when no edge line runs along it and they meet at
/// less than `SMOOTH_ANGLE_DEGREES`.
fn vertex_normals(
    triangles: &[(Color, [GridPoint; 3])],
    edges: &[(Color, [GridPoint; 2])],
    spot_of: &[usize],
    spot: &dyn Fn(&GridPoint) -> Option<usize>,
) -> Vec<[i8; 3]> {
    let areas: Vec<[f64; 3]> = triangles
        .iter()
        .map(|(_, corners)| area_vector(corners).map(to_f64))
        .collect();
    let units: Vec<[f64; 3]> = areas.iter().map(|area| unit(*area).unwrap_or([0.0; 3])).collect();

    let mut hard: Vec<(usize, usize)> = edges
        .iter()
        .filter_map(|(_, [a, b])| Some(ordered(spot(a)?, spot(b)?)))
        .collect();
    hard.sort_unstable();
    hard.dedup();

    // Each triangle edge: its two spots, lower first, and the corners at each.
    let mut sides: Vec<((usize, usize), usize, usize)> = Vec::with_capacity(spot_of.len());
    for face in 0..triangles.len() {
        for k in 0..3 {
            let (c, d) = (3 * face + k, 3 * face + (k + 1) % 3);
            let (low, high) = if spot_of[c] < spot_of[d] { (c, d) } else { (d, c) };
            sides.push(((spot_of[low], spot_of[high]), low, high));
        }
    }
    sides.sort_unstable();

    let limit = SMOOTH_ANGLE_DEGREES.to_radians().cos();
    let mut parent: Vec<usize> = (0..spot_of.len()).collect();
    let mut start = 0;
    while start < sides.len() {
        let key = sides[start].0;
        let end = start + sides[start..].iter().take_while(|side| side.0 == key).count();
        if hard.binary_search(&key).is_err() {
            for i in start..end {
                for j in i + 1..end {
                    let (_, low_i, high_i) = sides[i];
                    let (_, low_j, high_j) = sides[j];
                    if dot(units[low_i / 3], units[low_j / 3]) >= limit {
                        join(&mut parent, low_i, low_j);
                        join(&mut parent, high_i, high_j);
                    }
                }
            }
        }
        start = end;
    }

    let mut sums = vec![[0.0f64; 3]; spot_of.len()];
    for corner in 0..spot_of.len() {
        let root = find(&mut parent, corner);
        for axis in 0..3 {
            sums[root][axis] += areas[corner / 3][axis];
        }
    }
    (0..spot_of.len())
        .map(|corner| {
            let root = find(&mut parent, corner);
            let normal = unit(sums[root]).unwrap_or(units[corner / 3]);
            normal.map(to_byte)
        })
        .collect()
}

fn find(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn join(parent: &mut [usize], a: usize, b: usize) {
    let (a, b) = (find(parent, a), find(parent, b));
    parent[a.max(b)] = a.min(b);
}

fn ordered(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// Grid steps per LDU for the step `2^shift / 64`.
pub(crate) fn steps_per_ldu(shift: i32) -> f64 {
    64.0 / 2f64.powi(shift)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded coordinate in whole steps; one past i64 saturates, and the step search refuses it"
)]
pub(crate) fn grid(point: &Point, scale: f64) -> GridPoint {
    point.map(|value| (value * scale).round() as i64)
}

/// Twice the triangle's area, as the vector its winding points along.
pub(crate) fn area_vector(corners: &[GridPoint; 3]) -> [i128; 3] {
    let [first, second, third] = corners.map(|corner| corner.map(i128::from));
    let along = [0, 1, 2].map(|axis| second[axis] - first[axis]);
    let across = [0, 1, 2].map(|axis| third[axis] - first[axis]);
    [
        along[1] * across[2] - along[2] * across[1],
        along[2] * across[0] - along[0] * across[2],
        along[0] * across[1] - along[1] * across[0],
    ]
}

/// The corners rotated so the smallest comes first, keeping the winding.
fn smallest_first(corners: [GridPoint; 3]) -> [GridPoint; 3] {
    rotate(&corners, first_corner(&corners))
}

/// Which corner is the smallest, the one a canonical triangle starts with.
pub(crate) fn first_corner(corners: &[GridPoint; 3]) -> usize {
    (0..3).min_by_key(|&k| corners[k]).unwrap_or(0)
}

/// The three values rotated to start at `first`, keeping their order around.
pub(crate) fn rotate<T: Copy>(values: &[T; 3], first: usize) -> [T; 3] {
    [0, 1, 2].map(|k| values[(first + k) % 3])
}

fn unit(vector: [f64; 3]) -> Option<[f64; 3]> {
    let length = dot(vector, vector).sqrt();
    (length > 1e-12).then(|| vector.map(|value| value / length))
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[expect(
    clippy::cast_precision_loss,
    reason = "an area on the grid, far below 2^52 for any part that fits 16 bits"
)]
fn to_f64(value: i128) -> f64 {
    value as f64
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a unit component times 127, rounded and clamped to the byte's range"
)]
fn to_byte(value: f64) -> i8 {
    (value * 127.0).round().clamp(-127.0, 127.0) as i8
}

fn to_u32(index: usize) -> u32 {
    u32::try_from(index).expect("a mesh has fewer than 2^32 vertices")
}
```

```rust edit path=src/sources/pins.rs
<<<<<<< find
/// The newest LDraw update any part or primitive file in the library names on its `!LDRAW_ORG`
=======
/// The SHA-256 of `bytes`, in lower-case hexadecimal.
#[must_use]
pub fn sha256_bytes(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The newest LDraw update any part or primitive file in the library names on its `!LDRAW_ORG`
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test mesh
```

Expected: 7 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/mesh.rs src/lib.rs src/shapes.rs src/shapes/mesh.rs src/sources/pins.rs
git commit -m "feat(shapes): quantize parts into meshes with smooth normals"
```

Expected: one commit.

### Task 4: Write, read back and check the GLB

**Implements:** CNV-1, OUT-3, CHK-1, CHK-3, LIC-2a

**Test:** `cargo test --locked --test glb`

**Files:** `Cargo.toml`, `Cargo.lock` (updated by cargo), `tests/glb.rs`, `src/shapes.rs`, `src/shapes/glb.rs`, `src/shapes/check.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `Mesh` and the grid helpers from Task 3, `Resolved` and `Credits` from Task 2.
- Produces: `shapes::glb::{EXTENSIONS, write, read, Decoded, copyright}`: `write(&Mesh, &str) -> Result<Vec<u8>>`, `read(&[u8]) -> Result<Decoded>`, `copyright(&Credits) -> String`; `shapes::check::{ROUNDING, ShapeCheck, check}`: `check(&Resolved, &Decoded) -> Result<ShapeCheck>`, failing with `CHK-1: ...` or `CHK-3: ...`. The `meshopt` dependency.

- [ ] **Step 1: Write the failing test**

```rust path=tests/glb.rs
//! OUT-3, CHK-1, CHK-3 and LIC-2a: writing a shape's GLB, reading it back, and checking it against the
//! part it was made from.

use std::collections::{BTreeMap, BTreeSet};

use brick_part_data::ldraw::resolve::{Edge, Resolved, Triangle};
use brick_part_data::shapes::check::check;
use brick_part_data::shapes::glb::{self, EXTENSIONS, copyright};
use brick_part_data::shapes::mesh::Mesh;
use serde_json::Value;

/// A wedge: two colors of triangles, one of them the main color, and edge lines.
fn wedge() -> Resolved {
    let (a, b, c, d) = ([0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, -24.0, 0.0], [0.0, 0.0, 20.0]);
    Resolved {
        triangles: vec![
            Triangle {
                color: 16,
                corners: [a, c, b],
            },
            Triangle {
                color: 16,
                corners: [a, b, d],
            },
            Triangle {
                color: 4,
                corners: [a, d, c],
            },
            Triangle {
                color: 4,
                corners: [b, c, d],
            },
        ],
        edges: vec![
            Edge {
                color: 24,
                ends: [a, b],
            },
            Edge { color: 0, ends: [c, d] },
        ],
        ..Resolved::default()
    }
}

fn document(bytes: &[u8]) -> Value {
    let length = usize::try_from(u32::from_le_bytes(bytes[12..16].try_into().unwrap())).unwrap();
    serde_json::from_slice(&bytes[20..20 + length]).unwrap()
}

#[test]
fn writes_a_glb_a_reader_gets_back_in_ldu() {
    let resolved = wedge();
    let mesh = Mesh::build(&resolved).unwrap();
    let bytes = glb::write(&mesh, "the credits").unwrap();
    assert_eq!(&bytes[..4], b"glTF");
    assert_eq!(bytes.len() % 4, 0);

    let decoded = glb::read(&bytes).unwrap();
    assert_eq!(decoded.copyright, "the credits");
    assert_eq!(decoded.step, 1.0 / 64.0);
    let colors: Vec<u32> = decoded.faces.iter().map(|(color, _)| *color).collect();
    assert_eq!(colors, [4, 16]);
    let line_colors: Vec<u32> = decoded.lines.iter().map(|(color, _)| *color).collect();
    assert_eq!(line_colors, [0, 24]);
    let corners = [[0.0, -24.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 20.0], [20.0, 0.0, 0.0]];
    assert!(corners.iter().all(|corner| decoded.positions.contains(corner)));
    assert!(decoded.positions.iter().all(|position| corners.contains(position)));
    let result = check(&resolved, &decoded).unwrap();
    assert_eq!((result.triangles, result.zero_area, result.duplicates), (4, 0, 0));
}

#[test]
fn requires_both_extensions_and_meshopt_codec_version_0() {
    let bytes = glb::write(&Mesh::build(&wedge()).unwrap(), "").unwrap();
    let json = document(&bytes);
    for key in ["extensionsUsed", "extensionsRequired"] {
        assert_eq!(json[key], serde_json::json!(EXTENSIONS));
    }
    let node = &json["nodes"][0];
    assert_eq!(node["scale"], serde_json::json!([1.0 / 64.0, 1.0 / 64.0, 1.0 / 64.0]));
    assert_eq!(node["translation"], serde_json::json!([10.0, -12.0, 10.0]));
    assert!(
        json["materials"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["name"].as_str().unwrap().starts_with("ldraw:"))
    );
    let body_start = 20 + usize::try_from(u32::from_le_bytes(bytes[12..16].try_into().unwrap())).unwrap() + 8;
    for view in json["bufferViews"].as_array().unwrap().iter().take(2) {
        let ext = &view["extensions"]["EXT_meshopt_compression"];
        assert_eq!(ext["mode"], "ATTRIBUTES");
        let start = body_start + usize::try_from(ext["byteOffset"].as_u64().unwrap()).unwrap();
        assert_eq!(meshopt::decode_vertex_version(&bytes[start..]), Some(0));
    }
}

#[test]
fn uses_32_bit_indices_past_65535_vertices() {
    let triangles = 22_000;
    let faces: Vec<[u32; 3]> = (0..triangles).map(|t| [3 * t, 3 * t + 1, 3 * t + 2]).collect();
    let positions: Vec<[i16; 3]> = (0..3 * triangles)
        .map(|v| {
            let v = i16::try_from(v % 30_000).unwrap();
            [v, v / 3 + i16::from(v % 3 == 1), i16::from(v % 3 == 2)]
        })
        .collect();
    let mesh = Mesh {
        shift: 0,
        offset: [0; 3],
        normals: vec![[0, 127, 0]; positions.len()],
        positions,
        faces: vec![(16, faces.clone())],
        lines: vec![],
        zero_area: 0,
        duplicates: 0,
    };
    let bytes = glb::write(&mesh, "").unwrap();
    assert_eq!(document(&bytes)["accessors"][2]["componentType"], 5125);
    let decoded = glb::read(&bytes).unwrap();
    assert_eq!(decoded.positions.len(), 66_000);
    assert_eq!(decoded.faces[0].1.len(), faces.len());
}

#[test]
fn counts_the_triangles_dropped_by_design() {
    let mut resolved = wedge();
    let first = resolved.triangles[0];
    resolved.triangles.push(Triangle {
        color: 16,
        corners: [first.corners[1], first.corners[2], first.corners[0]],
    });
    resolved.triangles.push(Triangle {
        color: 16,
        corners: [[0.0; 3], [0.001, 0.0, 0.0], [0.0, 1.0, 0.0]],
    });
    let mesh = Mesh::build(&resolved).unwrap();
    let decoded = glb::read(&glb::write(&mesh, "").unwrap()).unwrap();
    let result = check(&resolved, &decoded).unwrap();
    assert_eq!((result.triangles, result.zero_area, result.duplicates), (4, 1, 1));
}

#[test]
fn fails_a_glb_that_lost_moved_or_gained_a_triangle() {
    let resolved = wedge();
    let decoded = glb::read(&glb::write(&Mesh::build(&resolved).unwrap(), "").unwrap()).unwrap();

    let mut lost = decoded.clone();
    lost.faces[0].1.pop();
    let error = check(&resolved, &lost).unwrap_err().to_string();
    assert!(error.starts_with("CHK-1: 1 triangles missing"), "{error}");

    let mut moved = decoded.clone();
    for position in &mut moved.positions {
        position[0] += 0.25;
    }
    assert!(check(&resolved, &moved).unwrap_err().to_string().starts_with("CHK-1"));

    let mut recolored = decoded.clone();
    recolored.faces[0].0 = 2;
    assert!(
        check(&resolved, &recolored)
            .unwrap_err()
            .to_string()
            .starts_with("CHK-1")
    );

    let mut fewer = resolved.clone();
    fewer.triangles.truncate(3);
    assert!(
        check(&fewer, &decoded)
            .unwrap_err()
            .to_string()
            .contains("1 in it that the part does not")
    );
}

#[test]
fn fails_an_unsound_mesh() {
    let resolved = wedge();
    let decoded = glb::read(&glb::write(&Mesh::build(&resolved).unwrap(), "").unwrap()).unwrap();

    let mut out_of_range = decoded.clone();
    out_of_range.faces[0].1[0][0] = 99;
    assert_eq!(
        check(&resolved, &out_of_range).unwrap_err().to_string(),
        "CHK-3: an index names no vertex"
    );

    let mut not_finite = decoded.clone();
    not_finite.positions[0][1] = f64::NAN;
    assert!(
        check(&resolved, &not_finite)
            .unwrap_err()
            .to_string()
            .starts_with("CHK-3")
    );

    let mut empty = decoded;
    empty.faces.clear();
    assert_eq!(
        check(&resolved, &empty).unwrap_err().to_string(),
        "CHK-3: the mesh has no triangle"
    );
}

#[test]
fn refuses_bytes_that_are_not_a_glb() {
    assert!(glb::read(b"not a GLB at all").is_err());
    let bytes = glb::write(&Mesh::build(&wedge()).unwrap(), "").unwrap();
    assert!(glb::read(&bytes[..bytes.len() - 8]).is_err());
}

#[test]
fn credits_each_license_with_its_authors() {
    let mut credits = BTreeMap::new();
    credits.insert("CC BY 2.0".to_owned(), BTreeSet::from(["James Jessiman".to_owned()]));
    credits.insert(
        "CC BY 4.0".to_owned(),
        BTreeSet::from(["Bob".to_owned(), "Alice [alice]".to_owned()]),
    );
    credits.insert("no license stated".to_owned(), BTreeSet::new());
    assert_eq!(
        copyright(&credits),
        "From the LDraw Parts Library, https://library.ldraw.org. CC BY 2.0: James Jessiman. \
         CC BY 4.0: Alice [alice], Bob. no license stated."
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test glb
```

Expected: fails to build: `brick_part_data::shapes` has no module `glb` or `check`, and there is no crate `meshopt`.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
# Describes the pins file's fields, so they can be read and written.
=======
# Compresses each shape's GLB with EXT_meshopt_compression, through the official meshoptimizer, and
# decodes it again for the shape checks (spec CNV-1, OUT-3, CHK-1).
meshopt = "=0.7.0"
# Describes the pins file's fields, so they can be read and written.
>>>>>>> replace
```

```rust edit path=src/shapes.rs
<<<<<<< find
pub mod mesh;
=======
pub mod check;
pub mod glb;
pub mod mesh;
>>>>>>> replace
```

```rust path=src/shapes/glb.rs
//! Writing a shape's GLB, with meshopt compression and 16-bit positions (OUT-3), and reading one back
//! for the shape checks (CHK-1, CHK-3). Reading covers what writing makes, nothing more.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Credits;
use crate::shapes::mesh::Mesh;

/// The glTF extensions every shape uses, which a reader must support.
pub const EXTENSIONS: [&str; 2] = ["EXT_meshopt_compression", "KHR_mesh_quantization"];

const BYTE: u32 = 5120;
const SHORT: u32 = 5122;
const UNSIGNED_SHORT: u32 = 5123;
const UNSIGNED_INT: u32 = 5125;
const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;
const TRIANGLES: u32 = 4;
const LINES: u32 = 1;
/// meshopt's vertex codec version 0, the one `EXT_meshopt_compression` allows.
const VERTEX_CODEC: i32 = 0;

/// Writes the mesh as a GLB: one node whose translation and scale are the mesh's offset and step, so
/// a reader with both extensions gets positions in LDU; one primitive per color of triangles and per
/// color of edge lines, each with a material named `ldraw:<color>`; and `copyright` in the asset.
///
/// # Errors
///
/// Fails when meshopt cannot encode a buffer, or the file would pass 4 GiB.
pub fn write(mesh: &Mesh, copyright: &str) -> Result<Vec<u8>> {
    let order = Reordered::new(mesh)?;
    let count = mesh.positions.len();
    let wide = count > 65535;
    let index_size = if wide { 4 } else { 2 };
    let mut streams = vec![
        Stream {
            encoded: meshopt::encode_vertex_buffer_level(&order.positions, 2, Some(VERTEX_CODEC))?,
            stride: 8,
            count,
            mode: "ATTRIBUTES",
        },
        Stream {
            encoded: meshopt::encode_vertex_buffer_level(&order.normals, 2, Some(VERTEX_CODEC))?,
            stride: 4,
            count,
            mode: "ATTRIBUTES",
        },
        Stream {
            encoded: meshopt::encode_index_buffer(&order.triangles, count)?,
            stride: index_size,
            count: order.triangles.len(),
            mode: "TRIANGLES",
        },
    ];
    if !order.lines.is_empty() {
        streams.push(Stream {
            encoded: meshopt::encode_index_sequence(&order.lines, count)?,
            stride: index_size,
            count: order.lines.len(),
            mode: "INDICES",
        });
    }
    let (body, views, fallback) = lay_out(&streams);

    let low: Vec<i16> = (0..3)
        .map(|axis| mesh.positions.iter().map(|p| p[axis]).min().unwrap_or(0))
        .collect();
    let high: Vec<i16> = (0..3)
        .map(|axis| mesh.positions.iter().map(|p| p[axis]).max().unwrap_or(0))
        .collect();
    let index_type = if wide { UNSIGNED_INT } else { UNSIGNED_SHORT };
    let colors: Vec<Color> = order
        .face_runs
        .iter()
        .chain(&order.line_runs)
        .map(|run| run.0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let material = |color: Color| colors.binary_search(&color).unwrap_or_default();
    let mut accessors = vec![
        json!({"bufferView": 0, "componentType": SHORT, "count": count, "type": "VEC3", "min": low, "max": high}),
        json!({"bufferView": 1, "componentType": BYTE, "normalized": true, "count": count, "type": "VEC3"}),
    ];
    let mut primitives = Vec::new();
    for (view, mode, runs) in [(2, TRIANGLES, &order.face_runs), (3, LINES, &order.line_runs)] {
        for &(color, start, length) in runs {
            let attributes = if mode == TRIANGLES {
                json!({"POSITION": 0, "NORMAL": 1})
            } else {
                json!({"POSITION": 0})
            };
            primitives.push(json!({"attributes": attributes, "indices": accessors.len(),
                                   "material": material(color), "mode": mode}));
            accessors.push(json!({"bufferView": view, "byteOffset": start * index_size,
                                  "componentType": index_type, "count": length, "type": "SCALAR"}));
        }
    }
    let step = mesh.step();
    let materials: Vec<Value> = colors
        .iter()
        .map(|color| json!({"name": format!("ldraw:{color}"), "doubleSided": true}))
        .collect();
    let document = json!({
        "asset": {"version": "2.0", "generator": "brick-part-data", "copyright": copyright},
        "extensionsUsed": EXTENSIONS,
        "extensionsRequired": EXTENSIONS,
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{
            "mesh": 0,
            "translation": mesh.offset.map(|at| grid_to_ldu(at, step)),
            "scale": [step, step, step],
        }],
        "meshes": [{"primitives": primitives}],
        "materials": materials,
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [
            {"byteLength": body.len()},
            {"byteLength": fallback, "extensions": {"EXT_meshopt_compression": {"fallback": true}}},
        ],
    });
    container(serde_json::to_string(&document)?.into_bytes(), body)
}

/// A mesh's buffers in meshopt's order: each color's triangles ordered for the vertex cache, and the
/// vertices ordered as they are first used.
struct Reordered {
    positions: Vec<[i16; 4]>,
    normals: Vec<[i8; 4]>,
    triangles: Vec<u32>,
    lines: Vec<u32>,
    /// Each color's triangles: color, first index, index count.
    face_runs: Vec<(Color, usize, usize)>,
    /// Each color's edge lines: color, first index, index count.
    line_runs: Vec<(Color, usize, usize)>,
}

impl Reordered {
    fn new(mesh: &Mesh) -> Result<Self> {
        let count = mesh.positions.len();
        let mut triangles: Vec<u32> = Vec::new();
        let mut face_runs = Vec::new();
        for (color, faces) in &mesh.faces {
            let flat: Vec<u32> = faces.iter().flatten().copied().collect();
            face_runs.push((*color, triangles.len(), flat.len()));
            triangles.extend(meshopt::optimize_vertex_cache(&flat, count));
        }
        // Vertices in the order the triangles, then the edge lines, first use them, as meshopt's
        // fetch optimization orders them; any other vertex after those.
        let line_indices = mesh.lines.iter().flat_map(|(_, pairs)| pairs.iter().flatten());
        let mut remap = vec![u32::MAX; count];
        let mut next = 0u32;
        let unused = 0..u32::try_from(count).context("too many vertices")?;
        for index in triangles.iter().chain(line_indices).copied().chain(unused) {
            let slot = &mut remap[index_of(index)];
            if *slot == u32::MAX {
                *slot = next;
                next += 1;
            }
        }
        let moved = |index: &u32| remap[index_of(*index)];
        let triangles = triangles.iter().map(moved).collect();
        let mut lines: Vec<u32> = Vec::new();
        let mut line_runs = Vec::new();
        for (color, pairs) in &mesh.lines {
            line_runs.push((*color, lines.len(), 2 * pairs.len()));
            lines.extend(pairs.iter().flatten().map(moved));
        }
        let mut positions = vec![[0i16; 4]; count];
        let mut normals = vec![[0i8; 4]; count];
        for (old, &new) in remap.iter().enumerate() {
            let position = mesh.positions[old];
            let normal = mesh.normals[old];
            positions[index_of(new)] = [position[0], position[1], position[2], 0];
            normals[index_of(new)] = [normal[0], normal[1], normal[2], 0];
        }
        Ok(Self {
            positions,
            normals,
            triangles,
            lines,
            face_runs,
            line_runs,
        })
    }
}

/// The binary chunk holding every compressed stream, each view's JSON, and the fallback buffer's
/// length: the streams uncompressed, one after another, each starting on 4 bytes.
fn lay_out(streams: &[Stream]) -> (Vec<u8>, Vec<Value>, usize) {
    let mut body = Vec::new();
    let mut fallback = 0;
    let mut views = Vec::new();
    for (number, stream) in streams.iter().enumerate() {
        let length = stream.stride * stream.count;
        let mut view = json!({
            "buffer": 1,
            "byteOffset": fallback,
            "byteLength": length,
            "extensions": {"EXT_meshopt_compression": {
                "buffer": 0,
                "byteOffset": body.len(),
                "byteLength": stream.encoded.len(),
                "byteStride": stream.stride,
                "count": stream.count,
                "mode": stream.mode,
            }},
        });
        if number < 2 {
            view["byteStride"] = json!(stream.stride);
            view["target"] = json!(ARRAY_BUFFER);
        } else {
            view["target"] = json!(ELEMENT_ARRAY_BUFFER);
        }
        views.push(view);
        body.extend(&stream.encoded);
        pad(&mut body, 0);
        fallback += length.next_multiple_of(4);
    }
    (body, views, fallback)
}

/// The GLB's copyright: the source, then each license with the authors whose files carry it (LIC-2a).
#[must_use]
pub fn copyright(credits: &Credits) -> String {
    let mut text = String::from("From the LDraw Parts Library, https://library.ldraw.org.");
    for (license, authors) in credits {
        let names: Vec<&str> = authors.iter().map(String::as_str).collect();
        if names.is_empty() {
            let _ = write!(text, " {license}.");
        } else {
            let _ = write!(text, " {license}: {}.", names.join(", "));
        }
    }
    text
}

struct Stream {
    encoded: Vec<u8>,
    stride: usize,
    count: usize,
    mode: &'static str,
}

/// A shape read back from its GLB.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
    /// Each vertex's position in LDU, after the node's translation and scale.
    pub positions: Vec<Point>,
    /// The triangles of each primitive, with the color its material names.
    pub faces: Vec<(Color, Vec<[u32; 3]>)>,
    /// The edge lines of each primitive, with the color its material names.
    pub lines: Vec<(Color, Vec<[u32; 2]>)>,
    /// The node's scale: the step between stored positions, in LDU.
    pub step: f64,
    /// The asset's copyright.
    pub copyright: String,
}

/// Reads a GLB that `write` made.
///
/// # Errors
///
/// Fails when the bytes are not such a GLB: a bad header or chunk, a field missing or out of range, or
/// a buffer meshopt cannot decode.
pub fn read(bytes: &[u8]) -> Result<Decoded> {
    if bytes.get(..4) != Some(b"glTF") || word(bytes, 4)? != 2 {
        bail!("not a version 2 GLB");
    }
    let json_length = index_of(word(bytes, 12)?);
    if word(bytes, 16)? != 0x4E4F_534A {
        bail!("the GLB's first chunk is not JSON");
    }
    let json_end = 20 + json_length;
    let document: Value = serde_json::from_slice(bytes.get(20..json_end).context("the JSON chunk is cut short")?)?;
    let body_length = index_of(word(bytes, json_end)?);
    let body = bytes
        .get(json_end + 8..json_end + 8 + body_length)
        .context("the binary chunk is cut short")?;

    let mut data = vec![0u8; number(&document["buffers"][1], "byteLength")?];
    for view in array(&document, "bufferViews")? {
        let ext = &view["extensions"]["EXT_meshopt_compression"];
        let start = number(ext, "byteOffset")?;
        let source = body
            .get(start..start + number(ext, "byteLength")?)
            .context("a compressed view is past the binary chunk")?;
        let count = number(ext, "count")?;
        let stride = number(ext, "byteStride")?;
        let decoded: Vec<u8> = match (ext["mode"].as_str(), stride) {
            (Some("ATTRIBUTES"), 4) => meshopt::decode_vertex_buffer::<[u8; 4]>(source, count)?.concat(),
            (Some("ATTRIBUTES"), 8) => meshopt::decode_vertex_buffer::<[u8; 8]>(source, count)?.concat(),
            (Some("TRIANGLES"), 2) => le(&meshopt::decode_index_buffer::<u16>(source, count)?, u16::to_le_bytes),
            (Some("TRIANGLES"), 4) => le(&meshopt::decode_index_buffer::<u32>(source, count)?, u32::to_le_bytes),
            (Some("INDICES"), 2) => le(&meshopt::decode_index_sequence::<u16>(source, count)?, u16::to_le_bytes),
            (Some("INDICES"), 4) => le(&meshopt::decode_index_sequence::<u32>(source, count)?, u32::to_le_bytes),
            (mode, stride) => bail!("a compressed view of mode {mode:?} and stride {stride} is not supported"),
        };
        let at = number(view, "byteOffset")?;
        data.get_mut(at..at + decoded.len())
            .context("a view is past the fallback buffer")?
            .copy_from_slice(&decoded);
    }

    let node = &document["nodes"][0];
    let translation = vector(&node["translation"], 0.0)?;
    let scale = vector(&node["scale"], 1.0)?;
    let primitives = array(&document["meshes"][0], "primitives")?;
    let first = primitives.first().context("the mesh has no primitive")?;
    let raw = accessor(&document, &data, number(&first["attributes"], "POSITION")?, SHORT, 3)?;
    let positions = raw
        .as_chunks::<3>()
        .0
        .iter()
        .map(|stored| -> Result<Point> {
            let mut point = [0.0; 3];
            for (axis, value) in point.iter_mut().enumerate() {
                *value = translation[axis] + f64::from(i16::try_from(stored[axis])?) * scale[axis];
            }
            Ok(point)
        })
        .collect::<Result<_>>()?;

    let mut faces = Vec::new();
    let mut lines = Vec::new();
    for primitive in primitives {
        let indices = number(primitive, "indices")?;
        let kind = document["accessors"][indices]["componentType"]
            .as_u64()
            .unwrap_or_default();
        let wide = kind == u64::from(UNSIGNED_INT);
        let values = accessor(
            &document,
            &data,
            indices,
            if wide { UNSIGNED_INT } else { UNSIGNED_SHORT },
            1,
        )?;
        let values: Vec<u32> = values.iter().map(|&v| u32::try_from(v).unwrap_or(u32::MAX)).collect();
        let name = document["materials"][number(primitive, "material")?]["name"]
            .as_str()
            .unwrap_or_default();
        let color: Color = name
            .strip_prefix("ldraw:")
            .and_then(|code| code.parse().ok())
            .with_context(|| format!("the material `{name}` names no LDraw color"))?;
        match number(primitive, "mode")? {
            4 => faces.push((color, values.as_chunks::<3>().0.to_vec())),
            1 => lines.push((color, values.as_chunks::<2>().0.to_vec())),
            mode => bail!("a primitive of mode {mode} is not supported"),
        }
    }
    Ok(Decoded {
        positions,
        faces,
        lines,
        step: scale[0],
        copyright: document["asset"]["copyright"].as_str().unwrap_or_default().to_owned(),
    })
}

/// The values of an accessor of `components` numbers each, of the given component type, widened.
fn accessor(document: &Value, data: &[u8], index: usize, kind: u32, components: usize) -> Result<Vec<i64>> {
    let accessor = &document["accessors"][index];
    if accessor["componentType"].as_u64() != Some(u64::from(kind)) {
        bail!("accessor {index} is not of component type {kind}");
    }
    let view = &document["bufferViews"][number(accessor, "bufferView")?];
    let size = if kind == UNSIGNED_INT { 4 } else { 2 };
    let stride = view["byteStride"]
        .as_u64()
        .map_or(Ok(size * components), usize::try_from)?;
    let start = number(view, "byteOffset")? + accessor["byteOffset"].as_u64().map_or(Ok(0), usize::try_from)?;
    let mut values = Vec::new();
    for item in 0..number(accessor, "count")? {
        for component in 0..components {
            let at = start + item * stride + component * size;
            let bytes = data.get(at..at + size).context("an accessor is past its buffer")?;
            values.push(match kind {
                UNSIGNED_INT => i64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
                UNSIGNED_SHORT => i64::from(u16::from_le_bytes([bytes[0], bytes[1]])),
                _ => i64::from(i16::from_le_bytes([bytes[0], bytes[1]])),
            });
        }
    }
    Ok(values)
}

fn container(mut text: Vec<u8>, mut body: Vec<u8>) -> Result<Vec<u8>> {
    pad(&mut text, b' ');
    pad(&mut body, 0);
    let total = 28 + text.len() + body.len();
    let size = |length: usize| u32::try_from(length).context("a GLB cannot pass 4 GiB");
    let mut out = Vec::with_capacity(total);
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(size(total)?.to_le_bytes());
    out.extend(size(text.len())?.to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend(size(body.len())?.to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(body);
    Ok(out)
}

fn pad(bytes: &mut Vec<u8>, fill: u8) {
    bytes.resize(bytes.len().next_multiple_of(4), fill);
}

fn le<T: Copy, const N: usize>(values: &[T], to_bytes: fn(T) -> [u8; N]) -> Vec<u8> {
    values.iter().flat_map(|&value| to_bytes(value)).collect()
}

fn word(bytes: &[u8], at: usize) -> Result<u32> {
    let slice = bytes.get(at..at + 4).context("the GLB is cut short")?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn number(value: &Value, key: &str) -> Result<usize> {
    let found = value[key]
        .as_u64()
        .with_context(|| format!("no whole number `{key}`"))?;
    Ok(usize::try_from(found)?)
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    value[key].as_array().with_context(|| format!("no array `{key}`"))
}

fn vector(value: &Value, default: f64) -> Result<[f64; 3]> {
    if value.is_null() {
        return Ok([default; 3]);
    }
    let mut out = [default; 3];
    for (axis, slot) in out.iter_mut().enumerate() {
        *slot = value[axis]
            .as_f64()
            .context("a node's vector has a value that is not a number")?;
    }
    Ok(out)
}

fn index_of(value: u32) -> usize {
    usize::try_from(value).expect("a u32 fits a usize on every platform this builds for")
}

#[expect(
    clippy::cast_precision_loss,
    reason = "an offset in whole steps, far below 2^52 for any part that fits 16 bits"
)]
fn grid_to_ldu(at: i64, step: f64) -> f64 {
    at as f64 * step
}
```

```rust path=src/shapes/check.rs
//! The shape checks every part's GLB passes before it is written: the mesh is sound (CHK-3), and it
//! holds every triangle the part's LDraw files resolve to (CHK-1).

use std::collections::HashMap;

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Resolved;
use crate::shapes::glb::Decoded;
use crate::shapes::mesh::{GridPoint, area_vector, first_corner, grid, rotate, steps_per_ldu};

/// Slack for rounding in the arithmetic, in LDU, on top of half a step (CHK-1).
pub const ROUNDING: f64 = 0.001;

/// What the shape checks counted on a shape that passed them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShapeCheck {
    /// The triangles the GLB holds.
    pub triangles: usize,
    /// The resolved triangles dropped by design for having no area at the GLB's step.
    pub zero_area: usize,
    /// The resolved triangles dropped by design as exact duplicates.
    pub duplicates: usize,
}

/// Checks a decoded GLB against the part it was made from. CHK-3: the mesh has a triangle, every
/// position is finite and every index names a vertex. CHK-1: every resolved triangle with an area at
/// the GLB's step is in the GLB, in its color and winding, each corner within half a step plus
/// `ROUNDING` of the resolved corner on every axis; the GLB holds no other triangle; only triangles of
/// zero area and exact duplicates are missing, and they are counted.
///
/// # Errors
///
/// Fails, saying which check and why, when either check fails.
pub fn check(resolved: &Resolved, decoded: &Decoded) -> Result<ShapeCheck> {
    let count = decoded.positions.len();
    if decoded.faces.iter().all(|(_, faces)| faces.is_empty()) {
        bail!("CHK-3: the mesh has no triangle");
    }
    if decoded.positions.iter().flatten().any(|value| !value.is_finite()) {
        bail!("CHK-3: the mesh has a position that is not finite");
    }
    let indices = decoded
        .faces
        .iter()
        .flat_map(|(_, faces)| faces.iter().flatten())
        .chain(decoded.lines.iter().flat_map(|(_, lines)| lines.iter().flatten()));
    if indices
        .copied()
        .any(|index| usize::try_from(index).map_or(true, |index| index >= count))
    {
        bail!("CHK-3: an index names no vertex");
    }
    let Some(shift) = (0..=40).find(|&shift| (decoded.step * steps_per_ldu(shift) - 1.0).abs() < 1e-12) else {
        bail!("CHK-1: the step {} LDU is not a step of the grid", decoded.step);
    };
    let scale = steps_per_ldu(shift);
    let tolerance = decoded.step / 2.0 + ROUNDING;

    let mut stored: HashMap<(Color, [GridPoint; 3]), ([Point; 3], bool)> = HashMap::new();
    let mut extra = 0;
    for (color, faces) in &decoded.faces {
        for face in faces {
            let points = face.map(|index| decoded.positions[usize::try_from(index).unwrap_or_default()]);
            let on_grid = points.each_ref().map(|point| grid(point, scale));
            let first = first_corner(&on_grid);
            if stored
                .insert((*color, rotate(&on_grid, first)), (rotate(&points, first), false))
                .is_some()
            {
                extra += 1;
            }
        }
    }
    let mut result = ShapeCheck {
        triangles: stored.len(),
        ..ShapeCheck::default()
    };
    let (mut missing, mut far) = (0, 0);
    for triangle in &resolved.triangles {
        let on_grid = triangle.corners.each_ref().map(|corner| grid(corner, scale));
        if area_vector(&on_grid) == [0; 3] {
            result.zero_area += 1;
            continue;
        }
        let first = first_corner(&on_grid);
        match stored.get_mut(&(triangle.color, rotate(&on_grid, first))) {
            None => missing += 1,
            Some((_, true)) => result.duplicates += 1,
            Some((points, matched)) => {
                *matched = true;
                let corners = rotate(&triangle.corners, first);
                let near = (0..3).all(|k| (0..3).all(|axis| (points[k][axis] - corners[k][axis]).abs() <= tolerance));
                if !near {
                    far += 1;
                }
            }
        }
    }
    extra += stored.values().filter(|(_, matched)| !matched).count();
    if missing + extra + far > 0 {
        bail!(
            "CHK-1: {missing} triangles missing from the GLB, {extra} in it that the part does not resolve to, \
             {far} with a corner out of tolerance"
        );
    }
    Ok(result)
}
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
melkert
powi
=======
melkert
meshopt
meshoptimizer
powi
>>>>>>> replace
```

- [ ] **Step 4: Add meshopt to the lock file**

```sh
cargo build --tests
```

Expected: `Cargo.lock` gains `meshopt` 0.7.0 and the crates it builds with; no version already in the lock changes (`git diff Cargo.lock` shows only added packages). meshopt compiles meshoptimizer's C++ with the system's compiler.

- [ ] **Step 5: Run it to see it pass**

```sh
cargo test --locked --test glb
```

Expected: 8 passed.

- [ ] **Step 6: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 7: Commit**

```sh
git add Cargo.toml Cargo.lock tests/glb.rs src/shapes.rs src/shapes/glb.rs src/shapes/check.rs .cspell/brick-part-data.txt
git commit -m "feat(shapes): write meshopt GLBs and check them against their parts"
```

Expected: one commit.

### Task 5: Convert every part with the shapes command

**Implements:** CNV-1, CNV-2

**Test:** `cargo test --locked --test shapes`

**Files:** `Cargo.toml`, `Cargo.lock` (updated by cargo), `tests/shapes.rs`, `src/shapes.rs`, `src/shapes/convert.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: everything from Tasks 1 to 4.
- Produces: `shapes::convert::{SHAPES_FOLDER, LIST_FILE, PartShape, Shape, converted_parts, keys_for, convert, write_list}`, and the command `brick-part-data shapes --ldraw <dir> --out <dir> [--part <name>]...`, which writes `<out>/shapes/<name>.glb` and `<out>/shapes.json`, prints `<n> shapes written, <m> parts without a shape`, and names each part without a shape on standard error. The `rayon` dependency.

- [ ] **Step 1: Write the failing test**

```rust path=tests/shapes.rs
//! RUN-1, RUN-2 and CNV-2: the shapes command converts every plain part and assembly, writes each
//! shape that passes its checks, and lists every part with its shape or why it has none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

fn library(dir: &Path) {
    let part = |description: &str, file_type: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-01\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    let box_body = format!("1 16 0 0 0 {IDENTITY} box.dat\n2 24 0 0 0 1 0 0\n");
    write_files(
        dir,
        &[
            ("ldraw/parts/3001.dat", &part("Brick  2 x  4", "Part", &box_body)),
            (
                "ldraw/parts/73983.dat",
                &part(
                    "Hinge Plate  1 x  4 (Complete)",
                    "Shortcut",
                    &format!("1 4 0 0 0 {IDENTITY} 3001.dat\n"),
                ),
            ),
            (
                "ldraw/parts/3001p11.dat",
                &part("Brick  2 x  4 with Pattern", "Part", &box_body),
            ),
            (
                "ldraw/parts/loop.dat",
                &part("Brick Looped", "Part", &format!("1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ),
            (
                "ldraw/parts/s/a.dat",
                &part("~Loop", "Subpart", &format!("1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ),
            (
                "ldraw/p/box.dat",
                &part("Box", "Primitive", "4 16 0 0 0 1 0 0 1 1 0 0 1 0\n"),
            ),
        ],
    );
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("shapes.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn converts_every_plain_part_and_assembly_and_lists_them() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let output = run(&[
        "shapes",
        "--ldraw",
        ldraw.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 shapes written, 1 parts without a shape\n"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("loop: no shape: a reference loop"));

    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3001", "73983", "loop"], "the printed part is not converted");

    let brick = &parts[0];
    assert_eq!(brick["kind"], "plain");
    assert_eq!(brick["description"], "Brick  2 x  4");
    assert_eq!(brick["category"], "Brick");
    let shape = &brick["shape"];
    assert_eq!(shape["file"], "shapes/3001.glb");
    assert_eq!(shape["triangles"], 2);
    assert_eq!(shape["credits"]["CC BY 4.0"], serde_json::json!(["Alice"]));
    let bytes = fs::read(out.join("shapes/3001.glb")).unwrap();
    assert_eq!(shape["sha256"], brick_part_data::sources::pins::sha256_bytes(&bytes));
    assert_eq!(shape["content_sha256"].as_str().unwrap().len(), 64);

    assert_eq!(parts[1]["kind"], "assembly");
    assert!(parts[2].get("shape").is_none());
    assert_eq!(parts[2]["missing"], "a reference loop: s/a.dat -> s/a.dat");
    assert!(!out.join("shapes/loop.glb").exists());
}

#[test]
fn converts_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let args = |part: &'static str| {
        let mut args = vec![
            "shapes",
            "--ldraw",
            ldraw.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend(["--part", part]);
        args
    };
    let output = run(&args("3001"));
    assert!(output.status.success());
    assert_eq!(list(&out).len(), 1);

    let printed = run(&args("3001p11"));
    assert!(!printed.status.success());
    assert!(String::from_utf8_lossy(&printed.stderr).contains("not a plain part or assembly"));
    assert!(!run(&args("9999")).status.success());
}

#[test]
fn gives_the_same_content_checksums_every_run() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let ldraw = dir.path().join("ldraw");
    let checksums = |out: &str| {
        let out = dir.path().join(out);
        assert!(
            run(&[
                "shapes",
                "--ldraw",
                ldraw.to_str().unwrap(),
                "--out",
                out.to_str().unwrap()
            ])
            .status
            .success()
        );
        list(&out)
            .iter()
            .map(|p| p["shape"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test shapes
```

Expected: builds, then 3 failed: the program has no `shapes` command, so it exits with an error and writes no list.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
meshopt = "=0.7.0"
=======
meshopt = "=0.7.0"
# Converts parts on every core, with one resolver cache all threads share (spec CNV-1, RUN-7).
rayon = "=1.12.0"
>>>>>>> replace
```

```rust edit path=src/shapes.rs
<<<<<<< find
pub mod check;
=======
pub mod check;
pub mod convert;
>>>>>>> replace
```

```rust path=src/shapes/convert.rs
//! Converting parts to shapes: resolve, build the mesh, write the GLB, read it back and check it, for
//! every plain part and plain assembly, on every core (CNV-1, CNV-2, RUN-2).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use rayon::prelude::*;
use serde::Serialize;

use crate::ldraw::classify::Kind;
use crate::ldraw::file::Header;
use crate::ldraw::library::{Library, part_name};
use crate::ldraw::resolve::{Credits, Resolver};
use crate::shapes::check::check;
use crate::shapes::glb;
use crate::shapes::mesh::{Mesh, content_checksum};
use crate::sources::pins::sha256_bytes;

/// The folder, inside the output folder, that holds the shapes.
pub const SHAPES_FOLDER: &str = "shapes";
/// The list of converted parts, inside the output folder.
pub const LIST_FILE: &str = "shapes.json";

/// One converted part, and its shape or why it has none.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartShape {
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a plain part, `assembly` for a plain assembly.
    pub kind: String,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// Its shape, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
    /// Why it has no shape, when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// A part's shape file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shape {
    /// Its path inside the output folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
    /// The step between stored positions, in LDU.
    pub step: f64,
    /// How many triangles it holds.
    pub triangles: usize,
    /// How many resolved triangles were dropped for having no area.
    pub zero_area: usize,
    /// How many resolved triangles were dropped as exact duplicates.
    pub duplicates: usize,
    /// The authors of every file the part reaches, under each license those files carry (LIC-2a).
    pub credits: Credits,
}

/// The keys of the plain parts and plain assemblies in `parts/`, sorted (CNV-2).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn converted_parts(library: &Library) -> Result<Vec<String>> {
    let kinds: Vec<(String, Kind)> = library
        .parts()
        .par_iter()
        .map(|key| Ok((key.clone(), Kind::of(&Header::read(&library.text(key)?)))))
        .collect::<Result<_>>()?;
    Ok(kinds
        .into_iter()
        .filter(|(_, kind)| kind.is_converted())
        .map(|(key, _)| key)
        .collect())
}

/// The keys of the parts to convert: the parts named, such as `3001`, or every plain part and plain
/// assembly when none is named.
///
/// # Errors
///
/// Fails when a name is not a file in `parts/`, or names a file that is not converted, or a file
/// cannot be read.
pub fn keys_for(library: &Library, names: &[String]) -> Result<Vec<String>> {
    if names.is_empty() {
        return converted_parts(library);
    }
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        let key = format!("{}.dat", Library::key(name));
        if !library.parts().contains(&key) {
            bail!("{name} is not a file in the library's parts folder");
        }
        let kind = Kind::of(&Header::read(&library.text(&key)?));
        if !kind.is_converted() {
            bail!("{name} is not a plain part or assembly ({kind:?}), so it is not converted");
        }
        keys.push(key);
    }
    Ok(keys)
}

/// Converts each part under `keys`, in parallel, writing each shape that passes its checks to the
/// shapes folder in `out`. A part whose shape fails is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a shape cannot be written.
pub fn convert(library: &Library, keys: &[String], out: &Path) -> Result<Vec<PartShape>> {
    let folder = out.join(SHAPES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    keys.par_iter()
        .map(|key| convert_part(library, &resolver, key, out))
        .collect()
}

/// Writes the list of converted parts as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartShape], out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn convert_part(library: &Library, resolver: &Resolver, key: &str, out: &Path) -> Result<PartShape> {
    let header = Header::read(&library.text(key)?);
    let name = part_name(key).to_owned();
    let mut part = PartShape {
        kind: if Kind::of(&header) == Kind::Assembly {
            "assembly"
        } else {
            "plain"
        }
        .to_owned(),
        description: header.description.clone(),
        category: header.category().to_owned(),
        name,
        shape: None,
        missing: None,
    };
    let made = (|| -> Result<(Vec<u8>, Shape)> {
        let part_files = resolver.resolve(key)?;
        let mesh = Mesh::build(&part_files)?;
        let bytes = glb::write(&mesh, &glb::copyright(&part_files.credits))?;
        let checked = check(&part_files, &glb::read(&bytes)?)?;
        let shape = Shape {
            file: format!("{SHAPES_FOLDER}/{}.glb", part.name),
            sha256: sha256_bytes(&bytes),
            content_sha256: content_checksum(&part_files),
            step: mesh.step(),
            triangles: checked.triangles,
            zero_area: checked.zero_area,
            duplicates: checked.duplicates,
            credits: part_files.credits.clone(),
        };
        Ok((bytes, shape))
    })();
    match made {
        Ok((bytes, shape)) => {
            let path = out.join(&shape.file);
            fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
            part.shape = Some(shape);
        }
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
```

```rust edit path=src/main.rs
<<<<<<< find
use anyhow::{Context, Result};
use brick_part_data::sources::archive::{self, Limits};
=======
use anyhow::{Context, Result};
use brick_part_data::ldraw::library::Library;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
>>>>>>> replace
<<<<<<< find
    #[command(subcommand)]
    Sources(SourcesCommand),
}
=======
    #[command(subcommand)]
    Sources(SourcesCommand),
    /// Convert plain parts and plain assemblies into checked GLB shapes, and list them.
    Shapes {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the shapes and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part to convert, by name, such as 3001; repeat for more. Every plain part and assembly
        /// when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}
>>>>>>> replace
<<<<<<< find
        Command::Sources(command) => sources(command),
    }
}
=======
        Command::Sources(command) => sources(command),
        Command::Shapes { ldraw, out, parts } => shapes(&ldraw, &out, &parts),
    }
}

fn shapes(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
    let parts = convert::convert(&library, &keys, out)?;
    convert::write_list(&parts, out)?;
    let mut missing = 0;
    for part in &parts {
        if let Some(reason) = &part.missing {
            missing += 1;
            eprintln!("{}: no shape: {reason}", part.name);
        }
    }
    println!(
        "{} shapes written, {missing} parts without a shape",
        parts.len() - missing
    );
    Ok(())
}
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
Nothing is built yet. The work is being specified.
=======
The converter is being built. So far it keeps an exact copy of every source it reads, and converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from. From an unpacked LDraw library, all parts, or one:

```sh
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder>
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder> --part 3001
```

The shapes go in `<folder>/shapes/`, and `<folder>/shapes.json` lists every part converted, with
its shape's checksums and credits, or why it has none.
>>>>>>> replace
````

- [ ] **Step 4: Add rayon to the lock file**

```sh
cargo build --tests
```

Expected: `Cargo.lock` gains `rayon` 1.12.0, `rayon-core` and the crates they build with; no version already in the lock changes.

- [ ] **Step 5: Run it to see it pass**

```sh
cargo test --locked --test shapes
```

Expected: 3 passed.

- [ ] **Step 6: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 7: Commit**

```sh
git add Cargo.toml Cargo.lock tests/shapes.rs src/shapes.rs src/shapes/convert.rs src/main.rs README.md
git commit -m "feat(shapes): convert every plain part and assembly from the command line"
```

Expected: one commit.

### Task 6: Convert the pinned library and look at shapes

**Implements:** CNV-2, OUT-3, CHK-1, CHK-3

**Check:** On the LDraw library of the pinned sources release, the `shapes` command converts every plain part and assembly. It exits 0, prints the counts (about 6,300 plain parts and 1,500 assemblies; the planning run had none without a shape), and the owner opens four shapes in a glTF viewer that decodes meshopt, such as the glTF Sample Viewer or three.js's editor, both of which read the file in the browser without uploading it: `3001.glb` (brick 2x4), `3003.glb` (brick 2x2), `3701.glb` (Technic brick 1x4 with holes) and `2780.glb` (Technic pin with friction). Each looks like the part, with studs and no logo, round surfaces shaded smoothly, edges where faces meet sharply, and the right size (3001 is 80 by 28 by 40 LDU with its studs). The run's wall time and peak memory are noted for plan 7. The commands, from the repository root, with `$D` an empty folder outside the repository:

```sh
cargo build --release --locked
gh release download sources-2026-12-15-1 --pattern complete.zip --dir "$D"
./target/release/brick-part-data sources unpack --archive "$D/complete.zip" --dest "$D/library"
/usr/bin/time -v ./target/release/brick-part-data shapes --ldraw "$D/library/ldraw" --out "$D/out"
```

Expected: `unpacked <n> files`, then `<n> shapes written, <m> parts without a shape` with each part without a shape named on standard error, and `$D/out/shapes/` holding one GLB per shape.
