# Give every print one route to its plain part, and check what models and prints draw: implementation plan

**Goal:** Give each Rebrickable part number an LDraw name that the lookup alone turns into a part, so a print has one plain part everywhere the package names one; list every number that draws another part than in the release before; and check the set models, the prints and the newly converted parts by where each name ends.

**Architecture:** The catalog table is built from the name endings the first plan works out (`names.json`) instead of the renames table, and holds names, not drawn parts. A new module, `package::drawn`, reads which part each number draws in this release and the one before. The overlap check resolves each model part through the same endings and counts the names with no shape, and a new check, `checks::prints`, compares each print's bounding box with its plain part's. The run report and the review sample take in what these find.

**Spec:** docs/specs/2026-12-17-names-that-reach-a-shape-design.md

**Implements:** PTP-3, PTP-4, CHK-12, CHK-13, CHK-15, CHK-17

This is the third and last of three stacked plans for the spec, each its own pull request: the first (which files are converted and where each name ends) is merged; the second (`lookup.json` and format 2) is on `feat/part-data-lookup`, which this branch, `feat/print-to-plain-route`, is stacked on. Release 2.0.0 is built after this one is merged.

All the code below was written and run first in a scratch copy of the branch: each task's tests pass on its own code, and a whole 2.0.0 build of the pinned sources passes. Figures marked "measured" come from that build.

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed (REP-1). This plan adds no dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- PTP-3: the name is the LDraw file Rebrickable maps, even when it ends at a part not for picking. Only when that name is not in the lookup or ends at no shape, or there is no mapped file, is a name found another way: the equal number TBL-1 allows (only with no `LD` row), then the `P` row's plain part; and then only when it ends at a part that is for picking. `renamed` and `print_of` go; `shown_plain: true` marks a name from a `P` row. A mapped name that ends at no shape is kept when no other is found. A name not in the lookup is not listed.
- PTP-4: the drawn part is the exact part the name ends at in the lookup; in a format-1 release it is the table's `file`. The change list gives only the count, pointing to the run report.
- OUT-1c as amended: the catalog table's part numbers and `file` names, and the lookup's names and entries, keep their names and meaning in every format version.
- CHK-12: counts by reason in the run report and the index's check results, compared and not a gate; `3660` must end at an exact shape or the build fails.
- CHK-13: more than 4 LDU beyond the plain part's box on any side, or not overlapping it, is listed; up to 20 of them join the review sample. CHK-15: up to 10 parts of each of KND-1's items join it, at random with the version as the seed. Neither is a gate.
- CHK-17: a stand-in is checked with its plain part's grid, at the placement its end carries; a part with no shape is skipped and counted by its reason.
- No product name in any name, path or file name; no machine, person's computer or other project's repository or work item named in anything committed (LIC-3, the spec's anti-goals).

## Decisions

- **`matched` stays in the catalog table,** as `mapping` or `number`. On an entry with `shown_plain` it says how the plain part's number got its name. The spec removes only `renamed` and `print_of`. Session's call.
- **The coverage share (CHK-8) counts the numbers whose name draws a part,** not those with a `file`, since a `file` can now end at no shape. Measured: 29,682 of 65,118 numbers (45.58%), against 41.87% in 1.0.1. Session's call.
- **The `tables` command now works out the names' ends before the catalog table,** which needs them, so its two lines of output swap places.
- **PTP-4 compares only the numbers both releases hold.** A number new to Rebrickable, or gone from it, is not a change of route. A number that began or stopped drawing is listed, with no part on that side. Measured against 1.0.1: 2,622 numbers, of which 2,428 drew nothing before, 194 drew another part, and none stopped drawing. Session's call.
- **`package --previous` still takes the release before's index, and now reads the catalog table and lookup beside it.** They lie together in the unpacked archive, as the workflow and `build` already give them, so no new flag is needed. The list goes in `redrawn.json`, a working file that is not packed, from which the run report copies it. Session's call.
- **The change list gains `catalog`,** holding `redrawn`, the count, and `listed_in`, `run-report.json`; it is `null` for the first release.
- **A part a model carries itself is not looked up** (LKP-6): it is skipped with a reason of its own and is not counted as a name with no shape. A name that is neither carried nor in the lookup is counted as `unknown`. Measured: none of the 601 carried parts the models place has a library file's name, so no pair is lost by this. Session's call.
- **CHK-12 counts both distinct names and times placed, by reason,** and gives each model's own total of placed parts with no shape, which is what the spec's Intent measured for 1.0.0. No code holds those 1.0.0 totals: the live check compares them by eye, once. Session's call.
- **The `3660` check runs only in the `build` command,** as a failure beside the others once all is written. `package` can be run on any library, such as the small ones its tests use. The name is a constant in `src/main.rs`. Session's call.
- **The print check has a command of its own, `prints`** (RUN-1), run by `build` after the overlap check. It compares prints only, not renames that lead to a print, since a rename draws the same print. Measured: 8,132 prints compared in under 2 seconds, and 2 listed, `30230p02` (30.2 LDU beyond) and `30231p02` (10.0 LDU beyond).
- **A listed print is converted as its own shape for the review page only,** into `prints/` in the build's folder. A print that stands in is not in the index, so without this the page would have nothing to draw for it. The archive packs only the files the index names, so it is never published. The page names the plain part drawn for it. Session's call.
- **The overlap limit does not change.** Measured with prints checked as their plain parts: 392 of 129,505 pairs share a cube, 0.3027%, against a limit of 0.5568%.

## Review focus

- **A Rebrickable part mapped to a part not for picking, and one that would reach such a part another way.** The first keeps its name, the second gets none. Pinned by `3010`, `3010pr0001` and `3011` in `tests/catalog.rs` (Task 1).
- **A format-1 release before this one.** Its archive has no `lookup.json`, and reading one must not be tried. Pinned by `lists_the_numbers_a_format_1_release_drew_as_another_part` in `tests/drawn.rs` (Task 2).
- **An index written before names with no shape were counted** (1.0.1's) must still read. Pinned by the `no_shape` assertion in `tests/index.rs` (Task 3).
- **A print whose plain name is a rename that moves or turns it.** The plain part's box must be placed first. Pinned by `4000p01` in `tests/prints.rs` (Task 4).
- **A print whose own file does not resolve.** It is listed apart and fails nothing. Pinned by `3001p05` in `tests/prints.rs` (Task 4).
- **A sampled print on the review page.** The page refuses a part it cannot find. Pinned by `shows_a_print_that_does_not_sit_on_its_plain_part_with_its_own_shape` in `tests/review.rs` (Task 4).

### Task 1: Name each Rebrickable part by the lookup alone

**Implements:** PTP-3

**Test:** `cargo test --locked --test catalog --test tables --test results --test run_report --test credits`

**Files:** `tests/catalog.rs`, `tests/credits.rs`, `tests/results.rs`, `tests/run_report.rs`, `tests/tables.rs`, `README.md`, `src/checks/report.rs`, `src/checks/results.rs`, `src/main.rs`, `src/package/credits.rs`, `src/tables/catalog.rs`, `src/tables/names.rs`

**Interfaces:**
- Consumes: `tables::names::{End, Names, Selected}` and `names::{work_out, read}` (the first plan).
- Produces: `End::drawn(&self, name) -> Option<&str>`, the part a name draws; `Selected::name`; `Names::offered() -> BTreeSet<String>`, the converted parts a parts picker offers; `catalog::build(&CatalogFiles, &BTreeMap<String, End>, &BTreeSet<String>) -> Catalog`; `CatalogPart { number, file, matched, shown_plain }`; `results::coverage(build: &Path)`, which now takes the build's folder.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/catalog.rs
<<<<<<< find
//! TBL-1, TBL-2 and TBL-3: each catalog part number reaches the published LDraw part its mapping
//! names, through the renames table, or its plain part's when it is a print; with no mapping, the
//! published part of its own name; else it is listed with no file. Each color number gets its LDraw
//! color, if it has one.
=======
//! TBL-1, TBL-3 and PTP-3: each catalog part number gets the LDraw name its mapping gives, whatever it
//! draws through a rename or a print; only when that draws nothing, or there is none, the name equal to
//! its number or its plain part's, when a parts picker offers what it draws; else the mapped name with
//! the reason it draws nothing, or no name. Each color number gets its LDraw color, if it has one.
>>>>>>> replace
<<<<<<< find
use std::collections::BTreeSet;
=======
use std::collections::{BTreeMap, BTreeSet};
>>>>>>> replace
<<<<<<< find
use brick_part_data::tables::renames::{Rename, RenameKind};
=======
use brick_part_data::tables::names::{End, Placed, Reason};
>>>>>>> replace
<<<<<<< find
         3009,Brick 1 x 6,11,Plastic\n\
=======
         3009,Brick 1 x 6,11,Plastic\n\
         3010,\"Brick 1 x 4, Old Mold\",11,Plastic\n\
         3010pr0001,\"Brick 1 x 4, Old Mold, Printed\",11,Plastic\n\
         3011,\"Brick 2 x 4, Obsolete\",11,Plastic\n\
         3012pr0001,Sticker on a Brick 2 x 4,11,Plastic\n\
>>>>>>> replace
<<<<<<< find
         3009,LD,n/a,True,True\n",
=======
         3009,LD,n/a,True,True\n\
         3010,LD,3010old,True,True\n\
         3012pr0001,LD,3012d01,True,True\n",
>>>>>>> replace
<<<<<<< find
         P,3006pr0001,3006\n",
=======
         P,3006pr0001,3006\n\
         P,3010pr0001,3010\n\
         P,3012pr0001,3001\n",
>>>>>>> replace
<<<<<<< find
fn published() -> BTreeSet<String> {
=======
/// Where each name ends: 3001 to 3007 and 3011 drawn as themselves, old names and a print drawn as
/// others, and names that draw nothing.
fn ends() -> BTreeMap<String, End> {
    let placed = |part: &str| Placed {
        part: part.to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    };
    let exact = ["3001", "3002", "3003", "3004", "3005", "3006", "3007", "3010a", "3011"];
    exact
        .map(|name| (name, End::Exact))
        .into_iter()
        .chain([
            ("3005old", End::Renamed(placed("3005"))),
            ("3006p01", End::StandIn(placed("3006"))),
            ("3010old", End::Renamed(placed("3010a"))),
            ("3008", End::NoShape { reason: Reason::Failed }),
            (
                "3012d01",
                End::NoShape {
                    reason: Reason::Sticker,
                },
            ),
        ])
        .map(|(name, end)| (name.to_owned(), end))
        .collect()
}

/// The converted parts a parts picker offers: not 3010a nor 3011, which are obsolete.
fn offered() -> BTreeSet<String> {
>>>>>>> replace
<<<<<<< find
fn renames() -> Vec<Rename> {
    vec![Rename {
        name: "3005old".to_owned(),
        kind: RenameKind::Redirect,
        to: "3005".to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    }]
=======
fn table(dir: &Path) -> catalog::Catalog {
    files(dir);
    catalog::build(&CatalogFiles::read(dir).unwrap(), &ends(), &offered())
>>>>>>> replace
<<<<<<< find
fn part(
    number: &str,
    file: Option<&str>,
    matched: Option<Matched>,
    renamed: Option<&str>,
    print_of: Option<&str>,
) -> CatalogPart {
=======
fn part(number: &str, file: Option<&str>, matched: Option<Matched>, shown_plain: bool) -> CatalogPart {
>>>>>>> replace
<<<<<<< find
        renamed: renamed.map(str::to_owned),
        print_of: print_of.map(str::to_owned),
=======
        shown_plain,
>>>>>>> replace
<<<<<<< find
fn each_part_number_reaches_its_published_part_or_none() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    let mapping = Some(Matched::Mapping);
=======
fn each_part_number_gets_its_mapped_name_or_one_found_another_way() {
    let dir = tempfile::tempdir().unwrap();
    let mapping = Some(Matched::Mapping);
>>>>>>> replace
<<<<<<< find
        table.parts,
=======
        table(dir.path()).parts,
>>>>>>> replace
<<<<<<< find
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
=======
            part("003383", None, None, false),
            part("3001", Some("3001"), mapping, false),
            part("3001pr0001", Some("3001"), mapping, true),
            part("3002", Some("3002"), mapping, false),
            part("3003", Some("3003"), mapping, false),
            part("3004", Some("3004"), Some(Matched::Number), false),
            part("3005", Some("3005old"), mapping, false),
            part("3006", Some("3006"), mapping, false),
            part("3006pr0001", Some("3006p01"), mapping, false),
            part("3007", Some("3008"), mapping, false),
            part("3009", None, None, false),
            part("3010", Some("3010old"), mapping, false),
            part("3010pr0001", None, None, false),
            part("3011", None, None, false),
            part("3012pr0001", Some("3001"), mapping, true),
>>>>>>> replace
<<<<<<< find
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    let color = |number, ldraw| CatalogColor { number, ldraw };
=======
    let dir = tempfile::tempdir().unwrap();
    let table = table(dir.path());
    let color = |number, ldraw| CatalogColor { number, ldraw };
>>>>>>> replace
<<<<<<< find
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    catalog::write(&table, dir.path()).unwrap();
=======
    let dir = tempfile::tempdir().unwrap();
    let table = table(dir.path());
    catalog::write(&table, dir.path()).unwrap();
>>>>>>> replace
<<<<<<< find
        serde_json::json!({ "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" })
=======
        serde_json::json!({ "number": "3001pr0001", "file": "3001", "matched": "mapping", "shown_plain": true })
    );
    assert_eq!(
        written["parts"][1],
        serde_json::json!({ "number": "3001", "file": "3001", "matched": "mapping" })
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
        "cache them by the release's `version`.",
=======
        "cache them by the release's `version`.",
        "With `shown_plain`, that name is\nthe plain part of a printed part, which a reader shows as a stand-in.",
>>>>>>> replace
```

```rust edit path=tests/results.rs
<<<<<<< find
//! the catalog's part numbers that reach a published shape.
=======
//! the catalog's part numbers whose name draws a part.
>>>>>>> replace
<<<<<<< find
}

#[test]
fn coverage_is_the_share_of_part_numbers_the_catalog_gives_a_file() {
=======
}

/// Where the names end: 3001 drawn as itself, 3001old as 3001, and 3001d01, a sticker, as nothing.
fn names() -> serde_json::Value {
    json!({ "names": {
        "3001": { "end": "exact" },
        "3001old": { "end": "renamed", "part": "3001", "position": [0.0, 0.0, 0.0],
                     "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
        "3001d01": { "end": "no_shape", "reason": "sticker" },
    } })
}

#[test]
fn coverage_is_the_share_of_part_numbers_whose_name_draws_a_part() {
>>>>>>> replace
<<<<<<< find
        { "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" },
=======
        { "number": "3001pr0001", "file": "3001old", "matched": "mapping" },
>>>>>>> replace
<<<<<<< find
        { "number": "bb0001" },
=======
        { "number": "bb0001", "file": "3001d01", "matched": "mapping" },
>>>>>>> replace
<<<<<<< find
    write_files(dir.path(), &[("catalog.json", &catalog.to_string())]);
=======
    write_files(
        dir.path(),
        &[
            ("catalog.json", &catalog.to_string()),
            ("names.json", &names().to_string()),
        ],
    );
>>>>>>> replace
<<<<<<< find
        coverage(&dir.path().join("catalog.json")).unwrap(),
=======
        coverage(dir.path()).unwrap(),
>>>>>>> replace
<<<<<<< find
    assert_eq!(coverage(&dir.path().join("catalog.json")).unwrap().percent, 0.0);
=======
    assert_eq!(coverage(dir.path()).unwrap().percent, 0.0);
>>>>>>> replace
<<<<<<< find
        coverage(&dir.path().join("catalog.json"))
=======
        coverage(dir.path())
>>>>>>> replace
<<<<<<< find
        &[(
            "catalog.json",
            r#"{ "parts": [ { "number": "3001", "file": "3001" } ] }"#,
        )],
=======
        &[
            (
                "catalog.json",
                r#"{ "parts": [ { "number": "3001", "file": "3001" } ] }"#,
            ),
            ("names.json", &names().to_string()),
        ],
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
            ("catalog.json", &catalog.to_string()),
=======
            ("catalog.json", &catalog.to_string()),
            ("names.json", r#"{ "names": { "3001": { "end": "exact" } } }"#),
>>>>>>> replace
```

```rust edit path=tests/tables.rs
<<<<<<< find
//! TBL-1 to TBL-5, NAM-1 and NAM-2 from the command line: the tables command writes the renames table,
//! the catalog table, what it left out and where every name ends, and carries forward the previous
//! release's renames.
=======
//! TBL-1 to TBL-5, PTP-3, NAM-1 and NAM-2 from the command line: the tables command writes the
//! renames table, the catalog table, what it left out and where every name ends, and carries forward
//! the previous release's renames.
>>>>>>> replace
<<<<<<< find
        "1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n\
         3 names: 1 exact, 1 renamed, 0 stand-in, 1 no shape\n"
=======
        "3 names: 1 exact, 1 renamed, 0 stand-in, 1 no shape\n\
         1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n"
>>>>>>> replace
<<<<<<< find
            { "number": "3001", "file": "3001", "matched": "mapping", "renamed": "3001old" },
=======
            { "number": "3001", "file": "3001old", "matched": "mapping" },
>>>>>>> replace
<<<<<<< find
        "2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n\
         4 names: 1 exact, 2 renamed, 0 stand-in, 1 no shape\n"
=======
        "4 names: 1 exact, 2 renamed, 0 stand-in, 1 no shape\n\
         2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n"
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test catalog --test tables --test results --test run_report --test credits`
Expected: FAIL: `CatalogPart` has no field `shown_plain`, and `catalog::build` takes other arguments.

- [ ] **Step 3: Write the code**

```markdown edit path=README.md
<<<<<<< find
`<folder>/catalog.json` gives each of Rebrickable's part numbers the part it is drawn with, through
a printed part's plain part where it needs to, or none, and each of its color numbers its LDraw
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
=======
`<folder>/catalog.json` gives each of Rebrickable's part numbers the LDraw name it is drawn as, or
none, and each of its color numbers its LDraw color. The name is the one Rebrickable maps the number to,
which may be an old name or a print: what it draws is where that name ends, so a print has one plain
part everywhere. Only a number whose mapped name draws nothing, or that has none, takes a name found
another way: the name equal to its number, or the name of the part Rebrickable says it is a print of,
marked `shown_plain`. `<folder>/tables.json` lists the files left out of the renames and the carried renames
>>>>>>> replace
<<<<<<< find
It writes the index, the lookup, the color table, the change list, the credits, a readme and the
license texts into `<folder>`, then packs them with every part's files into
`<release>/part-data-2.0.0.zip`, beside a `SHA256SUMS` that lists its checksum. The lookup maps every
name a design can use to what it draws, in a few characters: a part drawn as itself, with which
files it has; a part drawn in its place, as a rename or as the plain part of a print, with how it is
placed and colored; or no shape, with why. The command fails, once all is written, when the lookup
lacks a name a design can use, holds a name that leads to no part drawn as itself, or does not agree
with the index on a part's files. The index gives every part's files with their checksums,
whether its grid is suspect, its authors and licenses, and why it lacks any output; it also records
the converter's commit, the Rust toolchain and the pins it was built from, and the check results the
next release compares against:
the overlap check's share and pairs, and the share of Rebrickable's part numbers that reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is the index's
format version, MINOR goes up when the sources change, and PATCH when only the converter does. Given
the previous release's index with `--previous`, the command checks the version follows it and lists
the parts added, removed, renamed and changed since; the first release of a format version is
=======
It writes the index, the lookup, the color table, the change list, the credits, a readme and the license
texts into `<folder>`, then packs them with every part's files into `<release>/part-data-2.0.0.zip`,
beside a `SHA256SUMS` that lists its checksum. The lookup maps every name a design can use to what it
draws, in a few characters: a part drawn as itself, with which files it has; a part drawn in its place,
as a rename or as the plain part of a print, with how it is placed and colored; or no shape, with why.
The command fails, once all is written, when the lookup lacks a name a design can use, holds a name that
leads to no part drawn as itself, or does not agree with the index on a part's files. The index gives
every part's files with their checksums, whether its grid is suspect, its authors and licenses, and why
it lacks any output; it also records the converter's commit, the Rust toolchain and the pins it was built
from, and the check results the next release compares against: the overlap check's share and pairs, and
the share of Rebrickable's part numbers that reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is
the index's format version, MINOR goes up when the sources change, and PATCH when only the converter
does. Given the previous release's index with `--previous`, the command checks the version follows it and
lists the parts added, removed, renamed and changed since; the first release of a format version is
>>>>>>> replace
<<<<<<< find
It checks every source against its pins and the version against the release before, unpacks the
libraries into `<empty folder>`, runs each command above on every part, and packages the release into
`<release>`, beside `run-report.json`: the sources, how many parts have each output, every part that
failed one and why, what each check found set against the release before, the ten largest files, and
the run's wall time, processor, threads and peak memory; and `review.html`, a page to open by
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since; given also the
folder its archive and run report were downloaded into, with `--previous-assets`, the run report sets
the archive's size and the wall time against that release's. The run report also gives the size of
=======
It checks every source against its pins and the version against the release before, unpacks the libraries
into `<empty folder>`, runs each command above on every part, and packages the release into `<release>`,
beside `run-report.json`: the sources, how many parts have each output, every part that failed one and
why, what each check found set against the release before, the ten largest files, and the run's wall
time, processor, threads and peak memory; and `review.html`, a page to open by double-clicking that draws
a sample of the parts, their connection points and their solid grids, and lists the files the draft
release must hold, for looking over before the release is published. Given the previous release's
unpacked archive with `--previous`, it carries its renames forward and lists the changes since; given
also the folder its archive and run report were downloaded into, with `--previous-assets`, the run report
sets the archive's size and the wall time against that release's. The run report also gives the size of
>>>>>>> replace
<<<<<<< find
connection points, and each printed part converted as its own shape. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, the
share of overlapping pairs is above the limit, or the lookup's check fails.
=======
connection points, and each printed part converted as its own shape. It fails, once all is written, when
a part differs from a reference that is not stale, a placement is wrong, the share of overlapping pairs
is above the limit, or the lookup's check fails.
>>>>>>> replace
```

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::tables::catalog::CATALOG_FILE;
=======
>>>>>>> replace
<<<<<<< find
            coverage: results::coverage(&build.join(CATALOG_FILE))?,
=======
            coverage: results::coverage(build)?,
>>>>>>> replace
```

```rust edit path=src/checks/results.rs
<<<<<<< find

use std::fs;
=======

use std::collections::BTreeMap;
use std::fs;
>>>>>>> replace
<<<<<<< find
use crate::tables::catalog::CATALOG_FILE;
=======
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::names::{self, End, NAMES_FILE};
>>>>>>> replace
<<<<<<< find
/// Fails when the overlap report or the catalog table cannot be read.
=======
/// Fails when the overlap report, the catalog table or the names' ends cannot be read.
>>>>>>> replace
<<<<<<< find
        coverage: coverage(&build.join(CATALOG_FILE))?,
=======
        coverage: coverage(build)?,
>>>>>>> replace
<<<<<<< find
/// The share of the part numbers in the catalog table at `path` that reach a published shape: those
/// the table gives a file.
=======
/// The share of the part numbers in the catalog table of the build in `build` that reach a published
/// shape: those whose name draws a part.
>>>>>>> replace
<<<<<<< find
/// Fails when the file cannot be read or holds no list of parts.
pub fn coverage(path: &Path) -> Result<Coverage> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
=======
/// Fails when the table or the names' ends cannot be read, or the table holds no list of parts.
pub fn coverage(build: &Path) -> Result<Coverage> {
    let path = build.join(CATALOG_FILE);
    let ends: BTreeMap<String, End> = names::read(&build.join(NAMES_FILE))?;
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
>>>>>>> replace
<<<<<<< find
    let reached = u64::try_from(parts.iter().filter(|part| part.get("file").is_some()).count())?;
=======
    let draws = |part: &&serde_json::Value| {
        part["file"]
            .as_str()
            .is_some_and(|name| ends.get(name).is_some_and(|end| end.drawn(name).is_some()))
    };
    let reached = u64::try_from(parts.iter().filter(draws).count())?;
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use std::collections::BTreeMap;
=======
use std::collections::{BTreeMap, BTreeSet};
>>>>>>> replace
<<<<<<< find
use brick_part_data::tables::names::{self, Selected};
=======
use brick_part_data::tables::names::{self, End, Selected};
>>>>>>> replace
<<<<<<< find
    /// Write the renames table, the catalog table and where every name a design can use ends, from
    /// the LDraw library, Rebrickable's files and the shapes list.
=======
    /// Write the renames table, where every name a design can use ends and the catalog table, from the
    /// LDraw library, Rebrickable's files and the shapes list.
>>>>>>> replace
<<<<<<< find
    let shape_list = build.join(convert::LIST_FILE);
    catalog_table(&args.sources, &shape_list, &table, &build)?;
    names_table(&files, &table.renames, &shape_list, &build)?;
=======
    let (ends, offered) = names_table(&files, &table.renames, &build.join(convert::LIST_FILE), &build)?;
    catalog_table(&args.sources, &table, &ends, &offered, &build)?;
>>>>>>> replace
<<<<<<< find
    catalog_table(rebrickable, shapes, &table, out)?;
    names_table(&library, &table.renames, shapes, out)
=======
    let (ends, offered) = names_table(&library, &table.renames, shapes, out)?;
    catalog_table(rebrickable, &table, &ends, &offered, out)
>>>>>>> replace
<<<<<<< find
/// Writes into `out` the catalog table, from Rebrickable's files in `rebrickable`, the renames
/// `table` and the shapes list at `shapes` (TBL-1 to TBL-3).
fn catalog_table(rebrickable: &Path, shapes: &Path, table: &Renames, out: &Path) -> Result<()> {
    let catalog = catalog::build(
        &catalog::CatalogFiles::read(rebrickable)?,
        &table.renames,
        &catalog::published(shapes)?,
    );
=======
/// Writes into `out` the catalog table, from Rebrickable's files in `rebrickable`, where every name
/// ends, `ends`, and the parts a parts picker offers, `offered` (TBL-1, TBL-3, PTP-3), and counts what
/// it reached beside the renames `table`'s.
fn catalog_table(
    rebrickable: &Path,
    table: &Renames,
    ends: &BTreeMap<String, End>,
    offered: &BTreeSet<String>,
    out: &Path,
) -> Result<()> {
    let catalog = catalog::build(&catalog::CatalogFiles::read(rebrickable)?, ends, offered);
>>>>>>> replace
<<<<<<< find
    let reached = catalog.parts.iter().filter(|part| part.file.is_some()).count();
=======
    let coverage = results::coverage(out)?;
>>>>>>> replace
<<<<<<< find
        "{} renames, {} left out, {} dropped; {reached} of {} catalog part numbers reach a shape",
=======
        "{} renames, {} left out, {} dropped; {} of {} catalog part numbers reach a shape",
>>>>>>> replace
<<<<<<< find
        catalog.parts.len()
=======
        coverage.reached,
        coverage.parts
>>>>>>> replace
<<<<<<< find
/// list at `shapes` says which parts have a shape (NAM-1, NAM-2).
fn names_table(library: &Library, renames: &[Rename], shapes: &Path, out: &Path) -> Result<()> {
    let ends = names::work_out(library, renames)?.after_shapes(&catalog::published(shapes)?);
=======
/// list at `shapes` says which parts have a shape (NAM-1, NAM-2). Returns those ends, and the names of
/// the converted parts a parts picker offers (KND-4).
fn names_table(
    library: &Library,
    renames: &[Rename],
    shapes: &Path,
    out: &Path,
) -> Result<(BTreeMap<String, End>, BTreeSet<String>)> {
    let names = names::work_out(library, renames)?;
    let ends = names.after_shapes(&catalog::published(shapes)?);
>>>>>>> replace
<<<<<<< find
        counts.no_shape
    );
    Ok(())
}
=======
        counts.no_shape
    );
    Ok((ends, names.offered()))
}
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
`file` of a part number in `catalog.json` is looked up the same way. A release's files never change:
=======
`file` of a part number in `catalog.json` is looked up the same way. With `shown_plain`, that name is
the plain part of a printed part, which a reader shows as a stand-in. A release's files never change:
>>>>>>> replace
<<<<<<< find
- `catalog.json`: Rebrickable's part and color numbers, each with the part or LDraw color it is.
=======
- `catalog.json`: Rebrickable's part and color numbers, each with the LDraw name or color it is, if it
  has one; `lookup.json` says what the name draws.
>>>>>>> replace
```

```rust edit path=src/tables/catalog.rs
<<<<<<< find
//! The catalog table: from each of the catalog's part numbers to the LDraw part it is drawn with, and
//! from each of its color numbers to an LDraw color, read from Rebrickable's downloadable files
//! (TBL-1, TBL-2, TBL-3).
=======
//! The catalog table: from each of the catalog's part numbers to an LDraw name, whose end in the lookup
//! says what it draws, and from each of its color numbers to an LDraw color, read from Rebrickable's
//! downloadable files (TBL-1, TBL-3, PTP-3).
>>>>>>> replace
<<<<<<< find
use crate::tables::renames::Rename;
=======
use crate::tables::names::End;
>>>>>>> replace
<<<<<<< find
/// How a part number reached its LDraw file.
=======
/// How a part number got its LDraw name.
>>>>>>> replace
<<<<<<< find
    /// It has no `LD` row in `part_mappings`, and an LDraw part of the same name is published.
=======
    /// It has no `LD` row in `part_mappings`, and the LDraw name equal to it draws a part a parts
    /// picker offers.
>>>>>>> replace
<<<<<<< find
/// One of the catalog's part numbers, and the published LDraw part it reaches, if any.
=======
/// One of the catalog's part numbers, and its LDraw name, if it has one.
>>>>>>> replace
<<<<<<< find
    /// The published LDraw part it is drawn with, by name; none when it reaches no published shape
    /// (TBL-3).
=======
    /// The LDraw name it is drawn as, which may be an old name or a print: the lookup says what it
    /// draws, or why it draws nothing. None when it has no name the lookup holds (TBL-3).
>>>>>>> replace
<<<<<<< find
    /// How `file` was reached.
=======
    /// How `file` was found; of a name that is the plain part's, how the plain part's number got it.
>>>>>>> replace
<<<<<<< find
    /// The old LDraw name the mapping gave, when the renames table led it to `file` (TBL-4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed: Option<String>,
    /// The catalog's number of the plain part this part is a print of, when `file` is that plain
    /// part's (TBL-2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_of: Option<String>,
=======
    /// Whether `file` is the name of the plain part this part is a print of, another part number, so a
    /// reader can say it is shown plain.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shown_plain: bool,
>>>>>>> replace
<<<<<<< find
/// Builds the table: each part number reaches the published LDraw part its mapping names, or, with
/// no `LD` row, the published part of its own name; either through the renames table. A part that
/// reaches none reaches its plain part's, when it is a print of one; else it has no file (TBL-1 to
/// TBL-3). `published` holds the names of the parts with a shape.
=======
/// Builds the table, from where every name ends, `ends`, and the converted parts a parts picker offers,
/// `offered`. Each part number gets the LDraw name its mapping gives, when that name draws a part. One
/// whose mapped name draws nothing, or that has no `LD` row, gets a name found another way, when that
/// name draws a part in `offered`: with no `LD` row, the name equal to its number; else the name of the
/// part it is a print of, shown plain. With none, it keeps a mapped name that ends at no shape, so the
/// lookup gives the reason, and any other part has no name (TBL-1, TBL-3, PTP-3).
>>>>>>> replace
<<<<<<< find
pub fn build(files: &CatalogFiles, renames: &[Rename], published: &BTreeSet<String>) -> Catalog {
    let by_name: HashMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let reach = |number: &str| -> Option<CatalogPart> {
        let (mapped, matched) = match files.part_mappings.get(number) {
=======
pub fn build(files: &CatalogFiles, ends: &BTreeMap<String, End>, offered: &BTreeSet<String>) -> Catalog {
    let named = |number: &str| -> (String, Matched) {
        let (name, matched) = match files.part_mappings.get(number) {
>>>>>>> replace
<<<<<<< find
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
=======
        (part_name(&Library::key(name)).to_owned(), matched)
    };
    let drawn = |name: &str| -> Option<String> { ends.get(name)?.drawn(name).map(str::to_owned) };
    let is_offered = |name: &str| drawn(name).is_some_and(|part| offered.contains(&part));
    let mut parts: Vec<CatalogPart> = files
>>>>>>> replace
<<<<<<< find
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
=======
            let (name, matched) = named(number);
            let reaches = match matched {
                Matched::Mapping => drawn(&name).is_some(),
                Matched::Number => is_offered(&name),
            };
            let plain = files.prints.get(number).map(|plain| named(plain));
            let plain = plain.filter(|(plain, _)| !reaches && is_offered(plain));
            let shown_plain = plain.is_some();
            let kept = reaches || matched == Matched::Mapping && ends.contains_key(&name);
            let found = plain.or_else(|| kept.then_some((name, matched)));
            let (file, matched) = found.unzip();
            CatalogPart {
                number: number.clone(),
                file,
                matched,
                shown_plain,
            }
>>>>>>> replace
```

```rust edit path=src/tables/names.rs
<<<<<<< find
impl Selected {
=======
impl Selected {
    /// Its name: its key without `.dat`.
    #[must_use]
    pub fn name(&self) -> &str {
        part_name(&self.key)
    }

>>>>>>> replace
<<<<<<< find

/// The files selected for conversion, and where each name ends.
=======

impl End {
    /// The part drawn for `name`, whose end this is: itself, the part a rename leads to or the plain
    /// part of a print; none when it has no shape.
    #[must_use]
    pub fn drawn<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        match self {
            Self::Exact => Some(name),
            Self::Renamed(placed) | Self::StandIn(placed) => Some(&placed.part),
            Self::NoShape { .. } => None,
        }
    }
}

/// The files selected for conversion, and where each name ends.
>>>>>>> replace
<<<<<<< find
impl Names {
=======
impl Names {
    /// The names of the parts selected for conversion that a parts picker offers (KND-4).
    #[must_use]
    pub fn offered(&self) -> BTreeSet<String> {
        self.selected
            .iter()
            .filter(|part| part.pick())
            .map(|part| part.name().to_owned())
            .collect()
    }

>>>>>>> replace
<<<<<<< find
                let part = match end {
                    End::Exact => Some(name),
                    End::Renamed(placed) | End::StandIn(placed) => Some(&placed.part),
                    End::NoShape { .. } => None,
                };
                let end = if part.is_some_and(|part| !published.contains(part)) {
=======
                let end = if end.drawn(name).is_some_and(|part| !published.contains(part)) {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test catalog --test tables --test results --test run_report --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/catalog.rs tests/credits.rs tests/results.rs tests/run_report.rs tests/tables.rs README.md src/checks/report.rs src/checks/results.rs src/main.rs src/package/credits.rs src/tables/catalog.rs src/tables/names.rs
git commit -m "feat(tables): name each catalog part by where its name ends"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 2: List the part numbers that draw another part than before

**Implements:** PTP-4

**Test:** `cargo test --locked --test drawn --test changes --test package --test run_report --test credits`

**Files:** `tests/changes.rs`, `tests/credits.rs`, `tests/drawn.rs`, `tests/package.rs`, `tests/run_report.rs`, `README.md`, `src/checks/report.rs`, `src/main.rs`, `src/package.rs`, `src/package/changes.rs`, `src/package/credits.rs`, `src/package/drawn.rs`, `src/package/index.rs`

**Interfaces:**
- Consumes: the catalog table of Task 1; `package::lookup::LOOKUP_FILE` and the lookup's entries (the second plan); `index::Previous::format_version`.
- Produces: `package::drawn`, with `REDRAWN_FILE` (`redrawn.json`), `Redrawn { number, previous, now }`, `read(release, format_version)`, `compare(previous, now) -> Vec<Redrawn>` and `write`; `changes::CatalogChange { redrawn, listed_in }`; `changes::compare` gains a last argument, `redrawn: usize`; `RunReport::redrawn`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/changes.rs
<<<<<<< find
//! PKG-4 and OUT-9: the change list names the parts added, removed and renamed since the release
//! before, the parts whose outputs changed by content checksum, and the carried renames dropped; a
//! grid's suspect mark alone lists no part as changed; the first release lists nothing.
=======
//! PKG-4, PTP-4 and OUT-9: the change list names the parts added, removed and renamed since the
//! release before, the parts whose outputs changed by content checksum, and the carried renames
//! dropped, and counts the catalog's part numbers that draw another part; a grid's suspect mark alone
//! lists no part as changed; the first release lists nothing.
>>>>>>> replace
<<<<<<< find
use brick_part_data::package::changes::{self, Changed};
=======
use brick_part_data::package::changes::{self, CatalogChange, Changed};
>>>>>>> replace
<<<<<<< find
    let changes = changes::compare(Some(&previous()), &index(), &renames, &dropped);
=======
    let changes = changes::compare(Some(&previous()), &index(), &renames, &dropped, 2);
>>>>>>> replace
<<<<<<< find
    assert_eq!(changes.dropped_renames, dropped);
=======
    assert_eq!(changes.dropped_renames, dropped);
    assert_eq!(
        changes.catalog,
        Some(CatalogChange {
            redrawn: 2,
            listed_in: "run-report.json".to_owned()
        })
    );
>>>>>>> replace
<<<<<<< find
        changes::compare(Some(&previous()), &marked, &[], &[]),
        changes::compare(Some(&previous()), &index(), &[], &[])
=======
        changes::compare(Some(&previous()), &marked, &[], &[], 0),
        changes::compare(Some(&previous()), &index(), &[], &[], 0)
>>>>>>> replace
<<<<<<< find
    let changes = changes::compare(None, &index(), &[rename("4000", "3001")], &[]);
=======
    let changes = changes::compare(None, &index(), &[rename("4000", "3001")], &[], 0);
>>>>>>> replace
<<<<<<< find
        json!({ "previous": null, "added": [], "removed": [], "renamed": [], "changed": [], "dropped_renames": [] })
=======
        json!({ "previous": null, "added": [], "removed": [], "renamed": [], "changed": [], "dropped_renames": [],
                "catalog": null })
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
        "- `shapes/<part>.glb`:",
=======
        "- `shapes/<part>.glb`:",
        "the release's `run-report.json`, beside the archive, lists them.",
>>>>>>> replace
```

```rust path=tests/drawn.rs
//! PTP-4: the part each of the catalog's part numbers draws is the one its name ends at in the lookup,
//! or the catalog table's own in a format-1 release; and the numbers two releases draw as different
//! parts are listed.

use std::path::Path;

use brick_part_data::package::drawn::{self, Redrawn};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A format-2 release in `dir`: a number for each way a name can end, one whose name the lookup lacks,
/// one with no name, and one the release before did not have.
fn release(dir: &Path) {
    let catalog = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001", "file": "3001", "matched": "mapping" },
        { "number": "3001pr0001", "file": "3001p01", "matched": "mapping" },
        { "number": "3660", "file": "3660", "matched": "number" },
        { "number": "4150", "file": "4150c07", "matched": "mapping" },
        { "number": "925pr0001", "file": "925p0z", "matched": "mapping" },
        { "number": "gone", "file": "gone", "matched": "mapping" },
        { "number": "new", "file": "3001", "matched": "mapping" },
        { "number": "none" },
    ] });
    let lookup = json!({ "format_version": 2, "version": "2.0.0", "names": {
        "3001": "scg",
        "3001p01": ["p", "3001"],
        "3660": ["r", "3660a", [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], 4],
        "3660a": "s-",
        "4150c07": ["n", "sticker"],
        "925": "s",
        "925p0z": ["p", "925"],
    } });
    write_files(
        dir,
        &[
            ("catalog.json", &catalog.to_string()),
            ("lookup.json", &lookup.to_string()),
        ],
    );
}

#[test]
fn reads_the_part_each_number_draws_through_the_lookup() {
    let dir = tempfile::tempdir().unwrap();
    release(dir.path());
    let drawn = drawn::read(dir.path(), 2).unwrap();
    let expected = [
        ("3001", Some("3001")),
        ("3001pr0001", Some("3001")),
        ("3660", Some("3660a")),
        ("4150", None),
        ("925pr0001", Some("925")),
        ("gone", None),
        ("new", Some("3001")),
        ("none", None),
    ]
    .map(|(number, part)| (number.to_owned(), part.map(str::to_owned)));
    assert_eq!(drawn, expected.into());
}

#[test]
fn lists_the_numbers_a_format_1_release_drew_as_another_part() {
    let dir = tempfile::tempdir().unwrap();
    release(&dir.path().join("now"));
    let before = json!({ "parts": [
        { "number": "3001", "file": "3001" },
        { "number": "3001pr0001", "file": "3001", "print_of": "3001" },
        { "number": "3660" },
        { "number": "4150", "file": "4150" },
        { "number": "925pr0001", "file": "3008", "print_of": "3008" },
        { "number": "gone" },
        { "number": "none" },
        { "number": "removed", "file": "3001" },
    ] });
    write_files(dir.path(), &[("before/catalog.json", &before.to_string())]);
    let previous = drawn::read(&dir.path().join("before"), 1).unwrap();
    let redrawn = drawn::compare(&previous, &drawn::read(&dir.path().join("now"), 2).unwrap());
    let part = |number: &str, previous: Option<&str>, now: Option<&str>| Redrawn {
        number: number.to_owned(),
        previous: previous.map(str::to_owned),
        now: now.map(str::to_owned),
    };
    assert_eq!(
        redrawn,
        [
            part("3660", None, Some("3660a")),
            part("4150", Some("4150"), None),
            part("925pr0001", Some("3008"), Some("925")),
        ]
    );
    drawn::write(&redrawn, dir.path()).unwrap();
    let written: Vec<Redrawn> =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("redrawn.json")).unwrap()).unwrap();
    assert_eq!(written, redrawn);
}

#[test]
fn refuses_a_format_2_release_without_its_lookup() {
    let dir = tempfile::tempdir().unwrap();
    release(dir.path());
    std::fs::remove_file(dir.path().join("lookup.json")).unwrap();
    let error = format!("{:#}", drawn::read(dir.path(), 2).unwrap_err());
    assert!(error.contains("lookup.json"), "{error}");
}
```

```rust edit path=tests/package.rs
<<<<<<< find
//! PKG-1, PKG-2, PKG-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10 and CHK-11 from the command line: the
//! package command writes a build's index, lookup, color table, change list, credits, readme and
//! license texts, packs them with every part's files into one archive beside its `SHA256SUMS`, marks
//! in the index the grids the grids command found suspect, gives the same content checksums whatever
//! the thread count, and fails, once all is written, when the lookup lacks a name.
=======
//! PKG-1, PKG-2, PKG-4, PTP-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10 and CHK-11 from the command
//! line: the package command writes a build's index, lookup, color table, change list, credits,
//! readme and license texts, packs them with every part's files into one archive beside its
//! `SHA256SUMS`, marks in the index the grids the grids command found suspect, gives the same content
//! checksums whatever the thread count, and fails, once all is written, when the lookup lacks a name.
>>>>>>> replace
<<<<<<< find
    fs::copy(dir.path().join("out/index.json"), dir.path().join("previous.json")).unwrap();
=======
    fs::rename(dir.path().join("out"), dir.path().join("before")).unwrap();
    write_gz(
        &dir.path().join("rebrickable/part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3004,True\n",
    );
>>>>>>> replace
<<<<<<< find
    let refused = package(dir.path(), "next", "2.1.0", &["--previous", "previous.json"]);
=======
    let refused = package(dir.path(), "next", "2.1.0", &["--previous", "before/index.json"]);
>>>>>>> replace
<<<<<<< find
    let output = package(dir.path(), "next", "2.0.1", &["--previous", "previous.json"]);
=======
    let output = package(dir.path(), "next", "2.0.1", &["--previous", "before/index.json"]);
>>>>>>> replace
<<<<<<< find
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .starts_with("3 parts; since 2.0.0: 1 added, 0 removed, 0 renamed, 1 changed, 0 renames dropped\n")
    );
=======
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(
        "3 parts; since 2.0.0: 1 added, 0 removed, 0 renamed, 1 changed, 0 renames dropped, \
                          1 catalog part numbers drawn as another part\n"
    ));
>>>>>>> replace
<<<<<<< find
                "changed": [ { "name": "3004", "outputs": ["shape", "grid"] } ], "dropped_renames": [] })
=======
                "changed": [ { "name": "3004", "outputs": ["shape", "grid"] } ], "dropped_renames": [],
                "catalog": { "redrawn": 1, "listed_in": "run-report.json" } })
    );
    assert_eq!(
        json(&dir.path().join("next/redrawn.json")),
        json!([{ "number": "3003", "previous": "3003", "now": "3004" }])
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3 and CHK-14: the run report gives the sources, the counts, every failed part, what each check
//! found against the release before, the largest files, how much the release grew, and how the run
//! went.
=======
//! RUN-3, PTP-4 and CHK-14: the run report gives the sources, the counts, every failed part, what
//! each check found against the release before, the largest files, how much the release grew, and how
//! the run went.
>>>>>>> replace
<<<<<<< find
            ("grids/3001.grid", "12345"),
=======
            ("grids/3001.grid", "12345"),
            (
                "redrawn.json",
                r#"[ { "number": "925pr0001", "previous": "3008", "now": "925" } ]"#,
            ),
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.coverage.previous_percent, Some(40.0));
=======
    assert_eq!(report.coverage.previous_percent, Some(40.0));
    assert_eq!(report.redrawn[0].number, "925pr0001");
    assert_eq!(report.redrawn[0].now.as_deref(), Some("925"));
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test drawn --test changes --test package --test run_report --test credits`
Expected: FAIL: unresolved import `brick_part_data::package::drawn`.

- [ ] **Step 3: Write the code**

```markdown edit path=README.md
<<<<<<< find
does. Given the previous release's index with `--previous`, the command checks the version follows it and
lists the parts added, removed, renamed and changed since; the first release of a format version is
`<format>.0.0`, and this format's is `2.0.0`.
=======
does. Given the previous release's index with `--previous`, in its unpacked archive, the command checks
the version follows it and lists the parts added, removed, renamed and changed since, and counts
Rebrickable's part numbers that draw another part, which `<folder>/redrawn.json` and the run report list;
the first release of a format version is `<format>.0.0`, and this format's is `2.0.0`.
>>>>>>> replace
<<<<<<< find
why, what each check found set against the release before, the ten largest files, and the run's wall
time, processor, threads and peak memory; and `review.html`, a page to open by double-clicking that draws
a sample of the parts, their connection points and their solid grids, and lists the files the draft
release must hold, for looking over before the release is published. Given the previous release's
unpacked archive with `--previous`, it carries its renames forward and lists the changes since; given
also the folder its archive and run report were downloaded into, with `--previous-assets`, the run report
sets the archive's size and the wall time against that release's. The run report also gives the size of
`lookup.json` as it is, with gzip and with brotli, how many parts are converted because they are
obsolete, a helper file a rename leads to, or printed with no plain part, and how many of those have
connection points, and each printed part converted as its own shape. It fails, once all is written, when
a part differs from a reference that is not stale, a placement is wrong, the share of overlapping pairs
is above the limit, or the lookup's check fails.
=======
why, what each check found set against the release before, each of Rebrickable's part numbers that draws
another part than in that release, the ten largest files, and the run's wall time, processor, threads and
peak memory; and `review.html`, a page to open by double-clicking that draws a sample of the parts, their
connection points and their solid grids, and lists the files the draft release must hold, for looking
over before the release is published. Given the previous release's unpacked archive with `--previous`, it
carries its renames forward and lists the changes since; given also the folder its archive and run report
were downloaded into, with `--previous-assets`, the run report sets the archive's size and the wall time
against that release's. The run report also gives the size of `lookup.json` as it is, with gzip and with
brotli, how many parts are converted because they are obsolete, a helper file a rename leads to, or
printed with no plain part, and how many of those have connection points, and each printed part converted
as its own shape. It fails, once all is written, when a part differs from a reference that is not stale,
a placement is wrong, the share of overlapping pairs is above the limit, or the lookup's check fails.
>>>>>>> replace
```

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::package::changes::CHANGES_FILE;
=======
use crate::package::changes::CHANGES_FILE;
use crate::package::drawn::{REDRAWN_FILE, Redrawn};
>>>>>>> replace
<<<<<<< find
    pub coverage: CoverageAgainst,
=======
    pub coverage: CoverageAgainst,
    /// The catalog's part numbers that draw another part than in the release before (PTP-4).
    pub redrawn: Vec<Redrawn>,
>>>>>>> replace
<<<<<<< find
        },
        overlap: OverlapAgainst {
=======
        },
        redrawn: read(&build.join(REDRAWN_FILE))?,
        overlap: OverlapAgainst {
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::package::{archive as release, changes, colors, credits, index, lookup};
=======
use brick_part_data::package::{archive as release, changes, colors, credits, drawn, index, lookup};
>>>>>>> replace
<<<<<<< find
        /// The index of the release before this one; none for the first release.
=======
        /// The index of the release before this one, in its unpacked archive, beside its catalog table
        /// and its lookup; none for the first release.
>>>>>>> replace
<<<<<<< find
    /// The unpacked archive of the release before this one: the folder holding its index and renames
    /// table. None for the first release.
=======
    /// The unpacked archive of the release before this one: the folder holding its index, renames
    /// table, catalog table and lookup. None for the first release.
>>>>>>> replace
<<<<<<< find
    previous: Option<&Path>,
=======
    previous_index: Option<&Path>,
>>>>>>> replace
<<<<<<< find
    let previous = previous.map(index::read_previous).transpose()?;
=======
    let previous = previous_index.map(index::read_previous).transpose()?;
>>>>>>> replace
<<<<<<< find
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped);
=======
>>>>>>> replace
<<<<<<< find
    lookup::write(&lookup, build)?;
=======
    lookup::write(&lookup, build)?;
    let redrawn = match (previous_index.and_then(Path::parent), &previous) {
        (Some(folder), Some(previous)) => drawn::compare(
            &drawn::read(folder, previous.format_version)?,
            &drawn::read(build, index::FORMAT_VERSION)?,
        ),
        _ => Vec::new(),
    };
    drawn::write(&redrawn, build)?;
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
>>>>>>> replace
<<<<<<< find
            "{} parts; since {before}: {} added, {} removed, {} renamed, {} changed, {} renames dropped",
=======
            "{} parts; since {before}: {} added, {} removed, {} renamed, {} changed, {} renames dropped, \
             {} catalog part numbers drawn as another part",
>>>>>>> replace
<<<<<<< find
            changes.dropped_renames.len()
=======
            changes.dropped_renames.len(),
            redrawn.len()
>>>>>>> replace
```

```rust edit path=src/package.rs
<<<<<<< find
pub mod credits;
=======
pub mod credits;
pub mod drawn;
>>>>>>> replace
```

```rust edit path=src/package/changes.rs
<<<<<<< find
//! checksum, and the carried renames dropped because the part they led to is gone (PKG-4, TBL-5).
=======
//! checksum, the carried renames dropped because the part they led to is gone, and how many of the
//! catalog's part numbers draw another part (PKG-4, PTP-4, TBL-5).
>>>>>>> replace
<<<<<<< find
pub const CHANGES_FILE: &str = "changes.json";
=======
pub const CHANGES_FILE: &str = "changes.json";
/// Where the part numbers that draw another part are listed: the run report, beside the archive.
const LISTED_IN: &str = "run-report.json";
>>>>>>> replace
<<<<<<< find
    pub dropped_renames: Vec<Rename>,
=======
    pub dropped_renames: Vec<Rename>,
    /// How the catalog table changed; none for the first release.
    pub catalog: Option<CatalogChange>,
}

/// How the catalog table changed since the release before: only how many of its part numbers draw
/// another part, as the run report lists them (PTP-4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogChange {
    /// How many part numbers draw another part.
    pub redrawn: usize,
    /// The file, beside the archive, that lists them.
    pub listed_in: String,
>>>>>>> replace
<<<<<<< find
/// list of the release before's renames that the tables command dropped.
=======
/// list of the release before's renames that the tables command dropped, and `redrawn` how many of the
/// catalog's part numbers draw another part.
>>>>>>> replace
<<<<<<< find
pub fn compare(previous: Option<&Previous>, index: &Index, renames: &[Rename], dropped: &[Rename]) -> Changes {
=======
pub fn compare(
    previous: Option<&Previous>,
    index: &Index,
    renames: &[Rename],
    dropped: &[Rename],
    redrawn: usize,
) -> Changes {
>>>>>>> replace
<<<<<<< find
        dropped_renames: dropped.to_vec(),
=======
        dropped_renames: dropped.to_vec(),
        catalog: Some(CatalogChange {
            redrawn,
            listed_in: LISTED_IN.to_owned(),
        }),
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
- `changes.json`: what changed since the release before.
=======
- `changes.json`: what changed since the release before. Of `catalog.json` it says only how many part
  numbers draw another part; the release's `run-report.json`, beside the archive, lists them.
>>>>>>> replace
```

```rust path=src/package/drawn.rs
//! Which part each of the catalog's part numbers draws in a release, and which numbers draw another
//! part than in the release before, so a change of route from a part number to its part is visible
//! (PTP-4). It reads of a release only what keeps its name and meaning in every format version: the
//! catalog table's part numbers and `file` names, and the lookup's names and entries (OUT-1c).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::package::lookup::LOOKUP_FILE;
use crate::tables::catalog::CATALOG_FILE;

/// The part numbers that draw another part than in the release before, inside the output folder: a
/// working file the run report reads, not in the archive.
pub const REDRAWN_FILE: &str = "redrawn.json";
/// The format version that has no lookup: its catalog table's `file` is already the part drawn.
const BEFORE_THE_LOOKUP: u32 = 1;

/// A part number that draws another part than in the release before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Redrawn {
    /// The catalog's part number.
    pub number: String,
    /// The part it drew in the release before; none when it drew nothing.
    pub previous: Option<String>,
    /// The part it draws now; none when it draws nothing.
    pub now: Option<String>,
}

/// The part each of the catalog's part numbers draws, none when it draws nothing, in the release of
/// format `format_version` whose files are in `release`: the part its name ends at in the lookup.
///
/// # Errors
///
/// Fails when the catalog table, or the lookup of a format that has one, cannot be read.
pub fn read(release: &Path, format_version: u32) -> Result<BTreeMap<String, Option<String>>> {
    #[derive(Deserialize)]
    struct Catalog {
        parts: Vec<Part>,
    }
    #[derive(Deserialize)]
    struct Part {
        number: String,
        file: Option<String>,
    }
    #[derive(Deserialize)]
    struct Lookup {
        names: BTreeMap<String, Value>,
    }
    let catalog: Catalog = read_json(&release.join(CATALOG_FILE))?;
    let names = if format_version == BEFORE_THE_LOOKUP {
        None
    } else {
        Some(read_json::<Lookup>(&release.join(LOOKUP_FILE))?.names)
    };
    Ok(catalog
        .parts
        .into_iter()
        .map(|part| {
            let drawn = match &names {
                Some(names) => part.file.and_then(|name| end(names, &name)),
                None => part.file,
            };
            (part.number, drawn)
        })
        .collect())
}

/// The part `name` draws by its entry in the lookup's `names`: itself, or the part a rename or a
/// stand-in leads to; none when it has no shape or the lookup does not hold it (LKP-2).
fn end(names: &BTreeMap<String, Value>, name: &str) -> Option<String> {
    match names.get(name)? {
        Value::String(_) => Some(name.to_owned()),
        entry if entry[0] == "r" || entry[0] == "p" => entry[1].as_str().map(str::to_owned),
        _ => None,
    }
}

/// The part numbers both releases hold that draw another part in `now` than in `previous`, or began or
/// stopped drawing one, by number.
#[must_use]
pub fn compare(previous: &BTreeMap<String, Option<String>>, now: &BTreeMap<String, Option<String>>) -> Vec<Redrawn> {
    now.iter()
        .filter_map(|(number, now)| {
            let previous = previous.get(number)?;
            (previous != now).then(|| Redrawn {
                number: number.clone(),
                previous: previous.clone(),
                now: now.clone(),
            })
        })
        .collect()
}

/// Writes the part numbers that draw another part into `out`, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(redrawn: &[Redrawn], out: &Path) -> Result<()> {
    let path = out.join(REDRAWN_FILE);
    let mut text = serde_json::to_string_pretty(redrawn)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

```rust edit path=src/package/index.rs
<<<<<<< find
/// every format version, so a build can read the release before it whatever its format (OUT-1c).
=======
/// every format version, so a build can read the release before it whatever its format (OUT-1c), as
/// do the fields [`drawn`](crate::package::drawn) reads from its catalog table and lookup.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test drawn --test changes --test package --test run_report --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/changes.rs tests/credits.rs tests/drawn.rs tests/package.rs tests/run_report.rs README.md src/checks/report.rs src/main.rs src/package.rs src/package/changes.rs src/package/credits.rs src/package/drawn.rs src/package/index.rs
git commit -m "feat(package): list the part numbers that draw another part"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 3: Check the set models by where each name ends, and count the names with no shape

**Implements:** CHK-12, CHK-17

**Test:** `cargo test --locked --test models --test set_overlap --test results --test index --test package --test run_report --test build`

**Files:** `tests/build.rs`, `tests/index.rs`, `tests/models.rs`, `tests/package.rs`, `tests/results.rs`, `tests/run_report.rs`, `tests/set_overlap.rs`, `README.md`, `src/checks/models.rs`, `src/checks/overlap.rs`, `src/checks/report.rs`, `src/checks/results.rs`, `src/main.rs`, `src/tables/names.rs`

**Interfaces:**
- Consumes: `names.json`, `End` and `Placed` (the first plan).
- Produces: `models::Placed::carried`; `Reason::as_str`; `overlap::{NoShape, UNKNOWN, CARRIED}`, with `NOT_PUBLISHED` gone; `overlap::Report::no_shape` and `ModelOutcome::no_shape`; `results::Checks::no_shape: Option<BTreeMap<String, NoShape>>`; `OverlapAgainst::previous_no_shape`; the build's failure when `3660` ends at no exact shape.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/build.rs
<<<<<<< find
//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-14 and LKP-1: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.
=======
//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-12, CHK-14 and LKP-1: the build command makes a release from the
//! kept sources in one run, writes the run report and the review page beside its archive, and fails
//! only once all is written, when a reference check or the overlap check fails, or 3660 does not end
//! at an exact shape; it refuses sources that do not match their pins, or a missing viewer, before
//! any work.
>>>>>>> replace
<<<<<<< find
/// library of a 2x2 brick, a 1x2 brick and a redirect to the 2x2; a Shadow Library that gives the
=======
/// library of a 2x2 brick, a 1x2 brick and 3660, a redirect to the 2x2; a Shadow Library that gives the
>>>>>>> replace
<<<<<<< find
            Entry::File("ldraw/parts/3003old.dat", moved.as_bytes()),
=======
            Entry::File("ldraw/parts/3660.dat", moved.as_bytes()),
>>>>>>> replace
<<<<<<< find
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3003old,True\n",
=======
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3660,True\n",
>>>>>>> replace
<<<<<<< find
        "0 A model\n1 4 0 0 0 {IDENTITY} 3003.dat\n1 4 0 -24 0 {IDENTITY} 3003old.dat\n\
=======
        "0 A model\n1 4 0 0 0 {IDENTITY} 3003.dat\n1 4 0 -24 0 {IDENTITY} 3660.dat\n\
>>>>>>> replace
<<<<<<< find
    assert_eq!(names["names"]["3003old"]["part"], "3003");
=======
    assert_eq!(names["names"]["3660"]["part"], "3003");
>>>>>>> replace
<<<<<<< find
        json!({ "3003": "scg", "3003old": ["r", "3003"], "3004": "sg" })
=======
        json!({ "3003": "scg", "3004": "sg", "3660": ["r", "3003"] })
>>>>>>> replace
<<<<<<< find
#[test]
fn refuses_before_any_work_sources_that_do_not_match_their_pins() {
=======
#[test]
fn fails_once_all_is_written_when_3660_has_no_exact_shape() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let sources = dir.path().join("sources");
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3004.dat", small().as_bytes()),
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
        stderr.contains("the build fails: 3660 does not end at an exact shape\n"),
        "{stderr}"
    );
    assert!(dir.path().join("release/part-data-2.0.0.zip").is_file());
}

#[test]
fn refuses_before_any_work_sources_that_do_not_match_their_pins() {
>>>>>>> replace
```

```rust edit path=tests/index.rs
<<<<<<< find
    assert_eq!(previous.checks.coverage.reached, 1);
=======
    assert_eq!(previous.checks.coverage.reached, 1);
    assert_eq!(previous.checks.no_shape, None, "a release before the count has none");
>>>>>>> replace
```

```rust edit path=tests/models.rs
<<<<<<< find
        placement: Placement { position, rotation },
=======
        placement: Placement { position, rotation },
        carried: false,
    }
}

/// A part the model carries itself.
fn carried(name: &str, position: [f64; 3], rotation: [f64; 9]) -> Placed {
    Placed {
        carried: true,
        ..placed(name, position, rotation)
>>>>>>> replace
<<<<<<< find
            placed("u1234", [0.0, 8.0, 0.0], IDENTITY),
=======
            carried("u1234", [0.0, 8.0, 0.0], IDENTITY),
>>>>>>> replace
<<<<<<< find
            placed("u1234", [100.0, 8.0, 0.0], QUARTER),
=======
            carried("u1234", [100.0, 8.0, 0.0], QUARTER),
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
                "coverage": { "percent": 100.0, "reached": 1, "parts": 1 } })
=======
                "coverage": { "percent": 100.0, "reached": 1, "parts": 1 }, "no_shape": {} })
>>>>>>> replace
```

```rust edit path=tests/results.rs
<<<<<<< find
//! the catalog's part numbers whose name draws a part.
=======
//! the catalog's part numbers whose name draws a part, and the set models' names with no shape
//! (CHK-12).
>>>>>>> replace
<<<<<<< find
use brick_part_data::checks::overlap::{self, Overlap, Report};
=======
use brick_part_data::checks::overlap::{self, NoShape, Overlap, Report};
>>>>>>> replace
<<<<<<< find
        limit: Some(1.1),
=======
        limit: Some(1.1),
        no_shape: [("sticker".to_owned(), NoShape { names: 1, placed: 2 })].into(),
>>>>>>> replace
<<<<<<< find
            },
        }
=======
            },
            no_shape: Some([("sticker".to_owned(), NoShape { names: 1, placed: 2 })].into()),
        }
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3, PTP-4 and CHK-14: the run report gives the sources, the counts, every failed part, what
//! each check found against the release before, the largest files, how much the release grew, and how
//! the run went.
=======
//! RUN-3, PTP-4, CHK-12 and CHK-14: the run report gives the sources, the counts, every failed part,
//! what each check found against the release before, the largest files, how much the release grew,
//! and how the run went.
>>>>>>> replace
<<<<<<< find
use brick_part_data::checks::overlap::{self, Overlap, Report};
=======
use brick_part_data::checks::overlap::{self, NoShape, Overlap, Report};
>>>>>>> replace
<<<<<<< find
        ],
        ..Report::default()
=======
        ],
        no_shape: [("sticker".to_owned(), NoShape { names: 1, placed: 1 })].into(),
        ..Report::default()
>>>>>>> replace
<<<<<<< find
                    "coverage": { "percent": 40.0, "reached": 2, "parts": 5 } }
=======
                    "coverage": { "percent": 40.0, "reached": 2, "parts": 5 },
                    "no_shape": { "sticker": { "names": 2, "placed": 3 } } }
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.overlap.new, [overlap("10030-1.mpd", "3001", "3002")]);
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.previous, None);
=======
    assert_eq!(report.overlap.new, [overlap("10030-1.mpd", "3001", "3002")]);
    let sticker = |names, placed| [("sticker".to_owned(), NoShape { names, placed })].into();
    assert_eq!(report.overlap.report.no_shape, sticker(1, 1));
    assert_eq!(report.overlap.previous_no_shape, Some(sticker(2, 3)));
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.overlap.previous_no_shape, None);
    assert_eq!(first.previous, None);
>>>>>>> replace
```

```rust edit path=tests/set_overlap.rs
<<<<<<< find
//! CHK-7: the grids checked on set models. Pairs whose boxes meet and whose grids line up are
//! checked, the rest counted by why, and the share that share a cube fails the build only above a
//! committed limit.
=======
//! CHK-7, CHK-12 and CHK-17: the grids checked on set models. Each placed part is the part its name
//! ends at; pairs whose boxes meet and whose grids line up are checked, the rest counted by why, and
//! the share that share a cube fails the build only above a committed limit. Names with no shape are
//! counted by why, and a part the model carries is not one.
>>>>>>> replace
<<<<<<< find
    self, Limits, NO_GRID, NOT_ALIGNED, NOT_PUBLISHED, Overlap, Report, check, read_limits,
=======
    self, CARRIED, Limits, NO_GRID, NOT_ALIGNED, NoShape, Overlap, Report, UNKNOWN, check, read_limits,
>>>>>>> replace
<<<<<<< find
/// A build whose grids command listed 3005, with a grid, and 3006, without; whose renames lead
/// 3005old to 3005, 24 LDU lower; and a model kept as `model.ldr` that places `lines`.
=======
/// A build whose grids command listed 3005, with a grid, and 3006, without; where 3005old is drawn as
/// 3005, 24 LDU lower, its print 3005p01 stands in as 3005, and a sticker, a helper file and a part
/// whose build failed have no shape; and a model kept as `model.ldr` that places `lines`.
>>>>>>> replace
<<<<<<< find
    let renames = json!({ "renames": [
        { "name": "3005old", "kind": "redirect", "to": "3005", "position": [0.0, 24.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
=======
    let unturned = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let names = json!({ "names": {
        "3005": { "end": "exact" },
        "3005old": { "end": "renamed", "part": "3005", "position": [0.0, 24.0, 0.0], "rotation": unturned },
        "3005p01": { "end": "stand_in", "part": "3005", "position": [0.0, 0.0, 0.0], "rotation": unturned },
        "3005d01": { "end": "no_shape", "reason": "sticker" },
        "3006": { "end": "exact" },
        "3007": { "end": "no_shape", "reason": "failed" },
        "3008s": { "end": "no_shape", "reason": "not-converted" },
    } });
>>>>>>> replace
<<<<<<< find
            ("build/renames.json", &renames.to_string()),
=======
            ("build/names.json", &names.to_string()),
>>>>>>> replace
<<<<<<< find
        line([5, 0, 0], "0.7071 0 0.7071 0 1 0 -0.7071 0 0.7071", "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005p01.dat"),
=======
        line([5, 0, 0], "0.7071 0 0.7071 0 1 0 -0.7071 0 0.7071", "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005d01.dat"),
>>>>>>> replace
<<<<<<< find
        [(NOT_PUBLISHED.to_owned(), 1), (NO_GRID.to_owned(), 1)].into()
=======
        [("sticker".to_owned(), 1), (NO_GRID.to_owned(), 1)].into()
>>>>>>> replace
<<<<<<< find
    assert!(report.skipped_parts.is_empty());
=======
    assert!(report.skipped_parts.is_empty());
}

#[test]
fn a_print_is_checked_as_its_plain_part() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005p01.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 1);
    assert_eq!(report.overlapping[0].parts, ["3005", "3005"]);
    assert!(report.no_shape.is_empty(), "{report:?}");
}

#[test]
fn counts_the_names_with_no_shape_by_why_and_not_the_parts_the_model_carries() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        "0 FILE main.ldr\n".to_owned(),
        line([0, 0, 0], IDENTITY, "3005d01.dat"),
        line([0, 0, 0], IDENTITY, "3005D01.DAT"),
        line([0, 0, 0], IDENTITY, "3007.dat"),
        line([0, 0, 0], IDENTITY, "3008s.dat"),
        line([0, 0, 0], IDENTITY, "nowhere.dat"),
        line([0, 0, 0], IDENTITY, "4-4cyli.dat"),
        line([0, 0, 0], IDENTITY, "u1234.dat"),
        "0 FILE u1234.dat\n0 A part the model carries\n".to_owned(),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    let count = |why: &str, names, placed| (why.to_owned(), NoShape { names, placed });
    assert_eq!(
        report.no_shape,
        [
            count("failed", 1, 1),
            count("not-converted", 1, 1),
            count("sticker", 1, 2),
            count(UNKNOWN, 2, 2),
        ]
        .into()
    );
    assert_eq!((report.models[0].placed, report.models[0].no_shape), (7, 6));
    assert_eq!(report.skipped_parts[CARRIED], 1);
    assert_eq!(report.skipped_parts["sticker"], 2);
>>>>>>> replace
<<<<<<< find
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005p01.dat"),
=======
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005d01.dat"),
>>>>>>> replace
<<<<<<< find
        "1 models: 1 of 1 pairs checked share a cube, 100.00%; 0 pairs and 1 parts skipped; limit 50%\n"
=======
        "1 models: 1 of 1 pairs checked share a cube, 100.00%; 0 pairs and 1 parts skipped; limit 50%\n\
         no shape, sticker: 1 names, placed 1 times\n"
>>>>>>> replace
<<<<<<< find
    assert!(String::from_utf8_lossy(&output.stdout).ends_with("; no limit yet\n"));
=======
    assert!(String::from_utf8_lossy(&output.stdout).contains("; no limit yet\n"));
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test models --test set_overlap --test results --test index --test package --test run_report --test build`
Expected: FAIL: unresolved imports `CARRIED`, `NoShape` and `UNKNOWN`, and `Placed` has no field `carried`.

- [ ] **Step 3: Write the code**

```markdown edit path=README.md
<<<<<<< find
from, and the check results the next release compares against: the overlap check's share and pairs, and
the share of Rebrickable's part numbers that reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is
the index's format version, MINOR goes up when the sources change, and PATCH when only the converter
does. Given the previous release's index with `--previous`, in its unpacked archive, the command checks
the version follows it and lists the parts added, removed, renamed and changed since, and counts
Rebrickable's part numbers that draw another part, which `<folder>/redrawn.json` and the run report list;
the first release of a format version is `<format>.0.0`, and this format's is `2.0.0`.
=======
from, and the check results the next release compares against: the overlap check's share and pairs, the
set models' names with no shape, and the share of Rebrickable's part numbers that reach a shape. The
version is `MAJOR.MINOR.PATCH`: MAJOR is the index's format version, MINOR goes up when the sources
change, and PATCH when only the converter does. Given the previous release's index with `--previous`, in
its unpacked archive, the command checks the version follows it and lists the parts added, removed,
renamed and changed since, and counts Rebrickable's part numbers that draw another part, which
`<folder>/redrawn.json` and the run report list; the first release of a format version is `<format>.0.0`,
and this format's is `2.0.0`.
>>>>>>> replace
<<<<<<< find
It places the parts of each set model where the model places them, through the renames table, and
checks every pair whose boxes meet and whose solid grids line up cube for cube: one turned from the
other by quarter turns, and moved by whole LDU. What it found goes in `<folder>/overlap.json`: the
share of checked pairs that share a cube, the pairs that do, and the pairs and parts it skipped, by
why. It fails only when `limits.json` sets a limit and the share is above it. The limit is 0.5568%:
release 1.0.0's measured share, 0.3068%, plus 0.25 percentage points, and it changes only by a pull
request that gives the reason.
=======
It places the parts of each set model where the model places them, each as the part its name ends at in
`<folder>/names.json`, a print as its plain part, and checks every pair whose boxes meet and whose solid
grids line up cube for cube: one turned from the other by quarter turns, and moved by whole LDU. What it
found goes in `<folder>/overlap.json`: the share of checked pairs that share a cube, the pairs that do,
the pairs and parts it skipped, by why, and how many of the names the models place have no shape, by why.
The index records those counts for the next release to compare with. A part a model carries itself is
skipped, and is not one of them. It fails only when `limits.json` sets a limit and the share is above it.
The limit is 0.5568%: release 1.0.0's measured share, 0.3068%, plus 0.25 percentage points, and it
changes only by a pull request that gives the reason.
>>>>>>> replace
<<<<<<< find
a placement is wrong, the share of overlapping pairs is above the limit, or the lookup's check fails.
=======
a placement is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, or
`3660`, a common old part that once led nowhere, does not end at an exact shape.
>>>>>>> replace
```

```rust edit path=src/checks/models.rs
<<<<<<< find
    pub placement: Placement,
=======
    pub placement: Placement,
    /// Whether the model carries the part's file itself, so a reader draws it from the model and never
    /// looks its name up (LKP-6).
    pub carried: bool,
>>>>>>> replace
<<<<<<< find
        if part.len() < child.len() || !files.contains_key(&child) {
=======
        let carried = files.contains_key(&child);
        if part.len() < child.len() || !carried {
>>>>>>> replace
<<<<<<< find
                placement,
=======
                placement,
                carried,
>>>>>>> replace
```

```rust edit path=src/checks/overlap.rs
<<<<<<< find
//! file; with no limit committed, it reports and does not fail.
=======
//! file; with no limit committed, it reports and does not fail. Each placed part is the part its name
//! ends at, as the lookup gives it (CHK-17), and the names that end at no shape are counted, by why
//! (CHK-12).
>>>>>>> replace
<<<<<<< find
use std::collections::{BTreeMap, HashMap};
=======
use std::collections::{BTreeMap, BTreeSet, HashMap};
>>>>>>> replace
<<<<<<< find
use crate::tables::renames::{self, RENAMES_FILE, Rename};
=======
use crate::tables::names::{self, End, NAMES_FILE, Placed};
>>>>>>> replace
<<<<<<< find
/// Why a placed part is skipped when its name, after the renames, is no published part: a printed,
/// sticker or unknown file.
pub const NOT_PUBLISHED: &str = "not a published part";
=======
/// Why a name a model does not carry has no shape when the lookup does not hold it either; the other
/// reasons are the lookup's own.
pub const UNKNOWN: &str = "unknown";
/// Why a placed part is skipped when the model carries its file itself.
pub const CARRIED: &str = "the model carries it itself";
>>>>>>> replace
<<<<<<< find
    /// The placed parts left out of every pair, counted by why.
    pub skipped_parts: BTreeMap<String, u64>,
=======
    /// The placed parts left out of every pair, counted by why: a part with no shape by the reason its
    /// name gives.
    pub skipped_parts: BTreeMap<String, u64>,
    /// The names the models place that have no shape, counted by why (CHK-12).
    pub no_shape: BTreeMap<String, NoShape>,
>>>>>>> replace
<<<<<<< find
    pub models: Vec<ModelOutcome>,
=======
    pub models: Vec<ModelOutcome>,
}

/// How many of the names the models place have no shape, for one reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoShape {
    /// How many names.
    pub names: u64,
    /// How many times the models place them.
    pub placed: u64,
>>>>>>> replace
<<<<<<< find
    pub placed: usize,
=======
    pub placed: usize,
    /// How many of them have no shape: a reader finds none for their names.
    pub no_shape: u64,
>>>>>>> replace
<<<<<<< find
/// Checks the set models `names`, kept in `models`, with the grids and the renames table in `build`,
/// held to `limits`. A model that cannot be read is listed with why, and the rest are checked.
=======
/// Checks the set models `names`, kept in `models`, with the grids in `build` and where each name ends
/// there, held to `limits`. A print is checked as its plain part, where its end places it. A model that
/// cannot be read is listed with why, and the rest are checked.
>>>>>>> replace
<<<<<<< find
/// Fails when the build's grid list, renames table or a grid it lists cannot be read.
=======
/// Fails when the build's grid list, its names' ends or a grid it lists cannot be read.
>>>>>>> replace
<<<<<<< find
    let renames: HashMap<String, Rename> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| (rename.name.clone(), rename))
        .collect();
=======
    let ends = names::read(&build.join(NAMES_FILE))?;
>>>>>>> replace
<<<<<<< find
    let mut overlapping: BTreeMap<(String, [String; 2]), u64> = BTreeMap::new();
=======
    let mut overlapping: BTreeMap<(String, [String; 2]), u64> = BTreeMap::new();
    let mut shapeless: BTreeSet<(&str, String)> = BTreeSet::new();
>>>>>>> replace
<<<<<<< find
            placed: 0,
=======
            placed: 0,
            no_shape: 0,
>>>>>>> replace
<<<<<<< find
            let (name, placement) = match renames.get(&part.name) {
                Some(rename) => (rename.to.clone(), moved(&part.placement, rename)),
                None => (part.name, part.placement),
            };
            let skipped = match listed.get(&name) {
                None => NOT_PUBLISHED,
                Some(false) => NO_GRID,
                Some(true) => {
                    let grid = if let Some(grid) = grids.get(&name) {
                        Arc::clone(grid)
                    } else {
                        let grid = Arc::new(read_grid(build, &name)?);
                        grids.insert(name.clone(), Arc::clone(&grid));
                        grid
                    };
                    solids.push(solid(name, placement, grid));
=======
            let (name, placement) = match drawn(&part, &ends) {
                Ok(drawn) => drawn,
                Err(why) => {
                    *report.skipped_parts.entry(why.to_owned()).or_default() += 1;
                    if why != CARRIED {
                        outcome.no_shape += 1;
                        report.no_shape.entry(why.to_owned()).or_default().placed += 1;
                        shapeless.insert((why, part.name));
                    }
>>>>>>> replace
<<<<<<< find
            *report.skipped_parts.entry(skipped.to_owned()).or_default() += 1;
=======
            if listed.get(&name) != Some(&true) {
                *report.skipped_parts.entry(NO_GRID.to_owned()).or_default() += 1;
                continue;
            }
            let grid = if let Some(grid) = grids.get(&name) {
                Arc::clone(grid)
            } else {
                let grid = Arc::new(read_grid(build, &name)?);
                grids.insert(name.clone(), Arc::clone(&grid));
                grid
            };
            solids.push(solid(name, placement, grid));
>>>>>>> replace
<<<<<<< find
        .collect();
    report.percent = percent(report.overlapping_pairs(), report.checked);
=======
        .collect();
    for (why, _) in shapeless {
        report.no_shape.entry(why.to_owned()).or_default().names += 1;
    }
    report.percent = percent(report.overlapping_pairs(), report.checked);
>>>>>>> replace
<<<<<<< find
/// Where the part a rename leads to sits, when the old part is placed at `at`.
fn moved(at: &Placement, rename: &Rename) -> Placement {
    let offset = turn(&at.rotation, &rename.position);
=======
/// The part drawn for `part`, a part a model places, by where its name ends in `ends`, and where that
/// part sits in the model; or why none is.
fn drawn(part: &models::Placed, ends: &BTreeMap<String, End>) -> Result<(String, Placement), &'static str> {
    if part.carried {
        return Err(CARRIED);
    }
    match ends.get(&part.name) {
        Some(End::Exact) => Ok((part.name.clone(), part.placement)),
        Some(End::Renamed(placed) | End::StandIn(placed)) => Ok((placed.part.clone(), moved(&part.placement, placed))),
        Some(End::NoShape { reason }) => Err(reason.as_str()),
        None => Err(UNKNOWN),
    }
}

/// Where the part a name draws in its place sits, when the name is placed at `at`.
fn moved(at: &Placement, placed: &Placed) -> Placement {
    let offset = turn(&at.rotation, &placed.position);
>>>>>>> replace
<<<<<<< find
        rotation: multiply(&at.rotation, &rename.rotation),
=======
        rotation: multiply(&at.rotation, &placed.rotation),
>>>>>>> replace
```

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::checks::overlap::{self, Overlap};
=======
use crate::checks::overlap::{self, NoShape, Overlap};
>>>>>>> replace
<<<<<<< find
/// What the overlap check found, and what is new since the release before.
=======
/// What the overlap check found, names with no shape included, and what is new since the release
/// before.
>>>>>>> replace
<<<<<<< find
    pub new: Vec<Overlap>,
=======
    pub new: Vec<Overlap>,
    /// The release before's names with no shape on the set models, counted by why, when it counted them
    /// (CHK-12).
    pub previous_no_shape: Option<BTreeMap<String, NoShape>>,
>>>>>>> replace
<<<<<<< find
            previous_percent: previous.map(|previous| previous.checks.overlap.percent),
=======
            previous_percent: previous.map(|previous| previous.checks.overlap.percent),
            previous_no_shape: previous.and_then(|previous| previous.checks.no_shape.clone()),
>>>>>>> replace
```

```rust edit path=src/checks/results.rs
<<<<<<< find
//! pairs that share a cube on the set models and their share (CHK-7), and the share of the catalog's
//! part numbers that reach a published shape (CHK-8) (OUT-1b). Their names and meaning are kept in
=======
//! pairs that share a cube on the set models and their share (CHK-7), the share of the catalog's part
//! numbers that reach a published shape (CHK-8), and the names the set models place that have no shape
//! (CHK-12) (OUT-1b). Their names and meaning are kept in
>>>>>>> replace
<<<<<<< find
use crate::checks::overlap::{self, Overlap, percent};
=======
use crate::checks::overlap::{self, NoShape, Overlap, percent};
>>>>>>> replace
<<<<<<< find
    pub coverage: Coverage,
=======
    pub coverage: Coverage,
    /// The names the set models place that have no shape, counted by why (CHK-12); none in an index
    /// written before they were counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_shape: Option<BTreeMap<String, NoShape>>,
>>>>>>> replace
<<<<<<< find
        coverage: coverage(build)?,
=======
        coverage: coverage(build)?,
        no_shape: Some(report.no_shape),
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    /// Check the solid grids on the set models, and write what was found into the build's folder.
    /// Fails when a limit is committed and the share of checked pairs that share a cube is above it.
=======
    /// Check the solid grids on the set models, count the names they place that have no shape, and
    /// write what was found into the build's folder. Fails when a limit is committed and the share of
    /// checked pairs that share a cube is above it.
>>>>>>> replace
<<<<<<< find
    /// placement is wrong, the share of overlapping pairs is above the committed limit, or the lookup
    /// lacks a name, leads one nowhere, or does not agree with the index.
=======
    /// placement is wrong, the share of overlapping pairs is above the committed limit, the lookup
    /// lacks a name, leads one nowhere, or does not agree with the index, or 3660 does not end at an
    /// exact shape.
>>>>>>> replace
<<<<<<< find
const UNREACHED: &str = "the lookup lacks a name, leads a name nowhere, or does not agree with the index";
=======
const UNREACHED: &str = "the lookup lacks a name, leads a name nowhere, or does not agree with the index";
/// The name that must end at an exact shape, its own or a rename's: a very common old part that led
/// nowhere before obsolete parts were converted (CHK-12).
const MUST_DRAW: &str = "3660";
/// Why the build fails when it does not.
const NOT_DRAWN: &str = "3660 does not end at an exact shape";
>>>>>>> replace
<<<<<<< find
        (!unreached.is_empty(), UNREACHED),
=======
        (!unreached.is_empty(), UNREACHED),
        (
            !matches!(ends.get(MUST_DRAW), Some(End::Exact | End::Renamed(_))),
            NOT_DRAWN,
        ),
>>>>>>> replace
<<<<<<< find
            .map_or_else(|| "no limit yet".to_owned(), |limit| format!("limit {limit}%"))
    );
    Ok(report)
=======
            .map_or_else(|| "no limit yet".to_owned(), |limit| format!("limit {limit}%"))
    );
    for (why, count) in &report.no_shape {
        println!("no shape, {why}: {} names, placed {} times", count.names, count.placed);
    }
    Ok(report)
>>>>>>> replace
```

```rust edit path=src/tables/names.rs
<<<<<<< find
    Failed,
=======
    Failed,
}

impl Reason {
    /// The reason as the lookup writes it (NAM-2).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sticker => "sticker",
            Self::FlexibleSection => "flexible-section",
            Self::NotConverted => "not-converted",
            Self::Failed => "failed",
        }
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test models --test set_overlap --test results --test index --test package --test run_report --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/build.rs tests/index.rs tests/models.rs tests/package.rs tests/results.rs tests/run_report.rs tests/set_overlap.rs README.md src/checks/models.rs src/checks/overlap.rs src/checks/report.rs src/checks/results.rs src/main.rs src/tables/names.rs
git commit -m "feat(checks): check set models by where each name ends"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 4: Compare each print with its plain part, and sample the new kinds of part

**Implements:** CHK-13, CHK-15

**Test:** `cargo test --locked --test prints --test sample --test review --test run_report --test build`

**Files:** `tests/build.rs`, `tests/prints.rs`, `tests/review.rs`, `tests/run_report.rs`, `tests/sample.rs`, `README.md`, `src/checks.rs`, `src/checks/prints.rs`, `src/checks/report.rs`, `src/checks/review.rs`, `src/checks/sample.rs`, `src/main.rs`

**Interfaces:**
- Consumes: `names.json` and `renames.json`; `ldraw::resolve::Resolver`; `shapes::convert::convert`; the shapes list's `converted_by` (the first plan).
- Produces: `checks::prints`, with `REPORT_FILE` (`prints.json`), `PRINTS_FOLDER`, `BEYOND_LIMIT`, `Report { compared, outliers, unresolved }`, `Outlier`, `check(build, library)`, `write` and `read`; the `prints` command; `RunReport::prints`; `Candidates::{prints, converted}`, `sample::CONVERTED` and four new reasons in `sample::why`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/build.rs
<<<<<<< find
//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-12, CHK-14 and LKP-1: the build command makes a release from the
=======
//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-12 to CHK-15 and LKP-1: the build command makes a release from the
>>>>>>> replace
<<<<<<< find
/// library of a 2x2 brick, a 1x2 brick and 3660, a redirect to the 2x2; a Shadow Library that gives the
/// 2x2 a stud; Rebrickable's files; and a set model that stacks two 2x2 bricks, one through the
/// redirect, and puts the 1x2 inside the lower one. Also empty references, no limit and a viewer.
=======
/// library of a 2x2 brick, a 1x2 brick, a print of it 10 LDU longer and 3660, a redirect to the 2x2;
/// a Shadow Library that gives the 2x2 a stud; Rebrickable's files; and a set model that stacks two
/// 2x2 bricks, one through the redirect, and puts the 1x2 inside the lower one. Also empty
/// references, no limit and a viewer.
>>>>>>> replace
<<<<<<< find
    let small = small();
=======
    let small = small();
    let print = part("Brick  1 x  2 with Pattern", &cuboid([-20, 0, -10], [30, 24, 10]));
>>>>>>> replace
<<<<<<< find
            Entry::File("ldraw/parts/3004.dat", small.as_bytes()),
=======
            Entry::File("ldraw/parts/3004.dat", small.as_bytes()),
            Entry::File("ldraw/parts/3004p01.dat", print.as_bytes()),
>>>>>>> replace
<<<<<<< find
    assert!(stdout.contains("2 parts to review in "), "{stdout}");
=======
    assert!(
        stdout.contains("1 prints compared with their plain parts; 1 do not sit on theirs\n"),
        "{stdout}"
    );
    assert!(stdout.contains("3 parts to review in "), "{stdout}");
>>>>>>> replace
<<<<<<< find
    assert!(page.contains("\"name\":\"3004\""), "{page}");
=======
    assert!(page.contains("\"name\":\"3004\""), "{page}");
    assert!(page.contains("\"name\":\"3004p01\""), "{page}");
>>>>>>> replace
<<<<<<< find
        json!({ "3003": "scg", "3004": "sg", "3660": ["r", "3003"] })
=======
        json!({ "3003": "scg", "3004": "sg", "3004p01": ["p", "3004"], "3660": ["r", "3003"] })
>>>>>>> replace
<<<<<<< find
    assert_eq!(report["failed"], json!([]));
=======
    assert_eq!(report["failed"], json!([]));
    assert_eq!(report["prints"]["outliers"][0]["print"], "3004p01");
>>>>>>> replace
```

```rust path=tests/prints.rs
//! CHK-13: each print that stands in as a plain part is compared with it, where its end places the
//! plain part; one that reaches more than 4 LDU beyond it on any side, or lies apart from it, is
//! listed, with its own shape; and the command never fails for what it finds.

use std::path::Path;
use std::process::Command;

use brick_part_data::checks::prints::{self, Outlier};
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A file of one upright rectangle, from `x0` to `x1`, 24 LDU high, at `z`.
fn file(description: &str, x0: i32, x1: i32, z: i32) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n0 !CATEGORY Tile\n\
         4 16 {x0} 0 {z} {x1} 0 {z} {x1} 24 {z} {x0} 24 {z}\n"
    )
}

/// An end at the plain part 3001, or at 4000 moved and turned a quarter about y.
fn stand_in(part: &str) -> Value {
    if part == "4000" {
        json!({ "end": "stand_in", "part": part, "position": [100.0, 0.0, 0.0],
                "rotation": [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0] })
    } else {
        json!({ "end": "stand_in", "part": part, "position": [0.0, 0.0, 0.0],
                "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] })
    }
}

/// A library of a plain part 3001, 40 LDU wide, and its prints: p01 the same, p02 reaching 4 LDU
/// beyond it and p03 5, p04 a small one 2 LDU in front of it, and p05, whose file does not resolve; a
/// rename to p03; and 4000p01, whose plain part is placed elsewhere. The build says where they end.
fn build(dir: &Path) {
    let names = json!({ "names": {
        "3001": { "end": "exact" },
        "3001p01": stand_in("3001"),
        "3001p02": stand_in("3001"),
        "3001p03": stand_in("3001"),
        "3001p04": stand_in("3001"),
        "3001p05": stand_in("3001"),
        "3001old": stand_in("3001"),
        "3001d01": { "end": "no_shape", "reason": "sticker" },
        "4000": { "end": "exact" },
        "4000p01": stand_in("4000"),
    } });
    let renames = json!({ "renames": [
        { "name": "3001old", "kind": "redirect", "to": "3001p03", "position": [0.0, 0.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
    let turned = "0 Tile with Pattern\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
                  4 16 100 0 -20 100 0 20 100 24 20 100 24 -20\n";
    write_files(
        dir,
        &[
            ("ldraw/parts/3001.dat", &file("Tile", -20, 20, 0)),
            ("ldraw/parts/3001p01.dat", &file("Tile with Pattern", -20, 20, 0)),
            ("ldraw/parts/3001p02.dat", &file("Tile with Pattern", -20, 24, 0)),
            ("ldraw/parts/3001p03.dat", &file("Tile with Wide Pattern", -25, 20, 0)),
            ("ldraw/parts/3001p04.dat", &file("Tile with Pattern", -5, 5, -2)),
            (
                "ldraw/parts/3001p05.dat",
                "0 Tile with Pattern\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 missing.dat\n",
            ),
            ("ldraw/parts/4000.dat", &file("Tile", -20, 20, 0)),
            ("ldraw/parts/4000p01.dat", turned),
            ("build/names.json", &names.to_string()),
            ("build/renames.json", &renames.to_string()),
        ],
    );
}

fn outlier(print: &str, beyond: f64, apart: bool, description: &str) -> Outlier {
    Outlier {
        print: print.to_owned(),
        plain: "3001".to_owned(),
        beyond,
        apart,
        description: description.to_owned(),
        category: "Tile".to_owned(),
        shape: Some(format!("prints/shapes/{print}.glb")),
        missing: None,
    }
}

#[test]
fn lists_the_prints_that_do_not_sit_on_their_plain_part_with_their_own_shape() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let out = dir.path().join("build");
    let library = Library::open(&dir.path().join("ldraw")).unwrap();
    let report = prints::check(&out, &library).unwrap();
    assert_eq!(report.compared, 5, "the rename is not a print of its own");
    assert_eq!(
        report.outliers,
        [
            outlier("3001p03", 5.0, false, "Tile with Wide Pattern"),
            outlier("3001p04", 2.0, true, "Tile with Pattern"),
        ]
    );
    for listed in &report.outliers {
        assert!(out.join(listed.shape.as_ref().unwrap()).is_file());
    }
    assert!(
        !out.join("shapes").exists(),
        "nothing goes where the archive packs from"
    );
    assert_eq!(report.unresolved.keys().collect::<Vec<_>>(), ["3001p05"]);
    prints::write(&report, &out).unwrap();
    assert_eq!(prints::read(&out).unwrap(), report);
}

#[test]
fn the_prints_command_says_what_it_found_and_does_not_fail_for_it() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let output = Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["prints", "--build", "build", "--ldraw", "ldraw"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "5 prints compared with their plain parts; 2 do not sit on theirs\n"
    );
    for line in [
        "3001p03: reaches 5.0 LDU beyond its plain part, 3001\n",
        "3001p04: reaches 2.0 LDU beyond its plain part, 3001, and lies apart from it\n",
        "3001p05: not compared with its plain part: ",
    ] {
        assert!(stderr.contains(line), "{stderr}");
    }
    assert!(dir.path().join("build/prints.json").is_file());
}
```

```rust edit path=tests/review.rs
<<<<<<< find
//! CHK-9 and RUN-5: the review page is one HTML file holding each sampled part's shape, connection
//! points and grid, the color table, the files the draft release must hold, and the viewer, with all
//! text from the sources escaped.
=======
//! CHK-9, CHK-13 and RUN-5: the review page is one HTML file holding each sampled part's shape,
//! connection points and grid, the own shape of a print that does not sit on its plain part, the
//! color table, the files the draft release must hold, and the viewer, with all text from the sources
//! escaped.
>>>>>>> replace
<<<<<<< find
/// holds markup, with a shape only.
=======
/// holds markup, with a shape only; and of two prints that do not sit on 3001,
/// one apart from it and with no shape of its own.
>>>>>>> replace
<<<<<<< find
                                       "alpha": 255, "finish": "solid" } ] });
=======
                                       "alpha": 255, "finish": "solid" } ] });
    let outliers = json!({ "compared": 1, "unresolved": {}, "outliers": [
        { "print": "3001p01", "plain": "3001", "beyond": 12.25, "apart": false, "description": "Brick with Pattern",
          "category": "Brick", "shape": "prints/shapes/3001p01.glb", "missing": null },
        { "print": "3001p02", "plain": "3001", "beyond": 2.0, "apart": true, "description": "Brick with Pattern",
          "category": "Brick", "shape": null, "missing": "it has no triangles" },
    ] });
>>>>>>> replace
<<<<<<< find
        &[
=======
        &[
            ("prints.json", &outliers.to_string()),
            ("prints/shapes/3001p01.glb", "glTF3"),
>>>>>>> replace
<<<<<<< find
#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
=======
#[test]
fn shows_a_print_that_does_not_sit_on_its_plain_part_with_its_own_shape() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let path = review::write(dir.path(), "1.0.0", &[sampled("3001p01", "a print")], "", dir.path()).unwrap();
    let why = "it is drawn as its plain part, 3001, which it reaches 12.2 LDU beyond";
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["parts"][0],
        json!({ "name": "3001p01", "description": "Brick with Pattern", "category": "Brick", "why": ["a print"],
                "missing": { "connections": why, "grid": why },
                "shape": base64(&gzip(b"glTF3")), "points": null, "grid": null })
    );
    let path = review::write(dir.path(), "1.0.0", &[sampled("3001p02", "a print")], "", dir.path()).unwrap();
    let why = "it is drawn as its plain part, 3001, which it reaches 2.0 LDU beyond and lies apart from";
    assert_eq!(
        data(&fs::read_to_string(path).unwrap())["parts"][0]["missing"],
        json!({ "connections": why, "grid": why, "shape": "it has no triangles" })
    );
}

#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
>>>>>>> replace
<<<<<<< find
fn refuses_a_part_not_in_the_index() {
=======
fn refuses_a_part_in_neither_the_index_nor_the_report_on_the_prints() {
>>>>>>> replace
<<<<<<< find
    assert_eq!(error.to_string(), "the sampled part 9999 is not in the index");
=======
    assert_eq!(
        error.to_string(),
        "the sampled part 9999 is in neither the index nor the report on the prints"
    );
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3, PTP-4, CHK-12 and CHK-14: the run report gives the sources, the counts, every failed part,
=======
//! RUN-3, PTP-4, CHK-12 to CHK-14: the run report gives the sources, the counts, every failed part,
>>>>>>> replace
<<<<<<< find
            ("grids/3001.grid", "12345"),
=======
            ("grids/3001.grid", "12345"),
            (
                "prints.json",
                r#"{ "compared": 7, "outliers": [], "unresolved": { "3001p05": "a reference loop" } }"#,
            ),
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.renames_left_out[0]["name"], "4000");
=======
    assert_eq!(report.renames_left_out[0]["name"], "4000");
    assert_eq!(report.prints.compared, 7);
    assert_eq!(report.prints.unresolved["3001p05"], "a reference loop");
>>>>>>> replace
```

```rust edit path=tests/sample.rs
<<<<<<< find
//! CHK-9: the review sample holds every part on the reference lists and with a stale reference, 60
//! parts at random, up to 40 whose shape changed and up to 20 of each of the run report's lists, picked
//! the same way again for the same version.
=======
//! CHK-9, CHK-13 and CHK-15: the review sample holds every part on the reference lists and with a
//! stale reference, 60 parts at random, up to 40 whose shape changed, up to 20 of each of the run
//! report's lists and up to 10 converted by each of KND-1's items, picked the same way again for the
//! same version.
>>>>>>> replace
<<<<<<< find
use brick_part_data::checks::sample::{CHANGED, Candidates, LISTED, RANDOM, Sampled, pick, why};
=======
use brick_part_data::checks::sample::{CHANGED, CONVERTED, Candidates, LISTED, RANDOM, Sampled, pick, why};
use brick_part_data::tables::names::Item;
>>>>>>> replace
<<<<<<< find
        updated: names("u", 50),
=======
        updated: names("u", 50),
        prints: names("p", 50),
        converted: [
            (Item::Obsolete, names("x", 50)),
            (Item::RenameTarget, names("y", 50)),
            (Item::PrintedOnly, names("z", 50)),
        ]
        .into(),
>>>>>>> replace
<<<<<<< find
    for reason in [why::SUSPECT, why::OFF_PART, why::UPDATED] {
=======
    for reason in [why::SUSPECT, why::OFF_PART, why::UPDATED, why::PRINT] {
>>>>>>> replace
<<<<<<< find
    assert_eq!(sample.len(), 3 + 30 + RANDOM + CHANGED + 3 * LISTED);
=======
    for (reason, prefix) in [
        (why::OBSOLETE, "x"),
        (why::RENAME_TARGET, "y"),
        (why::PRINTED_ONLY, "z"),
    ] {
        let picked = with(&sample, reason);
        assert_eq!(picked.len(), CONVERTED, "{reason}");
        assert!(picked.iter().all(|name| name.starts_with(prefix)), "{picked:?}");
    }
    assert_eq!(sample.len(), 3 + 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED);
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test prints --test sample --test review --test run_report --test build`
Expected: FAIL: unresolved import `brick_part_data::checks::prints`.

- [ ] **Step 3: Write the code**

````markdown edit path=README.md
<<<<<<< find

To build a whole release in one run, from the folder holding the kept sources, as the sources release
=======

From the folder the `tables` command wrote into, and the unpacked LDraw library:

```sh
cargo run --release -- prints --build <folder> --ldraw <library>/ldraw
```

It compares the bounding box of each print with that of the plain part it stands in as, to catch a plain
part picked wrongly from the print's name. `<folder>/prints.json` lists each print that reaches more than
4 LDU beyond its plain part on any side, or lies apart from it, and its own shape goes in
`<folder>/prints/` for the review page. It never fails for what it finds, and the release's archive holds
neither.

To build a whole release in one run, from the folder holding the kept sources, as the sources release
>>>>>>> replace
<<<<<<< find
printed with no plain part, and how many of those have connection points, and each printed part converted
as its own shape. It fails, once all is written, when a part differs from a reference that is not stale,
a placement is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, or
=======
printed with no plain part, and how many of those have connection points, each printed part converted as
its own shape, and each print that does not sit on its plain part. The page's sample takes some of each
of these. It fails, once all is written, when a part differs from a reference that is not stale, a
placement is wrong, the share of overlapping pairs is above the limit, the lookup's check fails, or
>>>>>>> replace
````

```rust path=src/checks.rs
//! The checks of a whole build: the solid grids on real set models (CHK-7), whether each print sits
//! on the plain part it stands in as (CHK-13), the results a later build compares against (OUT-1b,
//! CHK-8), the run report (RUN-3), and the owner's review page and the sample it shows (CHK-9).

pub mod models;
pub mod overlap;
pub mod prints;
pub mod report;
pub mod results;
pub mod review;
pub mod sample;
```

```rust path=src/checks/prints.rs
//! CHK-13: whether each print sits on the plain part it stands in as. The print code is cut from the
//! name alone (PTP-2), so each print's bounding box is compared with its plain part's, where the
//! print's end places it: a print that reaches beyond its plain part, or lies apart from it, may have
//! the wrong one. It is reported, with the print's own shape for the review page, and does not fail
//! the build.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::turn;
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::shapes::convert;
use crate::tables::names::{self, End, NAMES_FILE, Placed, Selected};
use crate::tables::renames::{self, RENAMES_FILE};

/// What the check found, inside the build's folder.
pub const REPORT_FILE: &str = "prints.json";
/// The folder, inside the build's folder, that holds the listed prints' own shapes, for the review page
/// only: they are not in the archive.
pub const PRINTS_FOLDER: &str = "prints";
/// How far, in LDU, a print may reach beyond its plain part's box on any side without being listed.
pub const BEYOND_LIMIT: f64 = 4.0;

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// How many prints stand in as a plain part, and were compared with it.
    pub compared: usize,
    /// The prints that do not sit on their plain part, by name.
    pub outliers: Vec<Outlier>,
    /// The prints that could not be compared, since their own files do not resolve, with why.
    pub unresolved: BTreeMap<String, String>,
}

/// A print that does not sit on its plain part.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outlier {
    /// The print's name.
    pub print: String,
    /// The plain part it stands in as.
    pub plain: String,
    /// How far it reaches beyond the plain part's box, in LDU, on the side where it reaches furthest; 0
    /// when it reaches beyond on none.
    pub beyond: f64,
    /// Whether its box lies wholly apart from the plain part's.
    pub apart: bool,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The path of its own shape inside the build's folder, when it has one.
    pub shape: Option<String>,
    /// Why it has no shape of its own, when it has none.
    pub missing: Option<String>,
}

/// The box that fits tightly around some points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    low: Point,
    high: Point,
}

impl Bounds {
    fn of(points: impl Iterator<Item = Point>) -> Self {
        let empty = Self {
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
        };
        points.fold(empty, |bounds, point| Self {
            low: [0, 1, 2].map(|axis| bounds.low[axis].min(point[axis])),
            high: [0, 1, 2].map(|axis| bounds.high[axis].max(point[axis])),
        })
    }

    /// How far this box reaches beyond `other` on the side where it reaches furthest; 0 when inside it.
    fn beyond(&self, other: &Self) -> f64 {
        (0..3)
            .flat_map(|axis| [other.low[axis] - self.low[axis], self.high[axis] - other.high[axis]])
            .fold(0.0, f64::max)
    }

    /// Whether this box and `other` share no point.
    fn is_apart(&self, other: &Self) -> bool {
        (0..3).any(|axis| self.low[axis] > other.high[axis] || other.low[axis] > self.high[axis])
    }
}

/// Compares each print of `library` that stands in as a plain part with that part, by where the names
/// end in the build in `build`, and writes the own shape of each print it lists into that folder. A
/// print is a name that ends at a stand-in and is not itself a rename.
///
/// # Errors
///
/// Fails when the build's names' ends or renames table cannot be read, a plain part, which has a shape,
/// does not resolve, or a listed print's shape cannot be written.
pub fn check(build: &Path, library: &Library) -> Result<Report> {
    let ends = names::read(&build.join(NAMES_FILE))?;
    let renames: HashSet<String> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| rename.name)
        .collect();
    let mut prints: BTreeMap<&str, Vec<(&str, &Placed)>> = BTreeMap::new();
    for (name, end) in &ends {
        if let End::StandIn(placed) = end
            && !renames.contains(name)
        {
            prints.entry(&placed.part).or_default().push((name, placed));
        }
    }
    let files = Resolver::new(library);
    let corners = |name: &str| -> Result<Vec<Point>> {
        let resolved = files.resolve(&format!("{name}.dat"))?;
        Ok(resolved
            .triangles
            .iter()
            .flat_map(|triangle| triangle.corners)
            .collect())
    };
    let compared: Vec<(&str, Result<Option<Outlier>>)> = prints
        .par_iter()
        .map(|(plain, prints)| {
            let plain_points = corners(plain).with_context(|| format!("resolving {plain}"))?;
            Ok(prints
                .par_iter()
                .map(|(print, placed)| {
                    let found = corners(print).map(|print_points| {
                        let plain_points = plain_points.iter().map(|point| moved(point, placed));
                        compare(print, plain, &print_points, plain_points)
                    });
                    (*print, found)
                })
                .collect::<Vec<_>>())
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut report = Report::default();
    for (print, found) in compared {
        match found {
            Ok(outlier) => {
                report.compared += 1;
                report.outliers.extend(outlier);
            }
            Err(error) => {
                report.unresolved.insert(print.to_owned(), format!("{error:#}"));
            }
        }
    }
    report.outliers.sort_by(|a, b| a.print.cmp(&b.print));
    let selected: Vec<Selected> = report
        .outliers
        .iter()
        .map(|outlier| Selected {
            key: format!("{}.dat", outlier.print),
            by: None,
        })
        .collect();
    let shapes = convert::convert(library, &selected, &build.join(PRINTS_FOLDER))?;
    for (outlier, made) in report.outliers.iter_mut().zip(shapes) {
        outlier.description = made.description;
        outlier.category = made.category;
        outlier.shape = made.shape.map(|shape| format!("{PRINTS_FOLDER}/{}", shape.file));
        outlier.missing = made.missing;
    }
    Ok(report)
}

/// Writes what the check found into the build's folder, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(report: &Report, build: &Path) -> Result<()> {
    let path = build.join(REPORT_FILE);
    let mut text = serde_json::to_string_pretty(report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads what a check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold what the check found.
pub fn read(build: &Path) -> Result<Report> {
    let path = build.join(REPORT_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not a report on the prints", path.display()))
}

/// `print` as an outlier of `plain`, when the box of its `points` reaches more than [`BEYOND_LIMIT`]
/// beyond that of `plain_points`, or lies apart from it.
fn compare(print: &str, plain: &str, points: &[Point], plain_points: impl Iterator<Item = Point>) -> Option<Outlier> {
    let (bounds, other) = (Bounds::of(points.iter().copied()), Bounds::of(plain_points));
    let (beyond, apart) = (bounds.beyond(&other), bounds.is_apart(&other));
    (beyond > BEYOND_LIMIT || apart).then(|| Outlier {
        print: print.to_owned(),
        plain: plain.to_owned(),
        beyond,
        apart,
        ..Outlier::default()
    })
}

/// Where `point`, in a part's coordinates, is in the coordinates of the name that draws it as `placed`.
fn moved(point: &Point, placed: &Placed) -> Point {
    let turned = turn(&placed.rotation, point);
    [0, 1, 2].map(|axis| placed.position[axis] + turned[axis])
}
```

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::checks::overlap::{self, NoShape, Overlap};
=======
use crate::checks::overlap::{self, NoShape, Overlap};
use crate::checks::prints;
>>>>>>> replace
<<<<<<< find
    pub overlap: OverlapAgainst,
=======
    pub overlap: OverlapAgainst,
    /// Whether each print sits on the plain part it stands in as (CHK-13).
    pub prints: prints::Report,
>>>>>>> replace
<<<<<<< find
        },
        largest: Vec::new(),
=======
        },
        prints: prints::read(build)?,
        largest: Vec::new(),
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
//! the color table, and the viewer, a bundle of three.js that the
//! `npm run viewer` script makes from `review/viewer.ts`. Text from the sources reaches the page only
//! inside its JSON, with every character that could end the script escaped, and the viewer writes it
//! into the page as text, never as HTML. The page also lists the files the draft release must hold
//! (RUN-5), so the owner can check the draft against it before publishing.
=======
//! the color table, and the viewer, a bundle of three.js that the `npm run viewer` script makes from
//! `review/viewer.ts`. A print that does not sit on its plain part has its own shape there, and no
//! grid or connection points (CHK-13). Text from the sources reaches the page only inside its JSON,
//! with every character that could end the script escaped, and the viewer writes it into the page as
//! text, never as HTML. The page also lists the files the draft release must hold (RUN-5), so the
//! owner can check the draft against it before publishing.
>>>>>>> replace
<<<<<<< find

use crate::checks::report::REPORT_FILE;
=======

use crate::checks::prints;
use crate::checks::report::REPORT_FILE;
>>>>>>> replace
<<<<<<< find

/// Writes the review page of the build in `build`, release `version`, for `sample`, into `out`, with
=======

impl From<prints::Outlier> for PartView {
    /// A print that does not sit on its plain part, with its own shape. The plain part's connection
    /// points and grid are drawn for it, so it has none, and the page names that part.
    fn from(outlier: prints::Outlier) -> Self {
        let apart = if outlier.apart { " and lies apart from" } else { "" };
        let why = format!(
            "it is drawn as its plain part, {}, which it reaches {:.1} LDU beyond{apart}",
            outlier.plain, outlier.beyond
        );
        let mut missing: BTreeMap<String, String> = ["connections", "grid"]
            .map(|output| (output.to_owned(), why.clone()))
            .into();
        missing.extend(outlier.missing.map(|reason| ("shape".to_owned(), reason)));
        Self {
            name: outlier.print,
            description: outlier.description,
            category: outlier.category,
            shape: outlier.shape.map(|file| FileView { file }),
            connections: None,
            grid: None,
            missing,
        }
    }
}

/// Writes the review page of the build in `build`, release `version`, for `sample`, into `out`, with
>>>>>>> replace
<<<<<<< find
/// a sampled part is not in the index, a file of the build cannot be read, the viewer's script could
/// end its script element, or the page cannot be written.
=======
/// a sampled part is in neither the index nor the report on the prints, a file of the build cannot be
/// read, the viewer's script could end its script element, or the page cannot be written.
>>>>>>> replace
<<<<<<< find
    let mut by_name: BTreeMap<String, PartView> =
        index.parts.into_iter().map(|part| (part.name.clone(), part)).collect();
=======
    let outliers = prints::read(build)?.outliers.into_iter().map(PartView::from);
    let mut by_name: BTreeMap<String, PartView> = index
        .parts
        .into_iter()
        .chain(outliers)
        .map(|part| (part.name.clone(), part))
        .collect();
>>>>>>> replace
<<<<<<< find
        let part = by_name
            .remove(&sampled.name)
            .with_context(|| format!("the sampled part {} is not in the index", sampled.name))?;
=======
        let part = by_name.remove(&sampled.name).with_context(|| {
            format!(
                "the sampled part {} is in neither the index nor the report on the prints",
                sampled.name
            )
        })?;
>>>>>>> replace
```

```rust edit path=src/checks/sample.rs
<<<<<<< find
//! random; every part with a stale reference (CHK-2a); and up to 20 each, at random, of the parts with
//! a suspect grid (OUT-5a), a connection point off the part (CHK-4) and connection points out of step
//! with their shape (CHK-4a). The release version seeds every random pick, so a build picks the same
//! parts again.
=======
//! random; every part with a stale reference (CHK-2a); up to 20 each, at random, of the parts with a
//! suspect grid (OUT-5a), a connection point off the part (CHK-4) and connection points out of step
//! with their shape (CHK-4a), and of the prints that do not sit on their plain part (CHK-13); and up
//! to 10 each, at random, of the obsolete parts, the helper files a rename leads to and the printed
//! parts with no plain part (CHK-15). The release version seeds every random pick, so a build picks
//! the same parts again.
>>>>>>> replace
<<<<<<< find
use crate::package::index::INDEX_FILE;
use crate::sources::pins::sha256_bytes;
=======
use crate::package::index::INDEX_FILE;
use crate::shapes::convert::LIST_FILE;
use crate::sources::pins::sha256_bytes;
use crate::tables::names::Item;
>>>>>>> replace
<<<<<<< find
pub const LISTED: usize = 20;
=======
pub const LISTED: usize = 20;
/// How many of the parts each of KND-1's items converts are picked, at most.
pub const CONVERTED: usize = 10;
>>>>>>> replace
<<<<<<< find
    pub const UPDATED: &str = "LDraw changed it after the Shadow Library";
=======
    pub const UPDATED: &str = "LDraw changed it after the Shadow Library";
    /// The part is a print that does not sit on the plain part it stands in as (CHK-13).
    pub const PRINT: &str = "a print that does not sit on its plain part";
    /// The part is an obsolete file (KND-1 item 1).
    pub const OBSOLETE: &str = "an obsolete part";
    /// The part is a helper file a rename leads to (KND-1 item 2).
    pub const RENAME_TARGET: &str = "a helper file a rename leads to";
    /// The part is printed, with no plain part (KND-1 item 3).
    pub const PRINTED_ONLY: &str = "a printed part with no plain part";
>>>>>>> replace
<<<<<<< find
    pub updated: Vec<String>,
=======
    pub updated: Vec<String>,
    /// The prints that do not sit on their plain part, which have a shape only for the review page.
    pub prints: Vec<String>,
    /// The parts with a shape that each of KND-1's items converts.
    pub converted: BTreeMap<Item, Vec<String>>,
>>>>>>> replace
<<<<<<< find
#[derive(Deserialize)]
struct ChangesView {
=======
#[derive(Deserialize)]
struct ShapesView {
    parts: Vec<ShapeView>,
}

#[derive(Deserialize)]
struct ShapeView {
    name: String,
    converted_by: Option<Item>,
    shape: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ChangesView {
>>>>>>> replace
<<<<<<< find
    /// from its index, the changed shapes from its change list, and the rest from the run report.
=======
    /// from its index, the changed shapes from its change list, the parts KND-1 converts from its
    /// shapes list, and the rest from the run report.
>>>>>>> replace
<<<<<<< find
    /// Fails when the index or the change list is missing or does not read.
=======
    /// Fails when the index, the change list or the shapes list is missing or does not read.
>>>>>>> replace
<<<<<<< find
        let changes: ChangesView = read(&build.join(CHANGES_FILE))?;
=======
        let changes: ChangesView = read(&build.join(CHANGES_FILE))?;
        let shapes: ShapesView = read(&build.join(LIST_FILE))?;
        let mut converted: BTreeMap<Item, Vec<String>> = BTreeMap::new();
        for part in shapes.parts.into_iter().filter(|part| part.shape.is_some()) {
            if let Some(item) = part.converted_by {
                converted.entry(item).or_default().push(part.name);
            }
        }
>>>>>>> replace
<<<<<<< find
            updated: report.updated_after_shadow.keys().cloned().collect(),
=======
            updated: report.updated_after_shadow.keys().cloned().collect(),
            prints: report
                .prints
                .outliers
                .iter()
                .map(|outlier| outlier.print.clone())
                .collect(),
            converted,
>>>>>>> replace
<<<<<<< find
    let groups: [(&str, &[String], Option<usize>); 7] = [
=======
    let converted = |item| candidates.converted.get(&item).map_or(&[][..], Vec::as_slice);
    let groups: [(&str, &[String], Option<usize>); 11] = [
>>>>>>> replace
<<<<<<< find
        (why::UPDATED, &candidates.updated, Some(LISTED)),
=======
        (why::UPDATED, &candidates.updated, Some(LISTED)),
        (why::PRINT, &candidates.prints, Some(LISTED)),
        (why::OBSOLETE, converted(Item::Obsolete), Some(CONVERTED)),
        (why::RENAME_TARGET, converted(Item::RenameTarget), Some(CONVERTED)),
        (why::PRINTED_ONLY, converted(Item::PrintedOnly), Some(CONVERTED)),
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::{overlap, results, review};
=======
use brick_part_data::checks::{overlap, prints, results, review};
>>>>>>> replace
<<<<<<< find
        limits: PathBuf,
=======
        limits: PathBuf,
    },
    /// Compare each print's bounding box with that of the plain part it stands in as, and write the
    /// prints that do not sit on theirs, with their own shapes, into the build's folder.
    Prints {
        /// The folder the tables command wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
>>>>>>> replace
<<<<<<< find
        }
        Command::Build(args) => build_release(&args),
=======
        }
        Command::Prints { build, ldraw } => prints_check(&build, &Library::open(&ldraw)?),
        Command::Build(args) => build_release(&args),
>>>>>>> replace
<<<<<<< find
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
=======
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    prints_check(&build, &files)?;
>>>>>>> replace
<<<<<<< find
    }
    Ok(report)
}
=======
    }
    Ok(report)
}

/// Compares the prints of `library` with their plain parts, by the build in `build`, and writes what it
/// found there (CHK-13).
fn prints_check(build: &Path, library: &Library) -> Result<()> {
    let report = prints::check(build, library)?;
    prints::write(&report, build)?;
    for outlier in &report.outliers {
        eprintln!(
            "{}: reaches {:.1} LDU beyond its plain part, {}{}",
            outlier.print,
            outlier.beyond,
            outlier.plain,
            if outlier.apart { ", and lies apart from it" } else { "" }
        );
    }
    for (print, problem) in &report.unresolved {
        eprintln!("{print}: not compared with its plain part: {problem}");
    }
    println!(
        "{} prints compared with their plain parts; {} do not sit on theirs",
        report.compared,
        report.outliers.len()
    );
    Ok(())
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test prints --test sample --test review --test run_report --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/build.rs tests/prints.rs tests/review.rs tests/run_report.rs tests/sample.rs README.md src/checks.rs src/checks/prints.rs src/checks/report.rs src/checks/review.rs src/checks/sample.rs src/main.rs
git commit -m "feat(checks): compare each print with its plain part"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 5: A build of the pinned sources draws prints one way and reports what it checked

**Implements:** PTP-3, PTP-4, CHK-12, CHK-13, CHK-15, CHK-17

**Check:** With the kept sources the pins name, and release 1.0.1's archive (unpacked) and run report, a person runs the `build` command for version 2.0.0, with `--previous` and `--previous-assets`, as in the second plan's check. The build passes. It prints the overlap share, which stays under 0.5568% (about 0.30%); a line for each reason names on the set models have no shape; how many prints were compared and how many do not sit on their plain part (2 of 8,132); and how many of Rebrickable's part numbers draw another part than in 1.0.1 (2,622). In the archive's `catalog.json`, `14pr0001` has `file` `3350p08` and no `shown_plain`, `3001pr0001` has `file` `3001` and `shown_plain: true`, and no entry has `renamed` or `print_of`. In `run-report.json`, `redrawn` lists `14pr0001` going from `u9006` to `3350`; `overlap.no_shape` gives names and times placed by reason, with `previous_no_shape` null, as 1.0.1 did not count them; in `overlap.models`, `10030-1.mpd` and `21309-1.mpd` have 0 placed parts with no shape, where the spec's Intent measured 56 and 2 in models of those sizes (3,037 and 1,845 parts). The archive's `changes.json` gives only the count and names `run-report.json`. Opening `review.html` shows `30230p02` and `30231p02` drawn with their own shape, each naming its plain part, and up to 10 obsolete parts, 10 helper files a rename leads to and 10 printed parts with no plain part. The owner looks at the two prints and says whether `30230` and `30231` are the right plain parts.

**Interfaces:**
- Consumes: the `build` command (Tasks 1 to 4) on the pinned sources, and release 1.0.1's files.
- Produces: nothing; the owner's check.
