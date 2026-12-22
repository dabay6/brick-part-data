# Draw prints that are turned from their plain part the right way round: implementation plan

**Goal:** The four prints LDraw draws turned from their plain part draw that part facing the right way, and a build says when one of those turns has become wrong or doubtful.

**Architecture:** A list of four rotations sits in `src/tables/names.rs`, where a print's plain part is found, and joins the placement the name's end already carries. So the lookup, the overlap check and every other reader of the ends follow it with no change. The `prints` step, which already reads both shapes, compares the corners of each listed pair, and fails the command and the build for a turn that is wrong.

**Spec:** docs/specs/2026-12-22-prints-turned-from-their-plain-part-design.md

**Implements:** TRN-1 to TRN-10

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- Only the entries of `30230p02`, `30231p02`, `98127pd7f`, `309p02` and of names that lead to them change in the lookup (TRN-3).
- A corner matches within 0.5 LDU, in a straight line. A turn is right at 95% or more. It is wrong under 95% when the share without the turn is at least 20 percentage points higher, and in doubt otherwise (TRN-4).
- The box check and its limit of 4 LDU stay as they are, and so does the lookup's format.
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **The list is a constant array of names and rotations,** private to `names.rs`, with two public functions: `listed_turn`, one print's rotation, and `turned_prints`, every listed name.
- **A repeated corner counts once,** in the plain part and in the print, as in the spec's measurements.
- **Near corners are found by sorting the print's corners along x** and looking only at those within 0.5 LDU along it. That needs no grid of cells and no lossy conversion of numbers.
- **The share without the turn is found by undoing the listed rotation** on the corners as placed. The listed rotation is the last one a print's end applies, so what is left is the rename's own placement, if there is one.
- **The names in `prints.json`:** `turns`, each with `print`, `plain`, `turned`, `unturned` and `wrong`; and `unused_turns`, a map from a print to why. Both are always written, and a file without them is refused, so an old file cannot pass for "nothing found".
- **A listed print whose file does not resolve** is under `unresolved`, as any print is, and has that one line only (TRN-6).
- **The tests of a wrong turn use a made-up library** in which `30231p02` is drawn the usual way round. The list needs no way in for tests.
- **The code below was run before this plan was written,** in a scratch copy: every test passes, and on the unpacked LDraw 2026-11 library only the four names' ends differ from those of release 2.0.1's build. The `prints` command took 1.3 seconds there, said nothing of the four, and listed no print off its plain part.

## Review focus

- **The turn applied on the wrong side of a rename.** Two tests in Task 1 use a rotation and a position that come out differently in the wrong order.
- **The turn undone on the wrong side of a rename.** `undoes_only_the_listed_turn_when_the_plain_part_goes_through_a_rename` pins it, in Task 2.
- **A print turned back whose mesh also changed a little.** `fails_for_a_listed_print_that_is_no_longer_turned_though_a_corner_moved` pins it, in Task 2.
- **A full build that notices the failure only in the `prints` command.** `fails_once_all_is_written_when_a_listed_print_is_no_longer_turned` runs the whole build, in Task 2.
- **The real shapes.** The tests use made-up faces. Task 4 reads the shares of the real four.

### Task 1: Turn the plain part of the four listed prints

**Implements:** TRN-1, TRN-2, TRN-3, TRN-8

**Test:** `cargo test --locked --test names`

**Files:**
- Modify: `src/tables/names.rs`
- Test: `tests/names.rs`

**Interfaces:**
- Consumes: `Placed::then`, `Placed::at_origin` and `Placed::of` (`src/tables/names.rs`), and `Matrix` (`src/connections/meta.rs`).
- Produces: `names::turned_prints() -> impl Iterator<Item = &'static str>` and `names::listed_turn(print: &str) -> Option<Matrix>`; the end of each listed print, with its rotation.

- [ ] **Step 1: Write the failing tests: each listed print and no other is turned, on the right side of a rename each way**

```rust edit path=tests/names.rs
<<<<<<< find
//! at no shape with a reason.
=======
//! at no shape with a reason. TRN-1 and TRN-2: a print the list turns has its plain part placed turned.
>>>>>>> replace
<<<<<<< find
        }
    );
}

=======
        }
    );
}

/// The entry of `print` in the ends of a library that holds only `files`.
fn end_in(files: &[(&str, String)], print: &str) -> End {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<(String, &str)> = files
        .iter()
        .map(|(name, text)| (format!("ldraw/parts/{name}.dat"), text.as_str()))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(path, text)| (path.as_str(), *text)).collect();
    write_files(dir.path(), &files);
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let table = renames::build(&library, &[]).unwrap();
    names::work_out(&library, &table.renames).unwrap().ends[print].clone()
}

#[test]
fn turns_the_plain_part_of_each_listed_print_and_of_no_other() {
    let plain = || file("Tile", "Part", FACE);
    let print = || file("Tile with Pattern", "Part", FACE);
    let half_about_z = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, listed, other, rotation) in [
        ("30230", "30230p02", "30230p01", half_about_z),
        ("30231", "30231p02", "30231p01", half_about_z),
        (
            "309",
            "309p02",
            "309p01",
            [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0],
        ),
        ("98127", "98127pd7f", "98127pd7", HALF),
    ] {
        let files = [(part, plain()), (listed, print()), (other, print())];
        assert_eq!(
            end_in(&files, listed),
            End::StandIn(placed(part, ORIGIN, rotation, None)),
            "{listed}"
        );
        assert_eq!(
            end_in(&files, other),
            End::StandIn(placed(part, ORIGIN, IDENTITY, None)),
            "{other}"
        );
    }
}

#[test]
fn turns_a_listed_print_outside_the_rename_its_plain_part_goes_through() {
    let files = [
        ("30231a", file("Wing", "Part", FACE)),
        (
            "30231",
            file(
                "~Moved to 30231a",
                "Part",
                &places(16, "10 -8 20", TURNED, "30231a.dat"),
            ),
        ),
        ("30231p02", file("Wing with Pattern", "Part", FACE)),
    ];
    assert_eq!(
        end_in(&files, "30231p02"),
        End::StandIn(placed(
            "30231a",
            [-10.0, 8.0, 20.0],
            [0.0, 0.0, -1.0, 0.0, -1.0, 0.0, -1.0, 0.0, 0.0],
            None
        ))
    );
}

#[test]
fn turns_a_listed_print_inside_the_rename_that_leads_to_it() {
    let files = [
        ("30231", file("Wing", "Part", FACE)),
        ("30231p02", file("Wing with Pattern", "Part", FACE)),
        (
            "4000",
            file(
                "~Moved to 30231p02",
                "Part",
                &places(16, "10 -8 20", TURNED, "30231p02.dat"),
            ),
        ),
    ];
    assert_eq!(
        end_in(&files, "4000"),
        End::StandIn(placed(
            "30231",
            [10.0, -8.0, 20.0],
            [0.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 0.0],
            None
        ))
    );
}

>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

```sh
cargo test --locked --test names
```

Expected: the three new tests fail, since each end has no turn. The others pass.

- [ ] **Step 3: Add the list, and place a listed print's plain part with its rotation**

```rust edit path=src/tables/names.rs
<<<<<<< find
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2).
=======
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2, TRN-1, TRN-2).
>>>>>>> replace
<<<<<<< find
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
=======
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The prints LDraw draws turned from their plain part, each with the rotation that takes a point of the
/// plain part to the print's coordinates, row by row (TRN-1). The prints check says when one is no longer
/// turned (TRN-4).
const TURNED: [(&str, Matrix); 4] = [
    ("30230p02", [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]),
    ("30231p02", [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]),
    ("309p02", [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0]),
    ("98127pd7f", [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]),
];

/// Every print in the list of those turned from their plain part, by name (TRN-1).
pub fn turned_prints() -> impl Iterator<Item = &'static str> {
    TURNED.iter().map(|(print, _)| *print)
}

/// How the list turns `print`'s plain part, when `print` is in it (TRN-1).
#[must_use]
pub fn listed_turn(print: &str) -> Option<Matrix> {
    TURNED
        .iter()
        .find(|(listed, _)| *listed == print)
        .map(|(_, rotation)| *rotation)
}
>>>>>>> replace
<<<<<<< find
    /// `part` where the name itself sits: at the origin, unturned, in no fixed color. A print adds no
    /// position or rotation of its own (PTP-2).
=======
    /// `part` where the name itself sits: at the origin, unturned, in no fixed color.
>>>>>>> replace
<<<<<<< find
            color: rename.color,
=======
            color: rename.color,
        }
    }

    /// This placement as `print` has it: turned as the list says, when `print` is in it. Any other print
    /// adds no position or rotation of its own (PTP-2, TRN-2).
    fn for_print(self, print: &str) -> Self {
        match listed_turn(print) {
            Some(rotation) => Self {
                rotation,
                ..Self::at_origin(print.to_owned())
            }
            .then(&self),
            None => self,
>>>>>>> replace
<<<<<<< find
                prints.insert(name.as_str(), plain);
=======
                prints.insert(name.as_str(), plain.for_print(name));
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test names
yak stack format
yak stack check
git add src/tables/names.rs tests/names.rs
git commit -m "fix(tables): turn the plain part of four prints LDraw draws turned"
```

Expected: all tests pass, no problem is reported, and one commit holds the two files.

### Task 2: Check each listed turn against the shapes

**Implements:** TRN-4, TRN-5, TRN-6, TRN-7, TRN-8, TRN-9

**Test:** `cargo test --locked --test prints --test build --test run_report --test review`

**Files:**
- Modify: `src/checks/prints.rs`, `src/main.rs`
- Test: `tests/prints.rs`, `tests/build.rs`, `tests/run_report.rs`, `tests/review.rs`

**Interfaces:**
- Consumes: `names::turned_prints` and `names::listed_turn` (Task 1), `overlap::percent` (`src/checks/overlap.rs`), and `meta::turn`.
- Produces: `prints::Report` with `turns: Vec<Doubt>` and `unused_turns: BTreeMap<String, String>`; `Report::fails(&self) -> bool`; `prints::Doubt { print, plain, turned, unturned, wrong }`. The run report holds them under `prints`, with no change to its code.

- [ ] **Step 1: Write the failing tests: a right, a wrong and a doubtful turn, one not used, one whose file does not resolve, and a whole build that fails**

```rust edit path=tests/prints.rs
<<<<<<< find
//! listed, with its own shape; and the command never fails for what it finds.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::prints::{self, Outlier};
=======
//! listed, with its own shape; and the command does not fail for it. TRN-4 to TRN-7: a print listed as
//! turned from its plain part is compared with it by their corners; one no longer turned fails the
//! command, one in doubt is reported, and one that is not a stand-in is named with why.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::prints::{self, Doubt, Outlier};
>>>>>>> replace
<<<<<<< find
    assert!(dir.path().join("build/prints.json").is_file());
}
=======
    assert!(dir.path().join("build/prints.json").is_file());
}

/// A file of one flat face through four corners, on the plane z = 0.
fn face(description: &str, corners: [[i32; 2]; 4]) -> String {
    let corners = corners.map(|[x, y]| format!("{x} {y} 0")).join(" ");
    format!("0 {description}\n0 !LDRAW_ORG Part UPDATE 2026-08\n4 16 {corners}\n")
}

/// The corners of a face with no corner on the origin, which half a turn about z takes elsewhere.
const FACE: [[i32; 2]; 4] = [[10, 10], [50, 10], [50, 30], [10, 30]];
/// Half a turn about z.
const HALF_ABOUT_Z: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];

/// A library of the listed print 30231p02, whose face has `corners`, and its plain part, with a build
/// that turns the plain part as the list does.
fn listed(dir: &Path, corners: [[i32; 2]; 4]) {
    let end = json!({ "end": "stand_in", "part": "30231", "position": [0.0, 0.0, 0.0], "rotation": HALF_ABOUT_Z });
    let names = json!({ "names": { "30231": { "end": "exact" }, "30231p02": end } });
    write_files(
        dir,
        &[
            ("ldraw/parts/30231.dat", &face("Wing", FACE)),
            ("ldraw/parts/30231p02.dat", &face("Wing with Pattern", corners)),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", r#"{ "renames": [] }"#),
        ],
    );
}

/// What the check finds of the library in `dir`.
fn checked(dir: &Path) -> prints::Report {
    prints::check(&dir.join("build"), &Library::open(&dir.join("ldraw")).unwrap()).unwrap()
}

/// Runs the prints command in `dir`: whether it succeeded, and what it printed to stderr.
fn prints_command(dir: &Path) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["prints", "--build", "build", "--ldraw", "ldraw"])
        .current_dir(dir)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn says_nothing_of_a_listed_print_that_is_turned_as_listed() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), FACE.map(|[x, y]| [-x, -y]));
    let report = checked(dir.path());
    assert_eq!(report.turns, []);
    assert!(!report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert!(!stderr.contains("30231p02"), "{stderr}");
}

#[test]
fn fails_for_a_listed_print_that_is_no_longer_turned_though_a_corner_moved() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), [[10, 10], [50, 10], [50, 30], [10, 34]]);
    let report = checked(dir.path());
    assert_eq!(
        report.turns,
        [Doubt {
            print: "30231p02".to_owned(),
            plain: "30231".to_owned(),
            turned: 0.0,
            unturned: 75.0,
            wrong: true,
        }]
    );
    assert!(report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(!succeeded);
    for line in [
        "30231p02: 0.0% of the corners of its plain part, 30231, match as turned, and 75.0% without the turn: \
         correct or remove its entry in src/tables/names.rs\n",
        "error: a print listed as turned from its plain part no longer is\n",
    ] {
        assert!(stderr.contains(line), "{stderr}");
    }
    assert!(
        dir.path().join("build/prints.json").is_file(),
        "it fails once all is written"
    );
}

#[test]
fn reports_a_listed_turn_in_doubt_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), [[100, 100], [140, 100], [140, 130], [100, 130]]);
    let report = checked(dir.path());
    assert_eq!(report.turns.len(), 1);
    assert!(!report.fails());
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert!(
        stderr.contains(
            "30231p02: 0.0% of the corners of its plain part, 30231, match as turned, and 0.0% without the turn: \
             its turn is in doubt\n"
        ),
        "{stderr}"
    );
}

#[test]
fn undoes_only_the_listed_turn_when_the_plain_part_goes_through_a_rename() {
    let dir = tempfile::tempdir().unwrap();
    // The rename moves the plain part by 5, 7, so the print, no longer turned, has its face there.
    listed(dir.path(), FACE.map(|[x, y]| [x + 5, y + 7]));
    let end = json!({ "end": "stand_in", "part": "30231", "position": [-5.0, -7.0, 0.0], "rotation": HALF_ABOUT_Z });
    let names = json!({ "names": { "30231": { "end": "exact" }, "30231p02": end } });
    write_files(dir.path(), &[("build/names.json", &names.to_string())]);
    let report = checked(dir.path());
    assert_eq!((report.turns[0].turned, report.turns[0].unturned), (0.0, 100.0));
}

#[test]
fn names_each_listed_print_whose_turn_is_not_used_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let names = json!({ "names": {
        "30230p02": { "end": "stand_in", "part": "30230", "position": [0.0, 0.0, 0.0], "rotation": HALF_ABOUT_Z },
        "30230": { "end": "exact" },
        "30231p02": { "end": "exact" },
        "309p02": { "end": "no_shape", "reason": "failed" },
    } });
    let renames = json!({ "renames": [
        { "name": "30230p02", "kind": "redirect", "to": "30230p05", "position": [0.0, 0.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
    write_files(
        dir.path(),
        &[
            ("ldraw/parts/30230.dat", &face("Wing", FACE)),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", &renames.to_string()),
        ],
    );
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    for (print, why) in [
        (
            "30230p02",
            "it is now a rename to 30230p05, which its entry may have to move to",
        ),
        ("30231p02", "it is not drawn as a plain part"),
        ("309p02", "it draws no shape: failed"),
        ("98127pd7f", "the library has no such part"),
    ] {
        let line = format!("{print}: its turn in src/tables/names.rs is not used: {why}\n");
        assert!(stderr.contains(&line), "{stderr}");
    }
    assert_eq!(checked(dir.path()).unused_turns.len(), 4);
}

#[test]
fn says_once_that_a_listed_print_whose_file_does_not_resolve_was_not_compared() {
    let dir = tempfile::tempdir().unwrap();
    listed(dir.path(), FACE);
    let broken = "0 Wing with Pattern\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 missing.dat\n";
    write_files(dir.path(), &[("ldraw/parts/30231p02.dat", broken)]);
    let (succeeded, stderr) = prints_command(dir.path());
    assert!(succeeded, "{stderr}");
    assert_eq!(stderr.matches("30231p02: ").count(), 1, "{stderr}");
    assert!(
        stderr.contains("30231p02: not compared with its plain part: "),
        "{stderr}"
    );
}
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
//! only once all is written, when a reference check or the overlap check fails, or 3660 does not end
//! at an exact shape; it refuses sources that do not match their pins, or a missing viewer, before
//! any work.
=======
//! only once all is written, when a reference check or the overlap check fails, 3660 does not end at an
//! exact shape, or a listed print is no longer turned (TRN-4); it refuses sources that do not match their
//! pins, or a missing viewer, before any work.
>>>>>>> replace
<<<<<<< find
    assert!(dir.path().join("release/part-data-2.0.0.zip").is_file());
}

#[test]
=======
    assert!(dir.path().join("release/part-data-2.0.0.zip").is_file());
}

#[test]
fn fails_once_all_is_written_when_a_listed_print_is_no_longer_turned() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let sources = dir.path().join("sources");
    let wing = |description: &str| part(description, &cuboid([5, 5, -10], [40, 24, 10]));
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3004.dat", small().as_bytes()),
            Entry::File("ldraw/parts/3660.dat", small().as_bytes()),
            Entry::File("ldraw/parts/30231.dat", wing("Wing").as_bytes()),
            Entry::File("ldraw/parts/30231p02.dat", wing("Wing with Pattern").as_bytes()),
            Entry::Folder("ldraw/p/"),
            Entry::File("ldraw/LDConfig.ldr", b"0 LDraw.org Configuration File\n"),
            Entry::File("ldraw/CAlicense.txt", b"Attribution 2.0\n"),
            Entry::File("ldraw/CAlicense4.txt", b"Attribution 4.0 International\n"),
        ],
    );
    let mut pins = json(&dir.path().join("pins.json"));
    pins["ldraw"]["files"][0]["sha256"] = json!(sha256_file(&sources.join("complete.zip")).unwrap());
    write_files(dir.path(), &[("pins.json", &pins.to_string())]);
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("the build fails: a print listed as turned from its plain part no longer is\n"),
        "{stderr}"
    );
    let report = json(&dir.path().join("release/run-report.json"));
    assert_eq!(report["prints"]["turns"][0]["print"], "30231p02");
}

#[test]
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
                r#"{ "compared": 7, "outliers": [], "unresolved": { "3001p05": "a reference loop" } }"#,
=======
                r#"{ "compared": 7, "outliers": [], "unresolved": { "3001p05": "a reference loop" },
                     "turns": [ { "print": "309p02", "plain": "309", "turned": 60.0, "unturned": 55.0,
                                  "wrong": false } ],
                     "unused_turns": { "30231p02": "the library has no such part" } }"#,
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.prints.unresolved["3001p05"], "a reference loop");
=======
    assert_eq!(report.prints.unresolved["3001p05"], "a reference loop");
    assert_eq!(report.prints.turns[0].print, "309p02");
    assert_eq!(report.prints.unused_turns["30231p02"], "the library has no such part");
>>>>>>> replace
```

```rust edit path=tests/review.rs
<<<<<<< find
    let outliers = json!({ "compared": 1, "unresolved": {}, "outliers": [
=======
    let outliers = json!({ "compared": 1, "unresolved": {}, "turns": [], "unused_turns": {}, "outliers": [
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

```sh
cargo test --locked --test prints --test build --test run_report --test review
```

Expected: `prints` and `run_report` do not compile, since `Doubt`, `turns`, `unused_turns` and `fails` do not exist.

- [ ] **Step 3: Compare the corners, and report what was found**

```rust edit path=src/checks/prints.rs
<<<<<<< find
//! the build.

use std::collections::{BTreeMap, HashSet};
=======
//! the build. Each print the list in `tables::names` turns is compared with its plain part more closely,
//! by their corners, and fails the build when it is no longer turned (TRN-4 to TRN-7).

use std::array;
use std::collections::{BTreeMap, HashMap};
>>>>>>> replace
<<<<<<< find
use crate::connections::meta::turn;
=======
use crate::checks::overlap::percent;
use crate::connections::meta::{Matrix, turn};
>>>>>>> replace
<<<<<<< find
pub const BEYOND_LIMIT: f64 = 4.0;
=======
pub const BEYOND_LIMIT: f64 = 4.0;
/// How far apart, in LDU, a corner of a plain part and a corner of its print may lie and still match (TRN-4).
const MATCH: f64 = 0.5;
/// The share of a plain part's corners, in percent, that match when the listed turn is right (TRN-4).
const FITS: f64 = 95.0;
/// How many percentage points more match without the turn when the print is no longer turned (TRN-4).
const CLEARLY: f64 = 20.0;
>>>>>>> replace
<<<<<<< find
    pub unresolved: BTreeMap<String, String>,
=======
    pub unresolved: BTreeMap<String, String>,
    /// The listed turns that are wrong or in doubt, by the print's name; a right one is not among them
    /// (TRN-7).
    pub turns: Vec<Doubt>,
    /// The listed prints whose turn was not used, and so not checked, with why (TRN-6).
    pub unused_turns: BTreeMap<String, String>,
}

impl Report {
    /// Whether the check fails: a listed print is no longer turned from its plain part (TRN-4).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.turns.iter().any(|turn| turn.wrong)
    }
}

/// A listed print whose turn is wrong or in doubt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doubt {
    /// The print's name.
    pub print: String,
    /// The plain part it stands in as.
    pub plain: String,
    /// The share of the plain part's corners that match the print's as the list turns it, in percent.
    pub turned: f64,
    /// The share that match without the listed turn, in percent.
    pub unturned: f64,
    /// Whether so many more match without the turn that it is wrong, and not only in doubt.
    pub wrong: bool,
>>>>>>> replace
<<<<<<< find
    pub missing: Option<String>,
}
=======
    pub missing: Option<String>,
}

/// What comparing a print with its plain part found: whether it sits on it, and whether its listed turn is
/// wrong or in doubt.
type Compared = (Option<Outlier>, Option<Doubt>);
>>>>>>> replace
<<<<<<< find
/// print is a name that ends at a stand-in and is not itself a rename.
=======
/// print is a name that ends at a stand-in and is not itself a rename. Each print the list turns is also
/// compared with its plain part by their corners (TRN-4).
>>>>>>> replace
<<<<<<< find
    let renames: HashSet<String> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| rename.name)
        .collect();
    let mut prints: BTreeMap<&str, Vec<(&str, &Placed)>> = BTreeMap::new();
    for (name, end) in &ends {
        if let End::StandIn(placed) = end
            && !renames.contains(name)
=======
    let renames: HashMap<String, String> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| (rename.name, rename.to))
        .collect();
    let mut prints: BTreeMap<&str, Vec<(&str, &Placed)>> = BTreeMap::new();
    for (name, end) in &ends {
        if let End::StandIn(placed) = end
            && !renames.contains_key(name)
>>>>>>> replace
<<<<<<< find
    let compared: Vec<(&str, Result<Option<Outlier>>)> = prints
=======
    let compared: Vec<(&str, Result<Compared>)> = prints
>>>>>>> replace
<<<<<<< find
                        compare(print, plain, &print_points, plain_points)
=======
                        let doubt = names::listed_turn(print).and_then(|listed| {
                            doubt(print, plain, &print_points, plain_points.clone().collect(), &listed)
                        });
                        (compare(print, plain, &print_points, plain_points), doubt)
>>>>>>> replace
<<<<<<< find
    let mut report = Report::default();
    for (print, found) in compared {
        match found {
            Ok(outlier) => {
                report.compared += 1;
                report.outliers.extend(outlier);
=======
    let mut report = Report {
        unused_turns: unused_turns(&ends, &renames),
        ..Report::default()
    };
    for (print, found) in compared {
        match found {
            Ok((outlier, doubt)) => {
                report.compared += 1;
                report.outliers.extend(outlier);
                report.turns.extend(doubt);
>>>>>>> replace
<<<<<<< find
    report.outliers.sort_by(|a, b| a.print.cmp(&b.print));
=======
    report.outliers.sort_by(|a, b| a.print.cmp(&b.print));
    report.turns.sort_by(|a, b| a.print.cmp(&b.print));
>>>>>>> replace
<<<<<<< find
    })
}

=======
    })
}

/// The listed prints that do not stand in as a plain part by themselves, by where the names end, `ends`,
/// and the part each rename leads to, `renames`, each with why its turn is not used (TRN-6).
fn unused_turns(ends: &BTreeMap<String, End>, renames: &HashMap<String, String>) -> BTreeMap<String, String> {
    names::turned_prints()
        .filter_map(|print| {
            let why = match (renames.get(print), ends.get(print)) {
                (Some(to), _) => format!("it is now a rename to {to}, which its entry may have to move to"),
                (None, None) => "the library has no such part".to_owned(),
                (None, Some(End::StandIn(_))) => return None,
                (None, Some(End::NoShape { reason })) => format!("it draws no shape: {}", reason.as_str()),
                (None, Some(End::Exact | End::Renamed(_))) => "it is not drawn as a plain part".to_owned(),
            };
            Some((print.to_owned(), why))
        })
        .collect()
}

/// Whether the listed turn of `print`, `listed`, is wrong or in doubt, from the corners of the print,
/// `points`, and those of `plain` where the print's end places them, `plain_points`; none when it is right
/// (TRN-4).
fn doubt(print: &str, plain: &str, points: &[Point], plain_points: Vec<Point>, listed: &Matrix) -> Option<Doubt> {
    let corners = distinct(points.to_vec());
    let plain_corners = distinct(plain_points);
    let turned = matching(&plain_corners, &corners);
    if turned >= FITS {
        return None;
    }
    // A rotation's inverse is its transpose, and the listed turn is the last one the print's end applies.
    let back: Matrix = array::from_fn(|at| listed[3 * (at % 3) + at / 3]);
    let unturned: Vec<Point> = plain_corners.iter().map(|point| turn(&back, point)).collect();
    let unturned = matching(&unturned, &corners);
    Some(Doubt {
        print: print.to_owned(),
        plain: plain.to_owned(),
        turned,
        unturned,
        wrong: unturned - turned >= CLEARLY,
    })
}

/// `points` in order along x, each once.
fn distinct(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| {
        a[0].total_cmp(&b[0])
            .then(a[1].total_cmp(&b[1]))
            .then(a[2].total_cmp(&b[2]))
    });
    points.dedup();
    points
}

/// The share of `corners`, in percent, that lie within [`MATCH`] of one of `others`, which are in order
/// along x.
fn matching(corners: &[Point], others: &[Point]) -> f64 {
    let matched = corners.par_iter().filter(|corner| {
        let first = others.partition_point(|other| other[0] < corner[0] - MATCH);
        others[first..]
            .iter()
            .take_while(|other| other[0] <= corner[0] + MATCH)
            .any(|other| (0..3).map(|axis| (corner[axis] - other[axis]).powi(2)).sum::<f64>() <= MATCH * MATCH)
    });
    percent(matched.count() as u64, corners.len() as u64)
}

>>>>>>> replace
```

- [ ] **Step 4: Print it, and fail the command and the build for a wrong turn**

```rust edit path=src/main.rs
<<<<<<< find
    /// prints that do not sit on theirs, with their own shapes, into the build's folder.
=======
    /// prints that do not sit on theirs, with their own shapes, into the build's folder. Fails when a
    /// print listed as turned from its plain part no longer is.
>>>>>>> replace
<<<<<<< find
    /// exact shape, or a pair whose stops are known does not stop there.
=======
    /// exact shape, a pair whose stops are known does not stop there, or a print listed as turned from
    /// its plain part no longer is.
>>>>>>> replace
<<<<<<< find
        Command::Prints { build, ldraw } => prints_check(&build, &Library::open(&ldraw)?),
=======
        Command::Prints { build, ldraw } => {
            if prints_check(&build, &Library::open(&ldraw)?)?.fails() {
                bail!("{NOT_TURNED}");
            }
            Ok(())
        }
>>>>>>> replace
<<<<<<< find
const WRONG_STOP: &str = "a pair whose stops are known does not stop there";
=======
const WRONG_STOP: &str = "a pair whose stops are known does not stop there";
/// Why the build fails when a listed print is no longer turned from its plain part (TRN-4).
const NOT_TURNED: &str = "a print listed as turned from its plain part no longer is";
>>>>>>> replace
<<<<<<< find
    prints_check(&build, &files)?;
=======
    let prints = prints_check(&build, &files)?;
>>>>>>> replace
<<<<<<< find
        (joints.by_hand.fails(), WRONG_STOP),
=======
        (joints.by_hand.fails(), WRONG_STOP),
        (prints.fails(), NOT_TURNED),
>>>>>>> replace
<<<<<<< find
/// found there (CHK-13).
fn prints_check(build: &Path, library: &Library) -> Result<()> {
=======
/// found there (CHK-13, TRN-4 to TRN-7).
fn prints_check(build: &Path, library: &Library) -> Result<prints::Report> {
>>>>>>> replace
<<<<<<< find
        eprintln!("{print}: not compared with its plain part: {problem}");
    }
=======
        eprintln!("{print}: not compared with its plain part: {problem}");
    }
    for turn in &report.turns {
        eprintln!(
            "{}: {:.1}% of the corners of its plain part, {}, match as turned, and {:.1}% without the turn: {}",
            turn.print,
            turn.turned,
            turn.plain,
            turn.unturned,
            if turn.wrong {
                "correct or remove its entry in src/tables/names.rs"
            } else {
                "its turn is in doubt"
            }
        );
    }
    for (print, why) in &report.unused_turns {
        eprintln!("{print}: its turn in src/tables/names.rs is not used: {why}");
    }
>>>>>>> replace
<<<<<<< find
        report.outliers.len()
    );
    Ok(())
=======
        report.outliers.len()
    );
    Ok(report)
>>>>>>> replace
```

- [ ] **Step 5: Run the tests, then commit**

```sh
cargo test --locked --test prints --test build --test run_report --test review
yak stack format
yak stack check
git add src/checks/prints.rs src/main.rs tests
git commit -m "feat(checks): fail a build whose listed print is no longer turned"
```

Expected: all tests pass, no problem is reported, and one commit holds the six files.

### Task 3: Say it in the readme and the publishing steps

**Implements:** TRN-9

**Test:** `grep -q 'unused_turns' README.md && grep -q 'unused_turns' CONTRIBUTING.md && ! grep -q 'It never fails for what it finds' README.md`

**Files:**
- Modify: `README.md`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the names and the rule of Task 2.
- Produces: nothing another task needs.

- [ ] **Step 1: Describe the check, what fails a build, and what to read before publishing**

```md edit path=README.md
<<<<<<< find
`<folder>/prints/` for the review page. It never fails for what it finds, and the release's archive holds
neither.
=======
`<folder>/prints/` for the review page. It does not fail for those, and the release's archive holds neither.

LDraw draws a few prints turned from their plain part, so a short list in `src/tables/names.rs` turns the plain
part to match. For each print on it the command counts the corners of the plain part that match a corner of the
print, as turned and without the turn. A right turn, with 95% or more, is not mentioned. The command fails when
a turn is wrong: the share without it is at least 20 percentage points higher. It only reports a turn in doubt, and
a listed print whose turn is not used, with why. `<folder>/prints.json` holds these under `turns` and
`unused_turns`. The folder must come from the same version of the converter as the command.
>>>>>>> replace
<<<<<<< find
pairs is above the limit, the lookup's check fails, a joint whose stops are known stops elsewhere, or
`3660`, a common old part that once led nowhere, does not end at an exact shape.
=======
pairs is above the limit, the lookup's check fails, a joint whose stops are known stops elsewhere, a
print listed as turned from its plain part no longer is, or `3660`, a common old part that once led
nowhere, does not end at an exact shape.
>>>>>>> replace
```

```md edit path=CONTRIBUTING.md
<<<<<<< find
   added, removed or changed. `counts` gives the number of files in the archive and of names in
   `lookup.json`, for anyone who checks a release by them.
=======
   added, removed or changed. Under `prints`, read `turns`, the prints whose listed turn from their plain
   part is in doubt, and `unused_turns`, the listed prints whose turn was not used, with why: either may need
   its entry in `src/tables/names.rs` changed. A listed print can also be under `unresolved`, when its file
   could not be read. `counts` gives the number of files in the archive and of names in `lookup.json`, for
   anyone who checks a release by them.
>>>>>>> replace
```

- [ ] **Step 2: Check the spelling, then commit**

```sh
npm run spell
git add README.md CONTRIBUTING.md
git commit -m "docs: say how the turned prints are checked"
```

Expected: no unknown word, and one commit with the two files.

### Task 4: Live check

**Implements:** TRN-10

**Check:** Two full builds of the same sources release (the one `sources/pins.json` names) against the same previous release, one with the converter as it is on `main` and one with this branch's, both in a scratch folder with nothing published. Comparing their two `lookup.json` files shows changes only for `30230p02`, `30231p02`, `98127pd7f`, `309p02` and names that lead to them, each now with its placement. This branch's build passes, prints no line for any of the four, and no longer lists the two wings as off their plain part. In a throwaway copy with the four turns undone in the list, the shares it reports without the turn are close to the spec's table. Last, the owner opens a small design file holding each of the four prints beside its plain part, once in a viewer that draws LDraw's own files and once in the designer with this branch's package. In the designer each print is blank and faces as it does in the viewer. If the designer cannot take an unreleased package, that last look waits for the next release, and the handover says so.
