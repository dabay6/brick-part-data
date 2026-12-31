# Draw the old names 32531 and 32532 the way round their bricks were: implementation plan

**Goal:** A design that uses the old names `32531` or `32532` draws its brick the way round the old file had it, for as long as LDraw's redirects turn it wrongly.

**Architecture:** `build` in `src/tables/renames.rs` reads each redirect as one step, then combines the steps of a chain. The two wrong steps are corrected as they are read, from the library or from the previous release's table, so `renames.json`, and `names.json` and `lookup.json` written from it, follow with no change of their own. A correction that corrects nothing is listed in `tables.json`, printed by `tables` and `build`, and copied into the run report.

**Spec:** docs/specs/2026-12-31-renamed-bricks-turned-wrong-design.md

**Implements:** RDR-1 to RDR-8

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npx --no-install dabay6-commit-config check`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- Only the entries of `32531` and `32532` change, in `renames.json` and `lookup.json`.
- The wrong placement is position `0 0 0` with rotation `0 0 -1, 0 1 0, 1 0 0`, in color 16, compared with no tolerance (RDR-1).
- An unused correction never fails the build (RDR-4).
- Nothing is posted to LDraw (RDR-8).

## Decisions

Each is the session's call.

- **The list is a constant, `WRONG`, beside the code that reads redirects,** in the form of `TURNED` in `src/tables/names.rs`.
- **The corrections not used are a map from old name to reason,** as `unused_turns` is in `prints.json`: `unused_corrections` in `tables.json`, and `renames_unused_corrections` in `run-report.json`, beside `renames_left_out`. The reason says what to do, so the printed line and the two files say the same.
- **A run report made from a `tables.json` without the new field fails.** A build writes both with the same converter, so a missing field means the folder is not that build's.
- **An alias or color file with the same placement is not corrected.** RDR-1 speaks of a redirect. Such a file is reported as "not a redirect that can be followed".

## Review focus

- **Other names changing.** Task 1 pins that another redirect with the same turn keeps it. Task 3 compares every name of the real library.
- **A file that differs from LDraw's by one thing: position, turn, color or part.** Task 1 tries each.
- **A turn carried forward from release 2.0.7.** Task 1 pins a wrong one, a right one and none.
- **Tests that hold the exact output of `tables`.** Task 1 changes the one in `tests/tables.rs`.

### Task 1: Correct the two redirects, and list a correction that is not used

**Implements:** RDR-1, RDR-2, RDR-3, RDR-4, RDR-5, RDR-6

**Test:** `cargo test --locked --test renames --test tables`

**Files:**
- Modify: `src/tables/renames.rs`, `src/main.rs`
- Test: `tests/renames.rs`, `tests/tables.rs`

**Interfaces:**
- Consumes: `IDENTITY` (`src/connections/meta.rs`); `Step`, `part_name` and `Library::contains`.
- Produces: `Renames::unused_corrections: BTreeMap<String, String>`, and the same under `unused_corrections` in `tables.json`.

- [ ] **Step 1: Write the failing tests: the two names lead to their bricks unturned, and a correction that is not used is listed**

```rust edit path=tests/renames.rs
<<<<<<< find
//! out with the reason; the previous release's renames are carried forward when their files are gone.
=======
//! out with the reason; the previous release's renames are carried forward when their files are gone.
//! RDR-1, RDR-2 and RDR-4: the two redirects LDraw turns wrongly lead to their part unturned, and a
//! correction that is not used is listed with the reason.
>>>>>>> replace
<<<<<<< find
const HALF: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
=======
const HALF: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
/// The quarter turn LDraw's redirects 32531 and 32532 have wrong: `0 0 -1 0 1 0 1 0 0`.
const WRONG: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];
/// Why the correction of a name whose file the library lacks is not used.
const GONE: &str = "its file is gone; remove its entry from src/tables/renames.rs";
>>>>>>> replace
<<<<<<< find
#[test]
fn reads_back_the_table_it_writes() {
=======
/// A redirect to `to`, placed as `placed` says: its color, position and rotation.
fn redirect(to: &str, placed: &str) -> String {
    file(&format!("~Moved to {to}"), "Part", &format!("1 {placed} {to}.dat\n"))
}

/// The renames table of a library that holds the bricks 32531a and 32532a and `files`, by name, after a
/// release whose renames were `previous`.
fn bricks(files: &[(&str, String)], previous: &[Rename]) -> Renames {
    let dir = tempfile::tempdir().unwrap();
    let brick = file("Technic Brick", "Part", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n");
    let bricks = [("32531a", brick.clone()), ("32532a", brick)];
    for (name, text) in bricks.iter().chain(files) {
        write_files(dir.path(), &[(&format!("ldraw/parts/{name}.dat"), text)]);
    }
    renames::build(&Library::open(&dir.path().join("ldraw")).unwrap(), previous).unwrap()
}

/// LDraw's two redirects with the wrong turn, as they are in Update 2026-11.
fn wrong_redirects() -> [(&'static str, String); 2] {
    ["32531", "32532"].map(|name| (name, redirect(&format!("{name}a"), "16 0 0 0 0 0 -1 0 1 0 1 0 0")))
}

/// The two old names, each leading to its brick with `rotation`.
fn both(rotation: [f64; 9]) -> [Rename; 2] {
    ["32531", "32532"].map(|name| {
        rename(
            name,
            RenameKind::Redirect,
            &format!("{name}a"),
            [0.0; 3],
            rotation,
            None,
        )
    })
}

#[test]
fn leads_the_two_names_ldraw_turns_wrongly_to_their_bricks_unturned() {
    let table = bricks(&wrong_redirects(), &[]);
    assert_eq!(table.renames, both(IDENTITY));
    assert_eq!(table.unused_corrections, BTreeMap::new());
}

#[test]
fn keeps_only_its_own_placement_for_a_rename_that_leads_to_a_corrected_one() {
    let [first, second] = wrong_redirects();
    let older = ("4000", redirect("32531", "16 10 -8 0 0 0 1 0 1 0 -1 0 0"));
    let table = bricks(&[first, second, older], &[]);
    assert_eq!(
        table.renames[2],
        rename("4000", RenameKind::Redirect, "32531a", [10.0, -8.0, 0.0], QUARTER, None)
    );
}

#[test]
fn keeps_the_same_turn_of_any_other_redirect() {
    let [first, second] = wrong_redirects();
    let other = ("4000", redirect("32531a", "16 0 0 0 0 0 -1 0 1 0 1 0 0"));
    let table = bricks(&[first, second, other], &[]);
    assert_eq!(
        table.renames[2],
        rename("4000", RenameKind::Redirect, "32531a", [0.0; 3], WRONG, None)
    );
}

#[test]
fn follows_the_redirect_once_it_places_the_brick_otherwise() {
    let another_way = "its file places 32531a another way now; check that it is right, then remove its entry from \
                       src/tables/renames.rs";
    let another_part = "its file leads to 32532a now; check that it is right, then remove its entry from \
                        src/tables/renames.rs";
    let to =
        |part: &str, position, rotation, color| rename("32531", RenameKind::Redirect, part, position, rotation, color);
    for (part, placed, expected, reason) in [
        (
            "32531a",
            "16 0 0 0 1 0 0 0 1 0 0 0 1",
            to("32531a", [0.0; 3], IDENTITY, None),
            another_way,
        ),
        (
            "32531a",
            "16 0 0 0 0 0 1 0 1 0 -1 0 0",
            to("32531a", [0.0; 3], QUARTER, None),
            another_way,
        ),
        (
            "32531a",
            "16 0 -8 0 0 0 -1 0 1 0 1 0 0",
            to("32531a", [0.0, -8.0, 0.0], WRONG, None),
            another_way,
        ),
        (
            "32531a",
            "4 0 0 0 0 0 -1 0 1 0 1 0 0",
            to("32531a", [0.0; 3], WRONG, Some(4)),
            another_way,
        ),
        (
            "32532a",
            "16 0 0 0 0 0 -1 0 1 0 1 0 0",
            to("32532a", [0.0; 3], WRONG, None),
            another_part,
        ),
    ] {
        let [_, second] = wrong_redirects();
        let table = bricks(&[("32531", redirect(part, placed)), second], &[]);
        assert_eq!(table.renames[0], expected, "{placed}");
        assert_eq!(
            table.unused_corrections,
            [("32531".to_owned(), reason.to_owned())].into(),
            "{placed}"
        );
    }
}

#[test]
fn lists_the_correction_of_a_name_that_is_no_longer_a_redirect() {
    let [_, second] = wrong_redirects();
    let part = file("Technic Brick", "Part", "4 16 0 0 0 1 0 0 1 0 1 0 0 1\n");
    let table = bricks(&[("32531", part), second], &[]);
    let reason = "its file is not a redirect that can be followed; remove its entry from src/tables/renames.rs";
    assert_eq!(
        table.unused_corrections,
        [("32531".to_owned(), reason.to_owned())].into()
    );
}

#[test]
fn corrects_a_wrong_turn_carried_forward_and_lists_the_corrections_not_needed() {
    let unused: BTreeMap<String, String> = [("32531", GONE), ("32532", GONE)]
        .map(|(name, why)| (name.to_owned(), why.to_owned()))
        .into();
    let corrected = bricks(&[], &both(WRONG));
    assert_eq!(corrected.renames, both(IDENTITY));
    assert_eq!(corrected.unused_corrections, BTreeMap::new());
    let right = bricks(&[], &both(IDENTITY));
    assert_eq!(right.renames, both(IDENTITY));
    assert_eq!(right.unused_corrections, unused);
    assert_eq!(bricks(&[], &[]).unused_corrections, unused);
}

#[test]
fn reads_back_the_table_it_writes() {
>>>>>>> replace
<<<<<<< find
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::tables::renames::{self, LeftOut, Rename, RenameKind};
=======
use std::collections::BTreeMap;
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::tables::renames::{self, LeftOut, Rename, RenameKind, Renames};
>>>>>>> replace
```

```rust edit path=tests/tables.rs
<<<<<<< find
        "9999: left out of the renames: it places 2 files, not one\n"
    );
=======
        "9999: left out of the renames: it places 2 files, not one\n\
         32531: its correction is not used: its file is gone; remove its entry from src/tables/renames.rs\n\
         32532: its correction is not used: its file is gone; remove its entry from src/tables/renames.rs\n"
    );
>>>>>>> replace
<<<<<<< find
        json!({ "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }], "dropped": [] })
=======
        json!({
            "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }],
            "dropped": [],
            "unused_corrections": {
                "32531": "its file is gone; remove its entry from src/tables/renames.rs",
                "32532": "its file is gone; remove its entry from src/tables/renames.rs",
            },
        })
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --locked --test renames --test tables
```

Expected: `tests/renames.rs` does not compile, since `Renames` has no field `unused_corrections`. Run alone, `tests/tables.rs` fails in `writes_the_renames_and_catalog_tables_and_what_it_left_out`.

- [ ] **Step 3: Correct the two steps, and list and print what is not used**

```rust edit path=src/tables/renames.rs
<<<<<<< find
//! carried forward when LDraw has deleted their files (TBL-4, TBL-5).

use std::collections::{BTreeMap, HashMap, HashSet};
=======
//! carried forward when LDraw has deleted their files (TBL-4, TBL-5). Two redirects LDraw turns wrongly
//! are corrected (RDR-1).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
>>>>>>> replace
<<<<<<< find
use crate::connections::meta::{Matrix, multiply, turn};
=======
use crate::connections::meta::{IDENTITY, Matrix, multiply, turn};
>>>>>>> replace
<<<<<<< find
pub const REPORT_FILE: &str = "tables.json";
=======
pub const REPORT_FILE: &str = "tables.json";

/// The quarter turn LDraw's redirects 32531 and 32532 have wrong, row by row.
const WRONG_TURN: Matrix = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];
/// The redirects LDraw places wrongly: each old name, the part it leads to, and the position and rotation
/// its file gives that part, where the brick the old name stood for was at the origin and unturned (RDR-1).
const WRONG: [(&str, &str, Point, Matrix); 2] = [
    ("32531", "32531a", [0.0; 3], WRONG_TURN),
    ("32532", "32532a", [0.0; 3], WRONG_TURN),
];
>>>>>>> replace
<<<<<<< find
/// One entry of the renames table: an old name and the part it leads to, placed as the old name's
/// file placed it.
=======
/// One entry of the renames table: an old name and the part it leads to, placed as the old name's
/// file placed it, or as it should have when LDraw has it wrong (RDR-1).
>>>>>>> replace
<<<<<<< find
    pub dropped: Vec<Rename>,
}
=======
    pub dropped: Vec<Rename>,
    /// The corrections of LDraw's wrong redirects that corrected nothing, by old name, with why and what to
    /// do about it (RDR-4).
    pub unused_corrections: BTreeMap<String, String>,
}
>>>>>>> replace
<<<<<<< find
#[derive(Clone, Debug)]
struct Step {
=======
#[derive(Clone, Debug, PartialEq)]
struct Step {
>>>>>>> replace
<<<<<<< find
/// Builds the renames table from every redirect, alias and physical-color file directly in the
/// library's `parts/` folder, each led to the end of its chain, then carries forward each entry of
/// `previous` whose old name is no longer in the library, led on through this table (TBL-4, TBL-5).
=======
/// Puts the part `step` places at the origin, unturned, when `step` is `name`'s and is exactly what LDraw is
/// known to have wrong (RDR-1). Returns whether it was.
fn correct(name: &str, step: &mut Step) -> bool {
    let wrong = WRONG.iter().any(|(old, to, position, rotation)| {
        *old == name
            && *step
                == Step {
                    kind: RenameKind::Redirect,
                    to: format!("{to}.dat"),
                    position: *position,
                    rotation: *rotation,
                    color: MAIN_COLOR,
                }
    });
    if wrong {
        step.position = [0.0; 3];
        step.rotation = IDENTITY;
    }
    wrong
}

/// The corrections not in `used`, by old name, with why: what `library` and its renames' `steps` now hold
/// for the name, and what to do about the entry (RDR-4).
fn unused_corrections(
    library: &Library,
    steps: &BTreeMap<String, Step>,
    used: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    WRONG
        .iter()
        .filter(|(old, ..)| !used.contains(*old))
        .map(|(old, to, ..)| {
            let key = format!("{old}.dat");
            let found = match steps.get(&key).filter(|step| step.kind == RenameKind::Redirect) {
                Some(step) if part_name(&step.to) == *to => {
                    format!("its file places {to} another way now; check that it is right, then")
                }
                Some(step) => format!(
                    "its file leads to {} now; check that it is right, then",
                    part_name(&step.to)
                ),
                None if library.contains(&key) => "its file is not a redirect that can be followed;".to_owned(),
                None => "its file is gone;".to_owned(),
            };
            (
                (*old).to_owned(),
                format!("{found} remove its entry from src/tables/renames.rs"),
            )
        })
        .collect()
}

/// Builds the renames table from every redirect, alias and physical-color file directly in the
/// library's `parts/` folder, each led to the end of its chain, then carries forward each entry of
/// `previous` whose old name is no longer in the library, led on through this table (TBL-4, TBL-5). A
/// redirect LDraw is known to have wrong is corrected before it is followed, from the library or carried
/// forward (RDR-1, RDR-2).
>>>>>>> replace
<<<<<<< find
    let mut steps = BTreeMap::new();
    for (key, step) in found {
        match step {
            Ok(step) => {
                steps.insert(key, step);
=======
    let mut steps = BTreeMap::new();
    let mut corrected = BTreeSet::new();
    for (key, step) in found {
        match step {
            Ok(mut step) => {
                if correct(part_name(&key), &mut step) {
                    corrected.insert(part_name(&key).to_owned());
                }
                steps.insert(key, step);
>>>>>>> replace
<<<<<<< find
        let carried = Step::of(old);
=======
        let mut carried = Step::of(old);
        if correct(&old.name, &mut carried) {
            corrected.insert(old.name.clone());
        }
>>>>>>> replace
<<<<<<< find
    table.renames = ends
=======
    table.unused_corrections = unused_corrections(library, &steps, &corrected);
    table.renames = ends
>>>>>>> replace
<<<<<<< find
/// Writes what was left out of the renames table and which carried renames were dropped, as JSON,
/// for the run report and the change list.
=======
/// Writes what was left out of the renames table, which carried renames were dropped and which corrections
/// were not used, as JSON, for the run report and the change list.
>>>>>>> replace
<<<<<<< find
    let report = serde_json::json!({ "left_out": renames.left_out, "dropped": renames.dropped });
=======
    let report = serde_json::json!({
        "left_out": renames.left_out,
        "dropped": renames.dropped,
        "unused_corrections": renames.unused_corrections,
    });
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
/// at `previous` carried forward, and what it left out and dropped (TBL-4, TBL-5).
=======
/// at `previous` carried forward, and what it left out and dropped (TBL-4, TBL-5), and says which
/// corrections of LDraw's wrong redirects are not used (RDR-4).
>>>>>>> replace
<<<<<<< find
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
=======
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    for (name, why) in &table.unused_corrections {
        eprintln!("{name}: its correction is not used: {why}");
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test renames --test tables
yak stack format
yak stack check
git add src/tables/renames.rs src/main.rs tests/renames.rs tests/tables.rs
git commit -m "fix(tables): undo the turn LDraw gives two renamed bricks"
```

Expected: all tests pass, no problem is reported, and one commit holds the four files.

### Task 2: Show unused corrections in the run report, and say so in the documents

**Implements:** RDR-4, RDR-5, RDR-6

**Test:** `cargo test --locked --test run_report --test credits`

**Files:**
- Modify: `src/checks/report.rs`, `src/package/credits.rs`, `README.md`, `CONTRIBUTING.md`
- Test: `tests/run_report.rs`, `tests/credits.rs`

**Interfaces:**
- Consumes: `unused_corrections` in `tables.json` (Task 1).
- Produces: `RunReport::renames_unused_corrections: BTreeMap<String, String>`.

- [ ] **Step 1: Write the failing tests: the run report lists an unused correction, and the archive's readme names the two old names**

```rust edit path=tests/run_report.rs
<<<<<<< find
                         "dropped": [] });
=======
                         "dropped": [],
                         "unused_corrections": { "32531": "its file is gone" } });
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.renames_left_out[0]["name"], "4000");
=======
    assert_eq!(report.renames_left_out[0]["name"], "4000");
    assert_eq!(
        serde_json::to_value(&report).unwrap()["renames_unused_corrections"],
        json!({ "32531": "its file is gone" })
    );
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
#[test]
fn the_readme_says_how_a_reader_searches_for_a_part() {
=======
#[test]
fn the_readme_says_which_old_names_are_placed_otherwise_than_ldraw_places_them() {
    let readme = credits::readme(Version::parse("2.0.8").unwrap(), &Fits::default());
    let expected = "Two,\n  `32531` and `32532`, are not placed as LDraw's own files say when those turn the brick a \
                    quarter turn:\n  the brick each name stood for was not turned.";
    assert!(readme.contains(expected), "{expected}\n---\n{readme}");
}

#[test]
fn the_readme_says_how_a_reader_searches_for_a_part() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --locked --no-fail-fast --test run_report --test credits
```

Expected: `reports_what_each_check_found` and `the_readme_says_which_old_names_are_placed_otherwise_than_ldraw_places_them` fail; every other test passes.

- [ ] **Step 3: Read the list into the run report, and write the documents**

```rust edit path=src/checks/report.rs
<<<<<<< find
    pub renames_left_out: Vec<serde_json::Value>,
=======
    pub renames_left_out: Vec<serde_json::Value>,
    /// The corrections of LDraw's wrong redirects that were not used, by old name, with why, as the tables
    /// command wrote them (RDR-4).
    pub renames_unused_corrections: BTreeMap<String, String>,
>>>>>>> replace
<<<<<<< find
        renames_left_out: tables["left_out"].as_array().cloned().unwrap_or_default(),
=======
        renames_left_out: tables["left_out"].as_array().cloned().unwrap_or_default(),
        renames_unused_corrections: BTreeMap::deserialize(&tables["unused_corrections"])
            .with_context(|| format!("{} lists no unused corrections", renames::REPORT_FILE))?,
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
- `renames.json`: old LDraw names, each with the part it leads to and how that part is placed.
=======
- `renames.json`: old LDraw names, each with the part it leads to and how that part is placed. Two,
  `32531` and `32532`, are not placed as LDraw's own files say when those turn the brick a quarter turn:
  the brick each name stood for was not turned.
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
names an old file opens on the current part. Given the previous release's renames table with
`--previous`, it also carries forward the renames whose files LDraw has since deleted.
=======
names an old file opens on the current part. Two redirects, `32531` and `32532`, turn their brick a quarter
turn that the brick they stood for did not have, so a short list in `src/tables/renames.rs` corrects them, for as
long as LDraw's files have that turn. Given the previous release's renames table with
`--previous`, it also carries forward the renames whose files LDraw has since deleted.
>>>>>>> replace
<<<<<<< find
`<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason. `<folder>/names.json`
=======
`<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason, and under `unused_corrections` each correction on that list that was not used, with
why and what to do about it. `<folder>/names.json`
>>>>>>> replace
```

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
can also be under `unresolved`, when its file could not be read. `counts`
=======
can also be under `unresolved`, when its file could not be read. Read `renames_unused_corrections`, the old
   names whose placement is no longer corrected, with why: each says what to do with its entry in
   `src/tables/renames.rs`. `counts`
>>>>>>> replace
```

- [ ] **Step 4: Run every test, then commit**

```sh
cargo test --locked
yak stack format
yak stack check
git add src/checks/report.rs src/package/credits.rs README.md CONTRIBUTING.md tests/run_report.rs tests/credits.rs
git commit -m "feat(report): list the corrections of old names not used"
```

Expected: all tests pass, no problem is reported, and one commit holds the six files.

### Task 3: Live check, and the report to LDraw

**Implements:** RDR-3, RDR-7, RDR-8

**Check:** The `tables` command is run twice in a scratch folder, once by the converter as it is on `main` and once by this branch's, with nothing published. Both read the same inputs: the LDraw library and Rebrickable files that `sources/pins.json` names, one `shapes.json` that the `shapes` command wrote for the whole library, and the `renames.json` of release 2.0.7 as the previous one. Comparing the two `renames.json` files, and the two `names.json` files, shows a change for `32531` and `32532` and nothing else: both now lead to their part at the origin, unturned. Neither run lists a correction as unused. The `overlap` command, run on each result with the same solid grids and the pinned set models, finds 392 overlapping pairs before and 299 after; of those, pairs that hold a `32531a` or a `32532a` go from 93 to 0, and every other pair stays. The owner needs to run nothing. Seeing the bricks in line in the designer, in a set such as 10179-1, waits for the next release.

The handover also gives the owner two texts. The first is a sentence for the next release's notes: "The old names 32531 and 32532 now draw their bricks unturned; LDraw's own redirects turn them a quarter turn too far." The second is this report to LDraw, kept as `ldraw-report.md` in the work item's report folder, for the owner to post:

> **32531.dat and 32532.dat ("~Moved to") turn the part by 90 degrees and should not**
>
> The redirects 32531.dat (Update 2022-05) and 32532.dat (Update 2023-03) place 32531a.dat and 32532a.dat with a quarter turn about Y:
>
> `1 16 0 0 0 0 0 -1 0 1 0 1 0 0 32531a.dat`
>
> `1 16 0 0 0 0 0 -1 0 1 0 1 0 0 32532a.dat`
>
> Before they were redirects, 32531.dat and 32532.dat held the parts themselves (Update 2004-04, still so in the library at Update 2020-02), and faced the same way as 32531a.dat and 32532a.dat do now. With the turn, 16% of the old 32531's corners and 13% of the old 32532's lie within about 1 LDU of a corner of the new part. Without it, 99% of both do, and the bounding boxes are the same.
>
> So a model that uses the old numbers now shows these bricks sideways, through their neighbors. In the OMR this can be seen in 10030-1, 10179-1, 10256-1 and 21318-1.
>
> The lines should be:
>
> `1 16 0 0 0 1 0 0 0 1 0 0 0 1 32531a.dat`
>
> `1 16 0 0 0 1 0 0 0 1 0 0 0 1 32532a.dat`
