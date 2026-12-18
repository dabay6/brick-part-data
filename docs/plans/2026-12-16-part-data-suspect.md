# Mark suspect grids in the index: implementation plan

**Goal:** Mark every published grid in the index as suspect or not, and have the archive's readme say what the mark means, with the threshold used, and that a reader ignores fields it does not know.

**Architecture:** The `grids` command already tests each grid once, when it is filled, and records the result in `grids.json`, the list the run report's suspect grids are read from. The index's builder reads the same list, and now carries the flag into each part's grid entry, written always. The 2% becomes one named constant that the test and the readme both use, so the readme states the threshold the release was built with.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** OUT-8, OUT-9, OUT-10

This plan carries the spec's amendment of 2026-12-16, "Suspect grids marked in the index". It changes the converter only. No release is built by it: a release is started by the owner, by hand (RUN-4), and Task 3 is the owner's check of the next one.

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed (REP-1). This plan adds no crate and no Node tool.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- OUT-1: the format version changes only when a reader written for the old one would read the new files wrongly. It stays 1 (OUT-9).
- OUT-1c: the fields a later build reads from an earlier index (the format version, what built it, the check results, part names and content checksums) keep their names and meaning.
- OUT-5a: a grid whose solid cubes fill less than 2% of its bounding box is suspect. This plan does not change the rule; a change to the 2% is made only by an amendment that says so (OUT-10).
- PKG-3: the first release with the field is 1.0.1 when only the converter changed since 1.0.0, and a new MINOR when the pins changed too.
- PKG-4: the change list compares content checksums (OUT-2a) only, so the field alone lists no part as changed (OUT-9).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed (LIC-3).

## Decisions

- **The index's grid entry is a type of its own, `GridOutput`:** the grid's `OutputFile`, flattened, and `suspect`. A part's shape and connection points stay `OutputFile`. Adding an optional `suspect` to `OutputFile` instead would leave the archive and change-list code untouched, but would put on every shape and connections entry a field that means nothing there. Session's call.
- **The grids list keeps leaving `suspect` out when it is false,** and the index reads a grid without it as not suspect. OUT-8 says "written always" of the index. `grids.json` is a working file of the build, not in the archive, and the run report already reads it as it is. Session's call.
- **The 2% is one constant, `grids::fill::SUSPECT_PERCENT`,** which `Grid::suspect` tests against and the readme prints, so the readme cannot state a threshold other than the one the release was built with (OUT-8, OUT-10). `count * 100 < cubes * 2` is the same test as today's `count * 50 < cubes`. Session's call.
- **The readme's rule replaces its sentence on the format version.** "A reader refuses an index whose `format_version` it does not know" becomes the rule of OUT-9: a reader ignores fields it does not know, in the index and in every other JSON file of the release, and refuses only a `format_version` it does not know. What `suspect` means goes in a section of its own, after "What is where". Session's call.
- **No release is built here.** The version of the first release with the field follows PKG-3, and the `package` command already refuses one that does not. Session's call.

## Review focus

- **The index and the run report naming the same parts (OUT-8).** No one test builds both from a library with a suspect grid: the `build` command's test keeps its sources in pinned archives, and neither of its two bricks is suspect. It is pinned in two halves. `marks_in_the_index_the_grids_the_grids_command_found_suspect` in `tests/package.rs` (Task 1) runs the real `grids` and `package` commands and checks the index marks exactly the parts `grids.json` marks. `reports_what_each_check_found` in `tests/run_report.rs`, which exists, checks the run report lists the parts `grids.json` marks. Task 3 compares the two on real data.
- **A grids list whose flag the index does not find.** The index reads an absent `suspect` as false, so a renamed field in `grids.json` would mark every grid false without failing. The same test in `tests/package.rs` pins it: it expects `true` for a grid the real `grids` command found suspect.
- **A reader that refuses unknown fields.** Nothing here can test one. The owner confirmed that nothing reads the releases yet; the readme states the rule from this release on (Task 2).
- **`suspect: false` on a grid that is wrong.** A hollow grid with thick enough walls passes the test. No test can pin that; the readme says it (Task 2), and `the_readme_says_what_is_where_and_which_license_covers_it` in `tests/credits.rs` checks the sentence is there.
- **A part listed as changed for the field alone (OUT-9).** `lists_no_part_as_changed_for_its_suspect_mark_alone` in `tests/changes.rs` (Task 1) pins it on made-up indexes. On real data it shows in Task 3: a build from 1.0.0's pins lists no part as changed.

### Task 1: The index marks each grid as suspect or not

**Implements:** OUT-8, OUT-9

**Test:** `cargo test --locked --test index --test changes --test package`

**Files:** `tests/index.rs`, `tests/changes.rs`, `tests/package.rs`, `src/package/index.rs`, `src/package/archive.rs`, `src/package/changes.rs`, `README.md`

**Interfaces:**
- Consumes: `grids.json` as `grids::convert::write_list` writes it: each part's `grid` holds `file`, `sha256`, `content_sha256` and, only when the grid is suspect, `suspect: true`.
- Produces: `package::index::GridOutput { file: OutputFile, suspect: bool }`, and `IndexPart::grid` of that type. In `index.json`, a part's `grid` holds `file`, `sha256`, `content_sha256` and `suspect`, `true` or `false`, always; a part with no grid has no `grid`, as before. `Previous`, the reader of an earlier index, is unchanged and ignores the field.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/index.rs
<<<<<<< find
//! OUT-1, OUT-1a, OUT-1c and OUT-2: the index gives the format version, what built it, and every part
//! from the three lists, with its credits, its files and their checksums, and why it lacks any; a
//! later build reads an earlier index's lasting fields whatever else it holds.
=======
//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8 and OUT-9: the index gives the format version, what built it,
//! and every part from the three lists, with its credits, its files and their checksums, whether its
//! grid is suspect, and why it lacks any; a later build reads an earlier index's lasting fields
//! whatever else it holds.
>>>>>>> replace
<<<<<<< find
                "grid": { "file": "grids/3001.grid", "sha256": "g1-file", "content_sha256": "g1" } })
    );
=======
                "grid": { "file": "grids/3001.grid", "sha256": "g1-file", "content_sha256": "g1",
                          "suspect": false } })
    );
    assert!(written["parts"][1].get("grid").is_none());
>>>>>>> replace
<<<<<<< find
#[test]
fn records_the_commit_and_toolchain_the_program_was_built_from() {
=======
#[test]
fn marks_every_grid_as_suspect_or_not_as_the_grids_list_has_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut thin = output("grids/3002.grid", "g2");
    thin["suspect"] = true.into();
    let grids = json!({ "parts": [
        { "name": "3001", "grid": output("grids/3001.grid", "g1") },
        { "name": "3002", "grid": thin },
    ] });
    lists(dir.path(), &grids);
    let index = index::build(dir.path(), Version::parse("1.0.1").unwrap(), &pins(), checks()).unwrap();
    index::write(&index, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(written["format_version"], 1);
    assert_eq!(written["parts"][0]["grid"]["suspect"], false);
    assert_eq!(
        written["parts"][1]["grid"],
        json!({ "file": "grids/3002.grid", "sha256": "g2-file", "content_sha256": "g2", "suspect": true })
    );
}

#[test]
fn records_the_commit_and_toolchain_the_program_was_built_from() {
>>>>>>> replace
<<<<<<< find
                                     "grid": { "content_sha256": "g1" } } ] });
=======
                                     "grid": { "content_sha256": "g1", "suspect": true } } ] });
>>>>>>> replace
```

```rust edit path=tests/changes.rs
<<<<<<< find
//! PKG-4: the change list names the parts added, removed and renamed since the release before, the
//! parts whose outputs changed by content checksum, and the carried renames dropped; the first release
//! lists nothing.
=======
//! PKG-4 and OUT-9: the change list names the parts added, removed and renamed since the release
//! before, the parts whose outputs changed by content checksum, and the carried renames dropped; a
//! grid's suspect mark alone lists no part as changed; the first release lists nothing.
>>>>>>> replace
<<<<<<< find
use brick_part_data::package::index::{Build, Index, IndexPart, OutputFile, Previous};
=======
use brick_part_data::package::index::{Build, GridOutput, Index, IndexPart, OutputFile, Previous};
>>>>>>> replace
<<<<<<< find
        grid: Some(output(grid)),
=======
        grid: Some(GridOutput {
            file: output(grid),
            suspect: false,
        }),
>>>>>>> replace
<<<<<<< find
#[test]
fn the_first_release_lists_nothing() {
=======
#[test]
fn lists_no_part_as_changed_for_its_suspect_mark_alone() {
    let mut marked = index();
    for grid in marked.parts.iter_mut().filter_map(|part| part.grid.as_mut()) {
        grid.suspect = true;
    }
    assert_eq!(
        changes::compare(Some(&previous()), &marked, &[], &[]),
        changes::compare(Some(&previous()), &index(), &[], &[])
    );
}

#[test]
fn the_first_release_lists_nothing() {
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
//! PKG-1, PKG-2, PKG-4, RUN-1 and REP-2 from the command line: the package command writes a build's
//! index, color table, change list, credits, readme and license texts, packs them with every part's
//! files into one archive beside its `SHA256SUMS`, and gives the same content checksums whatever the
//! thread count.
=======
//! PKG-1, PKG-2, PKG-4, OUT-8, RUN-1 and REP-2 from the command line: the package command writes a
//! build's index, color table, change list, credits, readme and license texts, packs them with every
//! part's files into one archive beside its `SHA256SUMS`, marks in the index the grids the grids
//! command found suspect, and gives the same content checksums whatever the thread count.
>>>>>>> replace
<<<<<<< find
#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
=======
#[test]
fn marks_in_the_index_the_grids_the_grids_command_found_suspect() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    // Two small boxes far apart: their solid cubes fill less than 2% of the grid's box.
    let apart = cuboid([0, 0, 0], [4, 4, 4]) + &cuboid([500, 0, 0], [504, 4, 4]);
    write_files(
        dir.path(),
        &[(
            "ldraw/parts/3005.dat",
            &part("Brick  1 x  1", "Bob", "CC BY 4.0", &apart),
        )],
    );
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "1.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let marks = |file: &str| {
        json(&dir.path().join("out").join(file))["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| (part["name"].clone(), part["grid"]["suspect"].clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        marks("index.json"),
        [
            (json!("3003"), json!(false)),
            (json!("3004"), json!(false)),
            (json!("3005"), json!(true)),
        ]
    );
    assert_eq!(
        marks("grids.json"),
        [
            (json!("3003"), Value::Null),
            (json!("3004"), Value::Null),
            (json!("3005"), json!(true)),
        ],
        "the grids list leaves the mark out when it is false; the index writes it always"
    );
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
>>>>>>> replace
```

- [ ] **Step 2: Run them, and see them fail**

Run: `cargo test --locked --test index --test changes --test package`
Expected: FAIL: `tests/changes.rs` does not build, since `package::index` has no `GridOutput`. With that file's edits left out, `lists_every_part_with_its_files_credits_and_what_it_lacks` and `marks_every_grid_as_suspect_or_not_as_the_grids_list_has_it` fail in `tests/index.rs`, and `marks_in_the_index_the_grids_the_grids_command_found_suspect` in `tests/package.rs`: the index's grids have no `suspect`.

- [ ] **Step 3: Write the code**

```rust edit path=src/package/index.rs
<<<<<<< find
//! The index: the format version, what the build came from, and every converted part with its
//! description, its credits, each of its files with their checksums, and why it lacks any output,
//! and the check results a later build compares against (OUT-1, OUT-1a, OUT-1b, OUT-1c, OUT-2).
=======
//! The index: the format version, what the build came from, and every converted part with its
//! description, its credits, each of its files with their checksums, whether its grid is suspect, and
//! why it lacks any output, and the check results a later build compares against (OUT-1, OUT-1a,
//! OUT-1b, OUT-1c, OUT-2, OUT-8).
>>>>>>> replace
<<<<<<< find
    /// Its solid grid, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<OutputFile>,
=======
    /// Its solid grid, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<GridOutput>,
>>>>>>> replace
<<<<<<< find
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
}
=======
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
}

/// A part's solid grid: its file, and whether the grid is suspect (OUT-8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridOutput {
    /// Its file, with its checksums.
    #[serde(flatten)]
    pub file: OutputFile,
    /// Whether the grid is suspect (OUT-5a). The index writes it always; the grids list, which it is
    /// read from, leaves it out when it is false.
    #[serde(default)]
    pub suspect: bool,
}
>>>>>>> replace
<<<<<<< find
    connections: Option<OutputFile>,
    grid: Option<OutputFile>,
=======
    connections: Option<OutputFile>,
    grid: Option<GridOutput>,
>>>>>>> replace
```

```rust edit path=src/package/archive.rs
<<<<<<< find
        GRIDS_FOLDER => |part| part.grid.as_ref(),
=======
        GRIDS_FOLDER => |part| part.grid.as_ref().map(|grid| &grid.file),
>>>>>>> replace
```

```rust edit path=src/package/changes.rs
<<<<<<< find
            let outputs = [&part.shape, &part.connections, &part.grid].map(|output| content(output.as_ref()));
=======
            let grid = part.grid.as_ref().map(|grid| &grid.file);
            let outputs = [part.shape.as_ref(), part.connections.as_ref(), grid].map(content);
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
a `SHA256SUMS` that lists its checksum. The index gives every part's files with their checksums, its
authors and licenses, and why it lacks any output; it also records the converter's commit, the Rust
toolchain and the pins it was built from, and the check results the next release compares against:
=======
a `SHA256SUMS` that lists its checksum. The index gives every part's files with their checksums,
whether its grid is suspect, its authors and licenses, and why it lacks any output; it also records
the converter's commit, the Rust toolchain and the pins it was built from, and the check results the
next release compares against:
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, and see them pass**

Run: `cargo test --locked --test index --test changes --test package`
Expected: PASS, every test of the three files.

- [ ] **Step 5: Run the gates, and commit**

Run: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell`
Expected: no output from `cargo fmt`, no warning from clippy, every test passes, and cspell reports no issue.

```sh
git add tests/index.rs tests/changes.rs tests/package.rs src/package/index.rs src/package/archive.rs src/package/changes.rs README.md
git commit -m "feat(package): mark suspect grids in the index"
```
Expected: one commit on `feat/suspect-grid-flag`.

### Task 2: The readme says what the mark means and how a reader treats fields it does not know

**Implements:** OUT-8, OUT-9, OUT-10

**Test:** `cargo test --locked --test credits --test fill`

**Files:** `tests/credits.rs`, `tests/fill.rs`, `src/grids/fill.rs`, `src/package/credits.rs`

**Interfaces:**
- Consumes: `Grid::suspect` and `Grid::from_bytes` (plan 4); `package::credits::readme` (plan 6); the `suspect` field of the index (Task 1).
- Produces: `grids::fill::SUSPECT_PERCENT: u64 = 2`, the threshold `Grid::suspect` tests against. The archive's `README.md` states the rule on fields a reader does not know, lists `suspect` under `index.json`, and gains a "Suspect grids" section that gives the threshold from `SUSPECT_PERCENT`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/credits.rs
<<<<<<< find
//! statement; the license texts come from the sources; the readme says what is where.
=======
//! statement; the license texts come from the sources; the readme says what is where, how a reader
//! treats fields it does not know, and what a suspect grid is (PKG-2, OUT-8, OUT-9, OUT-10).
>>>>>>> replace
<<<<<<< find
        "This is format version 1. A reader refuses an index whose `format_version` it does\nnot know.",
=======
        "This is format version 1. A reader ignores fields it does not know, in the index and\n\
         in every other JSON file of the release, and refuses only a `format_version` it does not know.",
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
        "## Suspect grids\n",
        "`suspect` is `true` when the grid's solid cubes fill less\nthan 2% of the grid's own box",
        "`false` means only that this test did not\ntrip, not that the grid is right",
>>>>>>> replace
```

```rust edit path=tests/fill.rs
<<<<<<< find
#[test]
fn a_part_too_big_gets_no_grid_and_says_how_big() {
=======
/// A grid `long` cubes long, and one cube high and deep, whose first cube alone is solid.
fn one_solid_cube_in(long: u32) -> Grid {
    let mut bytes = vec![0; 12];
    for size in [long, 1, 1] {
        bytes.extend(size.to_le_bytes());
    }
    bytes.push(1);
    bytes.resize(HEADER_BYTES + usize::try_from(long.div_ceil(8)).unwrap(), 0);
    Grid::from_bytes(&bytes).unwrap()
}

#[test]
fn a_grid_filling_exactly_2_percent_of_its_box_is_not_suspect() {
    assert!(!one_solid_cube_in(50).suspect());
    assert!(one_solid_cube_in(51).suspect());
}

#[test]
fn a_part_too_big_gets_no_grid_and_says_how_big() {
>>>>>>> replace
```

- [ ] **Step 2: Run them, and see them fail**

Run: `cargo test --locked --test credits --test fill`
Expected: FAIL: `the_readme_says_what_is_where_and_which_license_covers_it`, on the rule about fields a reader does not know, which the readme does not hold yet. `a_grid_filling_exactly_2_percent_of_its_box_is_not_suspect` passes already: it pins the test `Grid::suspect` makes while Step 3 rewrites it.

- [ ] **Step 3: Write the code**

```rust edit path=src/grids/fill.rs
<<<<<<< find
/// The most cubes a part's bounding box may hold for the part to get a grid (OUT-5).
pub const CUBE_LIMIT: u64 = 120_000_000;
=======
/// The most cubes a part's bounding box may hold for the part to get a grid (OUT-5).
pub const CUBE_LIMIT: u64 = 120_000_000;

/// The share of its own box, in percent, that a grid's solid cubes fill at the least when the grid is
/// not suspect (OUT-5a). It is part of what `suspect` means in the index, so the release's readme
/// states it, and only an amendment to the spec changes it (OUT-8, OUT-10).
pub const SUSPECT_PERCENT: u64 = 2;
>>>>>>> replace
<<<<<<< find
    /// Whether the solid cubes fill less than 2% of the grid's box, so the grid is suspect (OUT-5a).
    #[must_use]
    pub fn suspect(&self) -> bool {
        let cubes: u64 = self.size.iter().map(|&size| u64::from(size)).product();
        self.count() * 50 < cubes
    }
=======
    /// Whether the solid cubes fill less than `SUSPECT_PERCENT` percent of the grid's box, so the grid
    /// is suspect (OUT-5a).
    #[must_use]
    pub fn suspect(&self) -> bool {
        let cubes: u64 = self.size.iter().map(|&size| u64::from(size)).product();
        self.count() * 100 < cubes * SUSPECT_PERCENT
    }
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
use crate::ldraw::file::Header;
=======
use crate::grids::fill::SUSPECT_PERCENT;
use crate::ldraw::file::Header;
>>>>>>> replace
<<<<<<< find
/// The readme: what is where in the release, which license covers each file and folder, and how a
/// reader treats the format version (PKG-2).
=======
/// The readme: what is where in the release, which license covers each file and folder, how a reader
/// treats the format version and the fields it does not know, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10).
>>>>>>> replace
<<<<<<< find
This is format version {FORMAT_VERSION}. A reader refuses an index whose `format_version` it does
not know.
=======
This is format version {FORMAT_VERSION}. A reader ignores fields it does not know, in the index and
in every other JSON file of the release, and refuses only a `format_version` it does not know.
>>>>>>> replace
<<<<<<< find
  its authors and licenses, each of its files with their checksums, and why it lacks any.
=======
  its authors and licenses, each of its files with their checksums, whether its grid is suspect, and
  why it lacks any.
>>>>>>> replace
<<<<<<< find
- `licenses/`: the license texts.

=======
- `licenses/`: the license texts.

## Suspect grids

Where `index.json` lists a part's grid, `suspect` is `true` when the grid's solid cubes fill less
than {SUSPECT_PERCENT}% of the grid's own box, the box that fits tightly around them, and `false`
otherwise. `true` is often right for a thin or open part, but it can also mean that a gap in the
part's surface let the fill in or took the part away. `false` means only that this test did not
trip, not that the grid is right: a hollow grid with thick enough walls passes it.

>>>>>>> replace
```

- [ ] **Step 4: Run the tests, and see them pass**

Run: `cargo test --locked --test credits --test fill`
Expected: PASS, every test of the two files.

- [ ] **Step 5: Run the gates, and commit**

Run: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell`
Expected: no output from `cargo fmt`, no warning from clippy, every test passes, and cspell reports no issue.

```sh
git add tests/credits.rs tests/fill.rs src/grids/fill.rs src/package/credits.rs
git commit -m "feat(package): say in the readme what a suspect grid is"
```
Expected: one commit on `feat/suspect-grid-flag`.

### Task 3: The next build's index and run report name the same suspect grids

**Implements:** OUT-8, OUT-9

**Check:** On the next build of a release, on GitHub as a draft or with the `build` command from the kept sources: every part's `grid` in `index.json` holds `suspect`, `true` or `false`; the parts marked `true` are exactly the run report's `suspect_grids`; the archive's `README.md` holds the "Suspect grids" section with 2%, and the rule on fields a reader does not know. When the build's pins are those of 1.0.0, the version is 1.0.1, 85 grids are marked, as 1.0.0's run report listed, and `changes.json` lists no part as changed.

**Interfaces:**
- Consumes: the index of Task 1, the readme of Task 2, and the run report (plan 8).
- Produces: nothing; the owner's check.
