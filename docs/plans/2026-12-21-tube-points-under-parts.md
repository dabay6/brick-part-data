# List a tube point at every open tube under a part, and let the review page's groups open and close: implementation plan

<!-- The words this plan's tasks add to the project's word list, for this file before they run. -->
<!-- cspell:words stug jfil -->

**Goal:** Every converted part's connection file lists a tube point at each open tube a tube file draws under it, the release says what one is and what became of each, and the review page draws them, says what the rules for tubes do not cover, and lets the groups of its list open and close.

**Architecture:** Each of the fourteen tube files of `p/` gets one point of a new type, `tube`, handed to the inheritance there is (`src/connections/inherit.rs`), whose rules come to pass it through mirrored and lengthening references. A new module, `src/connections/tubes.rs`, holds what is tubes' own: the lists of files, the rule for a reference, the rule for a repeat, and what a build reports of a library the lists do not cover. `connections::convert` puts a part's tube points after its other points and writes what became of them into `connections.json`, which the run report, the sample and the review page read. The page's viewer gains two files a test can load, for a point's color and for the finds, and its list becomes a run of the browser's own `details` elements, made from the order `review/list.ts` gives.

**Spec:** docs/specs/2026-12-21-tube-points-under-parts-design.md

**Implements:** TUB-1 to TUB-5, GTH-1 to GTH-9, HND-1, HND-2, TRL-1 to TRL-6, TCK-1 to TCK-5, PGE-1, PGE-2, PGE-5, PGE-6 to PGE-9

This is the second of the spec's two plans. The first, the review page's headings and its drawing area (PGE-3, PGE-4), is merged. This one also carries the spec's amendment of 2026-12-21, the groups that open and close (PGE-6 to PGE-9).

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- No point of another type changes, moves, comes or goes. Every point a part has without tubes keeps the place it has in its file, and the tube points follow, in the order they were gathered (GTH-7). Inheritance's own test for a scaled direction, one part in a million, stays as it is for every other type (GTH-3).
- A tube point has `type` `tube`, a `position`, an `orientation` and `values`, an empty map that is always written, and `added` when it was placed by hand; no other field (TUB-1). The format version stays 2 (TRL-1).
- The numbers are the spec's: a tube file's mouth at `[0, -4, 0]` with the orientation `[-1, 0, 0, 0, -1, 0, 0, 0, 1]` (GTH-1); a tube point dropped when its x or z direction is more than 1 in 100 from one unit long, its y direction is shorter than 0.01, or two of its directions are out of square by more than 1 in 100 (GTH-3); a repeat within 0.5 LDU and 8 degrees (GTH-6); the first 50 parts named (TCK-4); up to 20 and up to 10 parts sampled (PGE-2).
- The same points, in the same order, with the same counts, on any number of threads (GTH-7, GTH-3).
- Nothing TUB-5 or TCK-4 reports fails a build.
- `connections/` stays under CC BY-SA 4.0 as a whole (TRL-3).
- This work places no tube point by hand: `by-hand/points.json` is not changed (HND-1).
- Every text from the sources goes into the page as text, never as HTML (CHK-9). The page stays one file that loads nothing, under the content policy it has.
- No script of the page opens or closes a group when its heading is pressed: the browser's own element does (PGE-6). The page remembers nothing between openings.
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **The tubes first, then the page.** Tasks 1 to 9 are the tube points, the release and its checks; Tasks 10 and 11 are the review page; Task 12 is the live check. The change to read for "no other point moved" is Tasks 1 and 2.
- **One module for what is tubes' own,** `src/connections/tubes.rs`: the two lists of files, the mouth, the rule for a reference (`fault`), for a repeat (`repeats`) and for a point by hand (`refused`), and the finds of TUB-5. Inheritance and the converter call into it.
- **How a tube file's point reaches inheritance.** When inheritance gathers a file that is a tube file, a file directly in `p/` whose name is on the list, it adds the one point of GTH-1 to what the file's own Shadow Library file gives. A file of the same name in `parts/` is no tube file. The point has no values, and inheritance's rules tell it by its type: a mirrored reference flips its x direction back as a `cyl` point's is, the rule against a scaled reference gives way to `tubes::fault`, and a `SNAP_CLEAR` line that names no id leaves it.
- **What was dropped travels with a file's points.** `Inheritance::gathered` gives a file's points with how many tubes were dropped on the way to it, and both are kept in the one cache, so the count is the same however often and on however many threads a file is gathered.
- **One function, `convert::arrange`, makes a part's points as its file holds them,** and both the build and `references remake` call it, so a remade reference cannot differ from what a build writes (TCK-2).
- **The names in `connections.json`.** A part's entry gains `tubes`, with `points`, `repeats`, `repeats_by_hand` (the positions, as the entries give them, left out when there are none) and `dropped`; the entry has no `tubes` when all are 0. The list gains `tube_finds`, with `new_files`, `with_shadow_points` and `coarse`, always written. The run report and the review page refuse a list without `tube_finds`, so a build cannot say "nothing found" for a list that did not look.
- **The names in the run report.** `tubes`, with `points`, `parts`, `only_tubes`, `repeats`, `repeats_by_hand`, `dropped` (by part), `finds` and `other_points`; and `counts.archive_files` and `counts.lookup_names` (TRL-5). `other_points` is `null` for a build with no release before, and otherwise `parts`, the number, and `first`, up to 50 names in order.
- **What the build prints.** On its output, `<n> tube points on <m> parts`. On its error output, a line for each find of TUB-5 and for each tube point by hand left out in its own part (HND-1); the texts are in Tasks 3 and 4.
- **A tube file whose Shadow Library file does not parse fails the build,** as any Shadow Library file that does not parse does today.
- **`main.rs` gains two helpers,** `print_tubes` and `write_report`, so that the `connections` and `build` commands stay under the lint's 100 lines a function.
- **The sample's reasons** are "it has tube points, and its connection points are new or changed" and "its only connection points are tube points, new or changed". A part both groups pick has both.
- **The four reference files are made in Task 8 by a converter built before that task's test is written.** `references remake` writes the converter's commit into each file, and says so when the working tree had changes. The spec puts the test of the four parts' tube points after the files; this plan's format has a task's tests fail before its work, so the test is written first in the same task, after the converter was built from the committed work of Tasks 1 to 7. The files are remade into a scratch folder and copied in, so that no shape reference of the same parts is remade with them. They are not printed here: each names the commit that made it. Task 8 records them as an amendment, "written by the command this task names".
- **The readme's part on tubes** is one section, "Tubes", between the balls and the suspect grids. Its wording is in Task 9.
- **The tube color is purple, `#9a30c8`,** apart from the red, blue and green a point has by its gender. The page's line reads "3 connection points, 1 of them a tube point, drawn in purple."
- **The finds on the page** are a list of their own under the files the draft must hold, one line a find, made in `review/finds.ts`. A build that found nothing shows no such list.
- **A group is `details` with its heading, still an `h3`, inside its `summary`.** Whether a group starts open is kept with the group (`ListGroup.open`), which PGE-9 leaves to the builder. A heading reads "Plate (12)". The two controls read "Open every group" and "Leave open only the group of what is shown".
- **PGE-5 is shared with the first plan,** which did its parts on PGE-3 and PGE-4. This plan does the test of a tube point's color.
- **TRL-1 and TRL-4 need no code.** Nothing here changes the format version or how `changes.json` is made; Task 12 builds release 2.0.2 and reads both.
- **The full build of Task 12 is release 2.0.2,** from the sources `sources/pins.json` names, with release 2.0.1 as the one before. It is a scratch build: nothing is published from it.

## Review focus

- **No other point moved, on the real library.** The tests hold it on made-up files; only a full build can show it for every converted part. Task 12 reads `tubes.other_points` of the run report, which must be 0 parts, and the joints of `changes.json`.
- **The counts on more than one thread.** A file gathered twice at once must not count its dropped tubes twice. `writes_the_same_points_in_the_same_order_on_any_number_of_threads` (Task 2) and `a_tube_a_reference_takes_out_of_shape_is_dropped_and_counted_for_every_part_that_reaches_it` (Task 1) pin it.
- **A file named as a tube file that is not in `p/`.** `a_file_of_the_same_name_in_the_parts_folder_is_no_tube_file` pins it, in Task 1.
- **A stretch that drops a tube must still drop the other points by their own rule.** `a_stretch_that_drops_a_tube_still_drops_any_other_point_by_its_own_rule` pins it, in Task 1.
- **A tube point by hand left out only in an assembly that uses its part.** Nothing is said of it, since the entry is still needed. `leaves_out_one_that_repeats_a_tube_point_of_its_part_and_says_so` pins both halves, in Task 3.
- **A release before whose index names a connection file it lacks.** `fails_when_a_connection_file_an_index_names_is_missing` pins it, in Task 5.
- **A remade reference that a right build fails.** `remakes_a_parts_points_as_a_build_writes_them_with_its_tube_points` pins the remake in Task 7, and Task 12's build compares the four real files.
- **The finds as the page shows them.** The viewer's own file cannot be loaded by a test, and the full build finds nothing. Task 12 opens a page with a made-up find.
- **The groups and the two controls in a browser.** No kept test holds them (PGE-9). Task 12 presses them with the pointer and reads which buttons are drawn; a closed group's buttons keep a box in the browser tried, so the measure is the element drawn at a button's middle.
- **The style of the groups undoing PGE-4.** Task 12 reads the page's height with every group open.

### Task 1: Give each tube file a tube point, and carry it through references

**Implements:** TUB-1, TUB-2, TUB-3, GTH-1, GTH-2, GTH-3, GTH-4, TCK-1

**Test:** `cargo test --locked --test tube_inherit`

**Files:**
- Create: `src/connections/tubes.rs`
- Modify: `src/connections.rs`, `src/connections/inherit.rs`, `.cspell/brick-part-data.txt`
- Test: `tests/tube_inherit.rs`

**Interfaces:**
- Consumes: `Inheritance::new` and `Inheritance::points`, `Connection`, and the rules of `inherit::through` for a turned, mirrored or scaled reference; `Library::is_primitive` and `part_name` (`src/ldraw/library.rs`).
- Produces: `connections::tubes::{KIND, FILES, MOUTH, INTO, is_tube_file, fault}`; `Connection::tube()`; `Inheritance::gathered(key) -> Result<Gathered>`, with `Gathered { points, dropped }`; `Inheritance::points`, as before, now with a file's tube points among them; `inherit::{dot, lengths, determinant}`, open to the other modules of `connections`.

- [ ] **Step 1: Write the failing tests: the tube files, a tube file's own point, and the point through mirrored, lengthening, widening, skewing and clearing references**

```rust path=tests/tube_inherit.rs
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
            let (assembly, wide, again) = pool.install(|| {
                (
                    inheritance.gathered("assembly.dat").unwrap(),
                    inheritance.gathered("wide.dat").unwrap(),
                    inheritance.gathered("assembly.dat").unwrap(),
                )
            });
            assert_eq!(wide.dropped, 1, "{name}");
            assert_eq!(wide.points.len(), 1, "{name}: the tube beside it is kept");
            assert_eq!(wide.points[0].position, [40.0, 8.0, 0.0], "{name}");
            assert_eq!(assembly.dropped, 2, "{name}: once for each time the file is reached");
            assert_eq!(assembly.points.len(), 2, "{name}");
            assert_eq!(again, assembly, "{name}: the same however often it is gathered");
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
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test tube_inherit`
Expected: FAIL: the test does not compile. It finds no `brick_part_data::connections::tubes` and no `Inheritance::gathered`.

- [ ] **Step 3: List the tube files, give each its point, and let inheritance's rules pass it**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
signum
=======
signum
stug
>>>>>>> replace
```

```rust edit path=src/connections.rs
<<<<<<< find
pub mod meta;
=======
pub mod meta;
pub mod tubes;
>>>>>>> replace
```

```rust edit path=src/connections/inherit.rs
<<<<<<< find
//! `scale` values say whether it passes through a mirrored or scaled reference, as LDCad's meta
//! documentation gives them.
=======
//! `scale` values say whether it passes through a mirrored or scaled reference, as LDCad's meta
//! documentation gives them. A tube file has a point of this project's own besides, which passes a
//! reference by a rule of its own (GTH-1 to GTH-4).
>>>>>>> replace
<<<<<<< find
use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
=======
use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
use crate::connections::tubes;
>>>>>>> replace
<<<<<<< find
    }
}

/// Gathers the connection points of the parts of one LDraw library from one Shadow Library. Every
/// file's points are kept once gathered, in one cache all threads share.
=======
    }

    /// The tube point a tube file has of its own, at its mouth, in the file's coordinates (GTH-1).
    #[must_use]
    pub fn tube() -> Self {
        Self {
            kind: tubes::KIND.to_owned(),
            position: tubes::MOUTH,
            orientation: tubes::INTO,
            values: BTreeMap::new(),
            added: false,
            mirrored_finger: false,
        }
    }
}

/// What a file gives every file that references it: its points, and what became of the tubes on the way
/// to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gathered {
    /// Its points, in its own coordinates, in the order they were gathered.
    pub points: Arc<Vec<Connection>>,
    /// How many tube points a reference took out of shape, and so dropped, in this file and in every file
    /// it references, once for each time a file is reached (GTH-3).
    pub dropped: usize,
}

/// Gathers the connection points of the parts of one LDraw library from one Shadow Library. Every
/// file's points are kept once gathered, with what was dropped on the way to it, in one cache all threads
/// share.
>>>>>>> replace
<<<<<<< find
    added: BTreeMap<String, Vec<Connection>>,
    cache: RwLock<HashMap<String, Arc<Vec<Connection>>>>,
=======
    added: BTreeMap<String, Vec<Connection>>,
    cache: RwLock<HashMap<String, Gathered>>,
>>>>>>> replace
<<<<<<< find
    pub fn points(&self, key: &str) -> Result<Arc<Vec<Connection>>> {
        self.points_in(key, &mut Vec::new())
    }

    fn points_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Arc<Vec<Connection>>> {
        if let Some(hit) = self.cache.read().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Ok(Arc::clone(hit));
=======
    pub fn points(&self, key: &str) -> Result<Arc<Vec<Connection>>> {
        Ok(self.gathered(key)?.points)
    }

    /// The points of the LDraw file under `key`, as [`points`](Self::points) gives them, with how many
    /// tube points were dropped on the way to it.
    ///
    /// # Errors
    ///
    /// Fails as [`points`](Self::points) does.
    pub fn gathered(&self, key: &str) -> Result<Gathered> {
        self.gathered_in(key, &mut Vec::new())
    }

    fn gathered_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Gathered> {
        if let Some(hit) = self.cache.read().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Ok(hit.clone());
>>>>>>> replace
<<<<<<< find
        let mut out = Vec::new();
=======
        let mut out = Vec::new();
        let mut dropped = 0;
>>>>>>> replace
<<<<<<< find
            {
                let child = self.points_in(&Library::key(file), chain)?;
                out.extend(child.iter().filter_map(|point| through(point, rotation, position)));
=======
            {
                let child = self.gathered_in(&Library::key(file), chain)?;
                dropped += child.dropped;
                for point in child.points.iter() {
                    match through(point, rotation, position) {
                        Some(placed) => out.push(placed),
                        None if point.kind == tubes::KIND => dropped += 1,
                        None => {}
                    }
                }
>>>>>>> replace
<<<<<<< find
        }
        out.extend(self.added.get(key).into_iter().flatten().cloned());
        drop_repeats(&mut out);
        let out = Arc::new(out);
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), Arc::clone(&out));
        Ok(out)
=======
        }
        if tubes::is_tube_file(self.library, key) {
            out.push(Connection::tube());
        }
        out.extend(self.added.get(key).into_iter().flatten().cloned());
        drop_repeats(&mut out);
        let gathered = Gathered {
            points: Arc::new(out),
            dropped,
        };
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), gathered.clone());
        Ok(gathered)
>>>>>>> replace
<<<<<<< find
                })),
                Meta::Clear { id } => out.retain(|point| match id {
                    None => false,
=======
                })),
                // A tube point is not the Shadow Library's to clear, and the tube is still drawn (GTH-4).
                Meta::Clear { id } => out.retain(|point| match id {
                    None => point.kind == tubes::KIND,
>>>>>>> replace
<<<<<<< find
/// its x and z axes are scaled alike and y is not, `YandR` when x and z are scaled alike, and never
/// for `none`, the default, or any other value.
=======
/// its x and z axes are scaled alike and y is not, `YandR` when x and z are scaled alike, and never
/// for `none`, the default, or any other value. A tube point has no values: it passes a mirrored
/// reference with its x axis flipped back (GTH-2), and a reference that scales it as long as it stays a
/// tube a reader can use, however long the reference makes it (GTH-3).
>>>>>>> replace
<<<<<<< find
    let after = lengths(&orientation);
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis].max(1.0));
    if scaled.contains(&true) {
=======
    let after = lengths(&orientation);
    let tube = point.kind == tubes::KIND;
    if tube && tubes::fault(&orientation).is_some() {
        return None;
    }
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis].max(1.0));
    if !tube && scaled.contains(&true) {
>>>>>>> replace
<<<<<<< find
    if mirrored {
        let default = if matches!(point.kind.as_str(), "cyl" | "fgr") {
=======
    if mirrored {
        let default = if matches!(point.kind.as_str(), "cyl" | "fgr" | tubes::KIND) {
>>>>>>> replace
<<<<<<< find
}

fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
=======
}

pub(super) fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
>>>>>>> replace
<<<<<<< find
/// The lengths of a matrix's columns: how long it makes each axis.
fn lengths(matrix: &Matrix) -> [f64; 3] {
=======
/// The lengths of a matrix's columns: how long it makes each axis.
pub(super) fn lengths(matrix: &Matrix) -> [f64; 3] {
>>>>>>> replace
```

```rust path=src/connections/tubes.rs
//! Tube points: this project's own type of connection point, one at the mouth of every open tube a part
//! draws with a tube file (TUB-1 to TUB-3), and the rule by which one passes a reference (GTH-3). The
//! Shadow Library leaves tubes out on purpose, so these points are worked out from the LDraw files alone.

use crate::connections::inherit::{dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::Point;
use crate::ldraw::library::{Library, part_name};

/// The type of a tube point (TUB-1).
pub const KIND: &str = "tube";
/// The tube files, each a file directly in the library's `p/` folder, by name without `.dat` (TUB-3).
pub const FILES: [&str; 14] = [
    "stud4", "stud4a", "stud4h", "stud4f1n", "stud4f1s", "stud4f1w", "stud4f2n", "stud4f2s", "stud4f2w", "stud4f3n",
    "stud4f3s", "stud4f4n", "stud4f4s", "stud4f5n",
];
/// A tube file's mouth, in the file's own coordinates: the middle of the open end of its bore (TUB-3).
pub const MOUTH: Point = [0.0, -4.0, 0.0];
/// The orientation of a tube file's own point. Its y direction is the file's -y, so that minus Y points
/// from the mouth into the tube, and its x direction is turned with it, so that the three are right-handed
/// (GTH-1).
pub const INTO: Matrix = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];
/// How far a tube point's x or z direction may be from one unit long, and how far two of its directions
/// may be out of square, as the cosine of the angle between them (GTH-3).
const OUT_OF_SHAPE: f64 = 0.01;
/// The shortest a tube point's y direction may be: a reader makes it one unit long (GTH-3).
const SHORTEST: f64 = 0.01;

/// Whether the file under `key` is a tube file of `library`: one of [`FILES`], in its `p/` folder.
#[must_use]
pub fn is_tube_file(library: &Library, key: &str) -> bool {
    library.is_primitive(key) && FILES.contains(&part_name(key))
}

/// Why a reader could not use a tube point with this orientation, when it could not: its y direction has
/// no length to speak of, the tube is no longer round or a stud wide, or its directions are no longer
/// square to each other (GTH-3).
#[must_use]
pub fn fault(orientation: &Matrix) -> Option<&'static str> {
    let [x, y, z] = lengths(orientation);
    if y < SHORTEST {
        return Some("its y direction is shorter than 0.01");
    }
    if (x - 1.0).abs() > OUT_OF_SHAPE || (z - 1.0).abs() > OUT_OF_SHAPE {
        return Some("its x or z direction is more than 1 in 100 from one unit long");
    }
    let column = |at: usize| [orientation[at], orientation[3 + at], orientation[6 + at]];
    let cosine = |a: usize, b: usize, product: f64| (dot(&column(a), &column(b)) / product).abs();
    if cosine(0, 1, x * y) > OUT_OF_SHAPE || cosine(1, 2, y * z) > OUT_OF_SHAPE || cosine(0, 2, x * z) > OUT_OF_SHAPE {
        return Some("its directions are out of square by more than 1 in 100");
    }
    None
}
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test tube_inherit`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/tube_inherit.rs src/connections.rs src/connections/inherit.rs src/connections/tubes.rs .cspell/brick-part-data.txt
git commit -m "feat(connections): give each tube file a tube point of its own"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Write a part's tube points after its other points, each tube once

**Implements:** TUB-1, GTH-5, GTH-6, GTH-7, GTH-8, GTH-9, TRL-4, TCK-1, TCK-3

**Test:** `cargo test --locked --test tube_points --test connections`

**Files:**
- Modify: `src/connections/convert.rs`, `src/connections/tubes.rs`, `src/main.rs`
- Test: `tests/tube_points.rs`, `tests/connections.rs`, `tests/common/mod.rs`

**Interfaces:**
- Consumes: `Inheritance::gathered` and `tubes::KIND` (Task 1); `convert::unique`, `Written` and `PartConnections`; the `connections` command and the check of a point against its part's shape (CHK-4).
- Produces: `tubes::repeats(first, second) -> bool`; `convert::arrange(points) -> Arranged`, with `Arranged { points, repeats }`; `PartConnections.tubes: Option<PartTubes>`, with `PartTubes { points, repeats, dropped }`, written for each part into `connections.json`; a connection file for a part whose only points are tube points; the `connections` command's line `<n> tube points on <m> parts`; `CONNECTIONS`, `PLATE`, `ldraw_file` and `points` in `tests/common/mod.rs`, which Tasks 3 and 4 use too.

- [ ] **Step 1: Write the failing tests: a tube point as written, the order of a part's points, a repeat, a part with only tube points, the check against the shape, the drops by part, the thread counts, and the joints**

```rust edit path=tests/common/mod.rs
<<<<<<< find
}

/// Checks that the program succeeded, and shows what it printed to stderr when it did not.
=======
}

/// The arguments of the connections command, run in a folder that holds the libraries in `ldraw` and
/// `shadow` and the pins in `pins.json`: it writes into `out`, the last argument.
pub const CONNECTIONS: [&str; 9] = [
    "connections",
    "--ldraw",
    "ldraw",
    "--shadow",
    "shadow",
    "--pins",
    "pins.json",
    "--out",
    "out",
];

/// The top and the bottom of a 2 x 2 plate, as the lines of an LDraw file.
pub const PLATE: &str = "4 16 -20 0 -20 20 0 -20 20 0 20 -20 0 20\n4 16 -20 8 -20 20 8 -20 20 8 20 -20 8 20\n";

/// An LDraw file of the update `update`, with `description` as its first line and `body` after its header.
pub fn ldraw_file(description: &str, update: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE {update}\n\
         0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// The points of `name`'s connection file in `out`, where the connections command wrote in `dir`.
pub fn points(dir: &Path, name: &str) -> Vec<Value> {
    let file = json(&dir.join(format!("out/connections/{name}.json")));
    file["points"].as_array().unwrap().clone()
}

/// Checks that the program succeeded, and shows what it printed to stderr when it did not.
>>>>>>> replace
```

```rust edit path=tests/connections.rs
<<<<<<< find
        "0 parts given points by hand: 0 stale; 0 lost and 0 no longer needed\n\
         3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n"
=======
        "0 parts given points by hand: 0 stale; 0 lost and 0 no longer needed\n\
         3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n\
         0 tube points on 0 parts\n"
>>>>>>> replace
<<<<<<< find
    assert!(checksums("first")[0].is_string());
=======
    assert!(checksums("first")[0].is_string());
    // A content checksum sorts a part's points, so the files are compared too: the order is the same (GTH-7).
    for name in ["3003", "3004", "3005"] {
        let file =
            |out: &str| fs::read_to_string(dir.path().join(out).join(format!("connections/{name}.json"))).unwrap();
        assert_eq!(file("first"), file("second"), "{name}");
    }
>>>>>>> replace
```

```rust path=tests/tube_points.rs
//! TUB-1, GTH-5 to GTH-9, TRL-4 and TCK-3 from the command line: the connections command writes a part's
//! tube points after its other points, also where a socket stands at a tube's mouth, each tube once, in the
//! same order on any number of threads; gives a part with only tube points a file; and lists for each part
//! what became of its tubes.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{
    CONNECTIONS, PLATE, command, cuboid, joints, json, ldraw_file, list, part, points, succeeds, write_files,
};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// A plate's reference to a tube file: turned over, so mirrored, with the tube's foot 4 LDU down.
const TURNED_OVER: &str = "1 0 0 0 -1 0 0 0 1";

/// The lines of a file's body, one after another.
fn lines(lines: &[&str]) -> String {
    lines.concat()
}

/// A reference to the tube file, turned over under a plate, with its mouth at `x`, 8, 0.
fn tube(x: f64) -> String {
    format!("1 16 {x} 4 0 {TURNED_OVER} stud4.dat\n")
}

/// An LDraw library and a Shadow Library in `dir`, the points placed by hand, and a pins file whose Shadow
/// Library covers LDraw's update 2026-08. Each part is a 2 x 2 plate, drawn by `plate.dat`.
fn sources(dir: &Path) {
    let plate = format!("1 16 0 0 0 {IDENTITY} plate.dat\n");
    let stud = format!("1 16 0 0 0 {IDENTITY} stud.dat\n");
    // Turned a quarter about the tube's own line, and turned over.
    let about_its_line = "1 16 0 4 0 0 0 1 0 -1 0 -1 0 0 stud4.dat\n";
    // Tilted 10 degrees about z, and turned over, with its mouth still at 0, 8, 0.
    let tilted = "1 16 0.694593 4.060769 0 0.984808 0.173648 0 0.173648 -0.984808 0 0 0 1 stud4.dat\n";
    let repeated = [
        &tube(0.0),
        &tube(0.0),
        about_its_line,
        &tube(0.4),
        &tube(0.6),
        tilted,
        &plate,
    ]
    .concat();
    let wide = format!("1 16 0 4 0 2 0 0 0 -1 0 0 0 1 stud4.dat\n{plate}");
    let pair = format!("1 16 0 0 0 {IDENTITY} wide.dat\n1 16 0 0 0 {IDENTITY} wide.dat\n{stud}");
    let finger = json!({
        "type": "fgr", "position": [20.0, 4.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        "values": { "genderofs": "M", "mirror": "cor", "seq": "8" },
    });
    let by_hand = json!({ "parts": [ { "part": "mixed", "note": "Measured.", "points": [finger] } ], "without": [] });
    write_files(
        dir,
        &[
            ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            ("ldraw/p/plate.dat", &ldraw_file("Plate", "2026-08", PLATE)),
            (
                "ldraw/parts/3022.dat",
                &ldraw_file("Plate  2 x  2", "2026-08", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/far.dat",
                &ldraw_file("Far", "2026-08", &lines(&[&tube(100.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/later.dat",
                &ldraw_file("Later", "2026-10", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/mixed.dat",
                &ldraw_file("Mixed", "2026-08", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            ("ldraw/parts/none.dat", &ldraw_file("None", "2026-08", &plate)),
            ("ldraw/parts/pair.dat", &ldraw_file("Pair", "2026-08", &pair)),
            (
                "ldraw/parts/repeated.dat",
                &ldraw_file("Repeated", "2026-08", &repeated),
            ),
            (
                "ldraw/parts/tubes.dat",
                &ldraw_file("Tubes", "2026-10", &lines(&[&tube(-10.0), &tube(10.0), &plate])),
            ),
            ("ldraw/parts/wide.dat", &ldraw_file("Wide", "2026-08", &wide)),
            ("shadow/p/stud.dat", "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4]\n"),
            (
                "shadow/parts/3022.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4] [pos=0 8 0]\n",
            ),
            ("shadow/parts/mixed.dat", "0 !LDCAD SNAP_CYL [gender=F] [pos=10 8 10]\n"),
            ("by-hand/points.json", &by_hand.to_string()),
            ("by-hand/sources.json", r#"{ "mixed": { "mixed.dat": "0" } }"#),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    let mut pins = json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"));
    pins["shadow"]["covers"] = "2026-08".into();
    fs::write(dir.join("pins.json"), pins.to_string()).unwrap();
}

fn kinds(points: &[Value]) -> Vec<&str> {
    points.iter().map(|point| point["type"].as_str().unwrap()).collect()
}

#[test]
fn writes_a_tube_point_as_the_spec_gives_it_also_where_a_socket_stands_at_its_mouth() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let plate = points(dir.path(), "3022");
    assert_eq!(kinds(&plate), ["cyl", "cyl", "tube"]);
    // The socket the Shadow Library gives at the tube's mouth, facing the same way, and the tube point.
    assert_eq!(plate[1]["position"], json!([0.0, 8.0, 0.0]));
    assert_eq!(plate[1]["values"]["gender"], "F");
    assert_eq!(
        plate[2],
        json!({ "type": "tube", "position": [0.0, 8.0, 0.0],
                "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
    );
    let text = fs::read_to_string(dir.path().join("out/connections/3022.json")).unwrap();
    assert!(text.contains("\"values\": {}"), "the empty values are written: {text}");
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(part(&parts, "3022")["connections"]["points"], 3);
    assert_eq!(
        part(&parts, "3022")["tubes"],
        json!({ "points": 1, "repeats": 0, "dropped": 0 })
    );
    assert!(String::from_utf8_lossy(&output.stdout).ends_with(
        "7 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow \
         Library\n9 tube points on 6 parts\n"
    ));
}

#[test]
fn keeps_every_other_point_in_its_place_and_puts_the_tube_points_after_them() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    // Gathered: the tube, the stud, the Shadow Library's own socket, the finger placed by hand.
    let mixed = points(dir.path(), "mixed");
    assert_eq!(kinds(&mixed), ["cyl", "cyl", "fgr", "tube"]);
    assert_eq!(mixed[0]["values"]["gender"], "M");
    assert_eq!(mixed[1]["values"]["gender"], "F");
    assert_eq!(mixed[2]["added"], true);
    assert!(mixed[3].get("added").is_none(), "{}", mixed[3]);
    // The same library with no part drawing a tube gives the same points in the same places.
    let without = tempfile::tempdir().unwrap();
    sources(without.path());
    for name in ["3022", "far", "later", "mixed"] {
        let path = without.path().join(format!("ldraw/parts/{name}.dat"));
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|line| !line.contains("stud4.dat")).collect();
        fs::write(path, lines.join("\n") + "\n").unwrap();
    }
    succeeds(&command(without.path(), "4", &CONNECTIONS));
    for name in ["3022", "far", "later", "mixed"] {
        let with = points(dir.path(), name);
        let others: Vec<&Value> = with.iter().filter(|point| point["type"] != "tube").collect();
        let plain = points(without.path(), name);
        assert_eq!(others, plain.iter().collect::<Vec<_>>(), "{name}");
        assert_eq!(others.len() + 1, with.len(), "{name}: its tube point follows them");
        assert_eq!(with.last().unwrap()["type"], "tube", "{name}");
        let checksum = |dir: &Path| {
            let parts = list(&dir.join("out"), "connections.json");
            part(&parts, name)["connections"]["content_sha256"].clone()
        };
        assert_ne!(
            checksum(dir.path()),
            checksum(without.path()),
            "{name}: its points changed (TRL-4)"
        );
    }
}

#[test]
fn keeps_only_the_first_of_the_tube_points_that_repeat_one_another() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    // Drawn twice alike, once turned about its own line and once 0.4 LDU off: one point. The one 0.6 LDU
    // off and the one tilted 10 degrees are tubes of their own.
    let repeated = points(dir.path(), "repeated");
    assert_eq!(kinds(&repeated), ["tube", "tube", "tube"]);
    assert_eq!(repeated[0]["position"], json!([0.0, 8.0, 0.0]));
    assert_eq!(
        repeated[0]["orientation"],
        json!([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        "the first gathered is the one kept"
    );
    assert_eq!(repeated[1]["position"], json!([0.59375, 8.0, 0.0]));
    assert_eq!(repeated[2]["orientation"][4], 0.984_808);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "repeated")["tubes"],
        json!({ "points": 3, "repeats": 3, "dropped": 0 })
    );
}

#[test]
fn gives_a_part_with_only_tube_points_a_file_and_leaves_it_out_of_those_updated_after_the_shadow_library() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    let tubes = part(&parts, "tubes");
    assert_eq!(tubes["connections"]["file"], "connections/tubes.json");
    assert_eq!(tubes["connections"]["points"], 2);
    assert_eq!(tubes["tubes"]["points"], 2);
    assert!(tubes.get("missing").is_none(), "{tubes}");
    // LDraw changed both after the Shadow Library was made. Only the one with a point that is no tube
    // point can be out of step with it.
    assert!(tubes["connections"].get("updated_after_shadow").is_none(), "{tubes}");
    assert_eq!(part(&parts, "later")["connections"]["updated_after_shadow"], "2026-10");
    assert_eq!(kinds(&points(dir.path(), "tubes")), ["tube", "tube"]);
    let none = part(&parts, "none");
    assert_eq!(none["missing"], "the Shadow Library gives it no connection points");
    assert!(none.get("tubes").is_none(), "{none}");
}

#[test]
fn checks_a_tube_point_against_the_parts_shape_by_its_place_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(kinds(&points(dir.path(), "far")), ["cyl", "tube"]);
    assert_eq!(
        part(&parts, "far")["connections"]["off_part"],
        json!([{ "point": 1, "reason": "outside the part's bounding box grown by 1 LDU" }])
    );
    // A mouth is on its part: 3022's is listed nowhere.
    assert!(part(&parts, "3022")["connections"].get("off_part").is_none());
}

#[test]
fn lists_the_tubes_dropped_on_the_way_to_each_part_with_a_file_or_without() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    let wide = part(&parts, "wide");
    assert_eq!(wide["missing"], "the Shadow Library gives it no connection points");
    assert_eq!(wide["tubes"], json!({ "points": 0, "repeats": 0, "dropped": 1 }));
    let pair = part(&parts, "pair");
    assert_eq!(pair["connections"]["points"], 1);
    assert_eq!(pair["tubes"], json!({ "points": 0, "repeats": 0, "dropped": 2 }));
}

#[test]
fn writes_the_same_points_in_the_same_order_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        let mut args = CONNECTIONS;
        args[8] = out;
        succeeds(&command(dir.path(), threads, &args));
    }
    let read = |out: &str, file: &str| fs::read_to_string(dir.path().join(out).join(file)).unwrap();
    assert_eq!(read("first", "connections.json"), read("second", "connections.json"));
    for name in ["3022", "far", "later", "mixed", "pair", "repeated", "tubes"] {
        let file = format!("connections/{name}.json");
        assert_eq!(read("first", &file), read("second", &file), "{name}");
    }
}

#[test]
fn leaves_the_joints_of_a_part_as_they_are_without_its_tube_points() {
    // A finger and a fork that make a hinge, as the joints tests have them; with a tube under each, or not.
    let finger = cuboid([-2, -2, -2], [12, 2, 2]);
    let fork = [
        cuboid([-14, 2, -2], [2, 4, 2]),
        cuboid([-14, -4, -2], [2, -2, 2]),
        cuboid([-14, -4, -2], [-6, 4, 2]),
    ]
    .concat();
    let build = |with_tubes: bool| {
        let dir = tempfile::tempdir().unwrap();
        let under = if with_tubes { tube(0.0) } else { String::new() };
        write_files(
            dir.path(),
            &[
                ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
                (
                    "ldraw/parts/finger.dat",
                    &ldraw_file("Finger", "2026-08", &lines(&[&under, &finger])),
                ),
                (
                    "ldraw/parts/fork.dat",
                    &ldraw_file("Fork", "2026-08", &lines(&[&under, &fork])),
                ),
                ("shadow/parts/finger.dat", "0 !LDCAD SNAP_FGR [genderOfs=M] [seq=4]\n"),
                ("shadow/parts/fork.dat", "0 !LDCAD SNAP_FGR [genderOfs=M] [seq=2 4 2]\n"),
                ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
                ("by-hand/sources.json", "{}"),
                ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            ],
        );
        let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
        for args in [
            &["shapes", "--ldraw", "ldraw", "--out", "out"][..],
            &[
                "connections",
                "--ldraw",
                "ldraw",
                "--shadow",
                "shadow",
                "--pins",
                pins,
                "--out",
                "out",
            ],
            &["grids", "--ldraw", "ldraw", "--out", "out"],
        ] {
            succeeds(&command(dir.path(), "4", args));
        }
        succeeds(&joints(dir.path(), "4"));
        let finger = points(dir.path(), "finger");
        let kinds: Vec<String> = kinds(&finger).into_iter().map(str::to_owned).collect();
        let mut list = json(&dir.path().join("out/joints.json"));
        (list["hinges"].take(), kinds)
    };
    let (with, kinds) = build(true);
    assert_eq!(kinds, ["fgr", "tube"]);
    let (without, kinds) = build(false);
    assert_eq!(kinds, ["fgr"]);
    assert_eq!(with[0]["points"], json!([0, 0]));
    assert_eq!(with, without);
}
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test tube_points --test connections`
Expected: FAIL: `writes_each_parts_points_once_in_their_own_folder_and_lists_every_part` of `tests/connections.rs` misses the line `0 tube points on 0 parts` on the command's output. Cargo stops there, before `tests/tube_points.rs`.

- [ ] **Step 3: Arrange a part's points, count what became of its tubes, and print the two numbers**

```rust edit path=src/connections/convert.rs
<<<<<<< find
//! Writing connection points: for every part, its points after inheritance, each identical point
//! once, in one file in a folder of their own, checked against the part's shape, and a list of every
//! part with its file or why it has none (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, RUN-2).
=======
//! Writing connection points: for every part, its points after inheritance, each identical point
//! once, its tube points after the others and each tube once, in one file in a folder of their own,
//! checked against the part's shape, and a list of every part with its file or why it has none, and
//! what became of its tubes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, RUN-2, GTH-5 to GTH-8, TCK-3).
>>>>>>> replace
<<<<<<< find
use crate::connections::inherit::{Connection, Inheritance};
=======
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::tubes;
>>>>>>> replace
<<<<<<< find
    pub missing: Option<String>,
=======
    pub missing: Option<String>,
    /// What became of its tubes, when it draws any with a tube file (TCK-3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tubes: Option<PartTubes>,
}

/// What became of the tubes a part draws with a tube file.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PartTubes {
    /// How many tube points its file holds.
    pub points: usize,
    /// How many were left out for repeating one before them (GTH-6).
    pub repeats: usize,
    /// How many a reference took out of shape on the way to the part, and so dropped (GTH-3).
    pub dropped: usize,
>>>>>>> replace
<<<<<<< find
}

/// The content checksum of a part's points: the SHA-256 of their canonical forms, sorted, one a line
=======
}

/// A part's points as its file holds them.
#[derive(Clone, Debug, PartialEq)]
pub struct Arranged {
    /// The points: those that are not tube points, then the tube points.
    pub points: Vec<Written>,
    /// The tube points left out for repeating one before them (GTH-6).
    pub repeats: Vec<Written>,
}

/// The points as a part's file holds them: every point that is not a tube point where [`unique`] puts
/// it, so in the place it has without tubes, then the tube points in the order they were gathered, less
/// each that repeats one kept before it (GTH-6, GTH-7).
#[must_use]
pub fn arrange(points: &[Connection]) -> Arranged {
    let mut kept: Vec<Written> = unique(points)
        .into_iter()
        .filter(|point| point.kind != tubes::KIND)
        .collect();
    let others = kept.len();
    let mut repeats = Vec::new();
    for tube in points
        .iter()
        .filter(|point| point.kind == tubes::KIND)
        .map(Written::new)
    {
        if kept[others..].iter().any(|before| tubes::repeats(before, &tube)) {
            repeats.push(tube);
        } else {
            kept.push(tube);
        }
    }
    Arranged { points: kept, repeats }
}

/// The content checksum of a part's points: the SHA-256 of their canonical forms, sorted, one a line
>>>>>>> replace
<<<<<<< find
        missing: None,
    };
    let made = (|| -> Result<Option<(String, Connections)>> {
        let gathered = inheritance.points(key)?;
        let mut points = unique(&gathered);
        if points.is_empty() {
            return Ok(None);
=======
        missing: None,
        tubes: None,
    };
    let made = (|| -> Result<(PartTubes, Option<(String, Connections)>)> {
        let gathered = inheritance.gathered(key)?;
        let Arranged { mut points, repeats } = arrange(&gathered.points);
        let others = points.iter().filter(|point| point.kind != tubes::KIND).count();
        let tubes = PartTubes {
            points: points.len() - others,
            repeats: repeats.len(),
            dropped: gathered.dropped,
        };
        if points.is_empty() {
            return Ok((tubes, None));
>>>>>>> replace
<<<<<<< find
            ),
            updated_after_shadow: header
                .update
                .filter(|update| *update > covers)
                .map(|(year, number)| format!("{year}-{number:02}")),
        };
        Ok(Some((text, connections)))
    })();
    match made {
        Ok(Some((text, connections))) => {
            let path = out.join(&connections.file);
            fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
            part.connections = Some(connections);
        }
        Ok(None) => part.missing = Some(NO_POINTS.to_owned()),
=======
            ),
            // A tube point comes from the LDraw files themselves, and cannot be out of step with them
            // (GTH-8).
            updated_after_shadow: header
                .update
                .filter(|update| *update > covers && others > 0)
                .map(|(year, number)| format!("{year}-{number:02}")),
        };
        Ok((tubes, Some((text, connections))))
    })();
    match made {
        Ok((tubes, file)) => {
            part.tubes = (tubes != PartTubes::default()).then_some(tubes);
            if let Some((text, connections)) = file {
                let path = out.join(&connections.file);
                fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
                part.connections = Some(connections);
            } else {
                part.missing = Some(NO_POINTS.to_owned());
            }
        }
>>>>>>> replace
```

```rust edit path=src/connections/tubes.rs
<<<<<<< find
//! Shadow Library leaves tubes out on purpose, so these points are worked out from the LDraw files alone.

use crate::connections::inherit::{dot, lengths};
=======
//! Shadow Library leaves tubes out on purpose, so these points are worked out from the LDraw files alone.

use crate::connections::convert::Written;
use crate::connections::inherit::{dot, lengths};
>>>>>>> replace
<<<<<<< find
const SHORTEST: f64 = 0.01;
=======
const SHORTEST: f64 = 0.01;
/// How near another, in LDU, a tube point of the same part repeats it (GTH-6).
const REPEATS_WITHIN: f64 = 0.5;
/// How near the same way, in degrees, the two then face (GTH-6).
const SAME_WAY_WITHIN: f64 = 8.0;
>>>>>>> replace
<<<<<<< find
    None
}
=======
    None
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
/// facing within `SAME_WAY_WITHIN` of the same way. How either is turned about its own line says nothing
/// of a round tube (GTH-6).
#[must_use]
pub fn repeats(first: &Written, second: &Written) -> bool {
    let apart = [0, 1, 2].map(|axis| first.position[axis] - second.position[axis]);
    let way = |point: &Written| [point.orientation[1], point.orientation[4], point.orientation[7]];
    let (a, b) = (way(first), way(second));
    let cosine = dot(&a, &b) / (dot(&a, &a) * dot(&b, &b)).sqrt();
    dot(&apart, &apart).sqrt() <= REPEATS_WITHIN && cosine >= SAME_WAY_WITHIN.to_radians().cos()
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    for part in &parts {
=======
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    let (mut tube_points, mut tube_parts) = (0, 0);
    for part in &parts {
        let tubes = part.tubes.as_ref().map_or(0, |tubes| tubes.points);
        tube_points += tubes;
        tube_parts += usize::from(tubes > 0);
>>>>>>> replace
<<<<<<< find
         {updated} updated after the Shadow Library"
    );
    Ok(())
=======
         {updated} updated after the Shadow Library"
    );
    println!("{tube_points} tube points on {tube_parts} parts");
    Ok(())
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test tube_points --test connections`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/tube_points.rs tests/connections.rs tests/common/mod.rs src/connections/convert.rs src/connections/tubes.rs src/main.rs
git commit -m "feat(connections): write a part's tube points after its other points"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Take tube points placed by hand

**Implements:** HND-1, HND-2, TCK-1, TCK-3

**Test:** `cargo test --locked --test tubes_by_hand --test by_hand`

**Files:**
- Modify: `src/connections/by_hand.rs`, `src/connections/convert.rs`, `src/connections/inherit.rs`, `src/connections/tubes.rs`, `src/main.rs`, `by-hand/README.md`
- Test: `tests/tubes_by_hand.rs`, `tests/by_hand.rs`

**Interfaces:**
- Consumes: `tubes::{KIND, fault}` and `inherit::determinant` (Task 1); `convert::arrange` and `PartTubes` (Task 2); `by_hand::read_points` and the entries of `by-hand/points.json` (PNT-2 to PNT-4).
- Produces: `tubes::refused(point) -> Option<&'static str>`; `Inheritance::added(key) -> &[Connection]`; `PartTubes.repeats_by_hand`; a point of type `tube` read from `by-hand/points.json`, or refused with `point <n> of <part> is a tube point a reader could not use: <reason>`; the build's line `<part>: the tube point placed by hand at <x> <y> <z> is left out: it repeats a tube point the part already has, so its entry can be removed` on its error output.

- [ ] **Step 1: Write the failing tests: a tube point by hand read, marked `added` and passed on mirrored; one refused for each reason; one left out where it repeats a tube point of its part**

```rust edit path=tests/by_hand.rs
<<<<<<< find
            "values": { "genderofs": "M", "mirror": "cor", "seq": "8" } })
=======
            "values": { "genderofs": "M", "mirror": "cor", "seq": "8" } })
}

fn tube() -> Value {
    json!({ "type": "tube", "position": [0.0, 8.0, 0.0], "orientation": IDENTITY, "values": {} })
>>>>>>> replace
<<<<<<< find
            vec![entry(&[finger(), stud])],
            "point 1 of hinge is neither a finger nor a ball",
=======
            vec![entry(&[finger(), stud])],
            "point 1 of hinge is neither a finger, a ball nor a tube",
>>>>>>> replace
<<<<<<< find
    assert_eq!(empty, Points::default());
}
=======
    assert_eq!(empty, Points::default());
}

#[test]
fn takes_a_tube_point_and_adds_it_whatever_the_shadow_library_gives() {
    let dir = tempfile::tempdir().unwrap();
    sources(
        dir.path(),
        "0 !LDCAD SNAP_FGR [seq=8]\n0 !LDCAD SNAP_GEN [gender=M] [bounding=sph 8]\n",
    );
    let points = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), tube()] } ],
                         "without": [] });
    write_files(dir.path(), &[("by-hand/points.json", &points.to_string())]);
    let settled = settled(dir.path(), &["hinge.dat"]).unwrap();
    // The finger gives way to the Shadow Library's. A tube point has nothing there to give way to.
    assert_eq!(
        settled.report.unneeded,
        [("hinge".to_owned(), [JointKind::Finger].into())].into()
    );
    assert_eq!(settled.report.given, ["hinge"]);
    let added = &settled.points["hinge.dat"];
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].kind, "tube");
    assert!(added[0].added && added[0].values.is_empty());
}

#[test]
fn refuses_a_tube_point_a_reader_could_not_use() {
    let dir = tempfile::tempdir().unwrap();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut point = tube();
        change(&mut point);
        point
    };
    let turned = |orientation: [f64; 9]| with(&|point| point["orientation"] = json!(orientation));
    for (point, wrong) in [
        (
            with(&|point| point["values"] = json!({ "mirror": "cor" })),
            "its values are not empty",
        ),
        (
            turned([1.0, 0.0, 0.0, 0.0, 0.009, 0.0, 0.0, 0.0, 1.0]),
            "its y direction is shorter than 0.01",
        ),
        (
            turned([1.02, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its x or z direction is more than 1 in 100 from one unit long",
        ),
        (
            turned([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.98]),
            "its x or z direction is more than 1 in 100 from one unit long",
        ),
        (
            turned([1.0, 0.1, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its directions are out of square by more than 1 in 100",
        ),
        (
            turned([-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            "its three directions are left-handed",
        ),
    ] {
        let text = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [finger(), point] } ],
                           "without": [] })
        .to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        let error = format!("{:#}", read_points(dir.path()).unwrap_err());
        let wrong = format!("point 1 of hinge is a tube point a reader could not use: {wrong}");
        assert!(error.ends_with(&wrong), "{error}");
    }
    // A brick's tube, five times as long, and one turned about its own line are fine.
    for orientation in [
        [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    ] {
        let text = json!({ "parts": [ { "part": "hinge", "note": "Measured.", "points": [turned(orientation)] } ],
                           "without": [] })
        .to_string();
        write_files(dir.path(), &[(POINTS_FILE, &text)]);
        assert_eq!(read_points(dir.path()).unwrap().parts[0].points[0].kind, "tube");
    }
}
>>>>>>> replace
```

```rust path=tests/tubes_by_hand.rs
//! HND-1 from the command line: a tube point placed by hand is written among a part's tube points, marked
//! as added, and reaches the parts that use the part through a mirrored reference; one that repeats a tube
//! point the part already has is left out, and the build says so.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, PLATE, command, json, ldraw_file, list, part, points, succeeds, write_files};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// A reference to the tube file, turned over under a plate, with its mouth at 0, 8, 0.
const TUBE: &str = "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stud4.dat\n";

/// A tube point as `by-hand/points.json` holds one, with its mouth at `x`, 8, 0.
fn by_hand(x: f64) -> Value {
    json!({ "type": "tube", "position": [x, 8.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
}

/// In `dir`: `hand`, a plate that draws its tube without a tube file and is given the point by hand;
/// `drawn`, a plate that draws its tube with one, and is given a point by hand 0.25 LDU from it all the
/// same; `mirrored`, which holds `hand` mirrored and five times as high; and `both`, which draws a tube
/// where the `hand` it holds has its point.
fn sources(dir: &Path) {
    let plate = format!("1 16 0 0 0 {IDENTITY} plate.dat\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let entry = |part: &str, x: f64| json!({ "part": part, "note": "Measured.", "points": [by_hand(x)] });
    let points = json!({ "parts": [entry("hand", 0.0), entry("drawn", 0.25)], "without": [] });
    write_files(
        dir,
        &[
            ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            ("ldraw/p/plate.dat", &ldraw_file("Plate", "2026-08", PLATE)),
            ("ldraw/parts/hand.dat", &ldraw_file("Hand", "2026-08", &plate)),
            (
                "ldraw/parts/drawn.dat",
                &ldraw_file("Drawn", "2026-08", &format!("{TUBE}{plate}")),
            ),
            (
                "ldraw/parts/mirrored.dat",
                &ldraw_file("Mirrored", "2026-08", "1 16 50 0 0 -1 0 0 0 5 0 0 0 1 hand.dat\n"),
            ),
            (
                "ldraw/parts/both.dat",
                &ldraw_file("Both", "2026-08", &format!("{TUBE}1 16 0 0 0 {IDENTITY} hand.dat\n")),
            ),
            ("shadow/p/stud.dat", "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4]\n"),
            ("shadow/parts/.keep", ""),
            ("by-hand/points.json", &points.to_string()),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    succeeds(&command(dir, "1", &["by-hand", "record", "--ldraw", "ldraw"]));
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

#[test]
fn writes_a_tube_point_placed_by_hand_marked_as_added_and_passes_it_on_mirrored() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let hand = points(dir.path(), "hand");
    let mut added = by_hand(0.0);
    added["added"] = true.into();
    assert_eq!(hand.len(), 2);
    assert_eq!(hand[0]["type"], "cyl");
    assert_eq!(hand[1], added, "after the part's other points, with no `mirror` value");
    // Through a reference that mirrors it and makes it five times as high: still right-handed, and long.
    let mirrored = points(dir.path(), "mirrored");
    assert_eq!(mirrored.len(), 1, "the stud's point does not pass the stretch");
    assert_eq!(mirrored[0]["type"], "tube");
    assert_eq!(mirrored[0]["position"], json!([50.0, 40.0, 0.0]));
    assert_eq!(
        mirrored[0]["orientation"],
        json!([1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0])
    );
    assert_eq!(mirrored[0]["added"], true);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "hand")["tubes"],
        json!({ "points": 1, "repeats": 0, "dropped": 0 })
    );
    let whole = json(&dir.path().join("out/connections.json"));
    assert_eq!(whole["by_hand"]["given"], json!(["hand", "drawn"]));
    assert_eq!(
        whole["by_hand"]["unneeded"],
        json!({}),
        "that list stays one of fingers and balls"
    );
}

#[test]
fn leaves_out_one_that_repeats_a_tube_point_of_its_part_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let drawn = points(dir.path(), "drawn");
    let kinds: Vec<&str> = drawn.iter().map(|point| point["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["cyl", "tube"]);
    assert!(
        drawn[1].get("added").is_none(),
        "the drawn tube's point is the one kept"
    );
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "drawn")["tubes"],
        json!({ "points": 1, "repeats": 1, "repeats_by_hand": [[0.25, 8.0, 0.0]], "dropped": 0 })
    );
    // In `both` the point by hand of the part it holds repeats the tube it draws itself. The entry is
    // still needed, for `hand`, so nothing is said of it.
    assert_eq!(
        part(&parts, "both")["tubes"],
        json!({ "points": 1, "repeats": 1, "dropped": 0 })
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "drawn: the tube point placed by hand at 0.25 8 0 is left out: it repeats a tube point the part \
          already has, so its entry can be removed"
        ]
    );
}
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test tubes_by_hand --test by_hand`
Expected: FAIL: three tests of `tests/by_hand.rs` get the refusal `point 1 of hinge is neither a finger nor a ball`. Cargo stops there, before `tests/tubes_by_hand.rs`.

- [ ] **Step 3: Read a tube point by hand, refuse one a reader could not use, and say when one is left out**

````markdown edit path=by-hand/README.md
<<<<<<< find
What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges
  and the ball points of ball joints. Each entry under `parts` names a part, says in `note` how its
  points were placed, and gives them as a connection-point file holds them. `without` lists the parts
  looked at and given none, with why.
- `stops.json` holds what is known about joints. `checks` names pairs of hinge halves whose stops are known, with
=======
What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges,
  the ball points of ball joints, and the tube points of tubes a part draws without a tube file. Each
  entry under `parts` names a part, says in `note` how its points were placed, and gives them as a
  connection-point file holds them. `without` lists the parts looked at and given no finger or ball
  point, with why.
- `stops.json` holds what is known about joints. `checks` names pairs of hinge halves whose stops are known, with
>>>>>>> replace
<<<<<<< find
A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. They give `mirror` as `cor`, so a part that uses this one
mirrored keeps them.
=======
A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. A finger or ball point gives `mirror` as `cor`, so a part that
uses this one mirrored keeps it. A tube point gives no values, and is kept mirrored all the same.

## Placing a tube point

A build gives a part a tube point at each tube it draws with a tube file, `stud4.dat` and the like. A
tube drawn in another way has none, and is placed here: `type` is `tube`, `position` is the tube's
mouth, the middle of its open end, and `values` is empty. Minus Y of the `orientation`, its second
column turned round, points from the mouth into the tube. That column is as long as the tube is high
over 4 LDU: 1 for a plate's tube, 5 for a brick's. The first and third columns are one unit long and
square to it, and the three are right-handed. This is a tube under a plate, with its mouth at the
plate's underside:

```json
{ "type": "tube", "position": [10, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} }
```

A build refuses a tube point with values, with a second column shorter than 0.01, with a first or third
column more than 1 in 100 from one unit long, with two columns out of square by more than 1 in 100, or
with left-handed columns. When the part already has a tube point within 0.5 LDU that faces within 8
degrees of the same way, the build leaves the one placed here out and prints, with the part and the
position as written here:

```text
3020: the tube point placed by hand at 10 8 0 is left out: it repeats a tube point the part already has, so its entry can be removed
```

The run report counts those too. Remove the point then. Nothing is printed when it is left out only in
another part that holds this one: the entry is still needed.
>>>>>>> replace
````

```rust edit path=src/connections/by_hand.rs
<<<<<<< find
//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, committed to
//! this repository, each part's with the SHA-256 of every LDraw file it is made from (PNT-2). The
//! Shadow Library's own points come first: an entry gives way to them, by kind (PNT-4).

use std::collections::{BTreeMap, BTreeSet};
=======
//! Connection points placed by hand: the finger and ball points the Shadow Library lacks, and the tube
//! points of tubes a part draws without a tube file, committed to this repository, each part's with the
//! SHA-256 of every LDraw file it is made from (PNT-2, HND-1). The Shadow Library's own points come first:
//! a finger or ball point gives way to them, by kind (PNT-4).

use std::collections::{BTreeMap, BTreeSet};
>>>>>>> replace
<<<<<<< find
use crate::connections::inherit::{Connection, Inheritance};
=======
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::tubes;
>>>>>>> replace
<<<<<<< find
///
/// Fails when the file cannot be read, names a part twice, or holds a point that is neither a finger
/// nor a ball.
=======
///
/// Fails when the file cannot be read, names a part twice, or holds a point that is neither a finger,
/// a ball nor a tube, or a tube point a reader could not use (HND-1).
>>>>>>> replace
<<<<<<< find
        for (at, point) in entry.points.iter().enumerate() {
            if JointKind::of(&point.kind, &point.values).is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger nor a ball",
=======
        for (at, point) in entry.points.iter().enumerate() {
            if point.kind == tubes::KIND {
                if let Some(wrong) = tubes::refused(point) {
                    bail!(
                        "{}: point {at} of {} is a tube point a reader could not use: {wrong}",
                        path.display(),
                        entry.part
                    );
                }
            } else if JointKind::of(&point.kind, &point.values).is_none() {
                bail!(
                    "{}: point {at} of {} is neither a finger, a ball nor a tube",
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
    pub repeats: usize,
=======
    pub repeats: usize,
    /// Of those, the ones placed by hand for this part, by their positions as its entry gives them: the
    /// entry is no longer needed (HND-1).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub repeats_by_hand: Vec<[f64; 3]>,
>>>>>>> replace
<<<<<<< find
            repeats: repeats.len(),
=======
            repeats: repeats.len(),
            repeats_by_hand: inheritance
                .added(key)
                .iter()
                .filter(|own| own.kind == tubes::KIND && repeats.contains(&Written::new(own)))
                .map(|own| own.position)
                .collect(),
>>>>>>> replace
```

```rust edit path=src/connections/inherit.rs
<<<<<<< find
        self
    }
=======
        self
    }

    /// The points placed by hand for the file under `key` itself (PNT-3).
    #[must_use]
    pub fn added(&self, key: &str) -> &[Connection] {
        self.added.get(key).map_or(&[], Vec::as_slice)
    }
>>>>>>> replace
<<<<<<< find
}

fn determinant(r: &Matrix) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
=======
}

pub(super) fn determinant(r: &Matrix) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
>>>>>>> replace
```

```rust edit path=src/connections/tubes.rs
<<<<<<< find
use crate::connections::convert::Written;
use crate::connections::inherit::{dot, lengths};
=======
use crate::connections::convert::Written;
use crate::connections::inherit::{determinant, dot, lengths};
>>>>>>> replace
<<<<<<< find
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
=======
}

/// Why a build refuses a tube point placed by hand, when it does: it has values, a reader could not use
/// it, or its three directions are left-handed (HND-1).
#[must_use]
pub fn refused(point: &Written) -> Option<&'static str> {
    if !point.values.is_empty() {
        return Some("its values are not empty");
    }
    fault(&point.orientation)
        .or_else(|| (determinant(&point.orientation) < 0.0).then_some("its three directions are left-handed"))
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
        let tubes = part.tubes.as_ref().map_or(0, |tubes| tubes.points);
=======
        let tubes = part.tubes.as_ref().map_or(0, |tubes| tubes.points);
        for [x, y, z] in part.tubes.iter().flat_map(|tubes| &tubes.repeats_by_hand) {
            eprintln!(
                "{}: the tube point placed by hand at {x} {y} {z} is left out: it repeats a tube point the part \
                 already has, so its entry can be removed",
                part.name
            );
        }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test tubes_by_hand --test by_hand`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/tubes_by_hand.rs tests/by_hand.rs src/connections/by_hand.rs src/connections/convert.rs src/connections/inherit.rs src/connections/tubes.rs src/main.rs by-hand/README.md
git commit -m "feat(connections): take tube points placed by hand"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 4: Report what the rules for tubes do not cover

**Implements:** TUB-4, TUB-5, TCK-1, TCK-3

**Test:** `cargo test --locked --test tube_finds`

**Files:**
- Modify: `src/connections/convert.rs`, `src/connections/inherit.rs`, `src/connections/tubes.rs`, `src/ldraw/library.rs`, `src/main.rs`, `.cspell/brick-part-data.txt`
- Test: `tests/tube_finds.rs`

**Interfaces:**
- Consumes: `tubes::{FILES, is_tube_file}` and `Inheritance::gathered` (Task 1); `Library`, `Header::read` and `part_name`; `convert::convert` and `convert::write_list`.
- Produces: `Library::primitives() -> Vec<&str>`; `Gathered.coarse`; `Inheritance::shadow_gives(key) -> Result<usize>`; `tubes::{NOT_TUBES, NOT_TUBE_STARTS, is_coarse_copy, Finds, finds}`; `convert::Converted { parts, finds }`, which `convert` returns and `write_list` takes; `tube_finds` in `connections.json`; a line on the build's error output for each find.

- [ ] **Step 1: Write the failing tests: a library the two lists cover, a new file described as a stud tube, a tube file the Shadow Library gives a point, and a part that reaches a coarser copy**

```rust path=tests/tube_finds.rs
//! TUB-4 and TUB-5 from the command line: the connections command reports a file of `p/` described as a
//! stud tube that neither list covers, a tube file whose Shadow Library file gives a point, and a part
//! that reaches a tube file's coarser copy; and none of them fails it.

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{CONNECTIONS, command, json, ldraw_file, succeeds, write_files};

/// The files of `p/` that are no tube files, by name (TUB-4).
const NOT_TUBES: [&str; 17] = [
    "stud3", "stud3a", "stud4s", "stud4s2", "stud2s", "stud2s2", "stud4o", "stud4od", "stud4oda", "stud16", "stud16a",
    "stud16od", "stud18a", "stud21a", "stud22a", "stud23", "stud23d",
];
/// Names of the kinds TUB-4 leaves out by how they start: groups, joints to a fillet, and partial tubes.
const NOT_TUBES_BY_START: [&str; 7] = [
    "stug4-2x2",
    "stug3-1x3",
    "st4jfil2",
    "3-4stud4",
    "2-4stud4",
    "1-4stud4f1w",
    "1-16stud4",
];
/// The fourteen tube files (TUB-3).
const TUBE_FILES: [&str; 14] = [
    "stud4", "stud4a", "stud4h", "stud4f1n", "stud4f1s", "stud4f1w", "stud4f2n", "stud4f2s", "stud4f2w", "stud4f3n",
    "stud4f3s", "stud4f4n", "stud4f4s", "stud4f5n",
];

/// A library whose `p/` holds every file the two lists cover, each described as a stud tube, with the
/// tube files' coarser copies in `p/8`; one part with a tube; and a Shadow Library whose file for the tube
/// file gives no point, as today's does.
fn sources(dir: &Path) {
    let tube = ldraw_file("Stud Tube Open", "2026-08", "");
    for name in TUBE_FILES.iter().chain(&NOT_TUBES).chain(&NOT_TUBES_BY_START) {
        write_files(dir, &[(&format!("ldraw/p/{name}.dat"), &tube)]);
    }
    write_files(
        dir,
        &[
            ("ldraw/p/8/stud4.dat", &tube),
            ("ldraw/p/8/stud4a.dat", &tube),
            ("ldraw/p/48/stud4.dat", &tube),
            (
                "ldraw/p/stu24.dat",
                &ldraw_file(
                    "~Moved to 8\\stud4",
                    "2026-08",
                    "1 16 0 0 0 1 0 0 0 1 0 0 0 1 8\\stud4.dat\n",
                ),
            ),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            (
                "ldraw/parts/plate.dat",
                &ldraw_file("Plate", "2026-08", "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stud4.dat\n"),
            ),
            // A part may be described as it likes: only files of `p/` are looked at.
            (
                "ldraw/parts/named.dat",
                &ldraw_file("Stud Tube Of A Part's Own", "2026-08", ""),
            ),
            (
                "shadow/p/stud4.dat",
                "0 LDCad shadow info\n0 //!LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4]\n",
            ),
            ("shadow/parts/.keep", ""),
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

/// Runs the connections command in `dir`, which must succeed, and gives what it found and what it said.
fn finds(dir: &Path) -> (Value, Vec<String>) {
    let output: Output = command(dir, "4", &CONNECTIONS);
    succeeds(&output);
    let said = String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    (json(&dir.join("out/connections.json"))["tube_finds"].take(), said)
}

#[test]
fn reports_nothing_of_a_library_whose_stud_tubes_the_two_lists_cover() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let (found, said) = finds(dir.path());
    assert_eq!(
        found,
        json!({ "new_files": [], "with_shadow_points": [], "coarse": {} })
    );
    assert_eq!(said, [""; 0]);
}

#[test]
fn reports_a_file_of_p_described_as_a_stud_tube_that_neither_list_covers() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "ldraw/p/stud4f6n.dat",
                &ldraw_file("Stud Tube Open With Fillet 6 Narrow", "2026-08", ""),
            ),
            (
                "ldraw/p/stud30.dat",
                &ldraw_file("Stud Tube Of A New Kind", "2026-08", ""),
            ),
            // Not described as one, and not directly in `p/`: neither is reported.
            ("ldraw/p/stud31.dat", &ldraw_file("Half Stud Tube", "2026-08", "")),
            (
                "ldraw/p/8/stud32.dat",
                &ldraw_file("Stud Tube Drawn Coarser", "2026-08", ""),
            ),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(found["new_files"], json!(["stud30", "stud4f6n"]));
    assert_eq!(found["with_shadow_points"], json!([]));
    assert_eq!(
        said,
        [
            "stud30: a file of p/ described as a stud tube that is on neither list of the converter's: no \
             part gets a tube point from it",
            "stud4f6n: a file of p/ described as a stud tube that is on neither list of the converter's: no \
             part gets a tube point from it",
        ]
    );
}

#[test]
fn reports_a_tube_file_whose_shadow_library_file_gives_a_point() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "shadow/p/stud4.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4]\n",
            ),
            // Only clears and gives nothing; and one that is no tube file.
            ("shadow/p/stud4a.dat", "0 !LDCAD SNAP_CLEAR\n"),
            ("shadow/p/stud3.dat", "0 !LDCAD SNAP_CYL [gender=F]\n"),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(found["with_shadow_points"], json!(["stud4"]));
    assert_eq!(found["new_files"], json!([]));
    assert_eq!(
        said,
        [
            "stud4: the Shadow Library has come to give this tube file a point of its own: a part that uses it \
          gets that point and the tube point"
        ]
    );
    // The part still gets both, and the build goes on.
    let plate = json(&dir.path().join("out/connections/plate.json"));
    let kinds: Vec<&str> = plate["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|point| point["type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["cyl", "tube"]);
}

#[test]
fn reports_a_part_that_reaches_a_tube_files_coarser_copy() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(
        dir.path(),
        &[
            (
                "ldraw/parts/coarse.dat",
                &ldraw_file(
                    "Coarse",
                    "2026-08",
                    "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 8\\stud4a.dat\n1 16 0 4 0 1 0 0 0 -1 0 0 0 1 48\\stud4.dat\n",
                ),
            ),
            // By the old name that stands for the coarser copy, and through a part that does.
            (
                "ldraw/parts/moved.dat",
                &ldraw_file("Moved", "2026-08", "1 16 0 4 0 1 0 0 0 -1 0 0 0 1 stu24.dat\n"),
            ),
            (
                "ldraw/parts/holds.dat",
                &ldraw_file("Holds", "2026-08", "1 16 0 0 0 1 0 0 0 1 0 0 0 1 moved.dat\n"),
            ),
        ],
    );
    let (found, said) = finds(dir.path());
    assert_eq!(
        found["coarse"],
        json!({ "coarse": ["48/stud4", "8/stud4a"], "holds": ["8/stud4"], "moved": ["8/stud4"] })
    );
    assert_eq!(
        said,
        [
            "coarse: reaches 48/stud4, 8/stud4a, a tube file drawn coarser or finer, which gives no tube point",
            "holds: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point",
            "moved: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point",
        ]
    );
    // None has a tube point, so none has a file.
    let list = json(&dir.path().join("out/connections.json"));
    for part in list["parts"].as_array().unwrap() {
        if part["name"] != "plate" {
            assert!(part.get("connections").is_none(), "{part}");
        }
    }
}
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test tube_finds`
Expected: FAIL: `connections.json` holds no `tube_finds`, and the command says nothing of a find.

- [ ] **Step 3: List what is no tube file, look through the library, and report each find**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
jessiman
=======
jessiman
jfil
>>>>>>> replace
```

```rust edit path=src/connections/convert.rs
<<<<<<< find
    pub dropped: usize,
=======
    pub dropped: usize,
}

/// What a run of the converter made: every part's entry, and what it found in the libraries.
#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    /// Every part, with its connection points or why it has none.
    pub parts: Vec<PartConnections>,
    /// What the rules for tubes do not cover (TUB-5).
    pub finds: tubes::Finds,
>>>>>>> replace
<<<<<<< find
/// to, and `outs` the ball points whose `out` is corrected by hand. `covers` is the last LDraw update the
/// Shadow Library covers, as (year, number). A part with no points is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a file cannot be written.
=======
/// to, and `outs` the ball points whose `out` is corrected by hand. `covers` is the last LDraw update the
/// Shadow Library covers, as (year, number). A part with no points is kept with the reason (RUN-2). What
/// the libraries hold that the rules for tubes do not cover is found on the way (TUB-5).
///
/// # Errors
///
/// Fails when a part's file cannot be read, a file cannot be written, or a tube file's Shadow Library file
/// does not parse.
>>>>>>> replace
<<<<<<< find
    out: &Path,
) -> Result<Vec<PartConnections>> {
=======
    out: &Path,
) -> Result<Converted> {
>>>>>>> replace
<<<<<<< find
    let resolver = Resolver::new(library);
    keys.par_iter()
        .map(|key| convert_part(library, &inheritance, &resolver, outs, key, covers, out))
        .collect()
}

/// Writes the list of parts and their connection points, and what became of the points placed by hand,
/// `by_hand`, as JSON.
=======
    let resolver = Resolver::new(library);
    let parts = keys
        .par_iter()
        .map(|key| convert_part(library, &inheritance, &resolver, outs, key, covers, out))
        .collect::<Result<_>>()?;
    let finds = tubes::finds(library, &inheritance, keys)?;
    Ok(Converted { parts, finds })
}

/// Writes the list of parts and their connection points, what became of the points placed by hand,
/// `by_hand`, and what the rules for tubes do not cover, as JSON.
>>>>>>> replace
<<<<<<< find
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartConnections], by_hand: &Report, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "by_hand": by_hand, "parts": parts }))?;
=======
/// Fails when the file cannot be written.
pub fn write_list(converted: &Converted, by_hand: &Report, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let list = serde_json::json!({
        "by_hand": by_hand,
        "parts": converted.parts,
        "tube_finds": converted.finds,
    });
    let mut text = serde_json::to_string_pretty(&list)?;
>>>>>>> replace
```

```rust edit path=src/connections/inherit.rs
<<<<<<< find
//! reference by a rule of its own (GTH-1 to GTH-4).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, PoisonError, RwLock};
=======
//! reference by a rule of its own (GTH-1 to GTH-4).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock};
>>>>>>> replace
<<<<<<< find
    pub dropped: usize,
=======
    pub dropped: usize,
    /// The coarser or finer copies of tube files it reaches, by key: they give no tube point (TUB-5).
    pub coarse: BTreeSet<String>,
>>>>>>> replace
<<<<<<< find
        let mut dropped = 0;
=======
        let mut dropped = 0;
        let mut coarse = BTreeSet::new();
        if tubes::is_coarse_copy(self.library, key) {
            coarse.insert(key.to_owned());
        }
>>>>>>> replace
<<<<<<< find
                dropped += child.dropped;
=======
                dropped += child.dropped;
                coarse.extend(child.coarse);
>>>>>>> replace
<<<<<<< find
            dropped,
=======
            dropped,
            coarse,
>>>>>>> replace
<<<<<<< find
        Ok(gathered)
=======
        Ok(gathered)
    }

    /// How many points the Shadow Library's own file for the LDraw file under `key` gives by itself: none
    /// when it has no such file.
    ///
    /// # Errors
    ///
    /// Fails when the Shadow Library's file does not parse or includes a file the Shadow Library lacks.
    pub fn shadow_gives(&self, key: &str) -> Result<usize> {
        let mut out = Vec::new();
        if self.shadow.contains(key) {
            self.apply(&self.shadow_file(key)?, &mut out, &IDENTITY, &[0.0; 3], true)?;
        }
        Ok(out.len())
>>>>>>> replace
```

```rust edit path=src/connections/tubes.rs
<<<<<<< find
//! Tube points: this project's own type of connection point, one at the mouth of every open tube a part
//! draws with a tube file (TUB-1 to TUB-3), and the rule by which one passes a reference (GTH-3). The
//! Shadow Library leaves tubes out on purpose, so these points are worked out from the LDraw files alone.

use crate::connections::convert::Written;
use crate::connections::inherit::{determinant, dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::Point;
=======
//! Tube points: this project's own type of connection point, one at the mouth of every open tube a part
//! draws with a tube file (TUB-1 to TUB-3), the rule by which one passes a reference (GTH-3), and what a
//! build reports of a library the rules do not cover (TUB-5). The Shadow Library leaves tubes out on
//! purpose, so these points are worked out from the LDraw files alone.

use std::collections::BTreeMap;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::connections::convert::Written;
use crate::connections::inherit::{Inheritance, determinant, dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::{Header, Point};
>>>>>>> replace
<<<<<<< find
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
=======
}

/// The files of `p/` whose names are those of stud tubes and that are no tube files: solid posts, sloped
/// collars, sliced tubes, bores alone, and snap, slot, split and square tubes (TUB-4).
pub const NOT_TUBES: [&str; 17] = [
    "stud3", "stud3a", "stud4s", "stud4s2", "stud2s", "stud2s2", "stud4o", "stud4od", "stud4oda", "stud16", "stud16a",
    "stud16od", "stud18a", "stud21a", "stud22a", "stud23", "stud23d",
];
/// How the names of the other files of `p/` that are no tube files start: the files that group tubes or
/// posts, and the joints of a tube to a fillet (TUB-4).
pub const NOT_TUBE_STARTS: [&str; 3] = ["stug4-", "stug3-", "st4jfil"];
/// How the description of a file that may be a tube file starts (TUB-5).
const DESCRIBED_AS: &str = "Stud Tube";
/// The folders of `p/` that hold its files drawn coarser and finer.
const COPIES: [&str; 2] = ["8/", "48/"];

/// Whether the file under `key` is a tube file's coarser or finer copy, in `p/8` or `p/48`. A part that
/// reaches one gets no tube point from it (TUB-5).
#[must_use]
pub fn is_coarse_copy(library: &Library, key: &str) -> bool {
    library.is_primitive(key)
        && COPIES.iter().any(|folder| {
            key.strip_prefix(folder)
                .is_some_and(|name| FILES.contains(&part_name(name)))
        })
}

/// Whether a file of `p/` with this name is on one of the two lists: a tube file, or a file that is none
/// by its name or by how its name starts. A partial tube's name starts with a fraction, as `3-4stud4`
/// does (TUB-4).
fn covered(name: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let fraction = name
        .split_once('-')
        .is_some_and(|(over, rest)| digits(over) && rest.starts_with(|next: char| next.is_ascii_digit()));
    FILES.contains(&name)
        || NOT_TUBES.contains(&name)
        || NOT_TUBE_STARTS.iter().any(|start| name.starts_with(start))
        || fraction
}

/// What a build found in its libraries that the rules for tubes do not cover, for the owner to decide
/// on before publishing (TUB-5).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finds {
    /// The files directly in `p/` described as a stud tube that neither list covers, by name.
    pub new_files: Vec<String>,
    /// The tube files whose Shadow Library file gives a point of its own, by name.
    pub with_shadow_points: Vec<String>,
    /// The parts that reach a tube file's coarser or finer copy, with the copies each reaches, by name.
    pub coarse: BTreeMap<String, Vec<String>>,
}

/// Looks through `library` and what `inheritance` gathered for the parts under `keys` for what TUB-5
/// reports. A part whose points could not be gathered is passed over: its list entry says why.
///
/// # Errors
///
/// Fails when a file of `p/` cannot be read, or a tube file's Shadow Library file does not parse.
pub fn finds(library: &Library, inheritance: &Inheritance, keys: &[String]) -> Result<Finds> {
    let mut finds = Finds::default();
    for key in library.primitives() {
        let name = part_name(key);
        if !covered(name) && Header::read(&library.text(key)?).description.starts_with(DESCRIBED_AS) {
            finds.new_files.push(name.to_owned());
        }
        if is_tube_file(library, key) && inheritance.shadow_gives(key)? > 0 {
            finds.with_shadow_points.push(name.to_owned());
        }
    }
    for key in keys {
        let Ok(gathered) = inheritance.gathered(key) else {
            continue;
        };
        if !gathered.coarse.is_empty() {
            let copies = gathered.coarse.iter().map(|copy| part_name(copy).to_owned()).collect();
            finds.coarse.insert(part_name(key).to_owned(), copies);
        }
    }
    Ok(finds)
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
>>>>>>> replace
```

```rust edit path=src/ldraw/library.rs
<<<<<<< find
    }

    /// Whether the library holds a file under this key.
=======
    }

    /// The keys of the files directly in `p/`, sorted.
    #[must_use]
    pub fn primitives(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self
            .files
            .iter()
            .filter(|(key, found)| found.primitive && !key.contains('/'))
            .map(|(key, _)| key.as_str())
            .collect();
        keys.sort_unstable();
        keys
    }

    /// Whether the library holds a file under this key.
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    let outs = stops_by_hand::read(by_hand)?.outs;
    let parts = connections_convert::convert(&library, &shadow, settled.points, &outs, &keys, covers, out)?;
    connections_convert::write_list(&parts, &settled.report, out)?;
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    let (mut tube_points, mut tube_parts) = (0, 0);
    for part in &parts {
        let tubes = part.tubes.as_ref().map_or(0, |tubes| tubes.points);
        for [x, y, z] in part.tubes.iter().flat_map(|tubes| &tubes.repeats_by_hand) {
            eprintln!(
                "{}: the tube point placed by hand at {x} {y} {z} is left out: it repeats a tube point the part \
                 already has, so its entry can be removed",
                part.name
            );
        }
        tube_points += tubes;
        tube_parts += usize::from(tubes > 0);
=======
    let outs = stops_by_hand::read(by_hand)?.outs;
    let converted = connections_convert::convert(&library, &shadow, settled.points, &outs, &keys, covers, out)?;
    connections_convert::write_list(&converted, &settled.report, out)?;
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    for part in &converted.parts {
>>>>>>> replace
<<<<<<< find
    );
    println!("{tube_points} tube points on {tube_parts} parts");
    Ok(())
=======
    );
    print_tubes(&converted);
    Ok(())
}

/// Says how many tube points were written, which placed by hand were left out (HND-1), and what the rules
/// for tubes do not cover (TUB-5).
fn print_tubes(converted: &connections_convert::Converted) {
    let (mut points, mut parts) = (0, 0);
    for part in &converted.parts {
        let Some(tubes) = &part.tubes else { continue };
        for [x, y, z] in &tubes.repeats_by_hand {
            eprintln!(
                "{}: the tube point placed by hand at {x} {y} {z} is left out: it repeats a tube point the part \
                 already has, so its entry can be removed",
                part.name
            );
        }
        points += tubes.points;
        parts += usize::from(tubes.points > 0);
    }
    let finds = &converted.finds;
    for name in &finds.new_files {
        eprintln!(
            "{name}: a file of p/ described as a stud tube that is on neither list of the converter's: no part \
             gets a tube point from it"
        );
    }
    for name in &finds.with_shadow_points {
        eprintln!(
            "{name}: the Shadow Library has come to give this tube file a point of its own: a part that uses it \
             gets that point and the tube point"
        );
    }
    for (part, copies) in &finds.coarse {
        eprintln!(
            "{part}: reaches {}, a tube file drawn coarser or finer, which gives no tube point",
            copies.join(", ")
        );
    }
    println!("{points} tube points on {parts} parts");
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test tube_finds`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/tube_finds.rs src/connections/convert.rs src/connections/inherit.rs src/connections/tubes.rs src/ldraw/library.rs src/main.rs .cspell/brick-part-data.txt
git commit -m "feat(connections): report what the rules for tubes do not cover"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 5: Say in the run report what became of the tubes, and whether any other point changed

**Implements:** TCK-3, TCK-4, TRL-5, TCK-1

**Test:** `cargo test --locked --test run_report --test other_points --test build`

**Files:**
- Modify: `src/checks/report.rs`, `src/main.rs`, `CONTRIBUTING.md`
- Test: `tests/run_report.rs`, `tests/other_points.rs`, `tests/build.rs`

**Interfaces:**
- Consumes: `connections.json` with each part's `tubes` and the list's `tube_finds` (Tasks 2 to 4); `tubes::{KIND, Finds}`; the release before as `build --previous` unpacks it; the archive and `lookup.json` of the build.
- Produces: `RunReport.tubes: Tubes`, with `points`, `parts`, `only_tubes`, `repeats`, `repeats_by_hand`, `dropped`, `finds` and `other_points`; `report::other_points(build, before) -> Result<OtherPoints>`, with `OtherPoints { parts, first }`; `Counts.archive_files` and `Counts.lookup_names`; the step of `CONTRIBUTING.md` that says what to read in the run report.

- [ ] **Step 1: Write the failing tests: the tubes' part of the run report, the two counts, and a part counted for a point that changed, moved, came or went**

```rust edit path=tests/build.rs
<<<<<<< find
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2 })
=======
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2, "archive_files": 18, "lookup_names": 4 })
    );
    assert!(stdout.contains("part-data-2.0.0.zip: 18 files, SHA-256 "), "{stdout}");
    assert!(stdout.contains("4 names in lookup.json\n"), "{stdout}");
    assert_eq!(
        report["tubes"]["other_points"],
        Value::Null,
        "no release before to set them against"
>>>>>>> replace
<<<<<<< find
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
=======
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
}

#[test]
fn counts_no_other_point_changed_in_a_release_built_again_from_the_same_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let first = build(dir.path(), "2.0.0");
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    // The build's folder holds every file its archive does, so it stands for the release unpacked.
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["build", "--sources", "sources", "--pins", "pins.json"])
        .args(["--version", "2.0.1", "--previous", "work/build"])
        .args(["--viewer", "viewer.js", "--work", "again", "--out", "next"])
        .current_dir(dir.path())
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let report = json(&dir.path().join("next/run-report.json"));
    assert_eq!(report["previous"], "2.0.0");
    assert_eq!(report["tubes"]["other_points"], json!({ "parts": 0, "first": [] }));
>>>>>>> replace
```

```rust path=tests/other_points.rs
//! TCK-4: the run report counts the parts whose points other than tube points are not those of the release
//! before, in content or in order, and names the first 50.

use std::path::Path;

use brick_part_data::checks::report::{OtherPoints, other_points};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests run no command and write no zip archive")]
mod common;
use common::write_files;

fn point(kind: &str, x: i32) -> Value {
    json!({ "type": kind, "position": [x, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} })
}

/// A release's folder, or a build's: its index, and the connection file of each part given points.
fn release(dir: &Path, parts: &[(&str, Option<Vec<Value>>)]) {
    let mut listed = Vec::new();
    for (name, points) in parts {
        let file = format!("connections/{name}.json");
        if let Some(points) = points {
            let text = json!({ "format_version": 2, "points": points }).to_string();
            write_files(dir, &[(&file, &text)]);
            listed.push(json!({ "name": name, "connections": { "file": file } }));
        } else {
            listed.push(json!({ "name": name, "missing": { "connections": "none" } }));
        }
    }
    let index = json!({ "format_version": 2, "version": "2.0.1", "parts": listed });
    write_files(dir, &[("index.json", &index.to_string())]);
}

#[test]
fn counts_a_part_whose_other_points_changed_moved_came_or_went() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    let (a, b) = (point("cyl", 0), point("cyl", 20));
    release(
        &before,
        &[
            ("changed", Some(vec![a.clone(), b.clone()])),
            ("lost", Some(vec![a.clone()])),
            ("moved", Some(vec![a.clone(), b.clone()])),
            ("neither", None),
            ("same", Some(vec![a.clone(), b.clone()])),
            ("tubes-gone", Some(vec![a.clone(), point("tube", 0)])),
        ],
    );
    release(
        &build,
        &[
            ("changed", Some(vec![a.clone(), point("cyl", 21)])),
            ("gained", Some(vec![point("tube", 0), a.clone()])),
            ("lost", None),
            ("moved", Some(vec![b.clone(), a.clone(), point("tube", 0)])),
            ("neither", None),
            // The same points in the same order, with tube points after them and among them.
            (
                "same",
                Some(vec![a.clone(), point("tube", 0), b.clone(), point("tube", 20)]),
            ),
            ("tubes-gone", Some(vec![a.clone()])),
            // A file gained with tube points only is the tubes' doing (GTH-8).
            ("tubes-only", Some(vec![point("tube", 0), point("tube", 20)])),
        ],
    );
    assert_eq!(
        other_points(&build, &before).unwrap(),
        OtherPoints {
            parts: 4,
            first: ["changed", "gained", "lost", "moved"].map(str::to_owned).to_vec(),
        }
    );
    assert_eq!(other_points(&build, &build).unwrap(), OtherPoints::default());
}

#[test]
fn names_the_first_fifty_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    let names: Vec<String> = (0..60).map(|n| format!("30{n:02}")).collect();
    let with: Vec<(&str, Option<Vec<Value>>)> = names
        .iter()
        .map(|name| (name.as_str(), Some(vec![point("cyl", 0)])))
        .collect();
    let without: Vec<(&str, Option<Vec<Value>>)> = names.iter().map(|name| (name.as_str(), None)).collect();
    release(&before, &with);
    release(&build, &without);
    let other = other_points(&build, &before).unwrap();
    assert_eq!(other.parts, 60);
    assert_eq!(other.first, names[..50]);
}

#[test]
fn fails_when_a_connection_file_an_index_names_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let (before, build) = (dir.path().join("before"), dir.path().join("build"));
    release(&before, &[("3001", Some(vec![point("cyl", 0)]))]);
    release(&build, &[("3001", Some(vec![point("cyl", 0)]))]);
    std::fs::remove_file(before.join("connections/3001.json")).unwrap();
    let error = format!("{:#}", other_points(&build, &before).unwrap_err());
    assert!(error.contains("before/connections/3001.json"), "{error}");
}
```

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3, PTP-4, CHK-12 to CHK-14: the run report gives the sources, the counts, every failed part,
//! what each check found against the release before, the largest files, how much the release grew,
//! and how the run went.

use std::path::{Path, PathBuf};
=======
//! RUN-3, PTP-4, CHK-12 to CHK-14, TCK-3, TRL-5: the run report gives the sources, the counts, every
//! failed part, what each check found against the release before, what became of the tubes, the largest
//! files, how much the release grew, and how the run went.

use std::path::{Path, PathBuf};
>>>>>>> replace
<<<<<<< find
use brick_part_data::checks::report::{
    self, Before, Failed, Largest, NewParts, OffPoint, Run, Sizes, peak_memory, processor,
=======
use brick_part_data::checks::report::{
    self, Before, Failed, Largest, NewParts, OffPoint, Run, Sizes, Tubes, peak_memory, processor,
>>>>>>> replace
<<<<<<< find
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{json, overlap, write_files};

fn pins() -> Value {
=======
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests run no command and unpack no archive")]
mod common;
use common::{Entry, json, overlap, write_files, write_zip};

fn pins() -> Value {
>>>>>>> replace
<<<<<<< find
/// big for a grid and given no connection points; 3003, obsolete, whose shape failed; with what every
/// step and check wrote, its lookup and its archive.
=======
/// big for a grid and given no connection points; 3003, obsolete, whose shape failed; with what every
/// step and check wrote, its lookup of 20 names and its archive of three files.
>>>>>>> replace
<<<<<<< find
        { "name": "3002" }, { "name": "3003" },
    ] });
=======
        { "name": "3002" }, { "name": "3003" },
    ], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } });
>>>>>>> replace
<<<<<<< find
    let catalog = json!({ "parts": [ { "number": "3001", "file": "3001" }, { "number": "x" } ] });
=======
    let catalog = json!({ "parts": [ { "number": "3001", "file": "3001" }, { "number": "x" } ] });
    let names: serde_json::Map<String, Value> = (0..20).map(|n| (format!("30{n:02}"), "scg".into())).collect();
>>>>>>> replace
<<<<<<< find
            ),
            ("lookup.json", &"{\"names\":{\"3001\":\"scg\"}}".repeat(10)),
            ("release/part-data-1.1.0.zip", "1234567"),
=======
            ),
            ("lookup.json", &json!({ "names": names }).to_string()),
            ("release/.keep", ""),
        ],
    );
    write_zip(
        &archive(dir),
        &[
            Entry::File("part-data-1.1.0/index.json", b"{}"),
            Entry::File("part-data-1.1.0/shapes/3001.glb", b"1234567890"),
            Entry::File("part-data-1.1.0/connections/3001.json", b"{}"),
>>>>>>> replace
<<<<<<< find
    let Sizes { raw, gzip, brotli } = growth.lookup;
    assert_eq!(raw, 240);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    assert_eq!(growth.archive_bytes, 7);
=======
    let Sizes { raw, gzip, brotli } = growth.lookup;
    assert_eq!(raw, 271);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    assert_eq!(
        growth.archive_bytes,
        std::fs::metadata(archive(dir.path())).unwrap().len()
    );
>>>>>>> replace
<<<<<<< find
#[test]
fn refuses_a_build_a_step_has_not_written_into() {
=======
#[test]
fn counts_the_files_of_the_archive_and_the_names_of_the_lookup() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!((report.counts.archive_files, report.counts.lookup_names), (3, 20));
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["counts"],
        json!({ "parts": 3, "shapes": 2, "connections": 1, "grids": 1, "archive_files": 3, "lookup_names": 20 })
    );
}

#[test]
fn reports_what_became_of_the_tubes() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let finds = json!({ "new_files": ["stud4f6n"], "with_shadow_points": ["stud4"],
                        "coarse": { "3003": ["8/stud4"] } });
    let connections = json!({ "by_hand": { "given": [], "stale": {}, "lost": {}, "unneeded": {} }, "parts": [
        { "name": "3001", "connections": { "points": 3 },
          "tubes": { "points": 2, "repeats": 1, "repeats_by_hand": [[0, 8, 0]], "dropped": 0 } },
        { "name": "3002", "connections": { "points": 4 }, "tubes": { "points": 4, "repeats": 2, "dropped": 1 } },
        { "name": "3003", "tubes": { "points": 0, "repeats": 0, "dropped": 2 } },
    ], "tube_finds": finds });
    write_files(dir.path(), &[("connections.json", &connections.to_string())]);
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
        written["tubes"],
        json!({ "points": 6, "parts": 2, "only_tubes": ["3002"], "repeats": 3, "repeats_by_hand": 1,
                "dropped": { "3002": 1, "3003": 2 }, "finds": finds, "other_points": null })
    );
}

#[test]
fn reports_no_tubes_of_a_build_that_has_none() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(report.tubes, Tubes::default());
    assert!(
        report.tubes.only_tubes.is_empty(),
        "a part with no tube point has not only tube points"
    );
}

#[test]
fn refuses_a_build_a_step_has_not_written_into() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test run_report --test other_points --test build`
Expected: FAIL: the tests do not compile. They find no `report::Tubes`, `report::OtherPoints` or `report::other_points`.

- [ ] **Step 3: Count the tubes from the list, set each part's other points beside the release before's, and count the archive's files and the lookup's names**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   joints whose stops moved, the ball joints under `uneven` and `small`, and the run's peak memory.
=======
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   joints whose stops moved, the ball joints under `uneven` and `small`, and the run's peak memory. Under
   `tubes`, read `finds`, what the build found that its rules for tubes do not cover, which the review page
   shows too; `dropped`, the tubes a part draws out of shape; and `other_points`, the parts whose points
   other than tube points are not those of the release before, in content or in order. In a release built
   from the same sources as the one before, `other_points.parts` is 0, and `changes.json` counts no joint
   added, removed or changed. `counts` gives the number of files in the archive and of names in
   `lookup.json`, for anyone who checks a release by them.
>>>>>>> replace
```

```rust edit path=src/checks/report.rs
<<<<<<< find
//! The run report: what a build made and what failed, what its checks found, set against the release
//! before, how much the release grew, and how the run went (RUN-3, CHK-14). It is attached to the
//! release beside the archive, not packed in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
=======
//! The run report: what a build made and what failed, what its checks found, set against the release
//! before, what became of the tubes, how much the release grew, and how the run went (RUN-3, CHK-14,
//! TCK-3, TCK-4, TRL-5). It is attached to the release beside the archive, not packed in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
>>>>>>> replace
<<<<<<< find
use serde::{Deserialize, Serialize};
=======
use serde::{Deserialize, Serialize};
use zip::ZipArchive;
>>>>>>> replace
<<<<<<< find
use crate::connections::convert::{self as connections, NO_POINTS};
=======
use crate::connections::convert::{self as connections, NO_POINTS};
use crate::connections::tubes;
>>>>>>> replace
<<<<<<< find
const BROTLI_BUFFER: usize = 4096;
=======
const BROTLI_BUFFER: usize = 4096;
/// How many of the parts whose other points changed the report names (TCK-4).
const OTHER_POINTS_NAMED: usize = 50;
>>>>>>> replace
<<<<<<< find
    pub by_hand: by_hand::Report,
=======
    pub by_hand: by_hand::Report,
    /// What became of the tubes (TCK-3).
    pub tubes: Tubes,
>>>>>>> replace
<<<<<<< find
    pub run: Run,
=======
    pub run: Run,
}

/// What became of the tubes: the tube points written, those left out and dropped, what the rules for
/// tubes do not cover, and whether any other point changed with them (TCK-3, TCK-4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Tubes {
    /// How many tube points were written.
    pub points: usize,
    /// On how many parts.
    pub parts: usize,
    /// The parts whose file holds only tube points (GTH-8).
    pub only_tubes: Vec<String>,
    /// How many tube points were left out for repeating one before them (GTH-6).
    pub repeats: usize,
    /// How many of those were placed by hand for the part they were left out of (HND-1).
    pub repeats_by_hand: usize,
    /// The tubes a reference took out of shape, and so dropped, by part (GTH-3).
    pub dropped: BTreeMap<String, usize>,
    /// What the rules for tubes do not cover (TUB-5).
    pub finds: tubes::Finds,
    /// The parts whose points other than tube points are not those of the release before; none when the
    /// build was given no release before (TCK-4).
    pub other_points: Option<OtherPoints>,
}

/// The parts whose points other than tube points are not those of the release before, in content or in
/// order (TCK-4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OtherPoints {
    /// How many parts.
    pub parts: usize,
    /// The first of them, by name.
    pub first: Vec<String>,
>>>>>>> replace
<<<<<<< find
    pub grids: usize,
=======
    pub grids: usize,
    /// How many files the archive holds (TRL-5).
    pub archive_files: usize,
    /// How many names the lookup holds (TRL-5).
    pub lookup_names: usize,
>>>>>>> replace
<<<<<<< find
}

#[derive(Deserialize)]
struct PartView {
=======
}

/// The parts of an index, this build's or an earlier release's.
#[derive(Deserialize)]
struct PartsView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
>>>>>>> replace
<<<<<<< find
}

/// What became of the points placed by hand, as the connections list gives it.
#[derive(Deserialize)]
struct ConnectionsView {
    by_hand: by_hand::Report,
}
=======
}

/// What became of the points placed by hand, and what the rules for tubes do not cover, as the
/// connections list gives them.
#[derive(Deserialize)]
struct ConnectionsView {
    by_hand: by_hand::Report,
    tube_finds: tubes::Finds,
}
>>>>>>> replace
<<<<<<< find
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let lookup = build.join(LOOKUP_FILE);
    let lookup = sizes(&fs::read(&lookup).with_context(|| format!("reading {}", lookup.display()))?)?;
    let archive_bytes = fs::metadata(archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
=======
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let list: ConnectionsView = read(&build.join(connections::LIST_FILE))?;
    let lookup_file = build.join(LOOKUP_FILE);
    let lookup = fs::read(&lookup_file).with_context(|| format!("reading {}", lookup_file.display()))?;
    let names: serde_json::Value =
        serde_json::from_slice(&lookup).with_context(|| format!("reading {}", lookup_file.display()))?;
    let lookup = sizes(&lookup)?;
    let archive_bytes = fs::metadata(archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
    let archive_files = File::open(archive)
        .map_err(anyhow::Error::from)
        .and_then(|file| Ok(ZipArchive::new(file)?.len()))
        .with_context(|| format!("reading {}", archive.display()))?;
>>>>>>> replace
<<<<<<< find
        },
        counts: Counts::default(),
=======
        },
        counts: Counts {
            archive_files,
            lookup_names: names["names"].as_object().map_or(0, serde_json::Map::len),
            ..Counts::default()
        },
>>>>>>> replace
<<<<<<< find
        updated_after_shadow: BTreeMap::new(),
        by_hand: read::<ConnectionsView>(&build.join(connections::LIST_FILE))?.by_hand,
=======
        updated_after_shadow: BTreeMap::new(),
        by_hand: list.by_hand,
        tubes: Tubes {
            finds: list.tube_finds,
            ..Tubes::default()
        },
>>>>>>> replace
<<<<<<< find
/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, the points off their parts and the parts
/// updated after the Shadow Library, and the parts KND-1 converts, by item, with connection points or
/// not.
=======
/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, the points off their parts, the parts updated
/// after the Shadow Library and what became of each part's tubes, and the parts KND-1 converts, by item,
/// with connection points or not.
>>>>>>> replace
<<<<<<< find
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
    }
=======
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
        count_tubes(&part, &mut report.tubes);
    }
>>>>>>> replace
<<<<<<< find
    Ok(())
=======
    Ok(())
}

/// Adds to `tubes` what the connections command listed of one part's tubes (TCK-3).
fn count_tubes(part: &serde_json::Value, tubes: &mut Tubes) {
    let listed = &part["tubes"];
    let count = |field: &str| {
        listed[field]
            .as_u64()
            .and_then(|count| usize::try_from(count).ok())
            .unwrap_or(0)
    };
    let points = count("points");
    tubes.points += points;
    tubes.parts += usize::from(points > 0);
    if points > 0 && part["connections"]["points"].as_u64() == listed["points"].as_u64() {
        tubes.only_tubes.push(name(part));
    }
    tubes.repeats += count("repeats");
    tubes.repeats_by_hand += listed["repeats_by_hand"].as_array().map_or(0, Vec::len);
    if count("dropped") > 0 {
        tubes.dropped.insert(name(part), count("dropped"));
    }
}

/// The parts whose points other than tube points are not those of the release before, whose unpacked
/// archive is in `before`: a part with a connection file in both whose other points differ in content or
/// in order, a part that lost its file, and a part that gained one holding a point that is no tube point.
/// It is reported and fails no build: a later release may change other points on purpose (TCK-4).
///
/// # Errors
///
/// Fails when an index, or a connection file one of them names, cannot be read.
pub fn other_points(build: &Path, before: &Path) -> Result<OtherPoints> {
    let (now, was) = (connection_files(build)?, connection_files(before)?);
    let names: BTreeSet<&String> = now.keys().chain(was.keys()).collect();
    let mut other = OtherPoints::default();
    for name in names {
        let differs = match (was.get(name), now.get(name)) {
            (Some(was), Some(now)) => not_tubes(&before.join(was))? != not_tubes(&build.join(now))?,
            (Some(_), None) => true,
            (None, Some(now)) => !not_tubes(&build.join(now))?.is_empty(),
            (None, None) => false,
        };
        if differs {
            other.parts += 1;
            if other.first.len() < OTHER_POINTS_NAMED {
                other.first.push(name.clone());
            }
        }
    }
    Ok(other)
}

/// The connection file of each part that has one, by the part's name, from the index in `folder`.
fn connection_files(folder: &Path) -> Result<BTreeMap<String, String>> {
    let index: PartsView = read(&folder.join(INDEX_FILE))?;
    Ok(index
        .parts
        .into_iter()
        .filter_map(|part| Some((part.name, part.connections?.file)))
        .collect())
}

/// The points of the connection file at `path` that are not tube points, in the order it holds them.
fn not_tubes(path: &Path) -> Result<Vec<serde_json::Value>> {
    let file: serde_json::Value = read(path)?;
    let points = file["points"].as_array().cloned().unwrap_or_default();
    Ok(points
        .into_iter()
        .filter(|point| point["type"] != tubes::KIND)
        .collect())
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    let archive = args.out.join(release::file_name(version));
    let report = run_report::build(&build, previous.as_ref(), Run::measure(started), &archive, before)?;
    run_report::write(&report, &args.out)?;
=======
    let archive = args.out.join(release::file_name(version));
    let report = write_report(args, &build, previous.as_ref(), Run::measure(started), &archive, before)?;
>>>>>>> replace
<<<<<<< find
        bail!("the build fails: {}", failures.join("; "));
    }
    Ok(())
}

fn overlap_check(build: &Path, models: &Path, pins_file: &Path, limits: &Path) -> Result<overlap::Report> {
=======
        bail!("the build fails: {}", failures.join("; "));
    }
    Ok(())
}

/// Writes the run report of the build in `build`, whose archive is at `archive`, beside the archive, with
/// the parts whose other points changed since the release before when the build was given one (RUN-3,
/// TCK-4).
fn write_report(
    args: &BuildArgs,
    build: &Path,
    previous: Option<&index::Previous>,
    run: Run,
    archive: &Path,
    before: Before,
) -> Result<run_report::RunReport> {
    let mut report = run_report::build(build, previous, run, archive, before)?;
    if let Some(folder) = &args.previous {
        report.tubes.other_points = Some(run_report::other_points(build, folder)?);
    }
    run_report::write(&report, &args.out)?;
    Ok(report)
}

fn overlap_check(build: &Path, models: &Path, pins_file: &Path, limits: &Path) -> Result<overlap::Report> {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test run_report --test other_points --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/run_report.rs tests/other_points.rs tests/build.rs src/checks/report.rs src/main.rs CONTRIBUTING.md
git commit -m "feat(checks): report the tubes and any other point that changed"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 6: Sample parts for their tube points

**Implements:** PGE-2, TCK-1

**Test:** `cargo test --locked --test sample --test run_report`

**Files:**
- Modify: `src/checks/sample.rs`
- Test: `tests/sample.rs`, `tests/run_report.rs`

**Interfaces:**
- Consumes: each part's `tubes` in `connections.json` (Task 2); the parts whose connection points are new or changed since the release before, as the sample already reads them; the sample's groups, each picked at random with the version as the seed.
- Produces: `sample::{TUBES, ONLY_TUBES}`, 20 and 10; `sample::why::{TUBES, ONLY_TUBES}`; `Candidates.tubes` and `Candidates.only_tubes`, filled by `sample::gather`.

- [ ] **Step 1: Write the failing tests: the two groups with their sizes, a part with both reasons, and a part whose points did not change left out**

```rust edit path=tests/run_report.rs
<<<<<<< find
    overlap::write(&report, dir).unwrap();
=======
    overlap::write(&report, dir).unwrap();
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
>>>>>>> replace
<<<<<<< find
        assert_eq!(gather().by_hand, ["3001"], "{changes}");
=======
        assert_eq!(gather().by_hand, ["3001"], "{changes}");
    }
}

#[test]
fn samples_parts_with_tube_points_when_their_points_are_new_or_changed() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let connections = json!({ "by_hand": { "given": [], "stale": {}, "lost": {}, "unneeded": {} }, "parts": [
        { "name": "3001", "connections": { "points": 3 }, "tubes": { "points": 2, "repeats": 0, "dropped": 0 } },
        { "name": "3002", "connections": { "points": 4 }, "tubes": { "points": 4, "repeats": 0, "dropped": 0 } },
        { "name": "3003", "tubes": { "points": 0, "repeats": 0, "dropped": 1 } },
        { "name": "3004", "connections": { "points": 1 } },
    ], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } });
    write_files(dir.path(), &[("connections.json", &connections.to_string())]);
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    let gather = || {
        let candidates = Candidates::gather(dir.path(), &report).unwrap();
        (candidates.tubes, candidates.only_tubes)
    };
    // Only 3001's grid changed, and 3003, which was added, has no tube point.
    assert_eq!(gather(), (vec![], vec![]));
    let points = json!({ "name": "3001", "outputs": ["connections"] });
    for (changes, tubes, only_tubes) in [
        // 3002's points did not change.
        (
            json!({ "previous": "1.0.0", "added": ["3003", "3004"], "changed": [points] }),
            vec!["3001"],
            vec![],
        ),
        (
            json!({ "previous": "1.0.0", "added": ["3002"], "changed": [points] }),
            vec!["3001", "3002"],
            vec!["3002"],
        ),
        // With no release before, every part's points are new.
        (
            json!({ "previous": null, "added": [], "changed": [] }),
            vec!["3001", "3002"],
            vec!["3002"],
        ),
    ] {
        write_files(dir.path(), &[("changes.json", &changes.to_string())]);
        let (with, only) = gather();
        assert_eq!((with, only), (names(&tubes), names(&only_tubes)), "{changes}");
>>>>>>> replace
```

```rust edit path=tests/sample.rs
<<<<<<< find
//! CHK-9, CHK-13 and CHK-15: the review sample holds every part on the reference lists and with a
//! stale reference, every one given new points by hand or whose points by hand are stale, 60 parts
//! at random, up to 40 whose shape changed, up to 20 of each of the run
//! report's lists and up to 10 converted by each of KND-1's items, picked the same way again for the
//! same version.

use brick_part_data::checks::sample::{CHANGED, CONVERTED, Candidates, LISTED, RANDOM, Sampled, pick, why};
use brick_part_data::tables::names::Item;
=======
//! CHK-9, CHK-13, CHK-15 and PGE-2: the review sample holds every part on the reference lists and with a
//! stale reference, every one given new points by hand or whose points by hand are stale, 60 parts
//! at random, up to 40 whose shape changed, up to 20 of each of the run
//! report's lists, up to 10 converted by each of KND-1's items, and up to 20 with new or changed tube
//! points and 10 with only those, picked the same way again for the same version.

use brick_part_data::checks::sample::{
    CHANGED, CONVERTED, Candidates, LISTED, ONLY_TUBES, RANDOM, Sampled, TUBES, pick, why,
};
use brick_part_data::tables::names::Item;
>>>>>>> replace
<<<<<<< find
        .into(),
=======
        .into(),
        tubes: names("b", 50),
        only_tubes: names("a", 50),
>>>>>>> replace
<<<<<<< find
    }
    assert_eq!(sample.len(), 3 + 3 * 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED);
=======
    }
    assert_eq!((TUBES, ONLY_TUBES), (20, 10));
    let tubes = with(&sample, why::TUBES);
    assert_eq!(tubes.len(), TUBES);
    assert!(tubes.iter().all(|name| name.starts_with('b')), "{tubes:?}");
    let only = with(&sample, why::ONLY_TUBES);
    assert_eq!(only.len(), ONLY_TUBES);
    assert!(only.iter().all(|name| name.starts_with('a')), "{only:?}");
    assert_eq!(
        sample.len(),
        3 + 3 * 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED + TUBES + ONLY_TUBES
    );
>>>>>>> replace
<<<<<<< find
        with(&pick("1.2.1", &candidates), why::RANDOM)
=======
        with(&pick("1.2.1", &candidates), why::RANDOM)
    );
    for reason in [why::TUBES, why::ONLY_TUBES] {
        assert_ne!(
            with(&pick("1.2.0", &candidates), reason),
            with(&pick("1.2.1", &candidates), reason),
            "{reason}"
        );
    }
}

#[test]
fn gives_a_part_with_only_tube_points_both_reasons_when_both_groups_pick_it() {
    let candidates = Candidates {
        tubes: vec!["3022".to_owned(), "4070".to_owned()],
        only_tubes: vec!["4070".to_owned()],
        ..Candidates::default()
    };
    assert_eq!(
        pick("2.0.2", &candidates),
        [
            Sampled {
                name: "3022".to_owned(),
                why: vec![why::TUBES.to_owned()],
            },
            Sampled {
                name: "4070".to_owned(),
                why: vec![why::TUBES.to_owned(), why::ONLY_TUBES.to_owned()],
            },
        ]
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test sample --test run_report`
Expected: FAIL: `tests/sample.rs` does not compile. `Candidates` has no `tubes` or `only_tubes`, and `sample` and `sample::why` no `TUBES` or `ONLY_TUBES`.

- [ ] **Step 3: Gather the parts with tube points that are new or changed, and pick the two groups**

```rust edit path=src/checks/sample.rs
<<<<<<< find
//! to 10 each, at random, of the obsolete parts, the helper files a rename leads to and the printed
//! parts with no plain part (CHK-15). The release version seeds every random pick, so a build picks
//! the same parts again.
=======
//! to 10 each, at random, of the obsolete parts, the helper files a rename leads to and the printed
//! parts with no plain part (CHK-15); and, at random, up to 20 of the parts with a tube point whose
//! connection points are new or changed since the release before, and up to 10 of those whose file holds
//! only tube points (PGE-2). The release version seeds every random pick, so a build picks the same parts
//! again.
>>>>>>> replace
<<<<<<< find
use crate::checks::report::RunReport;
=======
use crate::checks::report::RunReport;
use crate::connections::convert::LIST_FILE as CONNECTIONS_FILE;
>>>>>>> replace
<<<<<<< find
pub const CONVERTED: usize = 10;
=======
pub const CONVERTED: usize = 10;
/// How many of the parts with a tube point whose connection points are new or changed are picked, at most
/// (PGE-2).
pub const TUBES: usize = 20;
/// How many of the parts with only tube points, new or changed, are picked, at most (PGE-2).
pub const ONLY_TUBES: usize = 10;
>>>>>>> replace
<<<<<<< find
    pub const PRINTED_ONLY: &str = "a printed part with no plain part";
=======
    pub const PRINTED_ONLY: &str = "a printed part with no plain part";
    /// The part has a tube point, and its connection points are new or changed since the release before
    /// (PGE-2).
    pub const TUBES: &str = "it has tube points, and its connection points are new or changed";
    /// The part's file holds only tube points, and is new or changed since the release before (PGE-2).
    pub const ONLY_TUBES: &str = "its only connection points are tube points, new or changed";
>>>>>>> replace
<<<<<<< find
    pub converted: BTreeMap<Item, Vec<String>>,
=======
    pub converted: BTreeMap<Item, Vec<String>>,
    /// The parts with a tube point whose connection points are new or changed since the release before.
    pub tubes: Vec<String>,
    /// Those of them whose file holds only tube points.
    pub only_tubes: Vec<String>,
>>>>>>> replace
<<<<<<< find
}

impl Candidates {
    /// The candidates of the build in `build`, whose run report is `report`: the parts with a shape
    /// from its index, the changed shapes from its change list, the parts KND-1 converts from its
    /// shapes list, and the rest from the run report.
    ///
    /// # Errors
    ///
    /// Fails when the index, the change list or the shapes list is missing or does not read.
    pub fn gather(build: &Path, report: &RunReport) -> Result<Self> {
=======
}

/// The connections list as the sample reads it: each part, and how many tube points its file holds.
#[derive(Deserialize)]
struct ConnectionsView {
    parts: Vec<TubesView>,
}

#[derive(Deserialize)]
struct TubesView {
    name: String,
    tubes: Option<TubePointsView>,
}

#[derive(Deserialize)]
struct TubePointsView {
    points: usize,
}

impl Candidates {
    /// The candidates of the build in `build`, whose run report is `report`: the parts with a shape
    /// from its index, the changed shapes from its change list, the parts KND-1 converts from its
    /// shapes list, the parts with a tube point from its connections list, and the rest from the run
    /// report.
    ///
    /// # Errors
    ///
    /// Fails when the index, the change list, the shapes list or the connections list is missing or does
    /// not read.
    pub fn gather(build: &Path, report: &RunReport) -> Result<Self> {
>>>>>>> replace
<<<<<<< find
        let shapes: ShapesView = read(&build.join(LIST_FILE))?;
=======
        let shapes: ShapesView = read(&build.join(LIST_FILE))?;
        let connections: ConnectionsView = read(&build.join(CONNECTIONS_FILE))?;
>>>>>>> replace
<<<<<<< find
            .collect();
        let by_hand = report
=======
            .collect();
        let is_new = |part: &str| changes.previous.is_none() || new_points.contains(part);
        let by_hand = report
>>>>>>> replace
<<<<<<< find
            .iter()
            .filter(|part| changes.previous.is_none() || new_points.contains(part.as_str()))
=======
            .iter()
            .filter(|part| is_new(part))
            .cloned()
            .collect();
        let tubes = connections
            .parts
            .into_iter()
            .filter(|part| part.tubes.as_ref().is_some_and(|tubes| tubes.points > 0) && is_new(&part.name))
            .map(|part| part.name)
            .collect();
        let only_tubes = report
            .tubes
            .only_tubes
            .iter()
            .filter(|part| is_new(part))
>>>>>>> replace
<<<<<<< find
            converted,
=======
            converted,
            tubes,
            only_tubes,
>>>>>>> replace
<<<<<<< find
    let converted = |item| candidates.converted.get(&item).map_or(&[][..], Vec::as_slice);
    let groups: [(&str, &[String], Option<usize>); 13] = [
=======
    let converted = |item| candidates.converted.get(&item).map_or(&[][..], Vec::as_slice);
    let groups: [(&str, &[String], Option<usize>); 15] = [
>>>>>>> replace
<<<<<<< find
        (why::PRINTED_ONLY, converted(Item::PrintedOnly), Some(CONVERTED)),
=======
        (why::PRINTED_ONLY, converted(Item::PrintedOnly), Some(CONVERTED)),
        (why::TUBES, &candidates.tubes, Some(TUBES)),
        (why::ONLY_TUBES, &candidates.only_tubes, Some(ONLY_TUBES)),
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test sample --test run_report`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/sample.rs tests/run_report.rs src/checks/sample.rs
git commit -m "feat(checks): sample parts for their tube points"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 7: Remake a reference's points as a build writes them

**Implements:** TCK-2, TRL-6, TCK-1

**Test:** `cargo test --locked --test references`

**Files:**
- Modify: `src/references/check.rs`, `references/README.md`
- Test: `tests/references.rs`

**Interfaces:**
- Consumes: `convert::arrange` (Task 2); `Inheritance::points`; `references::check::remake` and the comparison of a build's points with a reference's (CHK-5).
- Produces: `references remake`, which writes a part's points as a build writes them into its file: its tube points after the others, each tube once; `references/README.md`, which says so and where the tube points come from.

- [ ] **Step 1: Write the failing tests: a reference remade with its tube points, and a build that fails when one is changed, lost or added**

```rust edit path=tests/references.rs
<<<<<<< find
//! CHK-2, CHK-2a, CHK-5 and CHK-6: the references command compares a build with its references and
//! fails only on a part that differs from a reference that is not stale, or on a wrong placement; it
//! remakes a reference from what the converter makes of the part now.

use std::fs;
=======
//! CHK-2, CHK-2a, CHK-5, CHK-6 and TCK-2: the references command compares a build with its references
//! and fails only on a part that differs from a reference that is not stale, or on a wrong placement; it
//! remakes a reference from what the converter makes of the part now, tube points included.

use std::fs;
>>>>>>> replace
<<<<<<< find
}

#[test]
fn a_placement_that_does_not_come_out_as_written_fails_the_build() {
=======
}

/// Sources whose brick draws one tube twice, the second time turned about its own line; a build; and
/// references remade from it.
fn ready_with_a_tube(dir: &Path) {
    sources(dir);
    let brick = dir.join("ldraw/parts/3003.dat");
    let tubes = "1 16 0 4 0 1 0 0 0 -5 0 0 0 1 stud4.dat\n1 16 0 4 0 0 0 1 0 -5 0 -1 0 0 stud4.dat\n";
    fs::write(&brick, fs::read_to_string(&brick).unwrap() + tubes).unwrap();
    write_files(dir, &[("ldraw/p/stud4.dat", "0 Stud Tube Open\n")]);
    build(dir);
    let output = run(dir, &["references", "remake", "--part", "3003"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn remakes_a_parts_points_as_a_build_writes_them_with_its_tube_points() {
    let dir = tempfile::tempdir().unwrap();
    ready_with_a_tube(dir.path());
    let reference = json(&dir.path().join("references/points/3003.json"));
    assert_eq!(reference.get("types"), None, "it covers every type of point");
    assert_eq!(reference["ldraw"].as_object().unwrap().len(), 3);
    let written = json(&dir.path().join("out/connections/3003.json"));
    assert_eq!(reference["points"], written["points"]);
    let points = reference["points"].as_array().unwrap();
    let kinds: Vec<&str> = points.iter().map(|point| point["type"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["cyl", "cyl", "cyl", "cyl", "tube"],
        "the tube drawn twice is one point"
    );
    assert_eq!(
        points[4],
        serde_json::json!({ "type": "tube", "position": [0.0, 24.0, 0.0],
                            "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
    );
    let (output, report) = check(dir.path());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(report["points"][0].get("problem"), None);
}

#[test]
fn a_tube_point_changed_lost_or_added_fails_the_build() {
    let dir = tempfile::tempdir().unwrap();
    ready_with_a_tube(dir.path());
    let path = dir.path().join("references/points/3003.json");
    let reference = json(&path);
    let tube = reference["points"][4].clone();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut changed = reference.clone();
        change(&mut changed);
        fs::write(&path, changed.to_string()).unwrap();
        let (output, report) = check(dir.path());
        assert!(!output.status.success());
        report["points"][0]["problem"].as_str().unwrap().to_owned()
    };
    // The reference has the tube as long as a plate's; it has none; it has one the build does not.
    assert_eq!(
        with(&|changed| changed["points"][4]["orientation"][4] = 1.0.into()),
        "CHK-5: 1 reference points have no converted point, 1 converted points are not in the reference"
    );
    assert_eq!(
        with(&|changed| drop(changed["points"].as_array_mut().unwrap().pop())),
        "CHK-5: 0 reference points have no converted point, 1 converted points are not in the reference"
    );
    assert_eq!(
        with(&|changed| {
            let mut second = tube.clone();
            second["position"][0] = 20.0.into();
            changed["points"].as_array_mut().unwrap().push(second);
        }),
        "CHK-5: 1 reference points have no converted point, 0 converted points are not in the reference"
    );
}

#[test]
fn a_placement_that_does_not_come_out_as_written_fails_the_build() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test references`
Expected: FAIL: `remakes_a_parts_points_as_a_build_writes_them_with_its_tube_points` finds the remade points other than a build writes them, and `a_tube_point_changed_lost_or_added_fails_the_build` gets a different count of converted points that are not in the reference.

- [ ] **Step 3: Remake a part's points through `arrange`, and say in the references' readme where tube points come from**

```markdown edit path=references/README.md
<<<<<<< find
  files hold them. A build's points for the part must match them (CHK-5). `types`, when present,
  names the kinds of point the file covers; points of other kinds are not compared.
=======
  files hold them. A build's points for the part must match them (CHK-5). `types`, when present,
  names the kinds of point the file covers; points of other kinds are not compared. A file that
  names none covers every kind, tube points among them: a point of type `tube` stands at the mouth
  of an open tube under the part, and brick-part-data works it out from the part's LDraw files,
  since the Shadow Library leaves tubes out.
>>>>>>> replace
<<<<<<< find
A remade reference says `made_by` the converter at its commit. The run report gives the share of
shape references the Python converter still made.
=======
A remade reference says `made_by` the converter at its commit. The run report gives the share of
shape references the Python converter still made. A file remade in `points/` holds the part's
points as a build writes them, less any placed by hand: the Shadow Library's points, then the tube
points, each tube once. It names no `types`, so it covers every kind.
>>>>>>> replace
<<<<<<< find
https://github.com/RolandMelkert/LDCadShadowLibrary, under CC BY-SA 4.0, placed by the LDraw files
of the part. `placements.json` is this repository's, under its MIT license.
=======
https://github.com/RolandMelkert/LDCadShadowLibrary, under CC BY-SA 4.0, placed by the LDraw files
of the part. A tube point in them is worked out from the LDraw library's files alone, and is offered
under CC BY-SA 4.0 with the rest of its file. `placements.json` is this repository's, under its MIT
license.
>>>>>>> replace
```

```rust edit path=src/references/check.rs
<<<<<<< find
//! compared, but its failure does not fail the build (CHK-2a). Also remaking a reference from the
//! converter's own output, once the owner has looked at the part.
=======
//! compared, but its failure does not fail the build (CHK-2a). Also remaking a reference from the
//! converter's own output, once the owner has looked at the part: its points as a build writes them,
//! tube points included (TCK-2).
>>>>>>> replace
<<<<<<< find
use serde::{Deserialize, Serialize};

use crate::connections::convert::{CONNECTIONS_FOLDER, Written, unique};
use crate::connections::inherit::Inheritance;
=======
use serde::{Deserialize, Serialize};

use crate::connections::convert::{CONNECTIONS_FOLDER, Written, arrange};
use crate::connections::inherit::Inheritance;
>>>>>>> replace
<<<<<<< find
/// now: its resolved triangles and its connection points, with the checksums of the files they come
/// from (CHK-2a). Returns which it remade.
=======
/// now: its resolved triangles and its connection points, with the checksums of the files they come
/// from (CHK-2a). The points are those a build writes into the part's file, less any placed by hand: its
/// tube points follow the others, each tube once (TCK-2). Returns which it remade.
>>>>>>> replace
<<<<<<< find
    if points {
        let points = unique(&Inheritance::new(library, shadow).points(&key)?);
=======
    if points {
        let points = arrange(&Inheritance::new(library, shadow).points(&key)?).points;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test references`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/references.rs src/references/check.rs references/README.md
git commit -m "feat(references): remake a part's points with its tube points"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 8: Hold the tube points of four parts by reference

**Implements:** TCK-2, TCK-1

**Test:** `cargo test --locked --test reference_facts`

**Files:**
- Create, by command: `references/points/3022.json`, `references/points/3020.json`, `references/points/3001.json`, `references/points/30565.json`
- Test: `tests/reference_facts.rs`

**Interfaces:**
- Consumes: `references remake` as Task 7 left it, built from the committed work of Tasks 1 to 7; the LDraw library and the Shadow Library that `sources/pins.json` names; `references/README.md`, which says how a part is added to a list.
- Produces: four files in `references/points/`, each holding every point of its part, tube points among them, with no `types`, so the build fails when one is changed, lost or added (CHK-5).

- [ ] **Step 1: Build the converter from the committed work, before anything of this task is written**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
git status --porcelain
cargo build --release --locked
cp target/release/brick-part-data <scratch>/converter
```
Expected: `git status` prints nothing, so the converter names its commit with no uncommitted changes; the build passes.

- [ ] **Step 2: Write the failing tests: the four parts' tube points, after their other points, and the three older references left as they are**

```rust edit path=tests/reference_facts.rs
<<<<<<< find
//! CHK-2, CHK-5 and CHK-6: the committed references hold what the checks need. At least 50 shape
//! references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; and the demo's placements.

use std::path::{Path, PathBuf};
=======
//! CHK-2, CHK-5, CHK-6 and TCK-2: the committed references hold what the checks need. At least 50 shape
//! references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; the tube points of four parts; and the demo's
//! placements.

use std::path::{Path, PathBuf};
>>>>>>> replace
<<<<<<< find
}

#[test]
fn the_placements_are_the_demos() {
=======
}

/// A reference's tube points, each as its position and its orientation, sorted.
fn tubes(reference: &PointsReference) -> Vec<([f64; 3], [f64; 9])> {
    let mut tubes: Vec<([f64; 3], [f64; 9])> = reference
        .points
        .iter()
        .filter(|point| point.kind == "tube")
        .map(|point| (point.position, point.orientation))
        .collect();
    tubes.sort_by(|a, b| a.partial_cmp(b).expect("no position or direction is not a number"));
    tubes
}

#[test]
fn four_parts_have_their_tube_points_after_their_other_points() {
    const PLATE: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    const BRICK: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0];
    let at = |positions: &[[f64; 3]], orientation: [f64; 9]| -> Vec<([f64; 3], [f64; 9])> {
        positions.iter().map(|position| (*position, orientation)).collect()
    };
    for (part, expected) in [
        ("3022", at(&[[0.0, 8.0, 0.0]], PLATE)),
        (
            "3020",
            at(&[[-20.0, 8.0, 0.0], [0.0, 8.0, 0.0], [20.0, 8.0, 0.0]], PLATE),
        ),
        (
            "3001",
            at(&[[-20.0, 24.0, 0.0], [0.0, 24.0, 0.0], [20.0, 24.0, 0.0]], BRICK),
        ),
        (
            "30565",
            at(
                &[
                    [-20.0, 8.0, -20.0],
                    [-20.0, 8.0, 0.0],
                    [-20.0, 8.0, 20.0],
                    [0.0, 8.0, 0.0],
                    [0.0, 8.0, 20.0],
                    [20.0, 8.0, 20.0],
                ],
                PLATE,
            ),
        ),
    ] {
        let reference = points(part);
        assert_eq!(reference.types, None, "{part}: it covers every type of point");
        assert!(
            reference.made_by.starts_with("the converter at "),
            "{part}: {}",
            reference.made_by
        );
        assert_eq!(tubes(&reference), expected, "{part}");
        let first = reference.points.iter().position(|point| point.kind == "tube").unwrap();
        assert!(first > 0, "{part} has other points too");
        assert!(
            reference.points[first..].iter().all(|point| point.kind == "tube"),
            "{part}: its tube points come last"
        );
        for tube in &reference.points[first..] {
            assert!(tube.values.is_empty() && !tube.added, "{part}: {tube:?}");
        }
    }
}

#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
    for part in ["2780", "3003", "3701"] {
        assert_eq!(points(part).types, Some(vec!["cyl".to_owned()]), "{part}");
    }
}

#[test]
fn the_placements_are_the_demos() {
>>>>>>> replace
```

- [ ] **Step 3: Run the tests to see them fail**

Run: `cargo test --locked --test reference_facts`
Expected: FAIL: `four_parts_have_their_tube_points_after_their_other_points` finds no reference for `3022`. `the_three_older_point_references_cover_cyl_points_alone` passes: it holds what is there.

- [ ] **Step 4: Make the four files with the converter of Step 1**

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --pattern shadow-library.zip --dir <scratch>
sha256sum <scratch>/complete.zip <scratch>/shadow-library.zip
<scratch>/converter sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
<scratch>/converter sources unpack --archive <scratch>/shadow-library.zip --dest <scratch>/shadow
mkdir -p <scratch>/remade/points
for part in 3022 3020 3001 30565; do echo '{}' > <scratch>/remade/points/$part.json; done
<scratch>/converter references remake --ldraw <scratch>/library/ldraw \
  --shadow <scratch>/shadow/LDCadShadowLibrary-9b1131fb1991f8c0bfc072325e4e12f6271aba35 \
  --references <scratch>/remade --part 3022 --part 3020 --part 3001 --part 30565
cp <scratch>/remade/points/3022.json <scratch>/remade/points/3020.json <scratch>/remade/points/3001.json \
  <scratch>/remade/points/30565.json references/points/
git status --short references
```
Expected: the archives' SHA-256 are `5aa29ab0e89f8956922eb3ccee8bdc98b99c1b51f2766ca3419315b9ad210241` and `eb62298a8f6aaff1d2ca143807d588f3477b3e83f886c8581afe960995be663a`, as `sources/pins.json` has them; the command prints `3022: remade its connection points` and the same for `3020`, `3001` and `30565`; and `git status` lists the four new files of `references/points/` and nothing else under `references/`. Each file's `made_by` is `the converter at ` and the commit of Step 1, with nothing after it. The files hold 10, 19, 19 and 28 points, of which 1, 3, 3 and 6 are tube points. Record the four files as an amendment: "written by the command this task names".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test reference_facts`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/reference_facts.rs references/points/3022.json references/points/3020.json references/points/3001.json references/points/30565.json
git commit -m "feat(references): hold the tube points of four parts by reference"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 9: Say in the release's readme and credits what a tube point is

**Implements:** TRL-2, TRL-3, TRL-6

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`, `README.md`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: the release's readme and credits as `src/package/credits.rs` writes them; the numbers of the spec (575 tubes at a socket's mouth, 4 LDU for a plate's tube and 20 for a brick's).
- Produces: the readme's section "Tubes" and its line on `connections/<part>.json`; the credits' sentence and the license list's on tube points; the paragraph on tube points where `README.md` describes the `connections` command.

- [ ] **Step 1: Write the failing tests: the readme's part on tubes, its line on a connection file, and the credits' sentence**

```rust edit path=tests/credits.rs
<<<<<<< find
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
=======
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
        "The tube points in `connections/` are worked out from the LDraw library's files, whose authors are named below, and are offered under CC BY-SA 4.0 with the rest of the folder.",
>>>>>>> replace
<<<<<<< find
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}
=======
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}

#[test]
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
    let readme = credits::readme(Version::parse("2.0.2").unwrap());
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
        "The tubes of a part are its tube points. Some 575 of them stand where the part also has an ordinary socket\nat the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes\nwithout being asked. A reader should take such a pair as one place, the socket's.",
        // A tube drawn another way.
        "A tube a part draws without one of those files may be missing.",
        // The order.
        "In a part's file the tube points follow the Shadow Library's points and those placed by hand, so adding them\nmoved no point",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    let (tubes, grids) = (
        readme.find("## Tubes").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
    assert!(readme.find("## Balls").unwrap() < tubes && tubes < grids);
}
>>>>>>> replace
<<<<<<< find
        "- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.",
        "A point with\n  `added` set to `true` was placed by hand by brick-part-data, where the LDCad Shadow Library has none",
=======
        "- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.",
        "A point with\n  `added` set to `true` was placed by hand by brick-part-data, whatever its type; a point of type `tube`\n  without it was worked out by brick-part-data from the LDraw files (see below); every other point is the\n  LDCad Shadow Library's.",
        "The tube points are worked out from the LDraw library's files, and are offered under that license with\n  the rest of the folder.",
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test credits`
Expected: FAIL: the readme has no section "Tubes", and the credits have no sentence on tube points.

- [ ] **Step 3: Write the part on tubes, and say whose each point is and under which license**

```markdown edit path=README.md
<<<<<<< find
came from, gathers their connection points from the LDCad Shadow Library and the few placed by hand in
`by-hand/`, fills each shape into a
=======
came from, gathers their connection points from the LDCad Shadow Library and the few placed by hand in
`by-hand/`, adds a point of its own at each open tube under a part, fills each shape into a
>>>>>>> replace
<<<<<<< find
gets the way its stem leaves it, or it opens, as `out`, worked out from the part's shape.
=======
gets the way its stem leaves it, or it opens, as `out`, worked out from the part's shape.

A part also gets a point of type `tube` at each open tube it draws with one of LDraw's tube files,
`stud4.dat` and the like. `tube` is this project's own type: the Shadow Library leaves tubes out on
purpose, since a reader that took them all the time would snap parts half a stud off, so the points are
worked out from the LDraw files alone. A tube point's `position` is the tube's mouth, a stud enters along
minus Y of its `orientation`, whose length times 4 LDU is the tube's length, and its `values` are empty. It
is written also where the part has an ordinary socket at the same mouth, and it does not promise that the
tube is empty. A tube a part draws without one of the tube files has none, unless one is placed for it in
`by-hand/`. In a part's file the tube points follow its other points, each tube once, so no other point
moves. `<folder>/connections.json` says for each part how many tube points its file holds, how many were
left out as repeats, and how many a reference took out of shape; and, under `tube_finds`, what the command
found that its rules for tubes do not cover: a file of `p/` described as a stud tube that is on neither of
its lists, a tube file the Shadow Library has come to give a point, and a part that reaches a tube file's
coarser copy. It prints those too, and none fails it. A release's `README.md` says how a reader takes a
tube point.
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
//! license, which license covers which file or folder, every author of every LDraw file used, and the
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2).
=======
//! license, which license covers which file or folder, every author of every LDraw file used, and the
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2); and what a reader needs to know of tube points (TRL-2,
//! TRL-3).
>>>>>>> replace
<<<<<<< find
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points \
         brick-part-data placed there by hand included, and `joints/`, which is worked out from them.",
=======
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points \
         brick-part-data placed there by hand included, and `joints/`, which is worked out from them. The \
         tube points in `connections/` are worked out from the LDraw library's files, whose authors are named \
         below, and are offered under CC BY-SA 4.0 with the rest of the folder.",
>>>>>>> replace
<<<<<<< find
ranges, and of what the stops cover and come from, holds for a ball too.";

/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, and what a suspect grid is, with the threshold this release used
/// (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6).
#[must_use]
=======
ranges, and of what the stops cover and come from, holds for a ball too.";

/// The readme's part on tubes: what a tube point is, how a reader takes one, and what it does not promise
/// (TRL-2).
const TUBES: &str = "\
## Tubes

Under a plate or a brick two studs wide or more stand round tubes, which hold the studs of the part below
between them. A stud also fits inside a tube, half a stud off the studs' own grid. A connection point of type
`tube` marks one:

- `position` is the tube's mouth, the middle of its open end.
- A stud enters along minus Y of the `orientation`: the matrix's second column, turned round, points
  from the mouth into the tube. A reader makes that direction one unit long.
- The length of that column, times 4 LDU, is the length of the tube as its tube file draws it: 4 for a
  plate's and 20 for a brick's, and less than a stud's 4 for a few. A tube under a sloped ceiling is longer
  than that on its high side.
- `values` is empty.

`tube` is this project's own type. The LDCad Shadow Library leaves tubes out on purpose: a reader that took
them all the time would snap parts half a stud off. So a reader should take a tube point only when the
person asks for it. A stud seated in a tube is a join like any other.

A tube point does not promise that the tube is empty or that a real stud fits: another piece of an assembly
may sit in it, and the part's solid grid shows that.

The tubes of a part are its tube points. Some 575 of them stand where the part also has an ordinary socket
at the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes
without being asked. A reader should take such a pair as one place, the socket's.

brick-part-data works the tube points out from the LDraw files: a part has one at each tube it draws with one
of LDraw's tube files, `stud4.dat` and the like. A tube a part draws without one of those files may be missing.

In a part's file the tube points follow the Shadow Library's points and those placed by hand, so adding them
moved no point, and `points` in `joints/joints.json` name the points they did. The first release with tube
points lists every part that has one as having changed connection points.";

/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, what a tube point is, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2).
#[must_use]
>>>>>>> replace
<<<<<<< find
- `connections/<part>.json`: each part's connection points, in the part's coordinates. A point with
  `added` set to `true` was placed by hand by brick-part-data, where the LDCad Shadow Library has none;
  every other point is the Shadow Library's. `out` and `up` say which way a ball or a socket points (see
  below).
=======
- `connections/<part>.json`: each part's connection points, in the part's coordinates. A point with
  `added` set to `true` was placed by hand by brick-part-data, whatever its type; a point of type `tube`
  without it was worked out by brick-part-data from the LDraw files (see below); every other point is the
  LDCad Shadow Library's. `out` and `up` say which way a ball or a socket points (see below).
>>>>>>> replace
<<<<<<< find
{BALLS}

## Suspect grids
=======
{BALLS}

{TUBES}

## Suspect grids
>>>>>>> replace
<<<<<<< find
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
=======
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
  The tube points are worked out from the LDraw library's files, and are offered under that license with
  the rest of the folder.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests/credits.rs src/package/credits.rs README.md
git commit -m "feat(package): say in the readme and the credits what a tube point is"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 10: Draw tube points in their own color, and say what the build found, on the review page

**Implements:** PGE-1, PGE-5, TUB-5

**Test:** `npm run viewer:test && cargo test --locked --test review`

**Files:**
- Create: `review/points.ts`, `review/finds.ts`, `review/types/tube-finds.type.ts`
- Modify: `review/viewer.ts`, `review/types/data.type.ts`, `src/checks/review.rs`
- Test: `review/points.test.ts`, `review/finds.test.ts`, `tests/review.rs`

**Interfaces:**
- Consumes: `tube_finds` in `connections.json` and `tubes::Finds` (Task 4); `convert::LIST_FILE`; `Point` (`review/types/point.type.ts`); the viewer's `markers`, `show`, `text` and `assetList`.
- Produces: `pointColor(point): number` and `pointsNote(points): string` in `review/points.ts`; `findLines(finds): string[]` in `review/finds.ts`; `TubeFinds` in `review/types/tube-finds.type.ts`; `tube_finds` in the page's data, which `review::write` reads from the build's `connections.json`; the finds listed above the first heading of the page's list.

- [ ] **Step 1: Write the failing tests: a point's color, the line on a part's points, a line for each find, and the finds in the page's data**

```ts path=review/finds.test.ts
// TUB-5: the review page says, above its list, what the build found that its rules for tubes do not cover.

import assert from "node:assert/strict";
import { test } from "node:test";

import { findLines } from "./finds.ts";

test("says nothing of a build that found nothing", () => {
  assert.deepEqual(findLines({ new_files: [], with_shadow_points: [], coarse: {} }), []);
});

test("says each find in a line of its own, by kind", () => {
  const lines = findLines({
    new_files: ["stud30", "stud4f6n"],
    with_shadow_points: ["stud4"],
    coarse: { "3003": ["48/stud4", "8/stud4a"], "3005": ["8/stud4"] },
  });
  const fresh = "a file of p/ described as a stud tube that is on neither list of the converter's.";
  assert.deepEqual(lines, [
    `stud30: ${fresh} No part gets a tube point from it.`,
    `stud4f6n: ${fresh} No part gets a tube point from it.`,
    "stud4: the Shadow Library has come to give this tube file a point of its own. " +
      "A part that uses it gets that point and the tube point.",
    "3003: reaches 48/stud4, 8/stud4a, a tube file drawn coarser or finer, which gives no tube point.",
    "3005: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point.",
  ]);
});
```

```ts path=review/points.test.ts
// PGE-1: a tube point is drawn in a color of its own, apart from the three a point has by its gender, and
// the page says of a part with tube points how many it has and which color they are.

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Point } from "./types/point.type.ts";

import { pointColor, pointsNote } from "./points.ts";

/** A connection point with only what the page reads to color it. */
function point(type: string, values: Record<string, string> = {}): Point {
  return { type, position: [0, 8, 0], orientation: [1, 0, 0, 0, 1, 0, 0, 0, 1], values };
}

test("draws a point in the color of its gender, or of none", () => {
  assert.equal(pointColor(point("cyl", { gender: "M" })), 0xd01012);
  assert.equal(pointColor(point("cyl", { gender: "F" })), 0x1060d0);
  assert.equal(pointColor(point("fgr", { genderofs: "M" })), 0x10a040);
  assert.equal(pointColor(point("cyl", { gender: "X" })), 0x10a040);
});

test("draws a tube point in a color of its own", () => {
  const tube = pointColor(point("tube"));
  assert.equal(tube, 0x9a30c8);
  for (const other of [point("cyl", { gender: "M" }), point("cyl", { gender: "F" }), point("cyl")]) {
    assert.notEqual(tube, pointColor(other));
  }
});

test("says how many points a part has", () => {
  assert.equal(pointsNote([point("cyl"), point("cyl")]), "2 connection points.");
  assert.equal(pointsNote([]), "0 connection points.");
});

test("says how many of them are tube points, and their color", () => {
  assert.equal(
    pointsNote([point("cyl"), point("tube"), point("cyl")]),
    "3 connection points, 1 of them a tube point, drawn in purple.",
  );
  assert.equal(
    pointsNote([point("cyl"), point("tube"), point("tube")]),
    "3 connection points, 2 of them tube points, drawn in purple.",
  );
  assert.equal(pointsNote([point("tube")]), "1 connection points, 1 of them a tube point, drawn in purple.");
});
```

```rust edit path=tests/review.rs
<<<<<<< find
//! CHK-9, CHK-13 and RUN-5: the review page is one HTML file holding each sampled part's shape,
//! connection points and grid, the own shape of a print that does not sit on its plain part, the
//! color table, each sampled joint with both its parts' shapes and its poses (VER-4), the files the draft
//! release must hold, and the viewer, with all text from the sources
//! escaped.

use std::fs;
=======
//! CHK-9, CHK-13, RUN-5 and TUB-5: the review page is one HTML file holding each sampled part's shape,
//! connection points and grid, the own shape of a print that does not sit on its plain part, the
//! color table, each sampled joint with both its parts' shapes and its poses (VER-4), the files the draft
//! release must hold, what the build found that its rules for tubes do not cover, and the viewer, with all
//! text from the sources escaped.

use std::fs;
>>>>>>> replace
<<<<<<< find
/// holds markup, with a shape only; and of two prints that do not sit on 3001,
/// one apart from it and with no shape of its own.
=======
/// holds markup, with a shape only; and of two prints that do not sit on 3001,
/// one apart from it and with no shape of its own. Its rules for tubes cover all it found.
>>>>>>> replace
<<<<<<< find
            ("connections/3001.json", &points.to_string()),
=======
            ("connections/3001.json", &points.to_string()),
            (
                "connections.json",
                r#"{ "parts": [], "tube_finds": { "new_files": [], "with_shadow_points": [], "coarse": {} } }"#,
            ),
>>>>>>> replace
<<<<<<< find
    assert_eq!(data["parts"][1]["missing"]["grid"], "its grid has no solid cube");
=======
    assert_eq!(data["parts"][1]["missing"]["grid"], "its grid has no solid cube");
}

#[test]
fn carries_what_the_build_found_that_its_rules_for_tubes_do_not_cover() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let write = || review::write(dir.path(), "1.0.0", &[], &[], "viewer();", dir.path());
    let nothing = json!({ "new_files": [], "with_shadow_points": [], "coarse": {} });
    assert_eq!(
        data(&fs::read_to_string(write().unwrap()).unwrap())["tube_finds"],
        nothing
    );
    let finds = json!({ "new_files": ["stud4f6n"], "with_shadow_points": ["stud4"],
                        "coarse": { "3001": ["8/stud4"] } });
    let list = json!({ "parts": [], "tube_finds": finds });
    write_files(dir.path(), &[("connections.json", &list.to_string())]);
    assert_eq!(
        data(&fs::read_to_string(write().unwrap()).unwrap())["tube_finds"],
        finds
    );
    fs::remove_file(dir.path().join("connections.json")).unwrap();
    let error = format!("{:#}", write().unwrap_err());
    assert!(error.contains("connections.json"), "{error}");
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `npm run viewer:test && cargo test --locked --test review`
Expected: FAIL: `review/points.test.ts` and `review/finds.test.ts` cannot find the modules `./points.ts` and `./finds.ts`.

- [ ] **Step 3: Choose a point's color and word the finds where a test can load them, and carry the finds into the page**

```ts path=review/finds.ts
/**
 * What the review page says of what the build found that its rules for tubes do not cover (TUB-5), which
 * the owner decides on before publishing. Nothing here touches the page, so a test can load it, which the
 * viewer's own file does not allow.
 */

import type { TubeFinds } from "./types/tube-finds.type.ts";

/**
 * A line for each find: the new files, then the tube files the Shadow Library gives a point, then the
 * parts that reach a coarser or finer copy, each in the order the build gives them.
 *
 * @param finds - What the build found.
 * @returns The lines, none when it found nothing.
 */
export function findLines(finds: TubeFinds): string[] {
  return [
    ...finds.new_files.map(
      (name) =>
        `${name}: a file of p/ described as a stud tube that is on neither list of the converter's. ` +
        "No part gets a tube point from it.",
    ),
    ...finds.with_shadow_points.map(
      (name) =>
        `${name}: the Shadow Library has come to give this tube file a point of its own. ` +
        "A part that uses it gets that point and the tube point.",
    ),
    ...Object.entries(finds.coarse).map(
      ([part, copies]) =>
        `${part}: reaches ${copies.join(", ")}, a tube file drawn coarser or finer, which gives no tube point.`,
    ),
  ];
}
```

```ts path=review/points.ts
/**
 * How the review page shows a part's connection points (PGE-1): the color each is drawn in, and what the
 * page says of them. Nothing here touches the page, so a test can load it, which the viewer's own file does
 * not allow.
 */

import type { Point } from "./types/point.type.ts";

/** The color of a connection point by its gender. */
const GENDERS: Record<string, number> = { M: 0xd01012, F: 0x1060d0 };
/** The color of a connection point with no gender. */
const NO_GENDER = 0x10a040;
/** The type of a tube point, this project's own. */
const TUBE = "tube";
/** The color a tube point is drawn in, apart from the three a point has by its gender. */
const TUBE_COLOR = 0x9a30c8;
/** What the page calls that color. */
const TUBE_COLOR_NAME = "purple";

/**
 * The color a connection point's marker is drawn in: a tube point's own, or that of the point's gender.
 *
 * @returns The color, as three.js takes it.
 */
export function pointColor(point: Point): number {
  if (point.type === TUBE) {
    return TUBE_COLOR;
  }
  return GENDERS[point.values.gender ?? ""] ?? NO_GENDER;
}

/**
 * What the page says of a part's connection points: how many it has, and, when some are tube points, how
 * many of them and which color they are drawn in.
 *
 * @param points - The part's points.
 * @returns The sentence.
 */
export function pointsNote(points: Point[]): string {
  const tubes = points.filter((point) => point.type === TUBE).length;
  if (tubes === 0) {
    return `${points.length} connection points.`;
  }
  const them = tubes === 1 ? "1 of them a tube point" : `${tubes} of them tube points`;
  return `${points.length} connection points, ${them}, drawn in ${TUBE_COLOR_NAME}.`;
}
```

```ts edit path=review/types/data.type.ts
<<<<<<< find
import type { Part } from "./part.type.ts";
=======
import type { Part } from "./part.type.ts";
import type { TubeFinds } from "./tube-finds.type.ts";
>>>>>>> replace
<<<<<<< find
  joints: Joint[];
=======
  joints: Joint[];
  tube_finds: TubeFinds;
>>>>>>> replace
```

```ts path=review/types/tube-finds.type.ts
/** What a build found in its libraries that its rules for tubes do not cover, as the page holds it (TUB-5). */
export type TubeFinds = {
  /** The files of `p/` described as a stud tube that are on neither list of the converter's, by name. */
  new_files: string[];
  /** The tube files the Shadow Library gives a point of its own, by name. */
  with_shadow_points: string[];
  /** The parts that reach a tube file's coarser or finer copy, each with the copies it reaches. */
  coarse: Record<string, string[]>;
};
```

```ts edit path=review/viewer.ts
<<<<<<< find
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), and
 * draws the chosen one with three.js, its shape from its GLB, its connection points as markers, and, when
 * asked, its solid grid. It lists the sampled joints after them, and draws the chosen one turned to each
 * of its stops (VER-4). Every text from the sources goes into the page as text, never as HTML.
=======
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), and
 * draws the chosen one with three.js, its shape from its GLB, its connection points as markers, a tube
 * point's in a color of its own (PGE-1), and, when asked, its solid grid. It lists the sampled joints after
 * them, and draws the chosen one turned to each of its stops (VER-4). Above the list it says what the build
 * found that its rules for tubes do not cover (TUB-5). Every text from the sources goes into the page as
 * text, never as HTML.
>>>>>>> replace
<<<<<<< find
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";

import { outerCubes, readGrid, unpack } from "./files.ts";
import { byCategory } from "./list.ts";
import type { Data } from "./types/data.type.ts";
=======
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";

import type { Data } from "./types/data.type.ts";
>>>>>>> replace
<<<<<<< find
import type { Pose } from "./types/pose.type.ts";
=======
import type { Pose } from "./types/pose.type.ts";

import { outerCubes, readGrid, unpack } from "./files.ts";
import { findLines } from "./finds.ts";
import { byCategory } from "./list.ts";
import { pointColor, pointsNote } from "./points.ts";
>>>>>>> replace
<<<<<<< find
const MOST_CUBES = 300_000;
/** The color of a connection point by its gender. */
const GENDERS: Record<string, number> = { M: 0xd01012, F: 0x1060d0 };
/** The color of a connection point with no gender. */
const NO_GENDER = 0x10a040;
=======
const MOST_CUBES = 300_000;
>>>>>>> replace
<<<<<<< find
 * Markers for a part's connection points: a ball at each, and a line along its axis, the y axis of its
 * orientation as LDCad gives it, colored by its gender.
=======
 * Markers for a part's connection points: a ball at each, and a line along its axis, the y axis of its
 * orientation as LDCad gives it, colored by its gender, or as a tube point.
>>>>>>> replace
<<<<<<< find
  for (const point of points) {
    const color = GENDERS[point.values.gender ?? ""] ?? NO_GENDER;
=======
  for (const point of points) {
    const color = pointColor(point);
>>>>>>> replace
<<<<<<< find
  if (part.points) {
    header.append(text("p", `${part.points.length} connection points.`));
=======
  if (part.points) {
    header.append(text("p", pointsNote(part.points)));
>>>>>>> replace
<<<<<<< find
/**
 * Lists the files the draft release must hold, then the parts under a heading for each category and the
 * joints under one of their own, each a button that shows it, and shows the first.
=======
/**
 * What the build found that its rules for tubes do not cover, for the owner to decide on before publishing
 * the draft (TUB-5).
 *
 * @returns The finds, after a line saying what they are, or nothing when the build found none.
 */
function findsList(): HTMLElement[] {
  const lines = findLines(data.tube_finds);
  if (lines.length === 0) {
    return [];
  }
  const section = document.createElement("section");
  const items = document.createElement("ul");
  items.append(...lines.map((line) => text("li", line)));
  section.append(
    text("p", "The build found what its rules for tubes do not cover. Decide on each before publishing:"),
    items,
  );
  return [section];
}

/**
 * Lists the files the draft release must hold and what the build found of tubes, then the parts under a
 * heading for each category and the joints under one of their own, each a button that shows it, and shows
 * the first.
>>>>>>> replace
<<<<<<< find
  }
  nav.replaceChildren(text("h2", document.title), assetList(), ...entries);
=======
  }
  nav.replaceChildren(text("h2", document.title), assetList(), ...findsList(), ...entries);
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
//! grid or connection points (CHK-13). It holds the sampled joints too, each with both its parts'
//! shapes and where the second is at each stop (VER-4). Text from the sources reaches the page only inside its JSON,
=======
//! grid or connection points (CHK-13). It holds the sampled joints too, each with both its parts'
//! shapes and where the second is at each stop (VER-4), and what the build found that its rules for tubes
//! do not cover (TUB-5). Text from the sources reaches the page only inside its JSON,
>>>>>>> replace
<<<<<<< find
use crate::checks::sample::Sampled;
=======
use crate::checks::sample::Sampled;
use crate::connections::convert::LIST_FILE;
use crate::connections::tubes::Finds;
>>>>>>> replace
<<<<<<< find
    joints: Vec<Joint<'a>>,
=======
    joints: Vec<Joint<'a>>,
    /// What the build found that its rules for tubes do not cover (TUB-5).
    tube_finds: Finds,
}

/// The connections list as the page reads it.
#[derive(Deserialize)]
struct ListView {
    tube_finds: Finds,
>>>>>>> replace
<<<<<<< find
/// a sampled part is in neither the index nor the report on the prints, a joint's part has no shape, a file of the build cannot be
/// read, the viewer's script could end its script element, or the page cannot be written.
=======
/// a sampled part is in neither the index nor the report on the prints, a joint's part has no shape, a file of the build cannot be
/// read, the connections list cannot, the viewer's script could end its script element, or the page cannot
/// be written.
>>>>>>> replace
<<<<<<< find
        .with_context(|| format!("{COLORS_FILE} holds no colors"))?;
=======
        .with_context(|| format!("{COLORS_FILE} holds no colors"))?;
    let list: ListView = serde_json::from_str(&read_text(&build.join(LIST_FILE))?)
        .with_context(|| format!("reading {}", build.join(LIST_FILE).display()))?;
>>>>>>> replace
<<<<<<< find
        joints,
=======
        joints,
        tube_finds: list.tube_finds,
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `npm run viewer:test && cargo test --locked --test review`
Expected: PASS.

Run: `npm run viewer:types`
Expected: no error.

Run: `npm run viewer`
Expected: `target/review/viewer.js` is written, with no error.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add review/points.ts review/points.test.ts review/finds.ts review/finds.test.ts review/types/tube-finds.type.ts review/types/data.type.ts review/viewer.ts src/checks/review.rs tests/review.rs
git commit -m "feat(review): draw tube points in their own color and list the tube finds"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 11: Let the groups of the review page's list open and close

**Implements:** PGE-6, PGE-7, PGE-8, PGE-9

**Test:** `npm run viewer:test`

**Files:**
- Create: `review/types/list-group.type.ts`
- Modify: `review/list.ts`, `review/viewer.ts`, `src/checks/review.rs`, `CONTRIBUTING.md`
- Test: `review/list.test.ts`

**Interfaces:**
- Consumes: `byCategory` and `CategoryGroup` (`review/list.ts`, the first plan); `Part` and `Joint`; the viewer's `list`, `text`, `show`, `showJoint`, `assetList` and `findsList` (Task 10); `nav h3` in `STYLE`.
- Produces: `listGroups(parts, joints): ListGroup[]` and `headingOf(group): string` in `review/list.ts`; `ListGroup` in `review/types/list-group.type.ts`; a `details` for each group in the page's list, the first one open, its `summary` holding the heading; the two controls above the first heading, in a `p` of class `groups`; the sentence in the first step of "To publish a draft" in `CONTRIBUTING.md`.

- [ ] **Step 1: Write the failing tests: the order of the groups, how many buttons each holds, and which one starts open**

```ts edit path=review/list.test.ts
<<<<<<< find
// PGE-3: the review page's list puts the sampled parts under a heading for each LDraw category, the
// categories in alphabetical order and each category's parts by name, compared as text.
=======
// PGE-3: the review page's list puts the sampled parts under a heading for each LDraw category, the
// categories in alphabetical order and each category's parts by name, compared as text. PGE-6, PGE-7 and
// PGE-9: the list is one run of groups, the categories and then the joints, each heading saying how many
// buttons its group holds, and only the first group starts open.
>>>>>>> replace
<<<<<<< find
import { test } from "node:test";

import type { Part } from "./types/part.type.ts";

import { byCategory } from "./list.ts";

/** A sampled part with only what the list reads. */
=======
import { test } from "node:test";

import type { Joint } from "./types/joint.type.ts";
import type { Part } from "./types/part.type.ts";

import { byCategory, headingOf, listGroups } from "./list.ts";

/** A sampled part with only what the list reads. */
>>>>>>> replace
<<<<<<< find
  assert.deepEqual(byCategory([]), []);
});
=======
  assert.deepEqual(byCategory([]), []);
});

/** A sampled joint with only what the list reads. */
function jointOf(first: string, second: string): Joint {
  return { parts: [first, second], about: "", why: "", poses: [], shapes: ["", ""] };
}

/** Each group's heading, whether it starts open, and what its buttons name, in the order given. */
function groups(parts: Part[], joints: Joint[]): [string, boolean, string[]][] {
  return listGroups(parts, joints).map((group) => [
    headingOf(group),
    group.open,
    [...group.parts.map((part) => part.name), ...group.joints.map((joint) => joint.parts.join(" with "))],
  ]);
}

test("gives the categories in their order, then the joints, each saying how many buttons it holds", () => {
  const parts = [sampled("3020", "Plate"), sampled("3001", "Brick"), sampled("3003", "Brick")];
  const joints = [jointOf("3937", "3938"), jointOf("2429", "2430")];
  assert.deepEqual(groups(parts, joints), [
    ["Brick (2)", true, ["3001", "3003"]],
    ["Plate (1)", false, ["3020"]],
    ["Joints (2)", false, ["3937 with 3938", "2429 with 2430"]],
  ]);
});

test("starts with only the first category open, which holds the first part", () => {
  const parts = [sampled("3020", "Plate"), sampled("3040", "Slope"), sampled("73200", "Animal")];
  const open = listGroups(parts, [jointOf("3937", "3938")]).filter((group) => group.open);
  assert.deepEqual(
    open.map((group) => group.parts.map((part) => part.name)),
    [["73200"]],
  );
});

test("starts with the joints open when the sample has no parts", () => {
  assert.deepEqual(groups([], [jointOf("3937", "3938")]), [["Joints (1)", true, ["3937 with 3938"]]]);
});

test("gives no group for the joints of a sample that has none", () => {
  assert.deepEqual(groups([sampled("3020", "Plate")], []), [["Plate (1)", true, ["3020"]]]);
});

test("gives no group for a sample with neither parts nor joints", () => {
  assert.deepEqual(listGroups([], []), []);
});
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `npm run viewer:test`
Expected: FAIL: `review/list.test.ts` finds no `headingOf` or `listGroups` in `./list.ts`. The other tests pass.

- [ ] **Step 3: Make the run of groups where a test can load it, write each as `details`, and add the two controls**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
   stops: the two halves touch at each, and do not go into each other. A ball can show slightly inside its
   socket where its tilt is that of the ball turned a quarter about its stem.
=======
   stops: the two halves touch at each, and do not go into each other. A ball can show slightly inside its
   socket where its tilt is that of the ball turned a quarter about its stem. The list's groups, one for
   each category and one for the joints, start closed, all but the first: "Open every group", above the
   first heading, opens them all. Press it before searching the page for a part by its number, since a
   browser's search may not look inside a closed group. Read what the page says above those buttons of
   what the build found that its rules for tubes do not cover, when it says anything there.
>>>>>>> replace
```

```ts edit path=review/list.ts
<<<<<<< find
 * The order of the review page's list (PGE-3): the sampled parts under a heading for each LDraw category.
 * Nothing here touches the page, so a test can load it, which the viewer's own file does not allow.
 */

import type { CategoryGroup } from "./types/category-group.type.ts";
import type { Part } from "./types/part.type.ts";
=======
 * The order of the review page's list (PGE-3): the sampled parts under a heading for each LDraw category.
 * And its groups (PGE-6, PGE-7): those categories and then the joints, each a heading that says how many
 * buttons it holds, the first one open. Nothing here touches the page, so a test can load it, which the
 * viewer's own file does not allow.
 */

import type { CategoryGroup } from "./types/category-group.type.ts";
import type { Joint } from "./types/joint.type.ts";
import type { ListGroup } from "./types/list-group.type.ts";
import type { Part } from "./types/part.type.ts";

/** The name of the group that holds the joints. */
const JOINTS = "Joints";
>>>>>>> replace
<<<<<<< find
    .sort((first, second) => byText(first.category, second.category));
}
=======
    .sort((first, second) => byText(first.category, second.category));
}

/**
 * The groups of the list, from its top down: a group for each category of the sampled parts, in the order
 * `byCategory` gives them, then one for the joints when the sample has any. Only the first group starts
 * open: it holds the first button of the list, which names what the page shows first.
 *
 * @param parts - The sampled parts, in any order.
 * @param joints - The sampled joints, in the order the list shows them.
 * @returns The groups, none for a sample with neither parts nor joints.
 */
export function listGroups(parts: Part[], joints: Joint[]): ListGroup[] {
  const groups: ListGroup[] = byCategory(parts).map((group) => ({
    name: group.category,
    parts: group.parts,
    joints: [],
    open: false,
  }));
  if (joints.length > 0) {
    groups.push({ name: JOINTS, parts: [], joints, open: false });
  }
  return groups.map((group, at) => ({ ...group, open: at === 0 }));
}

/**
 * A group's heading: its name, then how many buttons it holds, so a closed group still says how much is in
 * it (PGE-7).
 *
 * @returns The heading's text.
 */
export function headingOf(group: ListGroup): string {
  return `${group.name} (${group.parts.length + group.joints.length})`;
}
>>>>>>> replace
```

```ts path=review/types/list-group.type.ts
import type { Joint } from "./joint.type.ts";
import type { Part } from "./part.type.ts";

/** One group of the page's list: a heading with the buttons under it, which opens and closes (PGE-6). */
export type ListGroup = {
  /** The heading's name: a category, or the joints' own. */
  name: string;
  /** The parts under the heading, by name: none in the joints' group. */
  parts: Part[];
  /** The joints under the heading: none in a category's group. */
  joints: Joint[];
  /** Whether the group is open when the page opens. */
  open: boolean;
};
```

```ts edit path=review/viewer.ts
<<<<<<< find
/**
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), and
 * draws the chosen one with three.js, its shape from its GLB, its connection points as markers, a tube
 * point's in a color of its own (PGE-1), and, when asked, its solid grid. It lists the sampled joints after
 * them, and draws the chosen one turned to each of its stops (VER-4). Above the list it says what the build
 * found that its rules for tubes do not cover (TUB-5). Every text from the sources goes into the page as
 * text, never as HTML.
=======
/**
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), in
 * groups that open and close (PGE-6), and draws the chosen one with three.js, its shape from its GLB, its
 * connection points as markers, a tube point's in a color of its own (PGE-1), and, when asked, its solid
 * grid. It lists the sampled joints after them, and draws the chosen one turned to each of its stops
 * (VER-4). Above the list it says what the build found that its rules for tubes do not cover (TUB-5). Every
 * text from the sources goes into the page as text, never as HTML.
>>>>>>> replace
<<<<<<< find
import { findLines } from "./finds.ts";
import { byCategory } from "./list.ts";
=======
import { findLines } from "./finds.ts";
import { headingOf, listGroups } from "./list.ts";
>>>>>>> replace
<<<<<<< find
/**
 * Lists the files the draft release must hold and what the build found of tubes, then the parts under a
 * heading for each category and the joints under one of their own, each a button that shows it, and shows
 * the first.
=======
/**
 * The two controls that stand right above the first heading (PGE-8): one opens every group, and one leaves
 * open only the group that holds the button of what is shown.
 *
 * @param groups - The list's groups.
 * @returns The controls, side by side.
 */
function groupControls(groups: HTMLDetailsElement[]): HTMLElement {
  const all = text("button", "Open every group");
  all.addEventListener("click", () => {
    for (const group of groups) {
      group.open = true;
    }
  });
  const one = text("button", "Leave open only the group of what is shown");
  one.addEventListener("click", () => {
    for (const group of groups) {
      group.open = group.querySelector("button[aria-current]") !== null;
    }
  });
  const both = document.createElement("p");
  both.className = "groups";
  both.append(all, one);
  return both;
}

/**
 * Lists the files the draft release must hold and what the build found of tubes, then the two controls for
 * the groups, then the groups: one for each category, with its parts, and one for the joints, each a heading
 * the browser opens and closes with a button under it for each part or joint, which shows it. Only the first
 * group starts open, and the page shows what its first button names.
>>>>>>> replace
<<<<<<< find
  const buttons: HTMLButtonElement[] = [];
  /** The list from its top down: each heading, and the buttons under it. */
  const entries: HTMLElement[] = [];
  /**
   * Adds a button to the list, which shows what it names when pressed and marks itself as the one shown.
=======
  const buttons: HTMLButtonElement[] = [];
  /**
   * Makes a button for the list, which shows what it names when pressed and marks itself as the one shown.
>>>>>>> replace
<<<<<<< find
   * @param open - Shows what the button names.
   */
  const add = (name: string, notes: string[], open: () => Promise<void>): void => {
=======
   * @param open - Shows what the button names.
   * @returns The button.
   */
  const add = (name: string, notes: string[], open: () => Promise<void>): HTMLButtonElement => {
>>>>>>> replace
<<<<<<< find
    buttons.push(button);
    entries.push(button);
  };
  for (const group of byCategory(data.parts)) {
    entries.push(text("h3", group.category));
    for (const part of group.parts) {
      add(part.name, [part.description, part.why.join("; ")], () => show(part));
    }
  }
  if (data.joints.length > 0) {
    entries.push(text("h3", "Joints"));
  }
  for (const joint of data.joints) {
    add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint));
  }
  nav.replaceChildren(text("h2", document.title), assetList(), ...findsList(), ...entries);
=======
    buttons.push(button);
    return button;
  };
  const groups = listGroups(data.parts, data.joints).map((group) => {
    const details = document.createElement("details");
    details.open = group.open;
    const summary = document.createElement("summary");
    summary.append(text("h3", headingOf(group)));
    details.append(
      summary,
      ...group.parts.map((part) => add(part.name, [part.description, part.why.join("; ")], () => show(part))),
      ...group.joints.map((joint) => add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint))),
    );
    return details;
  });
  nav.replaceChildren(text("h2", document.title), assetList(), ...findsList(), groupControls(groups), ...groups);
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
/// smaller than its picture and cuts off what overflows it, so it takes the room the text above it
/// leaves, and the page does not grow past the window (PGE-4).
=======
/// smaller than its picture and cuts off what overflows it, so it takes the room the text above it
/// leaves, and the page does not grow past the window (PGE-4). Each group of the list is a `details`
/// whose `summary` holds its heading, and the two controls for the groups stand side by side above the
/// first (PGE-6, PGE-8).
>>>>>>> replace
<<<<<<< find
nav li { overflow-wrap: anywhere; }
nav h3 { margin: 0; padding: 0.3rem 0.6rem; border-bottom: 1px solid #ccc; background: #eee; font-size: 0.85rem; }
=======
nav li { overflow-wrap: anywhere; }
nav summary { padding: 0.3rem 0.6rem; border-bottom: 1px solid #ccc; background: #eee; cursor: pointer; }
nav h3 { display: inline; margin: 0; font-size: 0.85rem; }
nav .groups { display: flex; gap: 0.4rem; margin: 0; padding: 0.4rem 0.6rem; border-bottom: 1px solid #ccc; }
nav .groups button { width: auto; padding: 0.2rem 0.5rem; border: 1px solid #999; border-radius: 3px; }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `npm run viewer:test`
Expected: PASS.

Run: `npm run viewer:types`
Expected: no error.

Run: `npm run viewer`
Expected: `target/review/viewer.js` is written, with no error.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add review/list.ts review/list.test.ts review/types/list-group.type.ts review/viewer.ts src/checks/review.rs CONTRIBUTING.md
git commit -m "feat(review): let the groups of the list open and close"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 12: A full build lists the recon's tube points and moves no other point, and its page shows them in groups that open and close

**Implements:** TRL-1, TRL-4, TCK-4, TCK-5, PGE-2, PGE-9

**Check:** Build release 2.0.2 from the kept sources that `sources/pins.json` names, with release 2.0.1 as the one before, into a scratch folder under `target/`. The build passes, its comparison with the references among its checks, the four new files of `references/points/` included. Its `connections` step prints the number of tube points and of parts, which the recon expects to be 16,148 on 1,786, and nothing of a find. The run report's `tubes` gives the same two numbers; 118 parts in `only_tubes`, which hold 357 tube points between them; 7 `repeats`, none by hand; `dropped` with one tube, in `98220`; `finds` with nothing in it; and `other_points` with 0 parts. Each number is set beside the recon's, and where one is off by more than 5 in 100 the builder says why; a tube dropped is named with its part whatever the number. `counts.archive_files` and `counts.lookup_names` are what a count of the archive's entries and of the names in `lookup.json` gives. The index's format version is 2. `changes.json` counts no joint added, removed or changed, and names the parts with a tube point among those whose connection points changed. In the archive, the last point of `connections/3022.json` is `{ "type": "tube", "position": [0, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} }`, the three tube points of `connections/3001.json` have the orientation `[1, 0, 0, 0, 5, 0, 0, 0, 1]`, and the readme has its section "Tubes". Then a throwaway script drives a headless browser that draws the build's `review.html`, pressing with the pointer on what is drawn, and reading a button as shown when the element drawn at its middle is that button. It saves a picture of the list as the page opens and one with every group open. As the page opens, the buttons of the first group are shown, the marked button among them, and those of every other group are hidden. The heading of a closed group, pressed, shows that group's buttons; one of them, pressed, shows its part; the heading, pressed again, hides them; and no other group changed. "Open every group" shows every button; "Leave open only the group of what is shown" then hides all but those of the group that holds the marked button, and shows them again after that group was closed by its heading. With every group open the page is no taller than its window, for a part and for the joint with the most stops. The script then opens a copy of the page with one made-up find of each kind written into its data: the finds stand above the two controls and the first heading, with the groups as they start. The owner then opens the build's `review.html`. The first category is open and the others closed, each heading with its number of parts. After "Open every group", the parts sampled with the reason "it has tube points, and its connection points are new or changed" or "its only connection points are tube points, new or changed", and `3022`, `3020`, `3001` and `30565`, each say how many of their points are tube points, and each purple marker sits at the mouth of a tube under the part with its line pointing out of the tube. A marker that is off, or a tube with none, is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command and `npm run viewer` (Tasks 1 to 11) on the pinned sources, and release 2.0.1's files.
- Produces: nothing; the owner's check.
