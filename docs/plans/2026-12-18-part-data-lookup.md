# Write lookup.json, raise the format to 2, and report the release's growth: implementation plan

**Goal:** Write `lookup.json`, the one small file a reader opening a design needs, from where every name ends and what the index gives each part; check it holds every name a design can use and agrees with the archive; raise the format version to 2 with a readme that tells readers how to use the lookup; and report in the run report how much the release grew.

**Architecture:** A new module, `package::lookup`, turns the name endings the previous plan writes to `names.json` and the build's index into the lookup's short entries (LKP-2), and checks the result against the names a design can use, taken from the library and the renames table, and against the index (CHK-10, CHK-11). The `package` command writes it beside the index, packs it at the top of the archive, and fails once all is written when the check finds a problem; the `build` command counts that among its failures. The run report reads the lookup, the archive, the shapes and connections lists and, when given them, the release before's archive and run report, for CHK-14.

**Spec:** docs/specs/2026-12-17-names-that-reach-a-shape-design.md

**Implements:** LKP-1 to LKP-6, FMT-1, FMT-2, NAM-4, NAM-5, CHK-10, CHK-11, CHK-14

This is the second of three stacked plans for the spec, by the owner's choice, each its own pull request: the first (which files are converted and where each name ends) is on `feat/names-that-reach-no-shape`; this one, on `feat/part-data-lookup`, adds `lookup.json` and format 2; the third adds one print-to-plain route for the Rebrickable table and the remaining checks (PTP-3, PTP-4, CHK-12, CHK-13, CHK-15, CHK-17). No release is built from this plan: 2.0.0 is built after the third.

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed (REP-1). Every dependency is pinned to one exact version with `=` and a comment saying why it is there. This plan adds one crate, `brotli` 9.1.6, and no Node tool.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- NAM-1: the names a design can use are the files directly in the library's `parts/` folder and the old names of the renames table, TBL-5's carried ones included, lower case, without `.dat`. A reference that still holds a `/` is not one.
- LKP-1: `lookup.json` sits at the top of the archive and holds the format version, the release version and a map from every name of NAM-1 to its entry. No descriptions, categories, credits or checksums (LKP-4).
- LKP-2: an exact part is a string, `s`, then `c` with connection points, `g` with a solid grid, `-` when not for picking; a rename is `["r", part]` and a stand-in `["p", part]`, then twelve placement numbers (position x, y, z, then the rotation row by row) when the placement is not the identity or there is a color, then the color number; no shape is `["n", reason]` with `sticker`, `flexible-section`, `not-converted` or `failed`. `part` always names an exact entry. A converted part with no shape is `["n", "failed"]`.
- LKP-3: a part's files are `shapes/<name>.glb`, `connections/<name>.json` and `grids/<name>.grid`, for exactly the outputs its entry lists.
- FMT-1: the format version is 2; the first release of this work is `2.0.0` (PKG-3).
- FMT-2: a reader ignores fields and connection-point types it does not know; in the lookup, an unknown first letter or reason is shown as no shape, an unknown letter in a string entry and elements after the known ones are ignored.
- RUN-2 as amended: CHK-10 and CHK-11 fail the build. CHK-14 is reported, not a gate.
- No product name in any name, path or file name; no machine, person's computer or other project's repository or work item named in anything committed (LIC-3, the spec's anti-goals).

## Decisions

- **The lookup lives in a new module, `package::lookup`, and the `package` command writes it,** beside the index it is built with, from `names.json` (the previous plan's working file, written by the `tables` command once the shapes say which parts have one). Session's call: the entry's letters `c` and `g` and its `-` come from the index, which is built in the same command, so the two cannot disagree.
- **A name is drawn only through a part the index lists with a shape.** An exact end whose part the index gives no shape, and a rename or stand-in whose part has none, are `["n", "failed"]`. `names.json` already says `failed` for these; reading the index too keeps CHK-11's "a part whose shape failed is `failed`" true by construction. Session's call.
- **The check (CHK-10, CHK-11) is independent of how the lookup was made.** The names it expects come from the library's `parts/` folder and `renames.json`, not from `names.json`; each entry is parsed as LKP-2 gives it; every `r` and `p` must lead to a string entry; every exact entry's letters must be what the index gives its part; and every file the index names must be at the path LKP-3 derives from its part's name. The archive already packs only the part files the index names and fails when one is missing (`archive::write`), so together every derived path is in the archive and every part file in the archive belongs to a part the index lists. Session's call.
- **A failed check fails the command once all is written,** as the build's other checks do: `package` writes everything and the archive, prints each problem as `name: what is wrong`, then fails; `build` adds it to the failures it reports at the end, so the run report and review page are still written. Session's call.
- **The lookup's top-level keys are `format_version`, `version` and `names`,** the index's names for the first two (the spec leaves them to the builder). It is written on one line, with no spaces, names sorted, so every build writes it the same way (REP-1). Placement numbers are written as `renames.json` writes them (`20.0`, not `20`).
- **JSON objects with short field names are not measured against the chosen layout.** The spec allows it; the owner chose L2 on measured sizes, and CHK-14 now reports the real size of every release's lookup, which is where a later switch would start. Session's call.
- **Sizes are measured with gzip at level 9 and brotli at quality 11 with a 22-bit window,** the settings a server uses to compress a file once ahead of time, through `flate2` (already a dependency) and `brotli` 9.1.6, pure Rust, added for this alone. Session's call.
- **The release before's archive size and wall time come from a new, optional `--previous-assets` flag on `build`:** the folder holding the release before's downloaded archive (named for its version, as `--previous`'s index gives it) and its `run-report.json`. It requires `--previous`. The build workflow downloads `run-report.json` with the archive and passes `--previous-assets previous`. The run report is not covered by `SHA256SUMS`; only its wall time is read, for a reported number. Release 1.0.1 carries a run report, so 2.0.0's comparison has both numbers. Session's call.
- **The new parts are counted from the shapes list's `converted_by`,** which already holds the first of KND-1's items that applies (the previous plan), and their connection points from the connections list. Session's call.
- **The archive's readme gains a section, "Opening a design",** saying NAM-4, NAM-5, LKP-5, LKP-6 and FMT-2 to a reader, and `lookup.json` joins the files the LDraw licenses cover, as it is made from the LDraw files' names. The repository's `README.md` and `CONTRIBUTING.md` say format 2's first release is `2.0.0`. Session's call on the wording.
- **Test fixtures that build an `Index` by hand with `format_version: 1` (`tests/changes.rs`, `tests/credits.rs`) keep it:** nothing there reads it. Every test that runs the `package` or `build` command moves to version `2.0.0`, since a version's MAJOR must be the format version.

## Review focus

- **A part whose shape failed while its connection points or grid were kept** (CHK-11). Its own name and a print standing in through it must be `["n", "failed"]`, and the check must not ask for its shape. Pinned by `9999` and `9999p01` in `tests/lookup.rs` (Task 1).
- **The identity placement left out, and written when there is a color.** A float comparison decides it. Pinned by `3660` (no placement), `3002old` (moved and turned) and `3001red` (color, identity written) in `tests/lookup.rs` (Task 1).
- **The lookup on the real library: its size, and whether the check passes.** No test holds the pinned library; the live check (Task 4) reports the sizes the build prints and whether the build fails on the lookup.
- **The workflow on GitHub with the release before's files.** `tests/workflows.rs` (Task 3) checks the commands name `run-report.json` and `--previous-assets`; only the first real 2.0.0 build runs them. A release before with no `run-report.json` would stop the download step.
- **The readme a reader follows.** `tests/credits.rs` (Task 2) pins its key sentences; the owner reads it whole in the live check (Task 4).

### Task 1: Build the lookup from where every name ends, and check it

**Implements:** LKP-1, LKP-2, LKP-3, CHK-10, CHK-11

**Test:** `cargo test --locked --test lookup`

**Files:** `tests/lookup.rs`, `src/package/lookup.rs`, `src/package.rs`

**Interfaces:**
- Consumes: `tables::names::{End, Placed, Reason}` (the previous plan); `package::index::{Index, IndexPart, FORMAT_VERSION}`; `package::version::Version`; `ldraw::library::{Library, part_name}`; `tables::renames::Rename`; `connections::meta::IDENTITY`; the folder names `SHAPES_FOLDER`, `CONNECTIONS_FOLDER`, `GRIDS_FOLDER`.
- Produces: `package::lookup`, with `LOOKUP_FILE` (`lookup.json`); `Lookup { format_version: u32, version: String, names: BTreeMap<String, serde_json::Value> }`; `names(&Library, &[Rename]) -> BTreeSet<String>`; `build(&BTreeMap<String, End>, &Index, Version) -> Lookup`; `check(&Lookup, &BTreeSet<String>, &Index) -> Vec<String>`, each problem as `name: what is wrong`; `write(&Lookup, &Path) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/lookup.rs
//! NAM-1, LKP-1 to LKP-3, CHK-10 and CHK-11: the lookup gives every name a design can use its entry,
//! from where the name ends and what the index gives its part, on one line of JSON; and its check finds
//! a name it lacks or should not hold, an entry LKP-2 does not give, a name that leads nowhere, and a
//! part file away from the path the lookup derives.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use brick_part_data::checks::results::Checks;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::index::{Build, FORMAT_VERSION, GridOutput, Index, IndexPart, OutputFile};
use brick_part_data::package::lookup::{self, LOOKUP_FILE};
use brick_part_data::package::version::Version;
use brick_part_data::sources::pins::read_pins;
use brick_part_data::tables::names::{End, Placed, Reason};
use brick_part_data::tables::renames::{Rename, RenameKind};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn file(path: &str) -> OutputFile {
    OutputFile {
        file: path.to_owned(),
        sha256: "a".to_owned(),
        content_sha256: "b".to_owned(),
    }
}

/// A part with the outputs named among `shape`, `connections` and `grid`, each at its usual path.
fn part(name: &str, pick: bool, outputs: &[&str]) -> IndexPart {
    let has = |output: &str| outputs.contains(&output);
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick,
        description: String::new(),
        category: String::new(),
        credits: None,
        shape: has("shape").then(|| file(&format!("shapes/{name}.glb"))),
        connections: has("connections").then(|| file(&format!("connections/{name}.json"))),
        grid: has("grid").then(|| GridOutput {
            file: file(&format!("grids/{name}.grid")),
            suspect: false,
        }),
        missing: BTreeMap::new(),
    }
}

/// The index of a build of 3001, with every output; 3660a, obsolete, with no connection points; 3002,
/// with a shape only; and 9999, whose shape failed but whose connection points were kept.
fn index() -> Index {
    Index {
        format_version: FORMAT_VERSION,
        version: "2.0.0".to_owned(),
        build: Build::of_this_program(),
        sources: read_pins(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
        checks: Checks::default(),
        parts: vec![
            part("3001", true, &["shape", "connections", "grid"]),
            part("3002", true, &["shape"]),
            part("3660a", false, &["shape", "grid"]),
            part("9999", true, &["connections"]),
        ],
    }
}

fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

/// Where every name of the build ends: the four parts as themselves, a plain redirect, a moved and
/// turned one, a physical-color file, a print of 3001 and of 9999, a sticker and a helper fragment.
fn ends() -> BTreeMap<String, End> {
    let turned = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0];
    BTreeMap::from([
        ("3001".to_owned(), End::Exact),
        ("3002".to_owned(), End::Exact),
        ("3660a".to_owned(), End::Exact),
        ("9999".to_owned(), End::Exact),
        (
            "3660".to_owned(),
            End::Renamed(placed("3660a", [0.0; 3], IDENTITY, None)),
        ),
        (
            "3002old".to_owned(),
            End::Renamed(placed("3002", [0.0, 0.0, 20.0], turned, None)),
        ),
        (
            "3001red".to_owned(),
            End::Renamed(placed("3001", [0.0; 3], IDENTITY, Some(4))),
        ),
        (
            "3001p01".to_owned(),
            End::StandIn(placed("3001", [0.0; 3], IDENTITY, None)),
        ),
        (
            "9999p01".to_owned(),
            End::StandIn(placed("9999", [0.0; 3], IDENTITY, None)),
        ),
        (
            "4150c07".to_owned(),
            End::NoShape {
                reason: Reason::Sticker,
            },
        ),
        (
            "10040".to_owned(),
            End::NoShape {
                reason: Reason::NotConverted,
            },
        ),
    ])
}

fn all_names() -> BTreeSet<String> {
    ends().into_keys().collect()
}

fn version() -> Version {
    Version::parse("2.0.0").unwrap()
}

#[test]
fn gives_every_name_its_entry() {
    let lookup = lookup::build(&ends(), &index(), version());
    assert_eq!(lookup.format_version, FORMAT_VERSION);
    assert_eq!(lookup.version, "2.0.0");
    let entries: BTreeMap<String, Value> = [
        ("3001", json!("scg")),
        ("3002", json!("s")),
        ("3660a", json!("sg-")),
        ("9999", json!(["n", "failed"])),
        ("3660", json!(["r", "3660a"])),
        (
            "3002old",
            json!([
                "r",
                "3002",
                [0.0, 0.0, 20.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0]
            ]),
        ),
        (
            "3001red",
            json!([
                "r",
                "3001",
                [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                4
            ]),
        ),
        ("3001p01", json!(["p", "3001"])),
        ("9999p01", json!(["n", "failed"])),
        ("4150c07", json!(["n", "sticker"])),
        ("10040", json!(["n", "not-converted"])),
    ]
    .into_iter()
    .map(|(name, entry)| (name.to_owned(), entry))
    .collect();
    assert_eq!(lookup.names, entries);
}

#[test]
fn writes_the_lookup_on_one_line() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = lookup::build(&ends(), &index(), version());
    lookup::write(&lookup, dir.path()).unwrap();
    let text = fs::read_to_string(dir.path().join(LOOKUP_FILE)).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(
        text.starts_with(&format!(
            "{{\"format_version\":{FORMAT_VERSION},\"version\":\"2.0.0\",\"names\":{{\"10040\":[\"n\",\"not-converted\"],"
        )),
        "{text}"
    );
    let read: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(read["names"]["3001"], "scg");
}

#[test]
fn takes_the_names_from_the_parts_folder_and_the_renames() {
    let dir = tempfile::tempdir().unwrap();
    write_files(
        dir.path(),
        &[
            ("parts/3001.dat", "0 Brick  2 x  4\n"),
            ("parts/3001old.dat", "0 ~Moved to 3001\n"),
            ("parts/s/3001s01.dat", "0 ~Brick  2 x  4 without Front Face\n"),
            ("p/stud.dat", "0 Stud\n"),
        ],
    );
    let rename = |name: &str| Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: "3001".to_owned(),
        position: [0.0; 3],
        rotation: IDENTITY,
        color: None,
    };
    let names = lookup::names(
        &Library::open(dir.path()).unwrap(),
        &[rename("3001old"), rename("3001older")],
    );
    let expected: BTreeSet<String> = ["3001", "3001old", "3001older"].map(str::to_owned).into();
    assert_eq!(names, expected);
}

#[test]
fn finds_nothing_wrong_in_the_lookup_it_builds() {
    let lookup = lookup::build(&ends(), &index(), version());
    assert_eq!(lookup::check(&lookup, &all_names(), &index()), Vec::<String>::new());
}

#[test]
fn finds_a_name_missing_or_extra_an_entry_wrong_and_a_file_away_from_its_path() {
    let mut lookup = lookup::build(&ends(), &index(), version());
    lookup.names.remove("10040");
    for (name, entry) in [
        ("zzz", json!("s")),
        ("3001", json!("sg")),
        ("3001p01", json!(["x", "3001"])),
        ("3001red", json!(["r", "3001", [1, 2], 4])),
        ("3660", json!(["r", "3003"])),
        ("4150c07", json!(["n", "glued"])),
    ] {
        lookup.names.insert(name.to_owned(), entry);
    }
    let mut index = index();
    index.parts[1].shape = Some(file("shapes/other.glb"));
    assert_eq!(
        lookup::check(&lookup, &all_names(), &index),
        [
            "10040: not in the lookup",
            "3001: its entry is `sg`, but the index gives `scg`",
            "3001p01: [\"x\",\"3001\"] is not an entry LKP-2 gives",
            "3001red: its placement [1,2] is not 12 numbers",
            "3660: it leads to 3003, which is not drawn as itself",
            "4150c07: it has no shape, for \"glued\", which is not a reason NAM-2 gives",
            "zzz: in the lookup, but not a name a design can use",
            "zzz: its entry is `s`, but the index lists no shape for it",
            "3002: the index names shapes/other.glb, not shapes/3002.glb",
        ]
    );
}
```


- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test lookup`
Expected: FAIL: unresolved import `brick_part_data::package::lookup`.

- [ ] **Step 3: Write the lookup**

```rust path=src/package/lookup.rs
//! The lookup: every name a design can use, each with where it ends in a few characters, so a reader
//! opening a design fetches one small file and then only the part files it needs; and the check that
//! it holds every such name and agrees with the index (LKP-1 to LKP-3, CHK-10, CHK-11).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::connections::meta::IDENTITY;
use crate::grids::convert::GRIDS_FOLDER;
use crate::ldraw::library::{Library, part_name};
use crate::package::index::{FORMAT_VERSION, Index, IndexPart};
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::tables::names::{End, Placed, Reason};
use crate::tables::renames::Rename;

/// The lookup, inside the output folder and at the top of the archive.
pub const LOOKUP_FILE: &str = "lookup.json";
/// How many numbers a placement holds: the position's three, then the rotation's nine.
const PLACEMENT: usize = 12;

/// The lookup of a build (LKP-1).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lookup {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// Every name a design can use, with its entry (LKP-2).
    pub names: BTreeMap<String, Value>,
}

/// Every name a design can use: each file directly in `library`'s `parts/` folder and each old name
/// in the renames table `renames`, without `.dat`, in lower case (NAM-1).
#[must_use]
pub fn names(library: &Library, renames: &[Rename]) -> BTreeSet<String> {
    library
        .parts()
        .iter()
        .map(|key| part_name(key).to_owned())
        .chain(renames.iter().map(|rename| rename.name.clone()))
        .collect()
}

/// The lookup of release `version`, from where every name ends, `ends`, as the `tables` command wrote
/// it, and the build's `index`. A name is drawn only through a part the index lists with a shape, so a
/// name whose part the index gives no shape ends at `failed` (NAM-2, LKP-2, CHK-11).
#[must_use]
pub fn build(ends: &BTreeMap<String, End>, index: &Index, version: Version) -> Lookup {
    let drawn: HashMap<&str, &IndexPart> = index
        .parts
        .iter()
        .filter(|part| part.shape.is_some())
        .map(|part| (part.name.as_str(), part))
        .collect();
    let names = ends
        .iter()
        .map(|(name, end)| {
            let entry = match end {
                End::Exact => drawn.get(name.as_str()).map(|part| Value::String(letters(part))),
                End::Renamed(placed) => drawn.contains_key(placed.part.as_str()).then(|| drawn_as("r", placed)),
                End::StandIn(placed) => drawn.contains_key(placed.part.as_str()).then(|| drawn_as("p", placed)),
                End::NoShape { reason } => Some(no_shape(*reason)),
            };
            (name.clone(), entry.unwrap_or_else(|| no_shape(Reason::Failed)))
        })
        .collect();
    Lookup {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        names,
    }
}

/// An exact part's entry: `s`, as it has a shape, then `c` when it has connection points, `g` when it
/// has a solid grid, and `-` when a parts picker does not offer it (LKP-2, KND-4).
fn letters(part: &IndexPart) -> String {
    let mut letters = String::from("s");
    for (letter, has) in [
        ('c', part.connections.is_some()),
        ('g', part.grid.is_some()),
        ('-', !part.pick),
    ] {
        if has {
            letters.push(letter);
        }
    }
    letters
}

/// The entry of a name drawn as `placed`'s part, as a rename (`r`) or a stand-in (`p`): the letter,
/// the part, then the placement when the part is moved or turned or there is a color, then the color
/// when there is one (LKP-2).
#[expect(
    clippy::float_cmp,
    reason = "a chain that neither moves nor turns its part carries the identity exactly, as the renames \
              table writes it"
)]
fn drawn_as(letter: &str, placed: &Placed) -> Value {
    let mut entry = vec![json!(letter), json!(placed.part)];
    let moved = placed.position != [0.0; 3] || placed.rotation != IDENTITY;
    if moved || placed.color.is_some() {
        entry.push(placed.position.iter().chain(&placed.rotation).copied().collect());
    }
    entry.extend(placed.color.map(Value::from));
    Value::Array(entry)
}

/// The entry of a name with no shape, for `reason`.
fn no_shape(reason: Reason) -> Value {
    json!(["n", reason])
}

/// Checks `lookup` against `names`, every name a design can use, and the build's `index`: every name
/// is in the lookup and nothing else is, every entry is one LKP-2 gives, every rename and stand-in
/// leads to an exact entry, every exact entry lists the outputs the index gives its part, and every
/// file the index names is at the path the lookup derives from its part's name (CHK-10, CHK-11).
/// Returns each problem found, as `name: what is wrong`; none when the lookup holds.
#[must_use]
pub fn check(lookup: &Lookup, names: &BTreeSet<String>, index: &Index) -> Vec<String> {
    let mut problems: Vec<String> = names
        .iter()
        .filter(|name| !lookup.names.contains_key(*name))
        .map(|name| format!("{name}: not in the lookup"))
        .collect();
    let parts: HashMap<&str, &IndexPart> = index.parts.iter().map(|part| (part.name.as_str(), part)).collect();
    for (name, entry) in &lookup.names {
        if !names.contains(name) {
            problems.push(format!("{name}: in the lookup, but not a name a design can use"));
        }
        let problem = match entry {
            Value::String(given) => exact(given, parts.get(name.as_str()).copied()),
            Value::Array(items) => other(items, &lookup.names),
            _ => Some("its entry is neither a string nor a list".to_owned()),
        };
        problems.extend(problem.map(|problem| format!("{name}: {problem}")));
    }
    for part in &index.parts {
        let name = &part.name;
        for (file, derived) in [
            (part.shape.as_ref(), format!("{SHAPES_FOLDER}/{name}.glb")),
            (part.connections.as_ref(), format!("{CONNECTIONS_FOLDER}/{name}.json")),
            (
                part.grid.as_ref().map(|grid| &grid.file),
                format!("{GRIDS_FOLDER}/{name}.grid"),
            ),
        ] {
            if let Some(file) = file.filter(|file| file.file != derived) {
                problems.push(format!("{name}: the index names {}, not {derived}", file.file));
            }
        }
    }
    problems
}

/// What is wrong with an exact entry, `given`, for the index's part of its name, `part`, if anything.
fn exact(given: &str, part: Option<&IndexPart>) -> Option<String> {
    let Some(part) = part.filter(|part| part.shape.is_some()) else {
        return Some(format!("its entry is `{given}`, but the index lists no shape for it"));
    };
    let expected = letters(part);
    (given != expected).then(|| format!("its entry is `{given}`, but the index gives `{expected}`"))
}

/// What is wrong with a list entry, `items`, among the lookup's `names`, if anything.
fn other(items: &[Value], names: &BTreeMap<String, Value>) -> Option<String> {
    match items {
        [letter, reason] if letter == "n" => serde_json::from_value::<Reason>(reason.clone())
            .is_err()
            .then(|| format!("it has no shape, for {reason}, which is not a reason NAM-2 gives")),
        [letter, part, rest @ ..] if letter == "r" || letter == "p" => {
            let Some(part) = part.as_str() else {
                return Some(format!("it leads to {part}, which is not a name"));
            };
            if !names.get(part).is_some_and(Value::is_string) {
                return Some(format!("it leads to {part}, which is not drawn as itself"));
            }
            match rest {
                [placement, ..] if !placement.as_array().is_some_and(|numbers| is_placement(numbers)) => {
                    Some(format!("its placement {placement} is not {PLACEMENT} numbers"))
                }
                [_, color] if !color.is_u64() => Some(format!("its color {color} is not a color number")),
                [_, _, _, ..] => Some("it has more than four elements".to_owned()),
                _ => None,
            }
        }
        _ => Some(format!("{} is not an entry LKP-2 gives", Value::from(items))),
    }
}

/// Whether `numbers` are a placement: twelve numbers.
fn is_placement(numbers: &[Value]) -> bool {
    numbers.len() == PLACEMENT && numbers.iter().all(Value::is_number)
}

/// Writes the lookup as JSON on one line, as small as it can be.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(lookup: &Lookup, out: &Path) -> Result<()> {
    let path = out.join(LOOKUP_FILE);
    let mut text = serde_json::to_string(lookup)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
```

```rust edit path=src/package.rs
<<<<<<< find
pub mod colors;
pub mod credits;
pub mod index;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
=======
pub mod colors;
pub mod credits;
pub mod index;
pub mod lookup;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
>>>>>>> replace
```


- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test lookup`
Expected: PASS, 5 tests.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/lookup.rs src/package/lookup.rs src/package.rs
git commit -m "feat(package): build every name's lookup entry and check it"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 2: Package the lookup in a format-2 release, and tell readers how to use it

**Implements:** LKP-1, LKP-4, LKP-5, LKP-6, NAM-4, NAM-5, FMT-1, FMT-2, CHK-10, CHK-11

**Test:** `cargo test --locked --test package --test build --test index --test credits`

**Files:** `tests/package.rs`, `tests/build.rs`, `tests/index.rs`, `tests/credits.rs`, `src/package/index.rs`, `src/package/archive.rs`, `src/package/credits.rs`, `src/main.rs`, `README.md`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: `package::lookup` (Task 1); `tables::names::{read, NAMES_FILE}` (the previous plan).
- Produces: `FORMAT_VERSION` 2; `archive::CONTENTS` with `lookup.json` after `index.json`; the readme's "Opening a design" section; the `package` command writing `lookup.json` and failing, once all is written, with `the lookup lacks a name, leads a name nowhere, or does not agree with the index` after printing each problem; the `build` command counting that failure with the others.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/package.rs
<<<<<<< find
//! PKG-1, PKG-2, PKG-4, OUT-8, RUN-1 and REP-2 from the command line: the package command writes a
//! build's index, color table, change list, credits, readme and license texts, packs them with every
//! part's files into one archive beside its `SHA256SUMS`, marks in the index the grids the grids
//! command found suspect, and gives the same content checksums whatever the thread count.

use std::collections::BTreeSet;
use std::fs::{self, File};
=======
//! PKG-1, PKG-2, PKG-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10 and CHK-11 from the command line: the
//! package command writes a build's index, lookup, color table, change list, credits, readme and
//! license texts, packs them with every part's files into one archive beside its `SHA256SUMS`, marks
//! in the index the grids the grids command found suspect, gives the same content checksums whatever
//! the thread count, and fails, once all is written, when the lookup lacks a name.

use std::collections::BTreeSet;
use std::fs::{self, File};
>>>>>>> replace
<<<<<<< find
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "1.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("out-release");
    let archive = release.join("part-data-1.0.0.zip");
    let sha256 = sha256_file(&archive).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("2 parts; the first release\nout-release/part-data-1.0.0.zip: 15 files, SHA-256 {sha256}\n")
    );
    assert_eq!(
        fs::read_to_string(release.join("SHA256SUMS")).unwrap(),
        format!("{sha256}  part-data-1.0.0.zip\n")
    );
    let mut zip = zip::ZipArchive::new(File::open(&archive).unwrap()).unwrap();
    let names: BTreeSet<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
=======
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("out-release");
    let archive = release.join("part-data-2.0.0.zip");
    let sha256 = sha256_file(&archive).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "2 parts; the first release\n3 names in lookup.json\n\
             out-release/part-data-2.0.0.zip: 16 files, SHA-256 {sha256}\n"
        )
    );
    assert_eq!(
        fs::read_to_string(release.join("SHA256SUMS")).unwrap(),
        format!("{sha256}  part-data-2.0.0.zip\n")
    );
    let mut zip = zip::ZipArchive::new(File::open(&archive).unwrap()).unwrap();
    let names: BTreeSet<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
>>>>>>> replace
<<<<<<< find
        "README.md",
        "CREDITS.md",
        "index.json",
        "colors.json",
        "catalog.json",
        "renames.json",
=======
        "README.md",
        "CREDITS.md",
        "index.json",
        "lookup.json",
        "colors.json",
        "catalog.json",
        "renames.json",
>>>>>>> replace
<<<<<<< find
        "grids/3004.grid",
    ]
    .iter()
    .map(|name| format!("part-data-1.0.0/{name}"))
    .collect();
    assert_eq!(names, expected);
    let mut index = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("part-data-1.0.0/index.json").unwrap(), &mut index).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    assert_eq!(index["format_version"], 1);
    assert_eq!(index["version"], "1.0.0");
    assert_eq!(index["parts"][0]["credits"], json!({ "CC BY 4.0": ["Alice", "Dave"] }));
    assert_eq!(
        index["checks"],
=======
        "grids/3004.grid",
    ]
    .iter()
    .map(|name| format!("part-data-2.0.0/{name}"))
    .collect();
    assert_eq!(names, expected);
    let mut index = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("part-data-2.0.0/index.json").unwrap(), &mut index).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    assert_eq!(index["format_version"], 2);
    assert_eq!(index["version"], "2.0.0");
    assert_eq!(index["parts"][0]["credits"], json!({ "CC BY 4.0": ["Alice", "Dave"] }));
    assert_eq!(
        index["checks"],
>>>>>>> replace
<<<<<<< find
        index["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points" })
    );
    let colors = json(&dir.path().join("out/colors.json"));
    assert_eq!(colors["colors"][0]["name"], "Red");
    let credits = fs::read_to_string(dir.path().join("out/CREDITS.md")).unwrap();
=======
        index["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points" })
    );
    let lookup = json(&dir.path().join("out/lookup.json"));
    assert_eq!(
        lookup,
        json!({ "format_version": 2, "version": "2.0.0",
                "names": { "3003": "scg", "3003old": ["r", "3003"], "3004": "sg" } })
    );
    let colors = json(&dir.path().join("out/colors.json"));
    assert_eq!(colors["colors"][0]["name"], "Red");
    let credits = fs::read_to_string(dir.path().join("out/CREDITS.md")).unwrap();
>>>>>>> replace
<<<<<<< find
            ("grids/3005.grid", "left from an earlier run"),
        ],
    );
    let output = package(dir.path(), "out", "1.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let archive = File::open(dir.path().join("out-release/part-data-1.0.0.zip")).unwrap();
    let zip = zip::ZipArchive::new(archive).unwrap();
    let parts: Vec<String> = zip
        .file_names()
=======
            ("grids/3005.grid", "left from an earlier run"),
        ],
    );
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let archive = File::open(dir.path().join("out-release/part-data-2.0.0.zip")).unwrap();
    let zip = zip::ZipArchive::new(archive).unwrap();
    let parts: Vec<String> = zip
        .file_names()
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        parts,
        [
            "part-data-1.0.0/shapes/3003.glb",
            "part-data-1.0.0/shapes/3004.glb",
            "part-data-1.0.0/connections/3003.json",
            "part-data-1.0.0/grids/3003.grid",
            "part-data-1.0.0/grids/3004.grid",
        ]
    );
}

#[test]
fn lists_what_changed_and_refuses_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    assert!(package(dir.path(), "out", "1.0.0", &[]).status.success());
    fs::copy(dir.path().join("out/index.json"), dir.path().join("previous.json")).unwrap();
    write_files(
        dir.path(),
=======
    assert_eq!(
        parts,
        [
            "part-data-2.0.0/shapes/3003.glb",
            "part-data-2.0.0/shapes/3004.glb",
            "part-data-2.0.0/connections/3003.json",
            "part-data-2.0.0/grids/3003.grid",
            "part-data-2.0.0/grids/3004.grid",
        ]
    );
}

#[test]
fn fails_once_all_is_written_when_the_lookup_lacks_a_name() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    let path = dir.path().join("out/names.json");
    let mut names = json(&path);
    names["names"].as_object_mut().unwrap().remove("3004");
    fs::write(&path, names.to_string()).unwrap();
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "3004: not in the lookup\nerror: the lookup lacks a name, leads a name nowhere, or does not agree \
             with the index\n"
        ),
        "{stderr}"
    );
    assert!(dir.path().join("out-release/part-data-2.0.0.zip").is_file());
}

#[test]
fn lists_what_changed_and_refuses_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    build(dir.path(), "out", "4");
    assert!(package(dir.path(), "out", "2.0.0", &[]).status.success());
    fs::copy(dir.path().join("out/index.json"), dir.path().join("previous.json")).unwrap();
    write_files(
        dir.path(),
>>>>>>> replace
<<<<<<< find
        ],
    );
    build(dir.path(), "next", "4");
    let refused = package(dir.path(), "next", "1.1.0", &["--previous", "previous.json"]);
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("after 1.0.0, whose sources this build keeps, the version must be 1.0.1")
    );
    let output = package(dir.path(), "next", "1.0.1", &["--previous", "previous.json"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .starts_with("3 parts; since 1.0.0: 1 added, 0 removed, 0 renamed, 1 changed, 0 renames dropped\n")
    );
    assert_eq!(
        json(&dir.path().join("next/changes.json")),
        json!({ "previous": "1.0.0", "added": ["3005"], "removed": [], "renamed": [],
                "changed": [ { "name": "3004", "outputs": ["shape", "grid"] } ], "dropped_renames": [] })
    );
}
=======
        ],
    );
    build(dir.path(), "next", "4");
    let refused = package(dir.path(), "next", "2.1.0", &["--previous", "previous.json"]);
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("after 2.0.0, whose sources this build keeps, the version must be 2.0.1")
    );
    let output = package(dir.path(), "next", "2.0.1", &["--previous", "previous.json"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .starts_with("3 parts; since 2.0.0: 1 added, 0 removed, 0 renamed, 1 changed, 0 renames dropped\n")
    );
    assert_eq!(
        json(&dir.path().join("next/changes.json")),
        json!({ "previous": "2.0.0", "added": ["3005"], "removed": [], "renamed": [],
                "changed": [ { "name": "3004", "outputs": ["shape", "grid"] } ], "dropped_renames": [] })
    );
}
>>>>>>> replace
<<<<<<< find
        )],
    );
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "1.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let marks = |file: &str| {
        json(&dir.path().join("out").join(file))["parts"]
=======
        )],
    );
    build(dir.path(), "out", "4");
    let output = package(dir.path(), "out", "2.0.0", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let marks = |file: &str| {
        json(&dir.path().join("out").join(file))["parts"]
>>>>>>> replace
<<<<<<< find
    sources(dir.path());
    let checksums = |out: &str, threads: &str| {
        build(dir.path(), out, threads);
        assert!(package(dir.path(), out, "1.0.0", &[]).status.success());
        json(&dir.path().join(out).join("index.json"))["parts"]
            .as_array()
            .unwrap()
=======
    sources(dir.path());
    let checksums = |out: &str, threads: &str| {
        build(dir.path(), out, threads);
        assert!(package(dir.path(), out, "2.0.0", &[]).status.success());
        json(&dir.path().join(out).join("index.json"))["parts"]
            .as_array()
            .unwrap()
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
//! RUN-1, RUN-2, RUN-3 and CHK-9: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.
=======
//! RUN-1, RUN-2, RUN-3, CHK-9 and LKP-1: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.
>>>>>>> replace
<<<<<<< find
fn builds_a_release_and_its_run_report_from_the_kept_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "1.0.0");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("release");
    for file in ["part-data-1.0.0.zip", "SHA256SUMS", "run-report.json", "review.html"] {
        assert!(release.join(file).is_file(), "{file}");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
=======
fn builds_a_release_and_its_run_report_from_the_kept_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "2.0.0");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("release");
    for file in ["part-data-2.0.0.zip", "SHA256SUMS", "run-report.json", "review.html"] {
        assert!(release.join(file).is_file(), "{file}");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
>>>>>>> replace
<<<<<<< find
        ),
        "{stdout}"
    );
    assert!(stdout.contains("1.0.0: built in "), "{stdout}");
    assert!(stdout.contains("2 parts to review in "), "{stdout}");
    let page = fs::read_to_string(release.join("review.html")).unwrap();
    assert!(page.contains("\"name\":\"3003\""), "{page}");
=======
        ),
        "{stdout}"
    );
    assert!(stdout.contains("2.0.0: built in "), "{stdout}");
    assert!(stdout.contains("2 parts to review in "), "{stdout}");
    let page = fs::read_to_string(release.join("review.html")).unwrap();
    assert!(page.contains("\"name\":\"3003\""), "{page}");
>>>>>>> replace
<<<<<<< find
    let names = json(&dir.path().join("work/build/names.json"));
    assert_eq!(names["names"]["3003"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3003old"]["part"], "3003");
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
    assert_eq!(
        index["checks"]["overlap"]["overlapping"],
=======
    let names = json(&dir.path().join("work/build/names.json"));
    assert_eq!(names["names"]["3003"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3003old"]["part"], "3003");
    let lookup = json(&dir.path().join("work/build/lookup.json"));
    assert_eq!(
        lookup["names"],
        json!({ "3003": "scg", "3003old": ["r", "3003"], "3004": "sg" })
    );
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
    assert_eq!(
        index["checks"]["overlap"]["overlapping"],
>>>>>>> replace
<<<<<<< find
        json!({ "percent": 100.0, "reached": 2, "parts": 2 })
    );
    let report = json(&release.join("run-report.json"));
    assert_eq!(report["version"], "1.0.0");
    assert_eq!(
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 1, "grids": 2 })
=======
        json!({ "percent": 100.0, "reached": 2, "parts": 2 })
    );
    let report = json(&release.join("run-report.json"));
    assert_eq!(report["version"], "2.0.0");
    assert_eq!(
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 1, "grids": 2 })
>>>>>>> replace
<<<<<<< find
            ("references/shapes/3004.json", &reference.to_string()),
        ],
    );
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
=======
            ("references/shapes/3004.json", &reference.to_string()),
        ],
    );
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
>>>>>>> replace
<<<<<<< find
        "{stderr}"
    );
    let release = dir.path().join("release");
    assert!(release.join("part-data-1.0.0.zip").is_file());
    assert_eq!(json(&release.join("run-report.json"))["overlap"]["limit"], 30.0);
}
=======
        "{stderr}"
    );
    let release = dir.path().join("release");
    assert!(release.join("part-data-2.0.0.zip").is_file());
    assert_eq!(json(&release.join("run-report.json"))["overlap"]["limit"], 30.0);
}
>>>>>>> replace
<<<<<<< find
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(dir.path(), &[("sources/model.ldr", "0 Changed\n")]);
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the sources do not match their pins"));
    assert!(!dir.path().join("work").exists());
=======
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(dir.path(), &[("sources/model.ldr", "0 Changed\n")]);
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the sources do not match their pins"));
    assert!(!dir.path().join("work").exists());
>>>>>>> replace
<<<<<<< find
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("viewer.js")).unwrap();
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the review page's viewer is made by `npm run viewer`"));
    assert!(!dir.path().join("work").exists());
=======
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("viewer.js")).unwrap();
    let output = build(dir.path(), "2.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the review page's viewer is made by `npm run viewer`"));
    assert!(!dir.path().join("work").exists());
>>>>>>> replace
<<<<<<< find
fn refuses_before_any_work_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "1.1.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("version 1.1.0: "));
    assert!(!dir.path().join("work").exists());
}
=======
fn refuses_before_any_work_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "2.1.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("version 2.1.0: "));
    assert!(!dir.path().join("work").exists());
}
>>>>>>> replace
```

```rust edit path=tests/index.rs
<<<<<<< find
        written["parts"][1]["credits"],
        json!({ "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] })
    );
    assert_eq!(written["format_version"], 1);
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
    assert_eq!(
        written["checks"],
=======
        written["parts"][1]["credits"],
        json!({ "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] })
    );
    assert_eq!(written["format_version"], 2);
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
    assert_eq!(
        written["checks"],
>>>>>>> replace
<<<<<<< find
    index::write(&index, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(written["format_version"], 1);
    assert_eq!(written["parts"][0]["grid"]["suspect"], false);
    assert_eq!(
        written["parts"][1]["grid"],
=======
    index::write(&index, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(written["format_version"], 2);
    assert_eq!(written["parts"][0]["grid"]["suspect"], false);
    assert_eq!(
        written["parts"][1]["grid"],
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
//! LIC-2, LIC-3 and LIC-4: the credits name each source with its version, link and license and the
//! files each license covers, list every author of every LDraw file used, and carry the trademark
//! statement; the license texts come from the sources; the readme says what is where, how a reader
//! treats fields it does not know, and what a suspect grid is (PKG-2, OUT-8, OUT-9, OUT-10).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
=======
//! LIC-2, LIC-3 and LIC-4: the credits name each source with its version, link and license and the
//! files each license covers, list every author of every LDraw file used, and carry the trademark
//! statement; the license texts come from the sources; the readme says what is where, how a reader
//! treats what it does not know, how it opens a design through the lookup, and what a suspect grid
//! is (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
>>>>>>> replace
<<<<<<< find
    for expected in [
        "The LDraw Parts Library, https://library.ldraw.org, up to update 2026-11.",
        "These licenses cover `shapes/`, `grids/`, `colors.json`,",
        "https://github.com/RolandMelkert/LDCadShadowLibrary, commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of",
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
        "downloaded on 2026-12-15: the",
=======
    for expected in [
        "The LDraw Parts Library, https://library.ldraw.org, up to update 2026-11.",
        "These licenses cover `shapes/`, `grids/`, `colors.json`,",
        "`renames.json`, `lookup.json`, `changes.json` and `index.json`.",
        "https://github.com/RolandMelkert/LDCadShadowLibrary, commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of",
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
        "downloaded on 2026-12-15: the",
>>>>>>> replace
<<<<<<< find
    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    for expected in [
        "# Part data 1.2.3\n",
        "This is format version 1. A reader ignores fields it does not know, in the index and\n\
         in every other JSON file of the release, and refuses only a `format_version` it does not know.",
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
        "## Suspect grids\n",
        "`suspect` is `true` when the grid's solid cubes fill less\nthan 2% of the grid's own box",
=======
    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    for expected in [
        "# Part data 1.2.3\n",
        "This is format version 2. A reader ignores fields it does not know, in the index and\n\
         in every other JSON file of the release, and connection points of types it does not know, and\n\
         refuses only a `format_version` it does not know.",
        "## Opening a design\n\nA reader opening a design file goes through `lookup.json`,",
        "write it in lower case, read `\\` as `/`, and remove a trailing\n`.dat`.",
        "- A string, for a part drawn as itself: `s`, as it has a shape, then `c` if it has connection",
        "- `[\"r\", part]`, for an old name drawn as another part, and `[\"p\", part]`, for a printed part",
        "- `[\"n\", reason]`, for a name with no shape: `sticker`, `flexible-section` (a piece of a bendable",
        "A reader shows as having no shape a name the lookup does not hold, which this release does not know",
        "It takes a part's file paths only from\nthe entry of a name the lookup holds, never by building a path from a name in a design file.",
        "cache them by the release's `version`.",
        "- `lookup.json`: every name a design can use, and what it draws (see above).",
        "each of its files with their checksums, whether its grid is suspect, and\n  why it lacks any.",
        "## Suspect grids\n",
        "`suspect` is `true` when the grid's solid cubes fill less\nthan 2% of the grid's own box",
>>>>>>> replace
```


- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test package --test build --test index --test credits`
Expected: FAIL: the version `2.0.0` is refused (`MAJOR must be the format version, 1`), `lookup.json` is not written, and the readme says format version 1.

- [ ] **Step 3: Write the code**

```rust edit path=src/package/index.rs
<<<<<<< find
use crate::sources::pins::Pins;

/// The format version. It changes only when a reader written for the old one would read the new
/// files wrongly; a reader refuses an index whose format version it does not know (OUT-1).
pub const FORMAT_VERSION: u32 = 1;
/// The index, inside the output folder.
pub const INDEX_FILE: &str = "index.json";
=======
use crate::sources::pins::Pins;

/// The format version. It changes only when a reader written for the old one would read the new
/// files wrongly; a reader refuses an index whose format version it does not know (OUT-1). Format 2
/// adds the lookup, through which a reader opens a design (FMT-1).
pub const FORMAT_VERSION: u32 = 2;
/// The index, inside the output folder.
pub const INDEX_FILE: &str = "index.json";
>>>>>>> replace
```

```rust edit path=src/package/archive.rs
<<<<<<< find
use crate::package::colors::COLORS_FILE;
use crate::package::credits::{CREDITS_FILE, LICENSES_FOLDER, README_FILE};
use crate::package::index::{INDEX_FILE, Index, IndexPart, OutputFile};
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::sources::pins::sha256_file;
=======
use crate::package::colors::COLORS_FILE;
use crate::package::credits::{CREDITS_FILE, LICENSES_FOLDER, README_FILE};
use crate::package::index::{INDEX_FILE, Index, IndexPart, OutputFile};
use crate::package::lookup::LOOKUP_FILE;
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::sources::pins::sha256_file;
>>>>>>> replace
<<<<<<< find
pub const SUMS_FILE: &str = "SHA256SUMS";
/// What the archive holds, from the output folder, in this order: each file, each folder whole, and
/// of the shapes, connections and grids folders only the files the index names.
pub const CONTENTS: [&str; 11] = [
    README_FILE,
    CREDITS_FILE,
    INDEX_FILE,
    COLORS_FILE,
    CATALOG_FILE,
    RENAMES_FILE,
=======
pub const SUMS_FILE: &str = "SHA256SUMS";
/// What the archive holds, from the output folder, in this order: each file, each folder whole, and
/// of the shapes, connections and grids folders only the files the index names.
pub const CONTENTS: [&str; 12] = [
    README_FILE,
    CREDITS_FILE,
    INDEX_FILE,
    LOOKUP_FILE,
    COLORS_FILE,
    CATALOG_FILE,
    RENAMES_FILE,
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
        "- The LDraw Parts Library, https://library.ldraw.org, up to update {}. Each file is under CC BY \
         4.0, CC BY 2.0, or both, as its header says (`licenses/CC-BY-4.0.txt`, \
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `changes.json` and `index.json`. Each part's authors and licenses are in \
         `index.json` and in its shape's copyright field.",
        pins.ldraw.version
    );
    let _ = writeln!(
=======
        "- The LDraw Parts Library, https://library.ldraw.org, up to update {}. Each file is under CC BY \
         4.0, CC BY 2.0, or both, as its header says (`licenses/CC-BY-4.0.txt`, \
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `lookup.json`, `changes.json` and `index.json`. Each part's authors and \
         licenses are in `index.json` and in its shape's copyright field.",
        pins.ldraw.version
    );
    let _ = writeln!(
>>>>>>> replace
<<<<<<< find
}

/// The readme: what is where in the release, which license covers each file and folder, how a reader
/// treats the format version and the fields it does not know, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10).
#[must_use]
pub fn readme(version: Version) -> String {
    format!(
=======
}

/// The readme: what is where in the release, which license covers each file and folder, how a reader
/// treats the format version and what it does not know, how a reader opening a design goes through
/// the lookup, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9,
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2).
#[must_use]
pub fn readme(version: Version) -> String {
    format!(
>>>>>>> replace
<<<<<<< find
LDU is 0.4 mm. Every part's files are named by its LDraw file name without `.dat`, in lower case.

This is format version {FORMAT_VERSION}. A reader ignores fields it does not know, in the index and
in every other JSON file of the release, and refuses only a `format_version` it does not know.

## What is where

- `index.json`: the format version, what the build came from, and every part with its description,
  its authors and licenses, each of its files with their checksums, whether its grid is suspect, and
  why it lacks any.
=======
LDU is 0.4 mm. Every part's files are named by its LDraw file name without `.dat`, in lower case.

This is format version {FORMAT_VERSION}. A reader ignores fields it does not know, in the index and
in every other JSON file of the release, and connection points of types it does not know, and
refuses only a `format_version` it does not know.

## Opening a design

A reader opening a design file goes through `lookup.json`, and needs neither `index.json` nor
`renames.json`, which are for builds, change lists, parts pickers and credits. A part the design file
carries itself is drawn from the design file; only a part reference it does not carry is looked up.
To turn a part reference into a name, write it in lower case, read `\\` as `/`, and remove a trailing
`.dat`. A reference that still holds a `/`, such as `s/3001s01`, is not a part a design can use, and
is not in the lookup.

`lookup.json` holds `format_version`, `version` and `names`, which maps every name a design can use
to one entry:

- A string, for a part drawn as itself: `s`, as it has a shape, then `c` if it has connection
  points, `g` if it has a solid grid, and `-` if a parts picker should not offer it, as for an
  obsolete part. Its files are `shapes/<name>.glb`, and `connections/<name>.json` and
  `grids/<name>.grid` when its entry says it has them.
- `[\"r\", part]`, for an old name drawn as another part, and `[\"p\", part]`, for a printed part
  drawn as its plain part: a stand-in, which a reader shows as one. Either may add where the part
  sits in the name's coordinates, as twelve numbers: its position x, y and z in LDU, then its
  rotation matrix row by row; then the color number the part is fixed in. With a color, the twelve
  numbers are always there. `part` always names a part drawn as itself, so a reader looks up at most
  one more entry.
- `[\"n\", reason]`, for a name with no shape: `sticker`, `flexible-section` (a piece of a bendable
  part), `not-converted` (a helper fragment or another file left out on purpose) or `failed` (its
  build failed).

A reader shows as having no shape a name the lookup does not hold, which this release does not know
(a part the design file should carry, or a typing error), an entry whose first element is a letter
it does not know, and a reason it does not know. It ignores a letter it does not know in a string
entry, and elements after the ones it knows in a list entry. It takes a part's file paths only from
the entry of a name the lookup holds, never by building a path from a name in a design file. The
`file` of a part number in `catalog.json` is looked up the same way. A release's files never change:
cache them by the release's `version`.

## What is where

- `lookup.json`: every name a design can use, and what it draws (see above).
- `index.json`: the format version, what the build came from, and every part with its description,
  its authors and licenses, each of its files with their checksums, whether its grid is suspect, and
  why it lacks any.
>>>>>>> replace
<<<<<<< find

## Licenses

- `shapes/`, `grids/`, `colors.json`, `renames.json`, `changes.json` and `index.json`: CC BY 4.0, or
  CC BY 2.0, or both, as the LDraw files they come from are; `index.json` gives each part's.
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is.
- `catalog.json`: data sourced from Rebrickable, under its terms.
"
=======

## Licenses

- `shapes/`, `grids/`, `colors.json`, `renames.json`, `lookup.json`, `changes.json` and
  `index.json`: CC BY 4.0, or CC BY 2.0, or both, as the LDraw files they come from are;
  `index.json` gives each part's.
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is.
- `catalog.json`: data sourced from Rebrickable, under its terms.
"
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::version::{self, Version};
use brick_part_data::package::{archive as release, changes, colors, credits, index};
use brick_part_data::references::check as references_check;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
=======
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::version::{self, Version};
use brick_part_data::package::{archive as release, changes, colors, credits, index, lookup};
use brick_part_data::references::check as references_check;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
>>>>>>> replace
<<<<<<< find
        #[arg(long)]
        out: PathBuf,
    },
    /// Package a build as a release: write its index, color table, change list, credits, readme and
    /// license texts into the build's folder, then the archive and its `SHA256SUMS`.
    Package {
        /// The folder the shapes, connections, grids and tables commands wrote into.
        #[arg(long)]
=======
        #[arg(long)]
        out: PathBuf,
    },
    /// Package a build as a release: write its index, lookup, color table, change list, credits,
    /// readme and license texts into the build's folder, then the archive and its `SHA256SUMS`. Fails,
    /// once all is written, when the lookup lacks a name a design can use, holds an entry that leads
    /// nowhere, or does not agree with the index.
    Package {
        /// The folder the shapes, connections, grids and tables commands wrote into.
        #[arg(long)]
>>>>>>> replace
<<<<<<< find
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report and the review page beside it.
    /// Fails, once all is written, when a part differs from a reference that is not stale, a
    /// placement is wrong, or the share of overlapping pairs is above the committed limit.
    Build(BuildArgs),
}
=======
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report and the review page beside it.
    /// Fails, once all is written, when a part differs from a reference that is not stale, a
    /// placement is wrong, the share of overlapping pairs is above the committed limit, or the lookup
    /// lacks a name, leads one nowhere, or does not agree with the index.
    Build(BuildArgs),
}
>>>>>>> replace
<<<<<<< find
            version,
            previous,
            out,
        } => package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out),
        Command::References(command) => references(command),
        Command::Overlap {
            build,
=======
            version,
            previous,
            out,
        } => {
            if !package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out)?.is_empty() {
                bail!("{UNREACHED}");
            }
            Ok(())
        }
        Command::References(command) => references(command),
        Command::Overlap {
            build,
>>>>>>> replace
<<<<<<< find
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
/// Why the build fails when the reference checks do (RUN-2).
const DIFFERS: &str = "a part differs from its reference, or a placement is wrong";

fn build_release(args: &BuildArgs) -> Result<()> {
    let started = Instant::now();
=======
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
/// Why the build fails when the reference checks do (RUN-2).
const DIFFERS: &str = "a part differs from its reference, or a placement is wrong";
/// Why the build fails when the lookup's check does (CHK-10, CHK-11).
const UNREACHED: &str = "the lookup lacks a name, leads a name nowhere, or does not agree with the index";

fn build_release(args: &BuildArgs) -> Result<()> {
    let started = Instant::now();
>>>>>>> replace
<<<<<<< find
    names_table(&files, &table.renames, &shape_list, &build)?;
    let references = references_check(&build, &ldraw, &shadow, &args.references)?;
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    package(
        &build,
        &ldraw,
        &shadow,
=======
    names_table(&files, &table.renames, &shape_list, &build)?;
    let references = references_check(&build, &ldraw, &shadow, &args.references)?;
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    let unreached = package(
        &build,
        &ldraw,
        &shadow,
>>>>>>> replace
<<<<<<< find
        args.out.join(run_report::REPORT_FILE).display()
    );
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [(references.fails(), DIFFERS), (overlap.fails(), ABOVE_LIMIT)]
        .into_iter()
        .filter_map(|(fails, why)| fails.then_some(why))
        .collect();
    if !failures.is_empty() {
        bail!("the build fails: {}", failures.join("; "));
    }
=======
        args.out.join(run_report::REPORT_FILE).display()
    );
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [
        (references.fails(), DIFFERS),
        (overlap.fails(), ABOVE_LIMIT),
        (!unreached.is_empty(), UNREACHED),
    ]
    .into_iter()
    .filter_map(|(fails, why)| fails.then_some(why))
    .collect();
    if !failures.is_empty() {
        bail!("the build fails: {}", failures.join("; "));
    }
>>>>>>> replace
<<<<<<< find
    Ok(report)
}

fn package(
    build: &Path,
    ldraw: &Path,
=======
    Ok(report)
}

/// Packages the build in `build` and returns each problem the lookup's check found (CHK-10, CHK-11),
/// once the archive is written.
fn package(
    build: &Path,
    ldraw: &Path,
>>>>>>> replace
<<<<<<< find
    version: &str,
    previous: Option<&Path>,
    out: &Path,
) -> Result<()> {
    let pins = pins::read_pins(pins_file)?;
    let previous = previous.map(index::read_previous).transpose()?;
    let version = release_version(version, &pins, previous.as_ref())?;
=======
    version: &str,
    previous: Option<&Path>,
    out: &Path,
) -> Result<Vec<String>> {
    let pins = pins::read_pins(pins_file)?;
    let previous = previous.map(index::read_previous).transpose()?;
    let version = release_version(version, &pins, previous.as_ref())?;
>>>>>>> replace
<<<<<<< find
    let renames = renames::read(&build.join(renames::RENAMES_FILE))?;
    let dropped = changes::read_dropped(&build.join(renames::REPORT_FILE))?;
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped);
    let authors = credits::authors(&index, &Library::open(ldraw)?, &renames, ldraw)?;
    index::write(&index, build)?;
    colors::write(&colors::read(ldraw)?, build)?;
    changes::write(&changes, build)?;
    credits::write_licenses(ldraw, shadow, build)?;
=======
    let renames = renames::read(&build.join(renames::RENAMES_FILE))?;
    let dropped = changes::read_dropped(&build.join(renames::REPORT_FILE))?;
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped);
    let library = Library::open(ldraw)?;
    let authors = credits::authors(&index, &library, &renames, ldraw)?;
    let lookup = lookup::build(&names::read(&build.join(names::NAMES_FILE))?, &index, version);
    let unreached = lookup::check(&lookup, &lookup::names(&library, &renames), &index);
    index::write(&index, build)?;
    lookup::write(&lookup, build)?;
    colors::write(&colors::read(ldraw)?, build)?;
    changes::write(&changes, build)?;
    credits::write_licenses(ldraw, shadow, build)?;
>>>>>>> replace
<<<<<<< find
        ),
        None => println!("{} parts; the first release", index.parts.len()),
    }
    println!(
        "{}: {} files, SHA-256 {}",
        archive.path.display(),
        archive.files,
        archive.sha256
    );
    Ok(())
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
=======
        ),
        None => println!("{} parts; the first release", index.parts.len()),
    }
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
    println!(
        "{}: {} files, SHA-256 {}",
        archive.path.display(),
        archive.files,
        archive.sha256
    );
    for problem in &unreached {
        eprintln!("{problem}");
    }
    Ok(unreached)
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason. `<folder>/names.json` says where every name a design can use ends:
at a part drawn as itself, at a part drawn in its place as a rename or as the plain part of a
print, with how it is placed and colored, or at no shape, with why.

From the folder those four commands and the `overlap` command below wrote into, the unpacked LDraw
library and Shadow Library, the pins file, and the release's version:

```sh
cargo run --release -- package --build <folder> --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --version 1.0.0 --out <release>
```

It writes the index, the color table, the change list, the credits, a readme and the license texts
into `<folder>`, then packs them with every part's files into `<release>/part-data-1.0.0.zip`, beside
a `SHA256SUMS` that lists its checksum. The index gives every part's files with their checksums,
whether its grid is suspect, its authors and licenses, and why it lacks any output; it also records
the converter's commit, the Rust toolchain and the pins it was built from, and the check results the
next release compares against:
the overlap check's share and pairs, and the share of Rebrickable's part numbers that reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is the index's
format version, MINOR goes up when the sources change, and PATCH when only the converter does. Given
the previous release's index with `--previous`, the command checks the version follows it and lists
the parts added, removed, renamed and changed since; the first release is `1.0.0`.

From the folder the `shapes`, `connections` and `grids` commands wrote into, and the unpacked LDraw
library and Shadow Library:
=======
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason. `<folder>/names.json` says where every name a design can use ends:
at a part drawn as itself, at a part drawn in its place as a rename or as the plain part of a
print, with how it is placed and colored, or at no shape, with why. The `package` command below
turns it into the release's `lookup.json`, which is what a program opening a design reads: the
renames table and the index are for builds, change lists, parts pickers and credits. The archive's
readme says how a reader goes through the lookup.

From the folder those four commands and the `overlap` command below wrote into, the unpacked LDraw
library and Shadow Library, the pins file, and the release's version:

```sh
cargo run --release -- package --build <folder> --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --version 2.0.0 --out <release>
```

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
`<format>.0.0`, and this format's is `2.0.0`.

From the folder the `shapes`, `connections` and `grids` commands wrote into, and the unpacked LDraw
library and Shadow Library:
>>>>>>> replace
<<<<<<< find
```sh
npm ci
npm run viewer
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 \
  --work <empty folder> --out <release>
```
=======
```sh
npm ci
npm run viewer
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 2.0.0 \
  --work <empty folder> --out <release>
```
>>>>>>> replace
<<<<<<< find
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, or the
share of overlapping pairs is above the limit.

A release is built on GitHub by the **Build a release** workflow, started by hand with the release's
version as its only input. It fetches the sources release the pins name and the latest published
=======
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, the
share of overlapping pairs is above the limit, or the lookup's check fails.

A release is built on GitHub by the **Build a release** workflow, started by hand with the release's
version as its only input. It fetches the sources release the pins name and the latest published
>>>>>>> replace
````

```markdown edit path=CONTRIBUTING.md
<<<<<<< find

A data release is built by the **Build a release** workflow, started by hand from the Actions tab on the
default branch with the release's version, `MAJOR.MINOR.PATCH`, as its only input. MAJOR is the index's format
version; MINOR goes up when the pins change, and PATCH when only the converter does; the first release is
`1.0.0`. The workflow refuses a version that already has a release or does not follow the latest published
release, and makes nothing while a draft data release is waiting. One build runs at a time; one more may
wait, and starting a third replaces the one waiting.
=======

A data release is built by the **Build a release** workflow, started by hand from the Actions tab on the
default branch with the release's version, `MAJOR.MINOR.PATCH`, as its only input. MAJOR is the index's format
version; MINOR goes up when the pins change, and PATCH when only the converter does; the first release of a
format version is `<format>.0.0`, and this format's is `2.0.0`. The workflow refuses a version that already has a release or does not follow the latest published
release, and makes nothing while a draft data release is waiting. One build runs at a time; one more may
wait, and starting a third replaces the one waiting.
>>>>>>> replace
```


- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test package --test build --test index --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS: no other test runs the `package` or `build` command or reads the format version.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/package.rs tests/build.rs tests/index.rs tests/credits.rs src/package/index.rs \
  src/package/archive.rs src/package/credits.rs src/main.rs README.md CONTRIBUTING.md
git commit -m "feat(package): pack the lookup in format 2 and say how to read it"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 3: Report the lookup's size, the archive's growth and the newly converted parts

**Implements:** CHK-14

**Test:** `cargo test --locked --test run_report --test build --test workflows`

**Files:** `tests/run_report.rs`, `tests/build.rs`, `tests/workflows.rs`, `Cargo.toml`, `Cargo.lock`, `src/checks/report.rs`, `src/main.rs`, `.github/workflows/build.yml`, `README.md`

**Interfaces:**
- Consumes: `lookup.json` in the build folder (Task 2); `archive::file_name`; `tables::names::Item`; the shapes list's `converted_by` and the connections list's `connections`.
- Produces: `checks::report::{Growth, Sizes, NewParts, Before}`; `report::before(&Path, &str) -> Result<Before>`; `report::build(&Path, Option<&Previous>, Run, &Path, Before) -> Result<RunReport>`, the archive's path and what the release before measured added; `RunReport.growth`; the `build` command's `--previous-assets <folder>` (requires `--previous`) and its line `lookup.json: <raw> bytes, <gzip> with gzip, <brotli> with brotli`; the `brotli` dependency.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3: the run report gives the sources, the counts, every failed part, what each check found
//! against the release before, the largest files, and how the run went.

use std::path::Path;

use brick_part_data::checks::overlap::{self, Overlap, Report};
use brick_part_data::checks::report::{self, Failed, Largest, OffPoint, Run, peak_memory, processor};
use brick_part_data::package::index::Previous;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
=======
//! RUN-3 and CHK-14: the run report gives the sources, the counts, every failed part, what each check
//! found against the release before, the largest files, how much the release grew, and how the run
//! went.

use std::path::{Path, PathBuf};

use brick_part_data::checks::overlap::{self, Overlap, Report};
use brick_part_data::checks::report::{
    self, Before, Failed, Largest, NewParts, OffPoint, Run, Sizes, peak_memory, processor,
};
use brick_part_data::package::index::Previous;
use brick_part_data::tables::names::Item;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
>>>>>>> replace
<<<<<<< find
    }
}

/// A build of three parts: 3001 with every output, 3002 too big for a grid and given no connection
/// points, 3003 whose shape failed; with what every step and check wrote.
fn build(dir: &Path) {
    let index = json!({ "format_version": 1, "version": "1.1.0", "sources": pins(), "parts": [
        { "name": "3001", "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
=======
    }
}

/// The archive the build in `dir` wrote.
fn archive(dir: &Path) -> PathBuf {
    dir.join("release/part-data-1.1.0.zip")
}

/// A build of three parts: 3001, printed and converted as its own shape, with every output; 3002 too
/// big for a grid and given no connection points; 3003, obsolete, whose shape failed; with what every
/// step and check wrote, its lookup and its archive.
fn build(dir: &Path) {
    let index = json!({ "format_version": 1, "version": "1.1.0", "sources": pins(), "parts": [
        { "name": "3001", "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
>>>>>>> replace
<<<<<<< find
                                       "grid": "a reference loop" } },
    ] });
    let shapes = json!({ "parts": [
        { "name": "3001", "shape": { "step": 0.015_625, "zero_area": 2, "duplicates": 1 } },
        { "name": "3002", "shape": { "step": 0.031_25, "zero_area": 0, "duplicates": 3 } },
        { "name": "3003", "missing": "a reference loop" },
    ] });
    let grids = json!({ "parts": [
        { "name": "3001", "grid": { "suspect": true } }, { "name": "3002" }, { "name": "3003" },
=======
                                       "grid": "a reference loop" } },
    ] });
    let shapes = json!({ "parts": [
        { "name": "3001", "converted_by": "printed_only",
          "shape": { "step": 0.015_625, "zero_area": 2, "duplicates": 1 } },
        { "name": "3002", "shape": { "step": 0.031_25, "zero_area": 0, "duplicates": 3 } },
        { "name": "3003", "converted_by": "obsolete", "missing": "a reference loop" },
    ] });
    let grids = json!({ "parts": [
        { "name": "3001", "grid": { "suspect": true } }, { "name": "3002" }, { "name": "3003" },
>>>>>>> replace
<<<<<<< find
            ("shapes/3002.glb", "12345678901234567890"),
            ("connections/3001.json", "{}"),
            ("grids/3001.grid", "12345"),
        ],
    );
    let report = Report {
=======
            ("shapes/3002.glb", "12345678901234567890"),
            ("connections/3001.json", "{}"),
            ("grids/3001.grid", "12345"),
            ("lookup.json", &"{\"names\":{\"3001\":\"scg\"}}".repeat(10)),
            ("release/part-data-1.1.0.zip", "1234567"),
        ],
    );
    let report = Report {
>>>>>>> replace
<<<<<<< find
fn reports_the_counts_and_every_failed_part() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), Some(&previous()), run()).unwrap();
    assert_eq!(report.version, "1.1.0");
    assert_eq!(report.previous.as_deref(), Some("1.0.0"));
    assert_eq!(report.sources.release, "sources-2026-12-15-1");
=======
fn reports_the_counts_and_every_failed_part() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.version, "1.1.0");
    assert_eq!(report.previous.as_deref(), Some("1.0.0"));
    assert_eq!(report.sources.release, "sources-2026-12-15-1");
>>>>>>> replace
<<<<<<< find
fn reports_what_each_check_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), Some(&previous()), run()).unwrap();
    assert_eq!(report.suspect_grids, ["3001"]);
    assert_eq!(report.coarser_steps, [("3002".to_owned(), 0.031_25)].into());
    assert_eq!(
=======
fn reports_what_each_check_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.suspect_grids, ["3001"]);
    assert_eq!(report.coarser_steps, [("3002".to_owned(), 0.031_25)].into());
    assert_eq!(
>>>>>>> replace
<<<<<<< find
fn sets_the_coverage_and_the_overlaps_against_the_release_before() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), Some(&previous()), run()).unwrap();
    assert_eq!(report.coverage.coverage.percent, 50.0);
    assert_eq!(report.coverage.previous_percent, Some(40.0));
    assert_eq!(report.overlap.report.percent, 50.0);
    assert_eq!(report.overlap.previous_percent, Some(25.0));
    assert_eq!(report.overlap.new, [overlap("10030-1.mpd", "3001", "3002")]);
    let first = report::build(dir.path(), None, run()).unwrap();
    assert_eq!(first.previous, None);
    assert_eq!(first.coverage.previous_percent, None);
    assert!(
=======
fn sets_the_coverage_and_the_overlaps_against_the_release_before() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(
        dir.path(),
        Some(&previous()),
        run(),
        &archive(dir.path()),
        Before::default(),
    )
    .unwrap();
    assert_eq!(report.coverage.coverage.percent, 50.0);
    assert_eq!(report.coverage.previous_percent, Some(40.0));
    assert_eq!(report.overlap.report.percent, 50.0);
    assert_eq!(report.overlap.previous_percent, Some(25.0));
    assert_eq!(report.overlap.new, [overlap("10030-1.mpd", "3001", "3002")]);
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.previous, None);
    assert_eq!(first.coverage.previous_percent, None);
    assert!(
>>>>>>> replace
<<<<<<< find
fn lists_the_largest_files_and_how_the_run_went() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run()).unwrap();
    let largest = |file: &str, bytes: u64| Largest {
        file: file.to_owned(),
        bytes,
=======
fn lists_the_largest_files_and_how_the_run_went() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    let largest = |file: &str, bytes: u64| Largest {
        file: file.to_owned(),
        bytes,
>>>>>>> replace
<<<<<<< find
    assert_eq!(written["references"]["shapes"][1]["stale"], json!(["stud.dat"]));
}

#[test]
fn refuses_a_build_a_step_has_not_written_into() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    std::fs::remove_file(dir.path().join("references.json")).unwrap();
    let error = format!("{:#}", report::build(dir.path(), None, run()).unwrap_err());
    assert!(error.contains("references.json"), "{error}");
}
=======
    assert_eq!(written["references"]["shapes"][1]["stale"], json!(["stud.dat"]));
}

#[test]
fn sets_the_lookup_the_archive_and_the_new_parts_against_the_release_before() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(
        dir.path(),
        &[
            ("before/part-data-1.0.0.zip", "12345"),
            ("before/run-report.json", r#"{ "run": { "seconds": 30.5 } }"#),
        ],
    );
    let before = report::before(&dir.path().join("before"), "1.0.0").unwrap();
    assert_eq!(
        before,
        Before {
            archive_bytes: Some(5),
            seconds: Some(30.5)
        }
    );
    let report = report::build(dir.path(), Some(&previous()), run(), &archive(dir.path()), before).unwrap();
    let growth = &report.growth;
    let Sizes { raw, gzip, brotli } = growth.lookup;
    assert_eq!(raw, 240);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    assert_eq!(growth.archive_bytes, 7);
    assert_eq!(growth.previous_archive_bytes, Some(5));
    assert_eq!(growth.previous_seconds, Some(30.5));
    assert_eq!(
        growth.new_parts,
        [
            (
                Item::Obsolete,
                NewParts {
                    parts: 1,
                    with_connections: 0
                }
            ),
            (
                Item::PrintedOnly,
                NewParts {
                    parts: 1,
                    with_connections: 1
                }
            ),
        ]
        .into()
    );
    assert_eq!(growth.printed_only, ["3001"]);
    report::write(&report, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("run-report.json")).unwrap()).unwrap();
    assert_eq!(
        written["growth"]["new_parts"],
        json!({ "obsolete": { "parts": 1, "with_connections": 0 },
                "printed_only": { "parts": 1, "with_connections": 1 } })
    );
    let first = report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap();
    assert_eq!(first.growth.previous_archive_bytes, None);
    assert_eq!(first.growth.previous_seconds, None);
    let error = format!("{:#}", report::before(&dir.path().join("before"), "1.0.1").unwrap_err());
    assert!(error.contains("part-data-1.0.1.zip"), "{error}");
}

#[test]
fn refuses_a_build_a_step_has_not_written_into() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    std::fs::remove_file(dir.path().join("references.json")).unwrap();
    let error = format!(
        "{:#}",
        report::build(dir.path(), None, run(), &archive(dir.path()), Before::default()).unwrap_err()
    );
    assert!(error.contains("references.json"), "{error}");
}
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
//! RUN-1, RUN-2, RUN-3, CHK-9 and LKP-1: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.
=======
//! RUN-1, RUN-2, RUN-3, CHK-9, CHK-14 and LKP-1: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.
>>>>>>> replace
<<<<<<< find
    assert_eq!(report["failed"], json!([]));
    assert_eq!(report["overlap"]["percent"], index["checks"]["overlap"]["percent"]);
    assert_eq!(report["run"]["threads"], 2);
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
}
=======
    assert_eq!(report["failed"], json!([]));
    assert_eq!(report["overlap"]["percent"], index["checks"]["overlap"]["percent"]);
    assert_eq!(report["run"]["threads"], 2);
    let zip = fs::metadata(release.join("part-data-2.0.0.zip")).unwrap().len();
    assert_eq!(report["growth"]["archive_bytes"], zip);
    let lookup = fs::metadata(dir.path().join("work/build/lookup.json")).unwrap().len();
    assert_eq!(report["growth"]["lookup"]["raw"], lookup);
    assert_eq!(report["growth"]["previous_archive_bytes"], Value::Null);
    assert!(stdout.contains(&format!("lookup.json: {lookup} bytes, ")), "{stdout}");
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
}
>>>>>>> replace
```

```rust edit path=tests/workflows.rs
<<<<<<< find
//! RUN-4 to RUN-7 and SRC-7: every workflow grants nothing by default, each job names its permissions,
//! only the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
//! A build is started by hand with the version alone, one at a time, on a standard hosted runner, and
//! its draft release is made only after it, with every asset.

use std::fs;
use std::path::Path;
=======
//! RUN-4 to RUN-7 and SRC-7: every workflow grants nothing by default, each job names its permissions,
//! only the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
//! A build is started by hand with the version alone, one at a time, on a standard hosted runner, is
//! given the release before's archive and run report (CHK-14), and its draft release is made only
//! after it, with every asset.

use std::fs;
use std::path::Path;
>>>>>>> replace
<<<<<<< find
    }
}

#[test]
fn every_workflow_grants_nothing_by_default() {
    for (name, workflow) in workflows() {
=======
    }
}

#[test]
fn the_build_is_given_the_release_before_with_its_run_report() {
    let build = workflow("build.yml");
    let commands: String = build["jobs"]["build"]["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect();
    assert!(
        commands.contains("--pattern run-report.json --dir previous"),
        "{commands}"
    );
    assert!(commands.contains("--previous-assets previous"), "{commands}");
}

#[test]
fn every_workflow_grants_nothing_by_default() {
    for (name, workflow) in workflows() {
>>>>>>> replace
```


- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --locked --test run_report --test build --test workflows`
Expected: FAIL: `report::build` takes three arguments and `report::{before, Before, NewParts, Sizes}` do not exist.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
# Decompresses Rebrickable's files, which come gzip-compressed (spec TBL-1). The backend is the one the
# zip crate already builds flate2 with.
flate2 = { version = "=1.1.11", default-features = false, features = ["zlib-rs"] }
# Describes the pins file's fields, so they can be read and written.
serde = { version = "=1.0.230", features = ["derive"] }
# Reads and writes the pins file, which is JSON.
=======
# Decompresses Rebrickable's files, which come gzip-compressed (spec TBL-1). The backend is the one the
# zip crate already builds flate2 with.
flate2 = { version = "=1.1.11", default-features = false, features = ["zlib-rs"] }
# Measures the lookup's size compressed with brotli, as a web server can send it, for the run report
# (spec CHK-14).
brotli = "=9.1.6"
# Describes the pins file's fields, so they can be read and written.
serde = { version = "=1.0.230", features = ["derive"] }
# Reads and writes the pins file, which is JSON.
>>>>>>> replace
```

<!-- cspell:disable -->
```toml edit path=Cargo.lock
<<<<<<< find
# It is not intended for manual editing.
version = 4

[[package]]
name = "anstream"
version = "1.0.1"
=======
# It is not intended for manual editing.
version = 4

[[package]]
name = "alloc-no-stdlib"
version = "3.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c2fb6cfd47bf496ff64095c20eaba0c201404ee38714d4142fcfa1dc334fcc7a"

[[package]]
name = "alloc-stdlib"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0b5c1865780388bfa186411ab5f247819487fc4864c6e9c3106611fa347586e1"
dependencies = [
 "alloc-no-stdlib",
]

[[package]]
name = "anstream"
version = "1.0.1"
>>>>>>> replace
<<<<<<< find
version = "0.1.0"
dependencies = [
 "anyhow",
 "clap",
 "csv",
 "flate2",
=======
version = "0.1.0"
dependencies = [
 "anyhow",
 "brotli",
 "clap",
 "csv",
 "flate2",
>>>>>>> replace
<<<<<<< find
 "zip",
]

[[package]]
name = "bumpalo"
version = "3.20.4"
=======
 "zip",
]

[[package]]
name = "brotli"
version = "9.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3f0a0059e8bade81e72d4f7f1c4a13f23b8463f325e2c847b0eb144fd795d8d2"
dependencies = [
 "alloc-no-stdlib",
 "alloc-stdlib",
 "brotli-decompressor",
]

[[package]]
name = "brotli-decompressor"
version = "6.4.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "968e28b51837a735d00f25c8d10cca6ab376cec4813a65bb8eab1bbce97502c2"
dependencies = [
 "alloc-no-stdlib",
 "alloc-stdlib",
]

[[package]]
name = "bumpalo"
version = "3.20.4"
>>>>>>> replace
```
<!-- cspell:enable -->

```rust edit path=src/checks/report.rs
<<<<<<< find
//! The run report: what a build made and what failed, what its checks found, set against the release
//! before, and how the run went (RUN-3). It is attached to the release beside the archive, not packed
//! in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::overlap::{self, Overlap};
use crate::checks::results::{self, Coverage};
use crate::connections::convert::{self as connections, NO_POINTS};
use crate::grids::convert as grids;
use crate::package::changes::CHANGES_FILE;
use crate::package::index::{INDEX_FILE, Previous};
use crate::references::check::{self as references, REPORT_FILE as REFERENCES_FILE};
use crate::shapes::convert as shapes;
use crate::sources::pins::Pins;
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::renames;

/// The run report, inside the folder the archive is written into.
=======
//! The run report: what a build made and what failed, what its checks found, set against the release
//! before, how much the release grew, and how the run went (RUN-3, CHK-14). It is attached to the
//! release beside the archive, not packed in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};

use crate::checks::overlap::{self, Overlap};
use crate::checks::results::{self, Coverage};
use crate::connections::convert::{self as connections, NO_POINTS};
use crate::grids::convert as grids;
use crate::package::archive::file_name;
use crate::package::changes::CHANGES_FILE;
use crate::package::index::{INDEX_FILE, Previous};
use crate::package::lookup::LOOKUP_FILE;
use crate::package::version::Version;
use crate::references::check::{self as references, REPORT_FILE as REFERENCES_FILE};
use crate::shapes::convert as shapes;
use crate::sources::pins::Pins;
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::names::Item;
use crate::tables::renames;

/// The run report, inside the folder the archive is written into.
>>>>>>> replace
<<<<<<< find
const LARGEST: usize = 10;
/// The finest step between a shape's stored positions, in LDU: a shape with a coarser one is listed.
const FINEST_STEP: f64 = 1.0 / 64.0;

/// The run report.
#[derive(Clone, Debug, PartialEq, Serialize)]
=======
const LARGEST: usize = 10;
/// The finest step between a shape's stored positions, in LDU: a shape with a coarser one is listed.
const FINEST_STEP: f64 = 1.0 / 64.0;
/// The brotli quality the lookup is measured at: the highest, as a server compressing a file once
/// ahead of time uses.
const BROTLI_QUALITY: u32 = 11;
/// The brotli window, as a base-2 logarithm of bytes: the largest the format's usual mode allows.
const BROTLI_WINDOW: u32 = 22;
/// The buffer brotli compresses through, in bytes.
const BROTLI_BUFFER: usize = 4096;

/// The run report.
#[derive(Clone, Debug, PartialEq, Serialize)]
>>>>>>> replace
<<<<<<< find
    pub overlap: OverlapAgainst,
    /// The largest of the parts' files.
    pub largest: Vec<Largest>,
    /// How the run went.
    pub run: Run,
}

/// The version of each source, from the pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sources {
=======
    pub overlap: OverlapAgainst,
    /// The largest of the parts' files.
    pub largest: Vec<Largest>,
    /// How much the release grew (CHK-14).
    pub growth: Growth,
    /// How the run went.
    pub run: Run,
}

/// How much the release grew: the lookup's size, the archive's size and the wall time against the
/// release before's, how many parts KND-1 newly converts and how many of those have connection
/// points, and which printed parts are converted as their own shape (CHK-14).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Growth {
    /// The lookup's size.
    pub lookup: Sizes,
    /// The archive's size, in bytes.
    pub archive_bytes: u64,
    /// The release before's archive's size, in bytes, when its files were given.
    pub previous_archive_bytes: Option<u64>,
    /// The release before's wall time, in seconds, when its run report was given and says it.
    pub previous_seconds: Option<f64>,
    /// The parts converted by each of KND-1's items, a part two items convert counted under the
    /// first.
    pub new_parts: BTreeMap<Item, NewParts>,
    /// The printed parts converted as their own shape (KND-1 item 3), by name.
    pub printed_only: Vec<String>,
}

/// A file's size, in bytes: as it is, with gzip at its best, and with brotli at its best.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Sizes {
    /// As it is.
    pub raw: u64,
    /// With gzip.
    pub gzip: u64,
    /// With brotli.
    pub brotli: u64,
}

/// How many parts one of KND-1's items converts, and how many of them have connection points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NewParts {
    /// The parts it converts.
    pub parts: usize,
    /// Those with connection points.
    pub with_connections: usize,
}

/// What the release before measured: its archive's size and its wall time (CHK-14).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Before {
    /// Its archive's size, in bytes.
    pub archive_bytes: Option<u64>,
    /// Its wall time, in seconds.
    pub seconds: Option<f64>,
}

/// What the release before measured, from the folder its downloaded files are in, `assets`: the size
/// of its archive, named for its version `version`, and the wall time its run report gives, if it
/// gives one.
///
/// # Errors
///
/// Fails when the version is not one, or the archive or the run report cannot be read.
pub fn before(assets: &Path, version: &str) -> Result<Before> {
    let archive = assets.join(file_name(Version::parse(version)?));
    let bytes = fs::metadata(&archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
    let report: serde_json::Value = read(&assets.join(REPORT_FILE))?;
    Ok(Before {
        archive_bytes: Some(bytes),
        seconds: report["run"]["seconds"].as_f64(),
    })
}

/// The size of `bytes` as they are, with gzip and with brotli.
fn sizes(bytes: &[u8]) -> Result<Sizes> {
    let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
    gzip.write_all(bytes)?;
    let gzip = gzip.finish()?;
    let mut brotli = brotli::CompressorWriter::new(Vec::new(), BROTLI_BUFFER, BROTLI_QUALITY, BROTLI_WINDOW);
    brotli.write_all(bytes)?;
    let brotli = brotli.into_inner();
    Ok(Sizes {
        raw: u64::try_from(bytes.len())?,
        gzip: u64::try_from(gzip.len())?,
        brotli: u64::try_from(brotli.len())?,
    })
}

/// The version of each source, from the pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sources {
>>>>>>> replace
<<<<<<< find
    file: String,
}

/// The run report of the build in `build`, from what each of its steps wrote there, set against the
/// index of the release before, `previous`.
///
/// # Errors
///
/// Fails when a file a step writes is missing or does not read.
pub fn build(build: &Path, previous: Option<&Previous>, run: Run) -> Result<RunReport> {
    let index: IndexView = read(&build.join(INDEX_FILE))?;
    let sources = index.sources;
    let references: references::Report = read(&build.join(REFERENCES_FILE))?;
=======
    file: String,
}

/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
/// wrote at `archive`, set against the index of the release before, `previous`, and what that release
/// measured, `before`.
///
/// # Errors
///
/// Fails when a file a step writes, or the archive, is missing or does not read.
pub fn build(build: &Path, previous: Option<&Previous>, run: Run, archive: &Path, before: Before) -> Result<RunReport> {
    let index: IndexView = read(&build.join(INDEX_FILE))?;
    let sources = index.sources;
    let references: references::Report = read(&build.join(REFERENCES_FILE))?;
>>>>>>> replace
<<<<<<< find
    let overlap = overlap::read(build)?;
    let tables: serde_json::Value = read(&build.join(renames::REPORT_FILE))?;
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let mut report = RunReport {
        version: index.version,
        previous: previous.map(|previous| previous.version.clone()),
=======
    let overlap = overlap::read(build)?;
    let tables: serde_json::Value = read(&build.join(renames::REPORT_FILE))?;
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let lookup = build.join(LOOKUP_FILE);
    let lookup = sizes(&fs::read(&lookup).with_context(|| format!("reading {}", lookup.display()))?)?;
    let archive_bytes = fs::metadata(archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
    let mut report = RunReport {
        version: index.version,
        previous: previous.map(|previous| previous.version.clone()),
>>>>>>> replace
<<<<<<< find
            report: overlap,
        },
        largest: Vec::new(),
        run,
    };
    let files = count_parts(index.parts, &mut report);
=======
            report: overlap,
        },
        largest: Vec::new(),
        growth: Growth {
            lookup,
            archive_bytes,
            previous_archive_bytes: before.archive_bytes,
            previous_seconds: before.seconds,
            ..Growth::default()
        },
        run,
    };
    let files = count_parts(index.parts, &mut report);
>>>>>>> replace
<<<<<<< find
}

/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, and the points off their parts and the
/// parts updated after the Shadow Library.
fn read_lists(build: &Path, report: &mut RunReport) -> Result<()> {
    for part in listed(build, shapes::LIST_FILE)? {
        let shape = &part["shape"];
        if let Some(step) = shape["step"].as_f64().filter(|step| *step > FINEST_STEP) {
            report.coarser_steps.insert(name(&part), step);
=======
}

/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, the points off their parts and the parts
/// updated after the Shadow Library, and the parts KND-1 converts, by item, with connection points or
/// not.
fn read_lists(build: &Path, report: &mut RunReport) -> Result<()> {
    let mut converted_by: BTreeMap<String, Item> = BTreeMap::new();
    for part in listed(build, shapes::LIST_FILE)? {
        if let Ok(item) = serde_json::from_value::<Item>(part["converted_by"].clone()) {
            converted_by.insert(name(&part), item);
        }
        let shape = &part["shape"];
        if let Some(step) = shape["step"].as_f64().filter(|step| *step > FINEST_STEP) {
            report.coarser_steps.insert(name(&part), step);
>>>>>>> replace
<<<<<<< find
    }
    for part in listed(build, connections::LIST_FILE)? {
        let points = &part["connections"];
        for off in points["off_part"].as_array().into_iter().flatten() {
            report.points_off_part.push(OffPoint {
                part: name(&part),
=======
    }
    for part in listed(build, connections::LIST_FILE)? {
        let points = &part["connections"];
        if let Some(item) = converted_by.get(&name(&part)).filter(|_| points.is_object()) {
            report.growth.new_parts.entry(*item).or_default().with_connections += 1;
        }
        for off in points["off_part"].as_array().into_iter().flatten() {
            report.points_off_part.push(OffPoint {
                part: name(&part),
>>>>>>> replace
<<<<<<< find
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
    }
    Ok(())
}
=======
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
    }
    for (name, item) in converted_by {
        report.growth.new_parts.entry(item).or_default().parts += 1;
        if item == Item::PrintedOnly {
            report.growth.printed_only.push(name);
        }
    }
    Ok(())
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use std::time::Instant;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::report::{self as run_report, Run};
use brick_part_data::checks::sample::{self, Candidates};
use brick_part_data::checks::{overlap, results, review};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
=======
use std::time::Instant;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::report::{self as run_report, Before, Run};
use brick_part_data::checks::sample::{self, Candidates};
use brick_part_data::checks::{overlap, results, review};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
>>>>>>> replace
<<<<<<< find
    /// table. None for the first release.
    #[arg(long)]
    previous: Option<PathBuf>,
    /// The folder of references.
    #[arg(long, default_value = "references")]
    references: PathBuf,
=======
    /// table. None for the first release.
    #[arg(long)]
    previous: Option<PathBuf>,
    /// The folder the release before's files were downloaded into, holding its archive and its run
    /// report, whose sizes and wall time this build's run report is set against.
    #[arg(long, requires = "previous")]
    previous_assets: Option<PathBuf>,
    /// The folder of references.
    #[arg(long, default_value = "references")]
    references: PathBuf,
>>>>>>> replace
<<<<<<< find
    pins.verify(&args.sources)?;
    let previous_index = args.previous.as_ref().map(|folder| folder.join(index::INDEX_FILE));
    let previous = previous_index.as_deref().map(index::read_previous).transpose()?;
    release_version(&args.version, &pins, previous.as_ref())?;
    let viewer = read(&args.viewer).context("the review page's viewer is made by `npm run viewer`")?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
        bail!("{} is not empty", args.work.display());
=======
    pins.verify(&args.sources)?;
    let previous_index = args.previous.as_ref().map(|folder| folder.join(index::INDEX_FILE));
    let previous = previous_index.as_deref().map(index::read_previous).transpose()?;
    let version = release_version(&args.version, &pins, previous.as_ref())?;
    let before = match (&args.previous_assets, &previous) {
        (Some(assets), Some(previous)) => run_report::before(assets, &previous.version)?,
        _ => Before::default(),
    };
    let viewer = read(&args.viewer).context("the review page's viewer is made by `npm run viewer`")?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
        bail!("{} is not empty", args.work.display());
>>>>>>> replace
<<<<<<< find
        previous_index.as_deref(),
        &args.out,
    )?;
    let report = run_report::build(&build, previous.as_ref(), Run::measure(started))?;
    run_report::write(&report, &args.out)?;
    let sampled = sample::pick(&report.version, &Candidates::gather(&build, &report)?);
    let page = review::write(&build, &report.version, &sampled, &viewer, &args.out)?;
=======
        previous_index.as_deref(),
        &args.out,
    )?;
    let archive = args.out.join(release::file_name(version));
    let report = run_report::build(&build, previous.as_ref(), Run::measure(started), &archive, before)?;
    run_report::write(&report, &args.out)?;
    let sampled = sample::pick(&report.version, &Candidates::gather(&build, &report)?);
    let page = review::write(&build, &report.version, &sampled, &viewer, &args.out)?;
>>>>>>> replace
<<<<<<< find
        ),
        args.out.join(run_report::REPORT_FILE).display()
    );
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [
        (references.fails(), DIFFERS),
=======
        ),
        args.out.join(run_report::REPORT_FILE).display()
    );
    let lookup = report.growth.lookup;
    println!(
        "{}: {} bytes, {} with gzip, {} with brotli",
        lookup::LOOKUP_FILE,
        lookup.raw,
        lookup.gzip,
        lookup.brotli
    );
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [
        (references.fails(), DIFFERS),
>>>>>>> replace
```

```yaml edit path=.github/workflows/build.yml
<<<<<<< find
          GH_REPO: ${{ github.repository }}
          PREVIOUS: ${{ steps.previous.outputs.tag }}
        run: |
          gh release download "$PREVIOUS" --pattern "part-data-${PREVIOUS#v}.zip" --pattern SHA256SUMS --dir previous
          (cd previous && sha256sum --check --strict SHA256SUMS)

      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
=======
          GH_REPO: ${{ github.repository }}
          PREVIOUS: ${{ steps.previous.outputs.tag }}
        run: |
          gh release download "$PREVIOUS" --pattern "part-data-${PREVIOUS#v}.zip" --pattern SHA256SUMS \
            --pattern run-report.json --dir previous
          (cd previous && sha256sum --check --strict SHA256SUMS)

      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
>>>>>>> replace
<<<<<<< find
          previous=()
          if [[ -n "$PREVIOUS" ]]; then
            "$converter" sources unpack --archive "previous/part-data-${PREVIOUS#v}.zip" --dest previous/unpacked
            previous=(--previous "previous/unpacked/part-data-${PREVIOUS#v}")
          fi
          "$converter" build --sources sources-release --pins sources/pins.json --version "$VERSION" \
            --work work --out out "${previous[@]}"
=======
          previous=()
          if [[ -n "$PREVIOUS" ]]; then
            "$converter" sources unpack --archive "previous/part-data-${PREVIOUS#v}.zip" --dest previous/unpacked
            previous=(--previous "previous/unpacked/part-data-${PREVIOUS#v}" --previous-assets previous)
          fi
          "$converter" build --sources sources-release --pins sources/pins.json --version "$VERSION" \
            --work work --out out "${previous[@]}"
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
the run's wall time, processor, threads and peak memory; and `review.html`, a page to open by
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, the
share of overlapping pairs is above the limit, or the lookup's check fails.
=======
the run's wall time, processor, threads and peak memory; and `review.html`, a page to open by
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since; given also the
folder its archive and run report were downloaded into, with `--previous-assets`, the run report sets
the archive's size and the wall time against that release's. The run report also gives the size of
`lookup.json` as it is, with gzip and with brotli, how many parts are converted because they are
obsolete, a helper file a rename leads to, or printed with no plain part, and how many of those have
connection points, and each printed part converted as its own shape. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, the
share of overlapping pairs is above the limit, or the lookup's check fails.
>>>>>>> replace
```


- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test run_report --test build --test workflows`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/run_report.rs tests/build.rs tests/workflows.rs Cargo.toml Cargo.lock src/checks/report.rs \
  src/main.rs .github/workflows/build.yml README.md
git commit -m "feat(report): report the lookup's size and how the release grew"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 4: A build of the pinned sources writes and packs the lookup in a 2.0.0 release

**Implements:** LKP-1, LKP-2, LKP-3, LKP-6, FMT-1, CHK-10, CHK-11, CHK-14

**Check:** Download the kept sources of the current pins (`gh release download sources-2026-12-15-1 --dir <sources>`) and release 1.0.1's archive and run report (`gh release download v1.0.1 --pattern part-data-1.0.1.zip --pattern run-report.json --dir <previous>`), unpack the archive (`cargo run --release -- sources unpack --archive <previous>/part-data-1.0.1.zip --dest <previous>/unpacked`), bundle the viewer (`npm ci && npm run viewer`), then run `cargo run --release -- build --sources <sources> --pins sources/pins.json --version 2.0.0 --previous <previous>/unpacked/part-data-1.0.1 --previous-assets <previous> --work <empty folder> --out <folder>`. The build may end failing on the overlap limit or a reference, as the previous plan's check found, but its failure line does not name the lookup, and no line on standard error names a lookup problem. It prints `lookup.json: <raw> bytes, <gzip> with gzip, <brotli> with brotli`, with the gzip size of the order the spec estimated (about 76 KB). In `<work>/build/lookup.json`: `3660` is `["r","3660a"]`; `3660a` is a string ending in `-`; `3001p01` is `["p","3001"]`; `809` is a string with no `-`; `4150c07` is `["n","sticker"]`; `10040` is `["n","not-converted"]`. `<folder>/part-data-2.0.0.zip` holds `part-data-2.0.0/lookup.json`, and its `README.md` opens with format version 2 and has the section "Opening a design". In `<folder>/run-report.json`, `growth` gives the lookup's three sizes, `archive_bytes` beside 1.0.1's `previous_archive_bytes`, `previous_seconds` beside `run.seconds`, `new_parts` for `obsolete`, `rename_target` and `printed_only` with how many have connection points, and the `printed_only` names. The owner notes the sizes and counts for the 2.0.0 release.

**Interfaces:**
- Consumes: the `build` command (Tasks 2 and 3) on the pinned LDraw library, and release 1.0.1's files.
- Produces: nothing; the owner's check.
