//! CNV-3 to CNV-5 and LIC-2a: resolving a part through its references, with their positions,
//! rotations, colors and winding, stopping at a loop, and gathering every file's authors and licenses.

use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::ldraw::resolve::{Resolver, Triangle, license_names};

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
    assert_eq!(
        license_names("Licensed under CC BY 4.0 : see CAreadme.txt"),
        ["CC BY 4.0"]
    );
    assert_eq!(
        license_names("Redistributable under CCAL version 2.0 : see CAreadme.txt"),
        ["CC BY 2.0"]
    );
    assert_eq!(
        license_names("Licensed under CC BY 2.0 : see CAreadme.txt"),
        ["CC BY 2.0"]
    );
    assert_eq!(license_names(""), ["no license stated"]);
    assert_eq!(license_names("Not redistributable"), ["Not redistributable"]);
}

#[test]
fn credits_a_file_under_both_licenses_its_line_names() {
    let dual = "Licensed under CC BY 2.0 and CC BY 4.0 : see CAreadme.txt";
    assert_eq!(license_names(dual), ["CC BY 2.0", "CC BY 4.0"]);
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), &[("parts/part.dat", &header("Carol", dual))]);
    let credits = Resolver::new(&library).resolve("part.dat").unwrap().credits.clone();
    let names = |license: &str| credits[license].iter().cloned().collect::<Vec<_>>();
    assert_eq!(credits.len(), 2);
    assert_eq!(names("CC BY 2.0"), ["Carol"]);
    assert_eq!(names("CC BY 4.0"), ["Carol"]);
}
