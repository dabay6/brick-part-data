# Part-data converter, plan 5 of 7: the renames and catalog tables: implementation plan

**Goal:** Write the renames table, which leads every redirect, alias and physical-color file in the LDraw library to the part it stands for, with the previous release's renames carried forward, and the catalog table, which gives each of Rebrickable's part numbers the published part it is drawn with and each of its color numbers its LDraw color.

**Architecture:** A new area of the library crate, `tables`, a module with two children beside `ldraw`, `shapes`, `connections` and `grids`. `renames` reads the header of every file directly in the library's `parts/` folder, takes each rename file's one reference as a step, follows the steps to the end of each chain, composing positions, rotations and colors, and carries forward the previous table's entries whose files are gone. `catalog` reads Rebrickable's five gzip-compressed CSV files and leads each part number through its mapping, or its own number, and the renames table to a published part, falling back to the plain part it is a print of. A new `tables` command writes `<out>/renames.json`, `<out>/catalog.json` and `<out>/tables.json` (RUN-1). The index, change list, run report and package come in plan 6; they read what this plan writes.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** TBL-1 to TBL-5

Plan 5 of 7 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 publishing. The color table (OUT-6) stays in plan 6, as plan 2 settled. CHK-8's coverage share is reported by plan 6's run report from the catalog table this plan writes; this plan's command prints the count. The change list's word on a dropped rename (PKG-4) is plan 6's, from the `dropped` list this plan writes. Fetching the previous release's renames table is plan 7's; this plan reads it from a file. The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds `csv` 1.4.0, and `flate2` 1.1.11, already in the lock through `zip`, as a direct dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- The catalog table maps each Rebrickable part number in `parts.csv.gz` to the LDraw file it is drawn with, and each Rebrickable color number in `colors.csv.gz` to an LDraw color number, from the rows of `part_mappings.csv.gz` and `color_mappings.csv.gz` whose `ext_system` is `LD`. Where a number has more than one such row, the one marked `is_export_id` is used; with none or several marked, the first of them in the file. A color with no `LD` row is listed with no LDraw color. A part is never matched by an equal number when Rebrickable maps it. A part with no `LD` row is matched to the LDraw file of the same name if one is published, and marked as matched by number (TBL-1).
- A part whose mapped LDraw file is printed, a sticker, or missing reaches the plain part it is a print of, through the `P` rows of `part_relationships.csv.gz` and that plain part's own mapping, and is marked so (TBL-2). A part that reaches no published shape is listed with no file (TBL-3).
- The renames table holds every redirect, alias and physical-color file: the old name, its kind, the current name it leads to (following chains to the end), its position and rotation, and for physical-color files the color. A chain that comes back on itself is cut, its names left out and listed. The catalog table resolves its entries through it (TBL-4).
- The renames table carries forward every entry of the previous release's table whose old name is no longer in the library, followed on through this library's renames. An entry is dropped only when the part it leads to is removed (TBL-5).
- Rebrickable's name is never the name of a file or folder in a release (LIC-3); the catalog table carries a statement that its data is sourced from Rebrickable (LIC-2).
- File names are matched without regard to case, with `\` and `/` the same (CNV-3).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- The renames are `<out>/renames.json`, `{"renames": [...]}`, one entry per old name, sorted by name: `name`, `kind` (`redirect`, `alias` or `physical_color`), `to`, `position` (three numbers, LDU), `rotation` (nine numbers, row by row, as LDraw writes it), and `color` when the chain fixes one. The catalog is `<out>/catalog.json`, `{"source": ..., "parts": [...], "colors": [...]}`. The catalog is named for what it holds, not for Rebrickable (LIC-3). Session's call.
- A rename file is a file directly in `parts/` whose description starts `~Moved to`, whatever its type, or whose type is an alias or physical-color type (CNV-2). Two redirects in the pinned library, 208 and 209, have the type `Part Flexible_Section`, which CNV-2's classification calls flexible sections; the Terms define a redirect by its description, so they are in. Session's call.
- A rename file must place exactly one file and draw nothing of its own. Every redirect and alias in the pinned library does. 172 of its 506 physical-color files place 2 to 60 parts, such as a figure fixed in its colors, and no single name, position, rotation and color can stand for them. They are left out of the table and listed in `tables.json` with how many files each places. A Rebrickable mapping to one of them reaches no published shape, so it falls back to its print (TBL-2) or has no file. Session's call; the owner may prefer such a file kept as several entries, which changes the table's layout for every reader.
- A chain is followed through rename files until a file that is not one. Each step's position and rotation are composed in the old file's coordinates: the next step's position is turned by the rotation so far and added, and its rotation is applied after the rotation so far. A step whose color is the main color (16) keeps the color so far, as LDraw passes colors down; the table gives a `color` only when the result is not the main color. So a redirect to a physical-color file carries its color too: 7 do on the pinned library. The entry's kind is the old name's own. A mirrored rotation is passed on as LDraw gives it. Session's call.
- A chain that ends at a file the library lacks is left out, with the name it leads to: a rename to nothing would send a design nowhere. A chain that comes back on itself leaves out every name that reaches the loop, each with the names of its chain. The pinned library has neither. Session's call.
- The previous release's table comes as a file, `--previous <renames.json>`; plan 7's workflow fetches it from the latest release, and a first release has none. An entry whose old name still has a file in this library is not carried: the library's own file decides. A carried entry whose current name is now a rename is composed with that rename; one whose current name is a file in this library is kept; any other is dropped and listed in `tables.json` under `dropped`, for plan 6's change list. Session's call.
- "Published" means having a shape: the parts the `shapes` command's list gives a shape, read from the file `--shapes` names. A Rebrickable name (a mapping's `ext_id`, or the part number) becomes an LDraw name as CNV-3 says, in lower case with `\` as `/`, without `.dat`, so `n/a`, a value some mappings hold, reaches nothing. Session's call.
- A part number reaches a file when its mapping, or with no `LD` row its own number, leads to a published part, directly or through the renames table. Any part number that reaches none, mapped or not, falls back to the first `P` row naming it, and that plain part's own mapping or number, once: a plain part is not followed to a print of its own. A part number with several `P` rows (3 in the pinned file) uses the first. Session's call.
- "With several marked, the first of them" is read as the first of the marked rows. In the pinned files every number with several `LD` rows has exactly one marked. Session's call.
- A catalog part entry gives `number`, and when it reaches a part, `file`, `matched` (`mapping` or `number`, of the mapping that gave the file, the plain part's when it is a print), `renamed` (the old LDraw name the renames table led to `file`, so a reader can find its turn and color there) and `print_of` (the Rebrickable number of the plain part, TBL-2). A color entry gives `number`, a whole number since Rebrickable has `-1`, and `ldraw` when it maps one. Session's call.
- Reading is strict: a missing file, a missing column, a row that does not read, or a color number that is not a whole number stops the command, naming the file and row. There is one catalog table, and a change in Rebrickable's layout must be seen, not turned into an empty table. Session's call.
- CSV is read with the `csv` crate, since Rebrickable's names hold commas and doubled quotes, and gzip with `flate2` on the `zlib-rs` backend the lock already builds it with for `zip`. The lock gains `csv`, `csv-core` and `ryu`. CNV-1 asks for existing crates where they exist.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates. On the pinned sources the command took 0.56 s and peaked at 115 MB. It wrote 2,034 renames (1,192 redirects, 508 aliases, 334 physical-color files; 76 of them moved or turned, 341 with a color), left out the 172 physical-color files that place several parts, and found no loop and no missing target. 27,252 of Rebrickable's 65,090 part numbers reach a shape: 21,164 of them as prints of their plain part, 135 by equal number, 321 through a rename. 219 of its 275 colors map to an LDraw color.

## Review focus

- **The physical-color files left out.** 172 on the pinned library; a saved design naming one does not open, and the owner may want them as several entries instead (see Decisions). Task 4 lists them.
- **Coverage by number against coverage by piece.** 41.9% of Rebrickable's part numbers reach a shape, most of the rest being stickers, prints with no plain part in LDraw, and parts LDraw does not have. The spec's 98.06% counts pieces in real sets; plan 6 reports CHK-8's share from this table, and only that comparison shows whether the mapping behaves as the spikes measured.
- **Mappings to printed files that reach nothing.** 1,980 part numbers map to an LDraw file that exists but is not published, nearly all prints (`10055pr0001` to `10055p01`): 1,274 have no `P` row to fall back on, and 706 have one whose plain part reaches no shape either. TBL-2 offers no other route; no test can say whether Rebrickable's relationships file is complete.
- **Turns from the files as written.** Positions and rotations are composed in floating point from the numbers LDraw writes; the tests pin quarter turns and moves, but a chain of non-quarter turns gives values a reader must not compare exactly.

### Task 1: Lead every rename to the part it stands for

**Implements:** TBL-4, TBL-5

**Test:** `cargo test --locked --test renames`

**Files:** `tests/renames.rs`, `src/lib.rs`, `src/tables.rs`, `src/tables/renames.rs`

**Interfaces:**
- Consumes: `ldraw::library::{Library, part_name}`, `ldraw::file::{Header, LdrawFile, Line, Color, Point, MAIN_COLOR}` and `ldraw::classify::Kind` from plan 2; `connections::meta::{Matrix, multiply, turn}` from plan 3.
- Produces: the module `tables`, and in it `renames::{RENAMES_FILE, REPORT_FILE, RenameKind, Rename, LeftOut, Renames, build, write, write_report, read}`: `build(&Library, previous: &[Rename]) -> Result<Renames>`, with `renames`, `left_out` and `dropped`; `write(&[Rename], out)` writes `<out>/renames.json`; `write_report(&Renames, out)` writes `<out>/tables.json`; `read(path) -> Result<Vec<Rename>>` reads a renames table back.

- [ ] **Step 1: Write the failing test**

```rust path=tests/renames.rs
//! TBL-4 and TBL-5: every redirect, alias and physical-color file leads to the part it stands for,
//! placed and colored as its chain places it; loops and files that are not one reference are left
//! out with the reason; the previous release's renames are carried forward when their files are gone.

use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::tables::renames::{self, LeftOut, Rename, RenameKind};

#[expect(
    dead_code,
    reason = "these tests write folders of files, never a zip archive or a gzip file"
)]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y, as LDraw writes it: `0 0 1 0 1 0 -1 0 0`.
const QUARTER: [f64; 9] = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0];
/// Two quarter turns about y.
const HALF: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];

fn file(description: &str, file_type: &str, body: &str) -> String {
    format!("0 {description}\n0 Name: x.dat\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-08\n{body}")
}

/// An LDraw library in `dir`: a brick, and renames of every kind leading to it, two that loop, one
/// that places two files, and one that leads to a file the library lacks.
fn library(dir: &Path) -> Library {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3001.dat",
                &file("Brick  2 x  4", "Part", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n"),
            ),
            (
                "ldraw/parts/3001old.dat",
                &file("~Moved to 3001", "Part", "1 16 10 0 0 0 0 1 0 1 0 -1 0 0 3001.dat\n"),
            ),
            (
                "ldraw/parts/3001older.dat",
                &file(
                    "~Moved to 3001old",
                    "Part",
                    "1 16 0 -8 0 1 0 0 0 1 0 0 0 1 3001OLD.DAT\n",
                ),
            ),
            (
                "ldraw/parts/3001a.dat",
                &file("Brick  2 x  4", "Part Alias", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n"),
            ),
            (
                "ldraw/parts/3001red.dat",
                &file(
                    "Brick  2 x  4 Red",
                    "Part Physical_Colour",
                    "1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
                ),
            ),
            (
                "ldraw/parts/4010.dat",
                &file(
                    "~Moved to 3001red",
                    "Part",
                    "1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001red.dat\n",
                ),
            ),
            (
                "ldraw/parts/208.dat",
                &file(
                    "~Moved to 3001",
                    "Part Flexible_Section",
                    "1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
                ),
            ),
            (
                "ldraw/parts/loop1.dat",
                &file("~Moved to loop2", "Part", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 loop2.dat\n"),
            ),
            (
                "ldraw/parts/loop2.dat",
                &file("~Moved to loop1", "Part", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 loop1.dat\n"),
            ),
            (
                "ldraw/parts/9999.dat",
                &file(
                    "Brick Pair Red",
                    "Shortcut Physical_Colour",
                    "1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n1 4 0 -24 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
                ),
            ),
            (
                "ldraw/parts/gone.dat",
                &file(
                    "~Moved to missing",
                    "Part",
                    "1 16 0 0 0 1 0 0 0 1 0 0 0 1 missing.dat\n",
                ),
            ),
            (
                "ldraw/p/stud.dat",
                &file("Stud", "Primitive", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n"),
            ),
        ],
    );
    Library::open(&dir.join("ldraw")).unwrap()
}

fn rename(
    name: &str,
    kind: RenameKind,
    to: &str,
    position: [f64; 3],
    rotation: [f64; 9],
    color: Option<u32>,
) -> Rename {
    Rename {
        name: name.to_owned(),
        kind,
        to: to.to_owned(),
        position,
        rotation,
        color,
    }
}

#[test]
fn leads_every_rename_to_the_end_of_its_chain_with_its_turn_and_color() {
    let dir = tempfile::tempdir().unwrap();
    let table = renames::build(&library(dir.path()), &[]).unwrap();
    assert_eq!(
        table.renames,
        [
            rename("208", RenameKind::Redirect, "3001", [0.0; 3], IDENTITY, None),
            rename("3001a", RenameKind::Alias, "3001", [0.0; 3], IDENTITY, None),
            rename("3001old", RenameKind::Redirect, "3001", [10.0, 0.0, 0.0], QUARTER, None),
            rename(
                "3001older",
                RenameKind::Redirect,
                "3001",
                [10.0, -8.0, 0.0],
                QUARTER,
                None
            ),
            rename(
                "3001red",
                RenameKind::PhysicalColor,
                "3001",
                [0.0; 3],
                IDENTITY,
                Some(4)
            ),
            rename("4010", RenameKind::Redirect, "3001", [0.0; 3], IDENTITY, Some(4)),
        ]
    );
    assert_eq!(table.dropped, Vec::new());
}

#[test]
fn leaves_out_loops_and_files_that_are_not_one_reference_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let table = renames::build(&library(dir.path()), &[]).unwrap();
    let left_out = |name: &str, reason: &str| LeftOut {
        name: name.to_owned(),
        reason: reason.to_owned(),
    };
    assert_eq!(
        table.left_out,
        [
            left_out("9999", "it places 2 files, not one"),
            left_out("gone", "it leads to missing, which is not in the library"),
            left_out("loop1", "its renames come back on themselves: loop1 -> loop2 -> loop1"),
            left_out("loop2", "its renames come back on themselves: loop2 -> loop1 -> loop2"),
        ]
    );
}

#[test]
fn carries_forward_the_previous_renames_whose_files_are_gone() {
    let dir = tempfile::tempdir().unwrap();
    let previous = [
        rename("3001a", RenameKind::Alias, "3001b", [5.0, 0.0, 0.0], IDENTITY, None),
        rename("4000", RenameKind::Redirect, "3001old", [0.0, 0.0, 2.0], IDENTITY, None),
        rename("4001", RenameKind::PhysicalColor, "3001", [0.0; 3], QUARTER, Some(1)),
        rename("4002", RenameKind::Redirect, "removed", [0.0; 3], IDENTITY, None),
        rename("4003", RenameKind::Redirect, "3001old", [0.0; 3], QUARTER, None),
    ];
    let table = renames::build(&library(dir.path()), &previous).unwrap();
    let carried: Vec<&Rename> = table
        .renames
        .iter()
        .filter(|rename| rename.name.starts_with("400") || rename.name == "3001a")
        .collect();
    assert_eq!(
        carried,
        [
            &rename("3001a", RenameKind::Alias, "3001", [0.0; 3], IDENTITY, None),
            &rename("4000", RenameKind::Redirect, "3001", [10.0, 0.0, 2.0], QUARTER, None),
            &rename("4001", RenameKind::PhysicalColor, "3001", [0.0; 3], QUARTER, Some(1)),
            &rename("4003", RenameKind::Redirect, "3001", [0.0, 0.0, -10.0], HALF, None),
        ],
        "3001a is still in the library, so its own file decides"
    );
    assert_eq!(table.dropped, [previous[3].clone()]);
}

#[test]
fn reads_back_the_table_it_writes() {
    let dir = tempfile::tempdir().unwrap();
    let table = renames::build(&library(dir.path()), &[]).unwrap();
    renames::write(&table.renames, dir.path()).unwrap();
    assert_eq!(renames::read(&dir.path().join("renames.json")).unwrap(), table.renames);
    let text = std::fs::read_to_string(dir.path().join("renames.json")).unwrap();
    assert!(text.contains("\"kind\": \"physical_color\""), "{text}");
    assert!(!text.contains("\"color\": null"), "{text}");
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test renames
```

Expected: it does not compile: the crate has no `tables` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod sources;
=======
pub mod sources;
pub mod tables;
>>>>>>> replace
```

```rust path=src/tables.rs
//! The tables: the renames table, leading every renamed, aliased or fixed-color LDraw file to the part
//! it stands for, and the catalog table, from the catalog's part and color numbers to LDraw's (TBL-1
//! to TBL-5).

pub mod renames;
```

```rust path=src/tables/renames.rs
//! The renames table: every redirect, alias and physical-color file in the library, led to the part
//! it stands for, with its position, rotation and color, and the renames of the previous release
//! carried forward when LDraw has deleted their files (TBL-4, TBL-5).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::{Matrix, multiply, turn};
use crate::ldraw::classify::Kind;
use crate::ldraw::file::{Color, Header, LdrawFile, Line, MAIN_COLOR, Point};
use crate::ldraw::library::{Library, part_name};

/// The renames table, inside the output folder.
pub const RENAMES_FILE: &str = "renames.json";
/// What was left out of the renames table and dropped from it, inside the output folder.
pub const REPORT_FILE: &str = "tables.json";

/// What kind of file an old name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenameKind {
    /// A redirect: its description starts `~Moved to`.
    Redirect,
    /// `Part Alias` or `Shortcut Alias`: the same part under a second number.
    Alias,
    /// `Part Physical_Colour` or `Shortcut Physical_Colour`: a part fixed in one color.
    PhysicalColor,
}

/// One entry of the renames table: an old name and the part it leads to, placed as the old name's
/// file placed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rename {
    /// The old name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// What kind of file the old name is, or was.
    pub kind: RenameKind,
    /// The current name it leads to, at the end of its chain.
    pub to: String,
    /// Where the current part sits in the old part's coordinates, in LDU.
    pub position: Point,
    /// How the current part is turned in the old part's coordinates, row by row.
    pub rotation: Matrix,
    /// The color the current part is fixed in, when the chain fixes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// A file that would be a rename, left out of the table, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LeftOut {
    /// Its name, without `.dat`.
    pub name: String,
    /// Why it is left out.
    pub reason: String,
}

/// The renames table, and what was left out of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Renames {
    /// Every entry, by name.
    pub renames: Vec<Rename>,
    /// The files left out: a chain that comes back on itself, a file that is not one reference, a
    /// file that leads to no file in the library, or a file that does not read; by name.
    pub left_out: Vec<LeftOut>,
    /// The previous release's entries not carried forward, since the part each leads to is gone; by
    /// name.
    pub dropped: Vec<Rename>,
}

/// One step of a chain: the one file a rename file places, and how.
#[derive(Clone, Debug)]
struct Step {
    kind: RenameKind,
    to: String,
    position: Point,
    rotation: Matrix,
    color: Color,
}

impl Step {
    /// This step followed by `next`, in this step's coordinates: the main color takes this step's.
    fn then(&self, next: &Step) -> Step {
        let turned = turn(&self.rotation, &next.position);
        Step {
            kind: self.kind,
            to: next.to.clone(),
            position: [0, 1, 2].map(|axis| self.position[axis] + turned[axis]),
            rotation: multiply(&self.rotation, &next.rotation),
            color: if next.color == MAIN_COLOR {
                self.color
            } else {
                next.color
            },
        }
    }

    fn of(rename: &Rename) -> Step {
        Step {
            kind: rename.kind,
            to: format!("{}.dat", rename.to),
            position: rename.position,
            rotation: rename.rotation,
            color: rename.color.unwrap_or(MAIN_COLOR),
        }
    }

    fn into_rename(self, name: String) -> Rename {
        Rename {
            name,
            kind: self.kind,
            to: part_name(&self.to).to_owned(),
            position: self.position,
            rotation: self.rotation,
            color: (self.color != MAIN_COLOR).then_some(self.color),
        }
    }
}

/// The kind of rename a file is, from its header: a redirect whatever its type, else an alias or a
/// physical-color file by its type (CNV-2), else none.
fn rename_kind(header: &Header) -> Option<RenameKind> {
    if header.description.starts_with("~Moved to") {
        return Some(RenameKind::Redirect);
    }
    match Kind::of(header) {
        Kind::Alias => Some(RenameKind::Alias),
        Kind::PhysicalColor => Some(RenameKind::PhysicalColor),
        _ => None,
    }
}

/// A rename file's one step, or why it has none.
fn step(kind: RenameKind, file: &LdrawFile) -> Result<Step, String> {
    let mut references = Vec::new();
    let mut others = 0;
    for line in &file.lines {
        match line {
            Line::Reference {
                color,
                position,
                rotation,
                file,
            } => references.push(Step {
                kind,
                to: Library::key(file),
                position: *position,
                rotation: *rotation,
                color: *color,
            }),
            Line::Edge { .. } | Line::Face { .. } => others += 1,
            Line::Bfc { .. } => {}
        }
    }
    match (references.len(), others) {
        (1, 0) => Ok(references.remove(0)),
        (count, 0) => Err(format!("it places {count} files, not one")),
        (_, others) => Err(format!("it draws {others} lines of its own")),
    }
}

/// Builds the renames table from every redirect, alias and physical-color file directly in the
/// library's `parts/` folder, each led to the end of its chain, then carries forward each entry of
/// `previous` whose old name is no longer in the library, led on through this table (TBL-4, TBL-5).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn build(library: &Library, previous: &[Rename]) -> Result<Renames> {
    let found: Vec<(String, Result<Step, String>)> = library
        .parts()
        .par_iter()
        .map(|key| {
            let text = library.text(key)?;
            let Some(kind) = rename_kind(&Header::read(&text)) else {
                return Ok(None);
            };
            let step = LdrawFile::parse(&text)
                .map_err(|error| format!("{error:#}"))
                .and_then(|file| step(kind, &file));
            Ok(Some((key.clone(), step)))
        })
        .filter_map(Result::transpose)
        .collect::<Result<_>>()?;
    let mut table = Renames::default();
    let mut steps = BTreeMap::new();
    for (key, step) in found {
        match step {
            Ok(step) => {
                steps.insert(key, step);
            }
            Err(reason) => table.left_out.push(LeftOut {
                name: part_name(&key).to_owned(),
                reason,
            }),
        }
    }
    let mut ends: HashMap<String, Step> = HashMap::new();
    for (key, first) in &steps {
        match follow(&steps, key, first) {
            Ok(end) if library.contains(&end.to) => {
                ends.insert(key.clone(), end);
            }
            Ok(end) => table.left_out.push(LeftOut {
                name: part_name(key).to_owned(),
                reason: format!("it leads to {}, which is not in the library", part_name(&end.to)),
            }),
            Err(reason) => table.left_out.push(LeftOut {
                name: part_name(key).to_owned(),
                reason,
            }),
        }
    }
    for old in previous {
        if library.contains(&format!("{}.dat", old.name)) {
            continue;
        }
        let carried = Step::of(old);
        match ends.get(&carried.to) {
            Some(end) => {
                ends.insert(format!("{}.dat", old.name), carried.then(end));
            }
            None if library.contains(&carried.to) => {
                ends.insert(format!("{}.dat", old.name), carried);
            }
            None => table.dropped.push(old.clone()),
        }
    }
    table.renames = ends
        .into_iter()
        .map(|(key, end)| end.into_rename(part_name(&key).to_owned()))
        .collect();
    table.renames.sort_by(|a, b| a.name.cmp(&b.name));
    table.left_out.sort_by(|a, b| a.name.cmp(&b.name));
    table.dropped.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(table)
}

/// Follows a chain of renames from `key` to its end, or says that it comes back on itself.
fn follow(steps: &BTreeMap<String, Step>, key: &str, first: &Step) -> Result<Step, String> {
    let mut chain = vec![key.to_owned()];
    let mut end = first.clone();
    while let Some(next) = steps.get(&end.to) {
        if chain.contains(&end.to) {
            chain.push(end.to.clone());
            let names: Vec<&str> = chain.iter().map(|key| part_name(key)).collect();
            return Err(format!("its renames come back on themselves: {}", names.join(" -> ")));
        }
        chain.push(end.to.clone());
        end = end.then(next);
    }
    Ok(end)
}

/// Writes the renames table as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(renames: &[Rename], out: &Path) -> Result<()> {
    let path = out.join(RENAMES_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "renames": renames }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Writes what was left out of the renames table and which carried renames were dropped, as JSON,
/// for the run report and the change list.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_report(renames: &Renames, out: &Path) -> Result<()> {
    let path = out.join(REPORT_FILE);
    let report = serde_json::json!({ "left_out": renames.left_out, "dropped": renames.dropped });
    let mut text = serde_json::to_string_pretty(&report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads a renames table a build wrote, such as the previous release's.
///
/// # Errors
///
/// Fails when the file cannot be read, or is not a renames table.
pub fn read(path: &Path) -> Result<Vec<Rename>> {
    #[derive(Deserialize)]
    struct Table {
        renames: Vec<Rename>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} is not a renames table", path.display()))?;
    Ok(table.renames)
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test renames
```

Expected: 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/renames.rs src/lib.rs src/tables.rs src/tables/renames.rs
git commit -m "feat(tables): lead every renamed LDraw file to its current part"
```

Expected: one commit.

### Task 2: Lead each catalog number to its published part

**Implements:** TBL-1, TBL-2, TBL-3

**Test:** `cargo test --locked --test catalog`

**Files:** `tests/common/mod.rs`, `tests/catalog.rs`, `Cargo.toml`, `Cargo.lock` (updated by cargo), `src/tables.rs`, `src/tables/catalog.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `tables::renames::Rename` from Task 1; `ldraw::library::{Library, part_name}` and `ldraw::file::Color` from plan 2.
- Produces: `catalog::{CATALOG_FILE, SOURCE, Matched, CatalogPart, CatalogColor, Catalog, CatalogFiles, build, published, write}`: `CatalogFiles::read(dir) -> Result<CatalogFiles>` reads Rebrickable's five files; `build(&CatalogFiles, &[Rename], published: &BTreeSet<String>) -> Catalog`; `published(shapes_list) -> Result<BTreeSet<String>>` reads the names with a shape from `shapes.json`; `write(&Catalog, out)` writes `<out>/catalog.json`. `write_gz(path, text)` in the tests' shared module. The `csv` and `flate2` dependencies.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/common/mod.rs
<<<<<<< find
        fs::write(path, text).unwrap();
    }
}
=======
        fs::write(path, text).unwrap();
    }
}

/// Writes `text`, gzip-compressed, at `path`, making the folders it needs.
pub fn write_gz(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = fs::File::create(path).unwrap();
    let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap();
}
>>>>>>> replace
```

```rust path=tests/catalog.rs
//! TBL-1, TBL-2 and TBL-3: each catalog part number reaches the published LDraw part its mapping
//! names, through the renames table, or its plain part's when it is a print; with no mapping, the
//! published part of its own name; else it is listed with no file. Each color number gets its LDraw
//! color, if it has one.

use std::collections::BTreeSet;
use std::path::Path;

use brick_part_data::tables::catalog::{self, CatalogColor, CatalogFiles, CatalogPart, Matched};
use brick_part_data::tables::renames::{Rename, RenameKind};

#[expect(
    dead_code,
    reason = "these tests write gzip files, never a zip archive or a folder of files"
)]
mod common;
use common::write_gz;

/// Rebrickable's five files in `dir`, with names that hold commas and quotes as the real files do.
fn files(dir: &Path) {
    write_gz(
        &dir.join("parts.csv.gz"),
        "part_num,name,part_cat_id,part_material\n\
         3001,Brick 2 x 4,11,Plastic\n\
         3001pr0001,\"Brick 2 x 4 with \"\"Police\"\" Print\",11,Plastic\n\
         3002,Brick 2 x 3,11,Plastic\n\
         3003,Brick 2 x 2,11,Plastic\n\
         3004,Brick 1 x 2,11,Plastic\n\
         3005,Brick 1 x 1,11,Plastic\n\
         3006pr0001,\"Brick 1 x 10, Printed\",11,Plastic\n\
         3006,Brick 1 x 10,11,Plastic\n\
         3007,Brick 2 x 8,11,Plastic\n\
         3009,Brick 1 x 6,11,Plastic\n\
         003383,\"Sticker Sheet for Sets 618-1, 628-2\",58,Plastic\n",
    );
    write_gz(
        &dir.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id,is_import_id\n\
         3001,BL,3001,True,True\n\
         3001,LD,3001,True,True\n\
         3002,LD,3002a,False,True\n\
         3002,LD,3002,True,True\n\
         3003,LD,3003,False,True\n\
         3003,LD,3003x,False,True\n\
         3004,BL,3004,True,True\n\
         3005,LD,3005OLD,True,True\n\
         3006pr0001,LD,3006p01,True,True\n\
         3006,LD,3006,True,True\n\
         3007,LD,3008,True,True\n\
         3009,LD,n/a,True,True\n",
    );
    write_gz(
        &dir.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n\
         P,3001pr0001,3001\n\
         P,3001pr0001,3002\n\
         M,3007,3001\n\
         P,3006pr0001,3006\n",
    );
    write_gz(
        &dir.join("colors.csv.gz"),
        "id,name,rgb,is_trans,num_parts,num_sets,y1,y2\n\
         4,Red,C91A09,False,1,1,1949,2027\n\
         -1,[Unknown],0033B2,False,1,1,2000,2000\n\
         0,Black,05131D,False,1,1,1957,2027\n\
         1001,\"Medium Violet, Old\",9391E4,False,1,1,2000,2000\n",
    );
    write_gz(
        &dir.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,ext_descr,is_export_id,is_import_id\n\
         0,BL,11,\"[\"\"Black\"\"]\",True,True\n\
         0,LD,256,\"[\"\"Rubber_Black\"\"]\",False,True\n\
         0,LD,0,\"[\"\"Black\"\"]\",True,True\n\
         4,LD,4,\"[\"\"Red\"\"]\",True,True\n\
         1001,LD,112,\"[\"\"Medium_Violet\"\"]\",False,True\n\
         1001,LD,219,\"[\"\"Old_Violet\"\"]\",False,True\n",
    );
}

fn published() -> BTreeSet<String> {
    ["3001", "3002", "3003", "3004", "3005", "3006", "3007"]
        .map(str::to_owned)
        .into()
}

fn renames() -> Vec<Rename> {
    vec![Rename {
        name: "3005old".to_owned(),
        kind: RenameKind::Redirect,
        to: "3005".to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    }]
}

fn part(
    number: &str,
    file: Option<&str>,
    matched: Option<Matched>,
    renamed: Option<&str>,
    print_of: Option<&str>,
) -> CatalogPart {
    CatalogPart {
        number: number.to_owned(),
        file: file.map(str::to_owned),
        matched,
        renamed: renamed.map(str::to_owned),
        print_of: print_of.map(str::to_owned),
    }
}

#[test]
fn each_part_number_reaches_its_published_part_or_none() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    let mapping = Some(Matched::Mapping);
    assert_eq!(
        table.parts,
        [
            part("003383", None, None, None, None),
            part("3001", Some("3001"), mapping, None, None),
            part("3001pr0001", Some("3001"), mapping, None, Some("3001")),
            part("3002", Some("3002"), mapping, None, None),
            part("3003", Some("3003"), mapping, None, None),
            part("3004", Some("3004"), Some(Matched::Number), None, None),
            part("3005", Some("3005"), mapping, Some("3005old"), None),
            part("3006", Some("3006"), mapping, None, None),
            part("3006pr0001", Some("3006"), mapping, None, Some("3006")),
            part("3007", None, None, None, None),
            part("3009", None, None, None, None),
        ]
    );
}

#[test]
fn each_color_number_gets_its_ldraw_color_if_it_has_one() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    let color = |number, ldraw| CatalogColor { number, ldraw };
    assert_eq!(
        table.colors,
        [
            color(-1, None),
            color(0, Some(0)),
            color(4, Some(4)),
            color(1001, Some(112))
        ]
    );
}

#[test]
fn writes_the_table_with_its_source_statement() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    catalog::write(&table, dir.path()).unwrap();
    let text = std::fs::read_to_string(dir.path().join("catalog.json")).unwrap();
    let written: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        written["source"],
        "The part and color numbers and their mappings are sourced from Rebrickable, https://rebrickable.com/."
    );
    assert_eq!(written["parts"][0], serde_json::json!({ "number": "003383" }));
    assert_eq!(
        written["parts"][2],
        serde_json::json!({ "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" })
    );
    assert_eq!(written["colors"][0], serde_json::json!({ "number": -1 }));
}

#[test]
fn refuses_a_file_without_a_column_it_reads() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    write_gz(&dir.path().join("colors.csv.gz"), "number,name\n4,Red\n");
    let error = CatalogFiles::read(dir.path()).unwrap_err();
    assert_eq!(format!("{error:#}"), "colors.csv.gz has no `id` column");
}

#[test]
fn refuses_a_color_that_is_not_a_whole_number() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    write_gz(
        &dir.path().join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,ext_descr,is_export_id,is_import_id\n4,LD,red,x,True,True\n",
    );
    let error = CatalogFiles::read(dir.path()).unwrap_err();
    assert_eq!(format!("{error:#}"), "`red` is not a whole number");
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test catalog
```

Expected: it does not compile: there is no `flate2` crate to use, and no `tables::catalog` module.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
rayon = "=1.12.0"
=======
rayon = "=1.12.0"
# Reads Rebrickable's part and color files, which are CSV (spec TBL-1).
csv = "=1.4.0"
# Decompresses Rebrickable's files, which come gzip-compressed (spec TBL-1). The backend is the one the
# zip crate already builds flate2 with.
flate2 = { version = "=1.1.11", default-features = false, features = ["zlib-rs"] }
>>>>>>> replace
```

```rust edit path=src/tables.rs
<<<<<<< find
pub mod renames;
=======
pub mod catalog;
pub mod renames;
>>>>>>> replace
```

```rust path=src/tables/catalog.rs
//! The catalog table: from each of the catalog's part numbers to the LDraw part it is drawn with, and
//! from each of its color numbers to an LDraw color, read from Rebrickable's downloadable files
//! (TBL-1, TBL-2, TBL-3).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::path::Path;

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use serde::Serialize;

use crate::ldraw::file::Color;
use crate::ldraw::library::{Library, part_name};
use crate::tables::renames::Rename;

/// The catalog table, inside the output folder.
pub const CATALOG_FILE: &str = "catalog.json";
/// The statement the catalog table carries, as Rebrickable's terms ask (LIC-2).
pub const SOURCE: &str = "The part and color numbers and their mappings are sourced from Rebrickable, \
                          https://rebrickable.com/.";
/// The `ext_system` of the mapping rows that name LDraw files and colors.
const LDRAW: &str = "LD";
/// The `rel_type` of a `part_relationships` row that says a part is a print of another.
const PRINT_OF: &str = "P";

/// How a part number reached its LDraw file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Matched {
    /// Through its row in `part_mappings`.
    Mapping,
    /// It has no `LD` row in `part_mappings`, and an LDraw part of the same name is published.
    Number,
}

/// One of the catalog's part numbers, and the published LDraw part it reaches, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogPart {
    /// The catalog's part number.
    pub number: String,
    /// The published LDraw part it is drawn with, by name; none when it reaches no published shape
    /// (TBL-3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// How `file` was reached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched: Option<Matched>,
    /// The old LDraw name the mapping gave, when the renames table led it to `file` (TBL-4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed: Option<String>,
    /// The catalog's number of the plain part this part is a print of, when `file` is that plain
    /// part's (TBL-2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_of: Option<String>,
}

/// One of the catalog's color numbers, and its LDraw color, if it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogColor {
    /// The catalog's color number.
    pub number: i32,
    /// The LDraw color number, when the catalog maps one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ldraw: Option<Color>,
}

/// The catalog table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    /// Every part number, sorted.
    pub parts: Vec<CatalogPart>,
    /// Every color number, sorted.
    pub colors: Vec<CatalogColor>,
}

/// What the table is built from, read from Rebrickable's five files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogFiles {
    /// Every part number in `parts.csv.gz`.
    pub parts: Vec<String>,
    /// Every color number in `colors.csv.gz`.
    pub colors: Vec<i32>,
    /// The LDraw file each part number maps to, from `part_mappings.csv.gz`.
    pub part_mappings: HashMap<String, String>,
    /// The LDraw color each color number maps to, from `color_mappings.csv.gz`.
    pub color_mappings: HashMap<i32, Color>,
    /// The part each printed part is a print of, from `part_relationships.csv.gz`.
    pub prints: HashMap<String, String>,
}

impl CatalogFiles {
    /// Reads the five files from `dir`. Where a number has several `LD` mapping rows, the one
    /// marked `is_export_id` is used, the first such row when several are marked, and the first row
    /// when none is (TBL-1). Where a part is a print of several, the first row is used.
    ///
    /// # Errors
    ///
    /// Fails when a file is missing, is not gzip-compressed CSV, lacks a column, or holds a row
    /// without one of its fields, or a color number or an LDraw color that is not a whole number.
    pub fn read(dir: &Path) -> Result<Self> {
        let mut files = Self {
            parts: rows(dir, "parts.csv.gz", &["part_num"])?
                .into_iter()
                .map(|mut row| row.remove(0))
                .collect(),
            ..Self::default()
        };
        for row in rows(dir, "colors.csv.gz", &["id"])? {
            files.colors.push(number(&row[0])?);
        }
        let mapping_columns = ["part_num", "ext_system", "ext_id", "is_export_id"];
        files.part_mappings = chosen(rows(dir, "part_mappings.csv.gz", &mapping_columns)?)
            .into_iter()
            .collect();
        let mapping_columns = ["id", "ext_system", "ext_id", "is_export_id"];
        for (id, ldraw) in chosen(rows(dir, "color_mappings.csv.gz", &mapping_columns)?) {
            files.color_mappings.insert(number(&id)?, number(&ldraw)?);
        }
        let relationship_columns = ["rel_type", "child_part_num", "parent_part_num"];
        for row in rows(dir, "part_relationships.csv.gz", &relationship_columns)? {
            if row[0] == PRINT_OF {
                files.prints.entry(row[1].clone()).or_insert_with(|| row[2].clone());
            }
        }
        Ok(files)
    }
}

/// The value of each number's chosen `LD` row, from rows of number, system, value and export mark.
fn chosen(rows: Vec<Vec<String>>) -> BTreeMap<String, String> {
    let mut first = BTreeMap::new();
    let mut marked = BTreeMap::new();
    for row in rows {
        let [number, system, value, export]: [String; 4] =
            row.try_into().expect("rows reads the four columns asked for");
        if system != LDRAW {
            continue;
        }
        if export == "True" {
            marked.entry(number.clone()).or_insert_with(|| value.clone());
        }
        first.entry(number).or_insert(value);
    }
    first.append(&mut marked);
    first
}

/// The named columns of every row of a gzip-compressed CSV file in `dir`, in the file's order.
fn rows(dir: &Path, name: &str, columns: &[&str]) -> Result<Vec<Vec<String>>> {
    let path = dir.join(name);
    let file = File::open(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut reader = csv::Reader::from_reader(GzDecoder::new(file));
    let headers = reader.headers().with_context(|| format!("reading {name}"))?.clone();
    let mut indexes = Vec::with_capacity(columns.len());
    for column in columns {
        let Some(index) = headers.iter().position(|header| header == *column) else {
            bail!("{name} has no `{column}` column");
        };
        indexes.push(index);
    }
    let mut out = Vec::new();
    for (row, record) in reader.records().enumerate() {
        let record = record.with_context(|| format!("reading row {} of {name}", row + 2))?;
        let mut fields = Vec::with_capacity(indexes.len());
        for (index, column) in indexes.iter().zip(columns) {
            let Some(field) = record.get(*index) else {
                bail!("row {} of {name} has no `{column}`", row + 2);
            };
            fields.push(field.to_owned());
        }
        out.push(fields);
    }
    Ok(out)
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T> {
    text.parse()
        .ok()
        .with_context(|| format!("`{text}` is not a whole number"))
}

/// Builds the table: each part number reaches the published LDraw part its mapping names, or, with
/// no `LD` row, the published part of its own name; either through the renames table. A part that
/// reaches none reaches its plain part's, when it is a print of one; else it has no file (TBL-1 to
/// TBL-3). `published` holds the names of the parts with a shape.
#[must_use]
pub fn build(files: &CatalogFiles, renames: &[Rename], published: &BTreeSet<String>) -> Catalog {
    let by_name: HashMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let reach = |number: &str| -> Option<CatalogPart> {
        let (mapped, matched) = match files.part_mappings.get(number) {
            Some(id) => (id.as_str(), Matched::Mapping),
            None => (number, Matched::Number),
        };
        let name = part_name(&Library::key(mapped)).to_owned();
        let (file, old_name) = match by_name.get(name.as_str()) {
            Some(rename) => (rename.to.clone(), Some(name)),
            None => (name, None),
        };
        published.contains(&file).then(|| CatalogPart {
            number: number.to_owned(),
            file: Some(file),
            matched: Some(matched),
            renamed: old_name,
            print_of: None,
        })
    };
    let mut parts: Vec<CatalogPart> = files
        .parts
        .iter()
        .map(|number| {
            reach(number)
                .or_else(|| {
                    let plain = files.prints.get(number)?;
                    reach(plain).map(|part| CatalogPart {
                        number: number.clone(),
                        print_of: Some(plain.clone()),
                        ..part
                    })
                })
                .unwrap_or_else(|| CatalogPart {
                    number: number.clone(),
                    file: None,
                    matched: None,
                    renamed: None,
                    print_of: None,
                })
        })
        .collect();
    parts.sort_by(|a, b| a.number.cmp(&b.number));
    let mut colors: Vec<CatalogColor> = files
        .colors
        .iter()
        .map(|&number| CatalogColor {
            number,
            ldraw: files.color_mappings.get(&number).copied(),
        })
        .collect();
    colors.sort_by_key(|color| color.number);
    Catalog { parts, colors }
}

/// The names of the parts with a shape, from the list the `shapes` command writes.
///
/// # Errors
///
/// Fails when the file cannot be read or is not that list.
pub fn published(shapes_list: &Path) -> Result<BTreeSet<String>> {
    let text = fs::read_to_string(shapes_list).with_context(|| format!("reading {}", shapes_list.display()))?;
    let list: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", shapes_list.display()))?;
    let Some(parts) = list["parts"].as_array() else {
        bail!("{} has no list of parts", shapes_list.display());
    };
    Ok(parts
        .iter()
        .filter(|part| part.get("shape").is_some())
        .filter_map(|part| part["name"].as_str().map(str::to_owned))
        .collect())
}

/// Writes the catalog table as JSON, with its source statement.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(catalog: &Catalog, out: &Path) -> Result<()> {
    let path = out.join(CATALOG_FILE);
    let table = serde_json::json!({ "source": SOURCE, "parts": catalog.parts, "colors": catalog.colors });
    let mut text = serde_json::to_string_pretty(&table)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
dedup
eprintln
hexdigit
=======
dedup
descr
eprintln
flate
hexdigit
>>>>>>> replace
```

- [ ] **Step 4: Add csv and flate2 to the lock file**

```sh
cargo build --tests
```

Expected: `Cargo.lock` gains `csv` 1.4.0, `csv-core` 0.1.13 and `ryu` 1.0.23, and `flate2` 1.1.11 joins the crate's own dependencies; no version already in the lock changes (`git diff Cargo.lock` shows only added lines).

- [ ] **Step 5: Run it to see it pass**

```sh
cargo test --locked --test catalog
```

Expected: 5 passed.

- [ ] **Step 6: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 7: Commit**

```sh
git add tests/common/mod.rs tests/catalog.rs Cargo.toml Cargo.lock src/tables.rs src/tables/catalog.rs .cspell/brick-part-data.txt
git commit -m "feat(tables): lead each catalog part and color number to LDraw"
```

Expected: one commit.

### Task 3: Write the tables from the command line

**Implements:** TBL-1 to TBL-5

**Test:** `cargo test --locked --test tables`

**Files:** `tests/tables.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: `tables::renames` from Task 1; `tables::catalog` from Task 2; `ldraw::library::Library` from plan 2.
- Produces: the command `brick-part-data tables --ldraw <folder> --rebrickable <folder> --shapes <shapes.json> [--previous <renames.json>] --out <folder>`, which writes `<out>/renames.json`, `<out>/catalog.json` and `<out>/tables.json`, prints each file left out of the renames and each rename dropped on standard error, and prints the counts.

- [ ] **Step 1: Write the failing test**

```rust path=tests/tables.rs
//! TBL-1 to TBL-5 from the command line: the tables command writes the renames table, the catalog
//! table and what it left out, and carries forward the previous release's renames.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

#[expect(
    dead_code,
    reason = "these tests write folders of files and gzip files, never a zip archive"
)]
mod common;
use common::{write_files, write_gz};

/// An LDraw library, Rebrickable's files and a shapes list in `dir`.
fn sources(dir: &Path) {
    let file = |description: &str, file_type: &str, body: &str| {
        format!("0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-08\n{body}")
    };
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3001.dat",
                &file("Brick  2 x  4", "Part", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n"),
            ),
            (
                "ldraw/parts/3001old.dat",
                &file("~Moved to 3001", "Part", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n"),
            ),
            (
                "ldraw/parts/9999.dat",
                &file(
                    "Brick Pair Red",
                    "Shortcut Physical_Colour",
                    "1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n1 4 0 -24 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
                ),
            ),
            (
                "out/shapes.json",
                r#"{ "parts": [ { "name": "3001", "shape": { "file": "shapes/3001.glb" } } ] }"#,
            ),
            (
                "previous.json",
                r#"{ "renames": [ { "name": "4000", "kind": "redirect", "to": "3001old",
                     "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] },
                   { "name": "4001", "kind": "alias", "to": "removed",
                     "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] } ] }"#,
            ),
        ],
    );
    let rebrickable = dir.join("rebrickable");
    write_gz(
        &rebrickable.join("parts.csv.gz"),
        "part_num,name\n3001,Brick 2 x 4\n3002,Brick 2 x 3\n",
    );
    write_gz(
        &rebrickable.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3001,LD,3001old,True\n",
    );
    write_gz(
        &rebrickable.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n",
    );
    write_gz(&rebrickable.join("colors.csv.gz"), "id,name\n4,Red\n");
    write_gz(
        &rebrickable.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
    );
}

fn run(dir: &Path, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args([
            "tables",
            "--ldraw",
            &path("ldraw"),
            "--rebrickable",
            &path("rebrickable"),
        ])
        .args(["--shapes", &path("out/shapes.json"), "--out", &path("out")])
        .args(extra)
        .output()
        .unwrap()
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn writes_the_renames_and_catalog_tables_and_what_it_left_out() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "9999: left out of the renames: it places 2 files, not one\n"
    );
    let out = dir.path().join("out");
    assert_eq!(read(&out.join("renames.json"))["renames"][0]["to"], "3001");
    let catalog = read(&out.join("catalog.json"));
    assert_eq!(
        catalog["parts"],
        json!([
            { "number": "3001", "file": "3001", "matched": "mapping", "renamed": "3001old" },
            { "number": "3002" },
        ])
    );
    assert_eq!(catalog["colors"], json!([{ "number": 4, "ldraw": 4 }]));
    assert_eq!(
        read(&out.join("tables.json")),
        json!({ "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }], "dropped": [] })
    );
}

#[test]
fn carries_forward_the_previous_releases_renames() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let previous = dir.path().join("previous.json");
    let output = run(dir.path(), &["--previous", previous.to_str().unwrap()]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("4001: rename dropped: removed is gone\n"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let out = dir.path().join("out");
    let renames = read(&out.join("renames.json"));
    assert_eq!(renames["renames"][1]["name"], "4000");
    assert_eq!(renames["renames"][1]["to"], "3001");
    assert_eq!(read(&out.join("tables.json"))["dropped"][0]["name"], "4001");
}

#[test]
fn refuses_a_shapes_list_that_is_not_one() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::write(dir.path().join("out/shapes.json"), "{}").unwrap();
    let output = run(dir.path(), &[]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("shapes.json has no list of parts"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test tables
```

Expected: 3 failed: the program has no `tables` command.

- [ ] **Step 3: Write the code**

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::sources::pins::{self, PinInputs};
=======
use brick_part_data::sources::pins::{self, PinInputs};
use brick_part_data::tables::{catalog, renames};
>>>>>>> replace
<<<<<<< find
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
=======
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Write the renames table and the catalog table, from the LDraw library and Rebrickable's files.
    Tables {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder holding Rebrickable's five files, as the sources release keeps them.
        #[arg(long)]
        rebrickable: PathBuf,
        /// The list the `shapes` command wrote, which says which parts have a shape.
        #[arg(long)]
        shapes: PathBuf,
        /// The previous release's renames table, whose renames are carried forward.
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the tables into.
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
>>>>>>> replace
<<<<<<< find
        Command::Grids { ldraw, out, parts } => grids(&ldraw, &out, &parts),
    }
}
=======
        Command::Grids { ldraw, out, parts } => grids(&ldraw, &out, &parts),
        Command::Tables {
            ldraw,
            rebrickable,
            shapes,
            previous,
            out,
        } => tables(&ldraw, &rebrickable, &shapes, previous.as_deref(), &out),
    }
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
    let library = Library::open(ldraw)?;
    let previous = previous.map(renames::read).transpose()?.unwrap_or_default();
    let table = renames::build(&library, &previous)?;
    let catalog = catalog::build(
        &catalog::CatalogFiles::read(rebrickable)?,
        &table.renames,
        &catalog::published(shapes)?,
    );
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    renames::write(&table.renames, out)?;
    catalog::write(&catalog, out)?;
    renames::write_report(&table, out)?;
    for left in &table.left_out {
        eprintln!("{}: left out of the renames: {}", left.name, left.reason);
    }
    for dropped in &table.dropped {
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    let reached = catalog.parts.iter().filter(|part| part.file.is_some()).count();
    println!(
        "{} renames, {} left out, {} dropped; {reached} of {} catalog part numbers reach a shape",
        table.renames.len(),
        table.left_out.len(),
        table.dropped.len(),
        catalog.parts.len()
    );
    Ok(())
}
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
came from, gathers their connection points from the LDCad Shadow Library, and fills each shape into
a solid grid for telling when parts overlap. From an unpacked LDraw library, all parts, or one:
=======
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
solid grid for telling when parts overlap, and writes the tables that lead renamed parts and
Rebrickable's part and color numbers to them. From an unpacked LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
checksums, its size and whether it is suspect, or why it has none.
=======
checksums, its size and whether it is suspect, or why it has none.

From an unpacked LDraw library, the folder holding Rebrickable's five files from the sources release,
and the list the `shapes` command wrote:

```sh
cargo run --release -- tables --ldraw <library>/ldraw --rebrickable <sources> \
  --shapes <folder>/shapes.json --out <folder>
```

`<folder>/renames.json` leads every redirect, alias and physical-color file in the library to the
part it stands for, with the position, rotation and color the file places it in, so a design that
names an old file opens on the current part. Given the previous release's renames table with
`--previous`, it also carries forward the renames whose files LDraw has since deleted.
`<folder>/catalog.json` gives each of Rebrickable's part numbers the part it is drawn with, through
a printed part's plain part where it needs to, or none, and each of its color numbers its LDraw
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason.
>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test tables
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/tables.rs src/main.rs README.md
git commit -m "feat(tables): write the renames and catalog tables from the command line"
```

Expected: one commit.

### Task 4: Write the pinned sources' tables

**Implements:** TBL-1 to TBL-4

**Check:** On the LDraw library and Rebrickable's files of the pinned sources release, the `tables` command writes the tables. It exits 0 and prints `2034 renames, 172 left out, 0 dropped; 27252 of 65090 catalog part numbers reach a shape`, and standard error names 172 physical-color files, each placing 2 to 60 files, such as `4539364` (60) and `2536c01` (14), and nothing else but the timing. In `renames.json`, `4073`, the round 1 x 1 plate's old number, leads to `6141`; `23065` is a physical-color file leading to `22119` in color 8; and `110` leads to `u9409-f1` 2 LDU up, mirrored in x. In `catalog.json`, `3001` reaches `3001` by its mapping, `3626cpr3662`, a printed figure head, reaches `3626c` as a print of `3626c`, `22670` reaches `72514`, the one of its five `LD` rows marked for export, and color `0` maps to LDraw `0`, not to its unmarked `256`. The run's wall time and peak memory are noted for plan 7. The commands, from the repository root, with `$D` an empty folder outside the repository:

```sh
cargo build --release --locked
gh release download sources-2026-12-15-1 --pattern complete.zip --pattern '*.csv.gz' --dir "$D"
./target/release/brick-part-data sources unpack --archive "$D/complete.zip" --dest "$D/library"
./target/release/brick-part-data shapes --ldraw "$D/library/ldraw" --out "$D/out"
/usr/bin/time -v ./target/release/brick-part-data tables --ldraw "$D/library/ldraw" --rebrickable "$D" \
  --shapes "$D/out/shapes.json" --out "$D/out"
```

Expected: `unpacked 37815 files`, `7821 shapes written, 0 parts without a shape`, then `2034 renames, 172 left out, 0 dropped; 27252 of 65090 catalog part numbers reach a shape`, and `$D/out` holding `renames.json`, `catalog.json` and `tables.json`.
