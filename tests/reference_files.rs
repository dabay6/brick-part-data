//! CHK-2a: a reference keeps the checksum of every source file it was made from, so a later library
//! can tell which have changed: the LDraw files a part reaches, and the Shadow Library files looked
//! for, present or not.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::references::files::{
    PointsReference, ShapeReference, checksums, looked_for, reached, read_shapes, write_shape,
};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// An LDraw library and a Shadow Library in `dir`: part 3003 reaches its subpart and a primitive,
/// and its Shadow Library file includes another.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &format!("0 Brick  2 x  2\n1 16 0 0 0 {IDENTITY} s/3003s01.dat\n1 16 0 0 0 {IDENTITY} box.dat\n"),
            ),
            (
                "ldraw/parts/s/3003s01.dat",
                &format!("0 ~Brick  2 x  2 Sides\n1 16 0 0 0 {IDENTITY} BOX.DAT\n"),
            ),
            ("ldraw/p/box.dat", "0 Box\n3 16 0 0 0 1 0 0 0 1 0\n"),
            ("ldraw/parts/3004.dat", "0 Brick  1 x  2\n"),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_INCL [ref=s\\studs.dat]\n"),
            ("shadow/parts/s/studs.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
        ],
    );
}

fn keys(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn shape(library: &Library) -> ShapeReference {
    let ldraw = checksums(library, &reached(library, "3003.dat").unwrap())
        .unwrap()
        .into_iter()
        .map(|(key, sha)| (key, sha.unwrap()))
        .collect();
    ShapeReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        ldraw,
        credits: BTreeMap::new(),
        triangles: vec![(16, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0])],
    }
}

#[test]
fn a_part_reaches_every_file_through_its_references_each_once() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert_eq!(
        reached(&library, "3003.dat").unwrap(),
        keys(&["3003.dat", "box.dat", "s/3003s01.dat"])
    );
    assert_eq!(reached(&library, "3004.dat").unwrap(), keys(&["3004.dat"]));
}

#[test]
fn a_missing_file_stops_the_walk() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("ldraw/p/box.dat")).unwrap();
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert!(reached(&library, "3003.dat").is_err());
}

#[test]
fn the_shadow_library_is_looked_for_under_every_key_reached_and_each_include() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    let looked = looked_for(&shadow, &reached(&library, "3003.dat").unwrap()).unwrap();
    assert_eq!(looked, keys(&["3003.dat", "box.dat", "s/3003s01.dat", "s/studs.dat"]));
    let sums = checksums(&shadow, &looked).unwrap();
    assert!(sums["3003.dat"].is_some() && sums["s/studs.dat"].is_some());
    assert_eq!(sums["box.dat"], None);
}

#[test]
fn a_reference_is_stale_when_a_file_it_was_made_from_changes_or_goes() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let reference = shape(&library);
    assert_eq!(reference.stale(&library).unwrap(), Vec::<String>::new());

    fs::write(dir.path().join("ldraw/p/box.dat"), "0 Box\n3 16 0 0 0 2 0 0 0 2 0\n").unwrap();
    fs::remove_file(dir.path().join("ldraw/parts/s/3003s01.dat")).unwrap();
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    assert_eq!(reference.stale(&library).unwrap(), ["box.dat", "s/3003s01.dat"]);
}

#[test]
fn points_are_stale_when_a_shadow_library_file_appears_where_none_was() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    let ldraw = reached(&library, "3003.dat").unwrap();
    let reference = PointsReference {
        part: "3003".to_owned(),
        made_by: "a test".to_owned(),
        types: None,
        ldraw: shape(&library).ldraw,
        shadow: checksums(&shadow, &looked_for(&shadow, &ldraw).unwrap()).unwrap(),
        points: Vec::new(),
    };
    assert_eq!(reference.stale(&library, &shadow).unwrap(), Vec::<String>::new());

    write_files(dir.path(), &[("shadow/p/box.dat", "0 !LDCAD SNAP_CLEAR\n")]);
    let shadow = Library::open(&dir.path().join("shadow")).unwrap();
    assert_eq!(
        reference.stale(&library, &shadow).unwrap(),
        ["the Shadow Library's box.dat"]
    );
}

#[test]
fn references_are_read_back_as_written_and_named_by_their_part() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let references = dir.path().join("references");
    write_shape(&references, &shape(&library)).unwrap();
    assert_eq!(read_shapes(&references).unwrap(), [shape(&library)]);

    fs::rename(references.join("shapes/3003.json"), references.join("shapes/3004.json")).unwrap();
    let error = read_shapes(&references).unwrap_err().to_string();
    assert!(
        error.contains("3004.json is not the reference of the part its name says"),
        "{error}"
    );
}
