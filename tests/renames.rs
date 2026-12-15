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
        rename("4004", RenameKind::Redirect, "gone", [0.0; 3], IDENTITY, None),
        rename("4005", RenameKind::Redirect, "loop1", [0.0; 3], IDENTITY, None),
        rename("4006", RenameKind::Redirect, "9999", [0.0; 3], IDENTITY, None),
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
    assert_eq!(
        table.dropped,
        [
            previous[3].clone(),
            previous[5].clone(),
            previous[6].clone(),
            previous[7].clone()
        ],
        "a rename file left out of this table leads to no current part"
    );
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
