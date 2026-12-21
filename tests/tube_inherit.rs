//! TUB-1 to TUB-3 and GTH-1 to GTH-4: each tube file has one tube point at its mouth, which a part gets by
//! inheritance, turned back through a mirrored reference, kept however long a reference makes it, dropped
//! and counted when a reference takes it out of shape, and kept by a line that clears a part's points.

use std::path::Path;

use brick_part_data::connections::inherit::{Connection, Inheritance};
use brick_part_data::connections::tubes::{FILES, KIND};
use brick_part_data::ldraw::library::Library;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A plate's reference to a tube file: turned over, so mirrored, with the tube's foot 4 LDU down.
const TURNED_OVER: &str = "1 0 0 0 -1 0 0 0 1";

/// Writes an LDraw library whose `p/` folder holds the tube file `stud4.dat`, a group of two of them and
/// a plain stud, with `parts` in `parts/`, and a Shadow Library that gives the stud a point and holds
/// `shadow`; and opens both.
fn libraries(dir: &Path, parts: &[(&str, &str)], shadow: &[(&str, &str)]) -> (Library, Library) {
    let group = "0 Stud Tube Open Group  1 x  2\n1 16 -10 0 0 1 0 0 0 1 0 0 0 1 stud4.dat\n\
                 1 16 10 0 0 1 0 0 0 1 0 0 0 1 stud4.dat\n";
    let mut files: Vec<(String, String)> = vec![
        ("ldraw/p/stud4.dat".to_owned(), "0 Stud Tube Open\n".to_owned()),
        ("ldraw/p/stug4-1x2.dat".to_owned(), group.to_owned()),
        ("ldraw/p/stud.dat".to_owned(), "0 Stud\n".to_owned()),
        (
            "shadow/p/stud.dat".to_owned(),
            "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4]\n".to_owned(),
        ),
        ("ldraw/parts/.keep".to_owned(), String::new()),
        ("shadow/parts/.keep".to_owned(), String::new()),
    ];
    files.extend(
        parts
            .iter()
            .map(|(name, text)| (format!("ldraw/parts/{name}"), (*text).to_owned())),
    );
    files.extend(
        shadow
            .iter()
            .map(|(path, text)| (format!("shadow/{path}"), (*text).to_owned())),
    );
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &borrowed);
    (
        Library::open(&dir.join("ldraw")).unwrap(),
        Library::open(&dir.join("shadow")).unwrap(),
    )
}

fn tubes(points: &[Connection]) -> Vec<&Connection> {
    points.iter().filter(|point| point.kind == KIND).collect()
}

#[test]
fn the_tube_files_are_the_fourteen_the_spec_lists() {
    let mut files = FILES;
    files.sort_unstable();
    assert_eq!(
        files,
        [
            "stud4", "stud4a", "stud4f1n", "stud4f1s", "stud4f1w", "stud4f2n", "stud4f2s", "stud4f2w", "stud4f3n",
            "stud4f3s", "stud4f4n", "stud4f4s", "stud4f5n", "stud4h",
        ]
    );
}

#[test]
fn a_tube_file_has_one_tube_point_at_its_mouth_with_minus_y_into_the_tube() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(dir.path(), &[], &[]);
    let points = Inheritance::new(&library, &shadow).points("stud4.dat").unwrap();
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].kind, "tube");
    assert_eq!(points[0].position, [0.0, -4.0, 0.0]);
    assert_eq!(points[0].orientation, [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]);
    assert!(points[0].values.is_empty() && !points[0].added);
}

#[test]
fn a_file_of_the_same_name_in_the_parts_folder_is_no_tube_file() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(dir.path(), &[("stud4a.dat", "0 A part of that name\n")], &[]);
    let points = Inheritance::new(&library, &shadow).points("stud4a.dat").unwrap();
    assert!(points.is_empty(), "{points:?}");
}

#[test]
fn a_plate_gets_the_point_turned_back_through_its_mirrored_reference() {
    let dir = tempfile::tempdir().unwrap();
    // As `3022.dat` references its tube.
    let plate = format!("0 Plate  2 x  2\n1 16 0 4 0 {TURNED_OVER} stud4.dat\n");
    let (library, shadow) = libraries(dir.path(), &[("3022.dat", &plate)], &[]);
    let points = Inheritance::new(&library, &shadow).points("3022.dat").unwrap();
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].kind, "tube");
    assert_eq!(points[0].position, [0.0, 8.0, 0.0]);
    assert_eq!(points[0].orientation, IDENTITY);
}

#[test]
fn a_brick_gets_it_five_times_as_long_through_a_sub_part() {
    let dir = tempfile::tempdir().unwrap();
    // As `3001.dat` references its sub-part, and that its three tubes.
    let tube = |x: i32| format!("1 16 {x} 4 0 1 0 0 0 -5 0 0 0 1 stud4.dat\n");
    let sub = format!(
        "0 ~Brick  2 x  4 without Front and Back Faces\n{}{}{}",
        tube(20),
        tube(0),
        tube(-20)
    );
    let brick = "0 Brick  2 x  4\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 s\\3001s01.dat\n";
    let (library, shadow) = libraries(dir.path(), &[("3001.dat", brick), ("s/3001s01.dat", &sub)], &[]);
    let gathered = Inheritance::new(&library, &shadow).gathered("3001.dat").unwrap();
    let positions: Vec<[f64; 3]> = gathered.points.iter().map(|point| point.position).collect();
    assert_eq!(positions, [[20.0, 24.0, 0.0], [0.0, 24.0, 0.0], [-20.0, 24.0, 0.0]]);
    for point in gathered.points.iter() {
        assert_eq!(point.orientation, [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0]);
    }
    assert_eq!(gathered.dropped, 0);
}

#[test]
fn a_tube_shorter_than_a_stud_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n1 16 0 2 0 1 0 0 0 -0.5 0 0 0 1 stud4.dat\n";
    let (library, shadow) = libraries(dir.path(), &[("part.dat", part)], &[]);
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(points[0].position, [0.0, 4.0, 0.0]);
    assert_eq!(points[0].orientation, [1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn a_part_gets_the_points_of_a_file_that_groups_tubes_and_of_the_parts_of_an_assembly() {
    let dir = tempfile::tempdir().unwrap();
    let plate = format!("0 Plate\n1 16 0 4 0 {TURNED_OVER} stug4-1x2.dat\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 stud.dat\n");
    let assembly = "0 Assembly\n1 16 100 0 0 1 0 0 0 1 0 0 0 1 plate.dat\n";
    let (library, shadow) = libraries(dir.path(), &[("plate.dat", &plate), ("assembly.dat", assembly)], &[]);
    let inheritance = Inheritance::new(&library, &shadow);
    let plate = inheritance.points("plate.dat").unwrap();
    let kinds: Vec<&str> = plate.iter().map(|point| point.kind.as_str()).collect();
    assert_eq!(kinds, ["tube", "tube", "cyl"], "in the order the file gives them");
    assert_eq!(plate[0].position, [-10.0, 8.0, 0.0]);
    assert_eq!(plate[1].position, [10.0, 8.0, 0.0]);
    assert_eq!((plate[0].orientation, plate[1].orientation), (IDENTITY, IDENTITY));
    let assembly = inheritance.points("assembly.dat").unwrap();
    let positions: Vec<[f64; 3]> = tubes(&assembly).iter().map(|point| point.position).collect();
    assert_eq!(positions, [[90.0, 8.0, 0.0], [110.0, 8.0, 0.0]]);
}

#[test]
fn a_tube_turned_by_an_angle_written_to_four_decimals_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    // Turned 45 degrees about y and turned over: each of x and z comes out 0.99998 long.
    let part = "0 Part\n1 16 0 4 0 0.7071 0 0.7071 0 -1 0 -0.7071 0 0.7071 stud4.dat\n";
    let (library, shadow) = libraries(dir.path(), &[("part.dat", part)], &[]);
    let gathered = Inheritance::new(&library, &shadow).gathered("part.dat").unwrap();
    assert_eq!(gathered.points.len(), 1);
    assert_eq!(gathered.points[0].position, [0.0, 8.0, 0.0]);
    assert_eq!(gathered.dropped, 0);
}

#[test]
fn a_tube_a_reference_takes_out_of_shape_is_dropped_and_counted_for_every_part_that_reaches_it() {
    let dir = tempfile::tempdir().unwrap();
    for (name, rotation) in [
        ("twice as wide", "2 0 0 0 -1 0 0 0 1"),
        ("wider one way", "1 0 0 0 -1 0 0 0 1.02"),
        ("of no length", "1 0 0 0 -0.001 0 0 0 1"),
        ("skewed", "1 0.5 0 0 -1 0 0 0 1"),
    ] {
        let wide = format!("0 Wide\n1 16 0 4 0 {rotation} stud4.dat\n1 16 40 4 0 {TURNED_OVER} stud4.dat\n");
        let assembly = "0 Assembly\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 wide.dat\n1 16 0 0 80 1 0 0 0 1 0 0 0 1 wide.dat\n";
        let folder = dir.path().join(name);
        let (library, shadow) = libraries(&folder, &[("wide.dat", &wide), ("assembly.dat", assembly)], &[]);
        for threads in [1, 8] {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            let inheritance = Inheritance::new(&library, &shadow);
            // Every thread of the pool gathers both files at once, from a cache that holds neither yet.
            let gathers = pool.broadcast(|_| {
                (
                    inheritance.gathered("assembly.dat").unwrap(),
                    inheritance.gathered("wide.dat").unwrap(),
                )
            });
            assert_eq!(gathers.len(), threads, "{name}");
            for (assembly, wide) in &gathers {
                assert_eq!(wide.dropped, 1, "{name}");
                assert_eq!(wide.points.len(), 1, "{name}: the tube beside it is kept");
                assert_eq!(wide.points[0].position, [40.0, 8.0, 0.0], "{name}");
                assert_eq!(assembly.dropped, 2, "{name}: once for each time the file is reached");
                assert_eq!(assembly.points.len(), 2, "{name}");
            }
            let again = inheritance.gathered("assembly.dat").unwrap();
            assert_eq!(again, gathers[0].0, "{name}: the same however often it is gathered");
        }
    }
}

#[test]
fn a_stretch_that_drops_a_tube_still_drops_any_other_point_by_its_own_rule() {
    let dir = tempfile::tempdir().unwrap();
    // Five times as long: the stud's point gives no `scale`, so it does not pass; the tube does.
    let part = "0 Part\n1 16 0 4 0 1 0 0 0 -5 0 0 0 1 stud4.dat\n1 16 0 0 0 1 0 0 0 5 0 0 0 1 stud.dat\n";
    let (library, shadow) = libraries(dir.path(), &[("part.dat", part)], &[]);
    let gathered = Inheritance::new(&library, &shadow).gathered("part.dat").unwrap();
    let kinds: Vec<&str> = gathered.points.iter().map(|point| point.kind.as_str()).collect();
    assert_eq!(kinds, ["tube"]);
    assert_eq!(gathered.dropped, 0, "only a dropped tube is counted");
}

#[test]
fn a_line_that_clears_a_parts_points_clears_no_tube_point() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 4 0 {TURNED_OVER} stud4.dat\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 stud.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[("part.dat", &part), ("kept.dat", &part)],
        &[
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_CLEAR\n0 !LDCAD SNAP_CYL [gender=F] [pos=0 8 0]\n",
            ),
            ("parts/kept.dat", "0 !LDCAD SNAP_CLEAR [id=other]\n"),
        ],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    let points = inheritance.points("part.dat").unwrap();
    let kinds: Vec<(&str, Option<&str>)> = points
        .iter()
        .map(|point| (point.kind.as_str(), point.values.get("gender").map(String::as_str)))
        .collect();
    assert_eq!(
        kinds,
        [("tube", None), ("cyl", Some("F"))],
        "the stud's point is cleared, the tube's is not"
    );
    assert_eq!(inheritance.points("kept.dat").unwrap().len(), 2);
}
