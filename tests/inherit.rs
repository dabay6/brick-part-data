//! OUT-4 and CNV-4: a part's connection points are its own Shadow Library file's, its includes', and
//! those of every file its LDraw references reach, placed by each reference, with the clear,
//! mirror and scale rules applied.

use std::path::Path;

use brick_part_data::connections::inherit::{Connection, Inheritance};
use brick_part_data::ldraw::library::Library;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
const STUD: &str = "0 !LDCAD SNAP_CYL [id=studC] [gender=M] [secs=R 6 4]\n";

/// Writes an LDraw library under `ldraw` and a Shadow Library under `shadow`, and opens both.
fn libraries(dir: &Path, ldraw: &[(&str, &str)], shadow: &[(&str, &str)]) -> (Library, Library) {
    let prefixed = |root: &str, files: &[(&str, &str)]| -> Vec<(String, String)> {
        files
            .iter()
            .map(|(path, text)| (format!("{root}/{path}"), (*text).to_owned()))
            .collect()
    };
    let files: Vec<(String, String)> = prefixed("ldraw", ldraw)
        .into_iter()
        .chain(prefixed("shadow", shadow))
        .chain([("shadow/parts/.keep".to_owned(), String::new())])
        .collect();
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

fn positions(points: &[Connection]) -> Vec<[f64; 3]> {
    points.iter().map(|point| point.position).collect()
}

#[test]
fn places_a_referenced_files_points_by_the_reference() {
    let dir = tempfile::tempdir().unwrap();
    // A quarter turn about y, then moved 10 along x.
    let part = "0 Part\n1 16 10 0 0 0 0 1 0 1 0 -1 0 0 STUD.DAT\n";
    let stud = "0 Stud\n0 !LDCAD SNAP_CYL [gender=F] [pos=0 0 0]\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("p/stud.dat", "0 Stud\n")],
        &[(
            "p/stud.dat",
            &format!("{stud}0 !LDCAD SNAP_CYL [gender=M] [pos=1 0 0]\n"),
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[10.0, 0.0, 0.0], [10.0, 0.0, -1.0]]);
    assert_eq!(points[1].orientation, [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0]);
    assert_eq!(points[1].kind, "cyl");
    assert_eq!(points[1].values["gender"], "M");
}

#[test]
fn adds_the_parts_own_lines_after_what_it_inherits() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", &part), ("p/stud.dat", "0 Stud\n")],
        &[
            ("p/stud.dat", STUD),
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [pos=0 24 0] [grid=2 1 20 0]\n",
            ),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(
        positions(&points),
        [[0.0, 0.0, 0.0], [0.0, 24.0, 0.0], [20.0, 24.0, 0.0]]
    );
}

#[test]
fn includes_another_files_lines_at_each_placement_but_not_its_includes() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n"), ("parts/s/sub.dat", "0 Sub\n")],
        &[
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_INCL [ref=s\\SUB.dat] [pos=0 10 0] [grid=2 1 20 0]\n",
            ),
            (
                "parts/s/sub.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [pos=1 0 0]\n0 !LDCAD SNAP_INCL [ref=deeper.dat]\n",
            ),
            ("parts/deeper.dat", "0 !LDCAD SNAP_CYL [gender=M]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[1.0, 10.0, 0.0], [21.0, 10.0, 0.0]]);
}

#[test]
fn scales_an_include_by_its_scale() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n")],
        &[
            ("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=sub.dat] [scale=1 2 1]\n"),
            ("parts/sub.dat", "0 !LDCAD SNAP_CYL [pos=0 -4 0]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[0.0, -8.0, 0.0]]);
    assert_eq!(points[0].orientation, [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn clears_what_was_gathered_so_far_all_of_it_or_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n1 16 0 0 0 {IDENTITY} hole.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/part.dat", &part),
            ("parts/cleared.dat", &part),
            ("p/stud.dat", "0 Stud\n"),
            ("p/hole.dat", "0 Hole\n"),
        ],
        &[
            ("p/stud.dat", STUD),
            ("p/hole.dat", "0 !LDCAD SNAP_CYL [id=hole] [gender=F] [pos=0 8 0]\n"),
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_CYL [id=HOLE] [pos=0 30 0]\n0 !LDCAD SNAP_CLEAR [ID=Hole]\n",
            ),
            (
                "parts/cleared.dat",
                "0 !LDCAD SNAP_CLEAR\n0 !LDCAD SNAP_CYL [pos=0 40 0]\n",
            ),
        ],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    assert_eq!(positions(&inheritance.points("part.dat").unwrap()), [[0.0, 0.0, 0.0]]);
    assert_eq!(
        positions(&inheritance.points("cleared.dat").unwrap()),
        [[0.0, 40.0, 0.0]]
    );
}

#[test]
fn an_included_clear_clears_the_including_files_points() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", &part), ("p/stud.dat", "0 Stud\n")],
        &[
            ("p/stud.dat", STUD),
            ("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=pin.dat]\n"),
            ("parts/pin.dat", "0 !LDCAD SNAP_CLEAR\n0 !LDCAD SNAP_CYL [pos=0 5 0]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[0.0, 5.0, 0.0]]);
}

#[test]
fn corrects_or_drops_points_through_a_mirrored_reference() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_CYL [pos=4 0 0]\n\
             0 !LDCAD SNAP_CYL [pos=5 0 0] [mirror=none]\n\
             0 !LDCAD SNAP_CYL [pos=6 0 0] [mirror=corZ]\n\
             0 !LDCAD SNAP_CLP [pos=7 0 0]\n\
             0 !LDCAD SNAP_GEN [pos=8 0 0] [mirror=cor]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(
        positions(&points),
        [[-4.0, 0.0, 0.0], [-6.0, 0.0, 0.0], [-8.0, 0.0, 0.0]]
    );
    let orientations: Vec<[f64; 9]> = points.iter().map(|point| point.orientation).collect();
    assert_eq!(
        orientations,
        [
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        ]
    );
}

#[test]
fn keeps_a_mirrored_finger_point_that_gives_no_mirror_value() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_FGR [seq=4 8] [pos=4 0 0]\n\
             0 !LDCAD SNAP_FGR [seq=4 8] [pos=5 0 0] [mirror=none]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[-4.0, 0.0, 0.0]]);
    // Its x axis is flipped back, and its y axis, which its widths run along, stays.
    assert_eq!(points[0].orientation, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(points[0].values["seq"], "4 8");
}

#[test]
fn leaves_out_a_mirrored_finger_point_that_repeats_another() {
    let dir = tempfile::tempdir().unwrap();
    let mirrored = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let assembly = format!("0 Assembly\n1 16 0 0 0 {IDENTITY} plain.dat\n1 16 0 0 0 {IDENTITY} other.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/sub.dat", "0 Sub\n"),
            ("parts/other.dat", "0 Other\n"),
            ("parts/plain.dat", mirrored),
            ("parts/near.dat", mirrored),
            ("parts/far.dat", mirrored),
            ("parts/across.dat", mirrored),
            ("parts/assembly.dat", &assembly),
        ],
        &[
            ("parts/sub.dat", "0 !LDCAD SNAP_FGR [pos=10 0 0]\n"),
            // Upside down, so its y axis is along the same line the other way.
            (
                "parts/near.dat",
                "0 !LDCAD SNAP_FGR [pos=-10 2 0] [ori=1 0 0 0 -1 0 0 0 -1]\n",
            ),
            ("parts/far.dat", "0 !LDCAD SNAP_FGR [pos=-10 2.5 0]\n"),
            (
                "parts/across.dat",
                "0 !LDCAD SNAP_FGR [pos=-10 0 0] [ori=0 -1 0 1 0 0 0 0 1]\n",
            ),
            ("parts/other.dat", "0 !LDCAD SNAP_FGR [pos=-10 1 0]\n"),
        ],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    let of = |key: &str| positions(&inheritance.points(key).unwrap());
    assert_eq!(of("plain.dat"), [[-10.0, 0.0, 0.0]]);
    assert_eq!(of("near.dat"), [[-10.0, 2.0, 0.0]]);
    assert_eq!(of("far.dat"), [[-10.0, 0.0, 0.0], [-10.0, 2.5, 0.0]]);
    assert_eq!(of("across.dat"), [[-10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]]);
    // Mirrored inside one part, it still gives way to another part's in an assembly.
    assert_eq!(of("assembly.dat"), [[-10.0, 1.0, 0.0]]);
}

#[test]
fn keeps_points_through_a_scaled_reference_only_as_their_scale_allows() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n\
        1 16 0 0 0 1 0 0 0 2 0 0 0 1 sub.dat\n\
        1 16 0 0 0 2 0 0 0 1 0 0 0 2 sub.dat\n\
        1 16 0 0 0 2 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_CYL [id=plain]\n\
             0 !LDCAD SNAP_CYL [id=y] [scale=YOnly]\n\
             0 !LDCAD SNAP_CYL [id=r] [scale=ROnly]\n\
             0 !LDCAD SNAP_CYL [id=both] [scale=YandR]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    let ids: Vec<&str> = points.iter().map(|point| point.values["id"].as_str()).collect();
    // Stretched along y; then along x and z alike; then along x alone, which no scale allows.
    assert_eq!(ids, ["y", "both", "r", "both"]);
}

/// The positions along x of the points `part` gets from `parts/sub.dat`, whose Shadow Library file is `snap`.
fn kept(part: &str, snap: &str) -> Vec<f64> {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[("parts/sub.dat", snap)],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    points.iter().map(|point| point.position[0]).collect()
}

#[test]
fn keeps_points_through_a_turn_written_with_rounded_numbers() {
    // Turns by 10 and by 120 degrees, whose rounded numbers change a length by 0.04% and 0.34%; a squeeze of
    // 0.9% along z; and a stretch of 10% along y.
    let part = "0 Part\n\
        1 16 1 0 0 0.985 -0.17 0 0.17 0.985 0 0 0 1 sub.dat\n\
        1 16 2 0 0 -0.5 -0.87 0 0.87 -0.5 0 0 0 1 sub.dat\n\
        1 16 3 0 0 1 0 0 0 1 0 0 0 0.991 sub.dat\n\
        1 16 4 0 0 1 0 0 0 1.1 0 0 0 1 sub.dat\n";
    assert_eq!(kept(part, STUD), [1.0, 2.0, 3.0]);
}

#[test]
fn measures_a_change_against_the_length_of_the_axis_itself() {
    // The point's y axis is 0.1 long. Made 5% longer it changes by 0.005, little beside 1 but not beside 0.1.
    let snap = "0 !LDCAD SNAP_CYL [id=short] [ori=1 0 0 0 0.1 0 0 0 1]\n";
    let part = "0 Part\n\
        1 16 1 0 0 1 0 0 0 1.005 0 0 0 1 sub.dat\n\
        1 16 2 0 0 1 0 0 0 1.05 0 0 0 1 sub.dat\n";
    assert_eq!(kept(part, snap), [1.0]);
}

#[test]
fn takes_x_and_z_as_scaled_alike_within_1_in_100() {
    let snap = "0 !LDCAD SNAP_CYL [id=round] [scale=ROnly]\n";
    let part = "0 Part\n\
        1 16 1 0 0 2 0 0 0 1 0 0 0 2.01 sub.dat\n\
        1 16 2 0 0 2 0 0 0 1 0 0 0 2.1 sub.dat\n";
    assert_eq!(kept(part, snap), [1.0]);
}

#[test]
fn fails_on_a_reference_loop_or_a_missing_include() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/loop.dat", &format!("0 Loop\n1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ("parts/s/a.dat", &format!("0 A\n1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ("parts/part.dat", "0 Part\n"),
        ],
        &[("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=gone.dat]\n")],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    let error = format!("{:#}", inheritance.points("loop.dat").unwrap_err());
    assert_eq!(error, "a reference loop: s/a.dat -> s/a.dat");
    let error = format!("{:#}", inheritance.points("part.dat").unwrap_err());
    assert_eq!(error, "SNAP_INCL names gone.dat, which is not in the Shadow Library");
}

#[test]
fn names_the_shadow_file_and_line_that_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n")],
        &[("parts/part.dat", "0 Part\n0 !LDCAD SNAP_CYL [pos=0 0]\n")],
    );
    let error = format!(
        "{:#}",
        Inheritance::new(&library, &shadow).points("part.dat").unwrap_err()
    );
    assert_eq!(
        error,
        "reading the Shadow Library's part.dat: line 2: `pos` needs 3 numbers, `0 0` has 2"
    );
}
