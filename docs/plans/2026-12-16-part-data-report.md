# Part-data converter, plan 8 of 10: the overlap check on set models, the check results and the run report: implementation plan

**Goal:** Check the solid grids on the pinned set models, record that check's result and the catalog's coverage in the index for the next release to compare against, write a run report of every build beside its archive, and build a whole release from the kept sources in one command that fails only as RUN-2 says, once everything is written.

**Architecture:** A new area of the library crate, `checks`, with four children beside `ldraw`, `shapes`, `connections`, `grids`, `tables`, `package` and `references`. `models` reads a set model, one LDraw file or a multi-part file, into the parts it places and where. `overlap` places them through the renames table, pairs those whose boxes meet, lines up their grids with plan 7's `grids::overlap`, and counts the pairs that share a cube against the limit committed in a new `limits.json`. `results` gathers what the index records of the checks (OUT-1b), which `package::index` now carries and reads back from the release before. `report` reads what every step wrote into the build's folder and writes the run report. Two new commands: `overlap` runs the check (RUN-1), and `build` runs every command in turn on the kept sources, then writes the run report.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** OUT-1b, CHK-7, CHK-8, RUN-1, RUN-2, RUN-3

Plan 8 of 10 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 reference checks, 8 the overlap check on set models, the coverage, the index's check results and the run report, 9 the review page, 10 publishing. This plan carries CHK-7, CHK-8, OUT-1b, RUN-2 and RUN-3, as plan 7 set out, and the `build` command that makes RUN-2's rules the build's: plan 7's reference checks and this plan's overlap check each say whether they fail, and the build fails on either only once the archive and the run report are written. Plan 9 carries CHK-9, whose sample reads what the run report lists (suspect grids, stale references, CHK-4a's parts). Plan 10 carries RUN-4, RUN-5, RUN-6 for the data release, and RUN-7: its workflow runs `build`, attaches the run report, and commits the first limit. The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- CHK-7 checks the set models of SRC-1 with the solid grids. Each model part's file is first resolved through the renames table (TBL-4, TBL-5). It checks only pairs of parts A and B whose bounding boxes meet, where A's rotation undone and B's applied is a combination of quarter turns (each entry of the relative rotation within 0.001 of 0, 1 or -1), and B's position minus A's, turned into A's own axes, is within 0.01 LDU of whole LDU. Pairs that are not aligned, or where a part has no published grid (a printed, sticker or unknown file, or a withheld grid), are skipped and counted by reason. It reports the share of checked pairs that overlap, and lists the parts in overlaps that the previous release did not have. Until a limit is committed, CHK-7 reports and does not fail the build. After the first build, the limit is set to its measured share plus 0.25 percentage points, in a pull request the owner merges; from then on a share above the limit fails the build, and the limit changes only by a pull request that gives the reason.
- CHK-8: the run report gives the share of Rebrickable part numbers in the table that reach a published shape, and how it compares with the previous release. It is reported, not a gate.
- OUT-1b: the index records the overlapping pairs and share of CHK-7 and the coverage share of CHK-8. OUT-1c: those fields keep their names and meaning in every format version.
- RUN-2: the build as a whole fails only when a source checksum is wrong, a part on a reference list fails against a reference that is not stale, REP-2 fails, or CHK-7 fails, besides the refusals before any work starts and a crash.
- RUN-3: each build writes a run report: the source versions, counts of parts with each output, every failed part with its reason, the suspect grids (OUT-5a), the parts of CHK-4a, the change list in short, the coverage of CHK-8, the overlap share and skipped pairs of CHK-7, the ten largest files, the wall time, the processor and thread count, and the peak memory. It is attached to the release beside the archive, not inside it (PKG-2).
- RUN-1: the same command builds a release locally from a folder of sources and in the build workflow.
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- A set model is one LDraw file, or a multi-part file of `0 FILE` sections (`0 NOFILE` ends one). Its first file is the model; a reference to another of its files places that file's parts in turn, moved and turned by the reference; any other reference is a part, by its name as the index names parts (lower case, `/` for `\`, no `.dat`). A section whose name ends `.dat` is a part the model carries itself, such as an unofficial one, and is placed as one part, not walked: walking it would count each of its primitives as a part. A file that places itself is refused. Session's call: LDraw's multi-part convention. During planning, walking carried parts counted 32,036 skipped parts on the 13 models; placing them as parts counts 4,590, almost all flexible-cable segments, which CNV-2 does not convert.
- A model that cannot be read, or places itself, is listed in the report with why, and the other models are checked: RUN-2 does not list it among the build's failures, and the pinned models are checked by checksum before any work. Session's call.
- A part's box is its grid's box grown by the one layer of cubes the fill took off, so it holds the part's shape: two bricks stacked, or side by side, meet. Boxes that touch meet. A placed part with no grid has no box, so it joins no pair: it is counted once for each time a model places it, as `not a published part` (a printed, sticker or unknown file, or a carried part) or `its grid is withheld`. Pairs whose boxes meet and whose grids do not line up are counted as `the two grids do not line up`. Session's call: CHK-7 counts the skipped by reason, and a part without a grid offers no box to pair it by.
- An overlap is recorded by model and the two parts' names, sorted, with how many times the model places the two so; the share is the pairs that share a cube over the pairs checked, in percent, 0 when none is checked. The run report's new overlaps are those whose model and parts the release before did not have; the first release lists none, as its change list does. Session's call.
- The limit is committed in `limits.json` at the repository's root, `{"overlap_percent": null}` until the first release's share is measured; the field must be written even when null, so a misspelt key is refused rather than read as no limit. A share equal to the limit passes. The `overlap` command writes `<build>/overlap.json` and exits non-zero only above the limit. Session's call.
- The index gains `checks`: `{"overlap": {"percent", "checked", "overlapping"}, "coverage": {"percent", "reached", "parts"}}`, and the reader of the release before requires it: no published release lacks it, since none is published yet, and from now on every index has it (OUT-1c). `index::build` takes the checks, which `package` reads from what the `overlap` and `tables` commands wrote, so `package` now needs the overlap check to have run. Session's call.
- CHK-8's share is over every part number in the catalog table, which is every part in `parts.csv.gz` (TBL-1, TBL-3), not weighted by how often sets use each part. It is not the 98.06% of pieces in real sets the spikes measured, which weighs each part by its sets: on the pinned sources it is 27,252 of 65,090, 41.87%, since most of Rebrickable's numbers are prints, stickers and parts LDraw does not have. Session's call: CHK-8 says "the share of Rebrickable part numbers in the table".
- The run report is JSON, `run-report.json`, written into the folder the archive goes in. Besides RUN-3's list it gives what the spec sends to it from elsewhere: every point off its part (CHK-4), the share of shape references the Python converter still made (CHK-2a) with the whole reference report, the files left out of the renames (TBL-4), the parts with a step coarser than 1/64 LDU (Risks), and the triangles dropped, by why (CHK-1). A part the Shadow Library gives no points is not a failed part. The processor and the peak memory are read from Linux's `/proc` (`model name`, `VmHWM`), and are `null` elsewhere. Session's call.
- `build --sources <dir> --pins <file> --version <v> [--previous <dir>] [--references references] [--limits limits.json] --work <dir> --out <dir>` checks the sources against their pins and the version against the release before, both before any work, and refuses a work folder that is not empty. It unpacks the LDraw library into `<work>/library` and the Shadow Library into `<work>/shadow`, taking the one folder GitHub's archive of a commit holds, runs `shapes`, `connections`, `grids`, `tables`, `references check`, `overlap` and `package` on every part into `<work>/build`, writes the run report into `<out>`, and fails, naming each, when the reference checks or the overlap check fail. `--previous` is the previous release's archive, unpacked: the folder holding its `index.json` and `renames.json`; plan 10's workflow downloads it. Session's call.
- During planning the code was compiled and run on a scratch copy of the branch: every task's stage passes the four gates, and the plan's blocks applied in order give exactly the files tested. On the pinned sources release, `build` makes 1.0.0 in 82 s on 16 threads, with a peak of 1.9 to 2.6 GB over three runs: 7,821 parts, 110 lacking a grid (34993c01 and 35011c01 too big, the rest empty) and no other failure. CHK-7 checks 127,463 pairs on the 13 models, of which 391 share a cube, 0.31%, in 178 recorded overlaps; 64,041 pairs whose boxes meet do not line up, and 4,590 placed parts are not published. CHK-8 gives 41.87%. The archive holds 22,003 files, as plan 6 measured.

## Review focus

- **The box a part is paired by.** A grid's box grown by one cube is up to half an LDU bigger than the shape's on each side, so two parts less than an LDU apart meet and are checked, adding a pair that shares no cube and lowering the share a little. Task 2's first test pins that a brick 100 LDU away meets none, and stacked bricks meet.
- **What the spike's 0.85% measured.** The spike counted pairs at odd angles too, which CHK-7 skips, and a different set of pairs; 0.31% on aligned pairs is not comparable with it, so the first limit, plan 10's, comes from this check's own first share.
- **A model's names.** Section names are matched as LDraw matches files (CNV-3), case ignored; a model that names a part under a folder (`parts/3001.dat`) keeps the folder in the name and is not published. Task 1's first test pins both.
- **A carried part that is also an official one.** A model that carries its own `3001.dat` is checked with the published 3001's grid, not its own version. None of the 13 models does; it is not tested.
- **The reader of the release before.** It now refuses an index without `checks`. An index from before this plan exists only in tests, which Task 3 updates.
- **The run report off Linux.** A contributor's build elsewhere reports `null` processor and memory; Task 4's test asserts them only on Linux.

### Task 1: Read the parts a set model places

**Implements:** CHK-7

**Test:** `cargo test --locked --test models`

**Files:** `tests/models.rs`, `src/lib.rs`, `src/checks.rs`, `src/checks/models.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `ldraw::file::{LdrawFile, Line}` and `ldraw::library::{Library::key, part_name}` from plan 2; `connections::meta::{turn, multiply}` from plan 3; `grids::overlap::Placement` from plan 7.
- Produces: `checks::models::{Placed, read}`: `read(text) -> Result<Vec<Placed>>`, every part a model places with its name and `Placement` in the model's coordinates. Task 2 reads each set model with it.

- [ ] **Step 1: Write the failing test**

```rust path=tests/models.rs
//! CHK-7: a set model gives every part it places, through its submodels, each placed in the model's
//! own coordinates.

use brick_part_data::checks::models::{Placed, read};
use brick_part_data::grids::overlap::Placement;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y: x goes to z.
const QUARTER: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];

fn placed(name: &str, position: [f64; 3], rotation: [f64; 9]) -> Placed {
    Placed {
        name: name.to_owned(),
        placement: Placement { position, rotation },
    }
}

#[test]
fn a_single_file_places_each_part_it_names() {
    let model = "0 Little model\n0 Name: little.ldr\n\
                 1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n\
                 1 1 20 -24 10 0 0 -1 0 1 0 1 0 0 Parts\\3062B.DAT\n\
                 2 24 0 0 0 1 1 1\n";
    assert_eq!(
        read(model).unwrap(),
        [
            placed("3001", [0.0, 0.0, 0.0], IDENTITY),
            placed("parts/3062b", [20.0, -24.0, 10.0], QUARTER),
        ]
    );
}

#[test]
fn a_submodel_places_its_parts_where_the_model_places_it_and_a_carried_part_is_a_part() {
    let model = "0 A comment before the first file\n\
                 0 FILE main.ldr\n0 Main\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 Wing.ldr\n\
                 1 16 100 0 0 0 0 -1 0 1 0 1 0 0 wing.ldr\n\
                 1 4 0 -24 0 1 0 0 0 1 0 0 0 1 3003.dat\n\
                 0 NOFILE\n\
                 1 4 0 0 0 1 0 0 0 1 0 0 0 1 left-out.dat\n\
                 0 FILE wing.ldr\n0 Wing\n\
                 1 1 20 0 0 1 0 0 0 1 0 0 0 1 3020.dat\n\
                 1 1 0 8 0 1 0 0 0 1 0 0 0 1 u1234.dat\n\
                 0 FILE u1234.dat\n0 An unofficial part the model carries\n\
                 0 !LDRAW_ORG Unofficial_Part\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 4-4cyli.dat\n";
    assert_eq!(
        read(model).unwrap(),
        [
            placed("3020", [20.0, 0.0, 0.0], IDENTITY),
            placed("u1234", [0.0, 8.0, 0.0], IDENTITY),
            placed("3020", [100.0, 0.0, 20.0], QUARTER),
            placed("u1234", [100.0, 8.0, 0.0], QUARTER),
            placed("3003", [0.0, -24.0, 0.0], IDENTITY),
        ]
    );
}

#[test]
fn refuses_a_submodel_that_places_itself() {
    let model = "0 FILE main.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n\
                 0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 b.ldr\n\
                 0 FILE b.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n";
    assert_eq!(
        read(model).unwrap_err().to_string(),
        "a.ldr places itself, through main.ldr, a.ldr, b.ldr"
    );
}

#[test]
fn refuses_a_line_that_does_not_read_naming_its_file() {
    let model = "0 FILE main.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1\n";
    let error = format!("{:#}", read(model).unwrap_err());
    assert!(
        error.starts_with("reading a.ldr: line 1: a type 1 line needs 15 fields"),
        "{error}"
    );
}

#[test]
fn an_empty_model_places_nothing() {
    assert_eq!(read("").unwrap(), []);
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test models
```

Expected: it does not compile: the crate has no `checks` module.

- [ ] **Step 3: Write the code**

```rust path=src/checks.rs
//! The checks of a whole build: the solid grids on real set models (CHK-7), the results a later
//! build compares against (OUT-1b, CHK-8), and the run report (RUN-3).

pub mod models;
```

```rust path=src/checks/models.rs
//! Reading a set model: every part it places, through its submodels, and where, in the model's own
//! coordinates (CHK-7). Everything read is untrusted data.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};

use crate::connections::meta::{multiply, turn};
use crate::grids::overlap::Placement;
use crate::ldraw::file::{LdrawFile, Line};
use crate::ldraw::library::{Library, part_name};

/// Where the model's own file places its lines: at the origin, unturned.
const ORIGIN: Placement = Placement {
    position: [0.0; 3],
    rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
};

/// One part a model places.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The part's name: the file the model names, trimmed, in lower case, with `\` written as `/`,
    /// and without `.dat`, as the index names parts.
    pub name: String,
    /// Where the part is placed, in the model's coordinates.
    pub placement: Placement,
}

/// Every part the model in `text` places, in the order its lines place them. The model is one LDraw
/// file, or a multi-part file whose `0 FILE` lines each start a file and whose `0 NOFILE` lines end
/// one. Its first file is the model; a reference to another of its files places that file's parts
/// in turn, moved by the reference, unless the file's name ends `.dat`: that is a part the model
/// carries itself, such as an unofficial one, and is placed as a part. Any other reference is a part.
///
/// # Errors
///
/// Fails when a file of the model does not parse, or one places itself, directly or through others.
pub fn read(text: &str) -> Result<Vec<Placed>> {
    let files = split(text);
    let mut parsed = HashMap::new();
    for (name, body) in &files {
        let file = LdrawFile::parse(body).with_context(|| format!("reading {name}"))?;
        parsed.entry(name.clone()).or_insert(file);
    }
    let main = &files[0].0;
    let mut placed = Vec::new();
    place(&parsed, main, &ORIGIN, &mut vec![main.clone()], &mut placed)?;
    Ok(placed)
}

/// What a line of a multi-part file says about its files.
enum Marker {
    /// `0 FILE <name>`: a file starts, under this key.
    File(String),
    /// `0 NOFILE`: the file ends.
    NoFile,
}

/// What `line` says about the model's files, when it is a `0 FILE` or `0 NOFILE` line.
fn marker(line: &str) -> Option<Marker> {
    let mut words = line.split_whitespace();
    if words.next() != Some("0") {
        return None;
    }
    match words.next()?.to_ascii_uppercase().as_str() {
        "FILE" => Some(Marker::File(Library::key(&words.collect::<Vec<_>>().join(" ")))),
        "NOFILE" => Some(Marker::NoFile),
        _ => None,
    }
}

/// The files of a model's text, by key, each with its lines, in order. Text with no `0 FILE` line is
/// one file, whose key is empty; in text with one, the lines outside every file are left out.
fn split(text: &str) -> Vec<(String, String)> {
    if !text
        .split('\n')
        .any(|line| matches!(marker(line), Some(Marker::File(_))))
    {
        return vec![(String::new(), text.to_owned())];
    }
    let mut files: Vec<(String, String)> = Vec::new();
    let mut open = false;
    for line in text.split('\n') {
        match marker(line) {
            Some(Marker::File(key)) => {
                files.push((key, String::new()));
                open = true;
            }
            Some(Marker::NoFile) => open = false,
            None => {
                if open && let Some((_, body)) = files.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    files
}

/// Places the parts of the model's file `key`, itself placed at `at`. `open` holds the files being
/// placed, from the model down to `key`.
fn place(
    files: &HashMap<String, LdrawFile>,
    key: &str,
    at: &Placement,
    open: &mut Vec<String>,
    placed: &mut Vec<Placed>,
) -> Result<()> {
    let Some(file) = files.get(key) else {
        unreachable!("only the model's own files are placed");
    };
    for line in &file.lines {
        let Line::Reference {
            position,
            rotation,
            file: name,
            ..
        } = line
        else {
            continue;
        };
        let moved = turn(&at.rotation, position);
        let placement = Placement {
            position: [0, 1, 2].map(|axis| at.position[axis] + moved[axis]),
            rotation: multiply(&at.rotation, rotation),
        };
        let child = Library::key(name);
        let part = part_name(&child);
        if part.len() < child.len() || !files.contains_key(&child) {
            placed.push(Placed {
                name: part.to_owned(),
                placement,
            });
        } else if open.contains(&child) {
            bail!("{child} places itself, through {}", open.join(", "));
        } else {
            open.push(child.clone());
            place(files, &child, &placement, open, placed)?;
            open.pop();
        }
    }
    Ok(())
}
```

```rust edit path=src/lib.rs
<<<<<<< find
pub mod connections;
=======
pub mod checks;
pub mod connections;
>>>>>>> replace
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
meshoptimizer
pearlescent
=======
meshoptimizer
nofile
pearlescent
>>>>>>> replace
<<<<<<< find
serde
usize
=======
serde
submodel
submodels
usize
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test models
```

Expected: 5 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/models.rs src/lib.rs src/checks.rs src/checks/models.rs .cspell/brick-part-data.txt
git commit -m "feat(checks): read the parts a set model places"
```

Expected: one commit.

### Task 2: Check the solid grids on the set models

**Implements:** CHK-7, RUN-1, RUN-2

**Test:** `cargo test --locked --test set_overlap`

**Files:** `tests/set_overlap.rs`, `src/checks.rs`, `src/checks/overlap.rs`, `limits.json`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: Task 1's `checks::models::read`; `grids::overlap::{align, shared, Placement}` and `grids::fill::Grid` from plans 4 and 7; `grids::convert::{GRIDS_FOLDER, LIST_FILE}` from plan 4; `tables::renames::{read, RENAMES_FILE, Rename}` from plan 5; `sources::pins::read_pins` from plan 1.
- Produces: `checks::overlap::{REPORT_FILE, LIMITS_FILE, NOT_PUBLISHED, NO_GRID, NOT_ALIGNED, Limits, read_limits, Report, Overlap, ModelOutcome, check, percent, write, read}`, with `Report::{fails, overlapping_pairs}`; `limits.json`; the command `overlap --build --models --pins [--limits]`, which writes `<build>/overlap.json` and fails as `Report::fails` says. Task 3 reads the report into the index; Task 4 into the run report; Task 5 runs the command's function.

- [ ] **Step 1: Write the failing test**

```rust path=tests/set_overlap.rs
//! CHK-7: the grids checked on set models. Pairs whose boxes meet and whose grids line up are
//! checked, the rest counted by why, and the share that share a cube fails the build only above a
//! committed limit.

use std::fs;
use std::path::Path;
use std::process::Command;

use brick_part_data::checks::overlap::{
    self, Limits, NO_GRID, NOT_ALIGNED, NOT_PUBLISHED, Overlap, Report, check, read_limits,
};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const NO_LIMIT: Limits = Limits { overlap_percent: None };

/// A 1x1 brick's grid, as the fill leaves it: x and z from -9 to 9, y from 1 to 23.
fn brick() -> Vec<u8> {
    let size: [u32; 3] = [19, 23, 19];
    let mut bytes: Vec<u8> = [-9i32, 1, -9].iter().flat_map(|value| value.to_le_bytes()).collect();
    bytes.extend(size.iter().flat_map(|value| value.to_le_bytes()));
    let cubes = usize::try_from(size.iter().product::<u32>()).unwrap();
    let mut bits = vec![u8::MAX; cubes.div_ceil(8)];
    *bits.last_mut().unwrap() = u8::MAX >> (8 - cubes % 8);
    bytes.extend(bits);
    bytes
}

/// A build whose grids command listed 3005, with a grid, and 3006, without; whose renames lead
/// 3005old to 3005, 24 LDU lower; and a model kept as `model.ldr` that places `lines`.
fn build(dir: &Path, lines: &str) {
    let grids = json!({ "parts": [
        { "name": "3005", "grid": { "file": "grids/3005.grid" } },
        { "name": "3006", "missing": "its grid has no solid cube" },
    ] });
    let renames = json!({ "renames": [
        { "name": "3005old", "kind": "redirect", "to": "3005", "position": [0.0, 24.0, 0.0],
          "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] },
    ] });
    write_files(
        dir,
        &[
            ("build/grids.json", &grids.to_string()),
            ("build/renames.json", &renames.to_string()),
            ("models/model.ldr", lines),
        ],
    );
    fs::create_dir_all(dir.join("build/grids")).unwrap();
    fs::write(dir.join("build/grids/3005.grid"), brick()).unwrap();
}

fn line(position: [i32; 3], rotation: &str, part: &str) -> String {
    let [x, y, z] = position;
    format!("1 4 {x} {y} {z} {rotation} {part}\n")
}

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

fn run(dir: &Path, limits: Limits) -> Report {
    let models = ["model.ldr".to_owned()];
    check(&dir.join("build"), &dir.join("models"), &models, limits).unwrap()
}

#[test]
fn checks_the_pairs_whose_boxes_meet_and_counts_those_that_share_a_cube() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([100, 0, 0], IDENTITY, "3005.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 3, "the brick 100 LDU away meets none");
    assert_eq!(
        report.overlapping,
        [Overlap {
            model: "model.ldr".to_owned(),
            parts: ["3005".to_owned(), "3005".to_owned()],
            pairs: 1
        }]
    );
    assert!((report.percent - 100.0 / 3.0).abs() < 1e-9);
    assert_eq!(report.models[0].placed, 4);
    assert_eq!(report.models[0].overlapping, 1);
    assert!(!report.fails());
}

#[test]
fn counts_by_why_the_pairs_and_parts_it_skips() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([5, 0, 0], "0.7071 0 0.7071 0 1 0 -0.7071 0 0.7071", "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005p01.dat"),
        line([0, 24, 0], IDENTITY, "3006.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!(report.checked, 0);
    assert_eq!(report.percent, 0.0);
    assert_eq!(report.skipped_pairs, [(NOT_ALIGNED.to_owned(), 1)].into());
    assert_eq!(
        report.skipped_parts,
        [(NOT_PUBLISHED.to_owned(), 1), (NO_GRID.to_owned(), 1)].into()
    );
}

#[test]
fn a_renamed_part_is_checked_as_the_part_it_leads_to_where_the_rename_puts_it() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([0, -48, 0], IDENTITY, "3005OLD.DAT"),
    ]
    .concat();
    build(dir.path(), &model);
    let report = run(dir.path(), NO_LIMIT);
    assert_eq!((report.checked, report.overlapping_pairs()), (1, 0), "{report:?}");
    assert!(report.skipped_parts.is_empty());
}

#[test]
fn lists_a_model_that_does_not_read_and_checks_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path(), &line([0, 0, 0], IDENTITY, "3005.dat"));
    let models = ["missing.ldr".to_owned(), "model.ldr".to_owned()];
    let report = check(&dir.path().join("build"), &dir.path().join("models"), &models, NO_LIMIT).unwrap();
    assert!(report.models[0].problem.as_ref().unwrap().starts_with("reading "));
    assert_eq!(report.models[1].placed, 1);
    assert_eq!(report.models[1].problem, None);
}

#[test]
fn fails_only_above_a_committed_limit() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    assert!(!run(dir.path(), NO_LIMIT).fails());
    let report = run(
        dir.path(),
        Limits {
            overlap_percent: Some(100.0),
        },
    );
    assert!(!report.fails(), "a share equal to the limit passes");
    let report = run(
        dir.path(),
        Limits {
            overlap_percent: Some(99.9),
        },
    );
    assert_eq!(report.limit, Some(99.9));
    assert!(report.fails());
    overlap::write(&report, &dir.path().join("build")).unwrap();
    assert_eq!(overlap::read(&dir.path().join("build")).unwrap(), report);
}

#[test]
fn reads_the_committed_limits_and_refuses_anything_else() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limits.json");
    fs::write(&path, r#"{ "overlap_percent": null }"#).unwrap();
    assert_eq!(read_limits(&path).unwrap(), NO_LIMIT);
    fs::write(&path, r#"{ "overlap_percent": 1.1 }"#).unwrap();
    assert_eq!(read_limits(&path).unwrap().overlap_percent, Some(1.1));
    fs::write(&path, r#"{ "overlap_share": 1.1 }"#).unwrap();
    assert!(read_limits(&path).is_err());
    fs::write(&path, "{}").unwrap();
    assert!(
        read_limits(&path).is_err(),
        "the limit is stated, even when there is none"
    );
}

#[test]
fn the_committed_limits_set_no_limit_until_the_first_share_is_measured() {
    let limits = read_limits(&Path::new(env!("CARGO_MANIFEST_DIR")).join(overlap::LIMITS_FILE)).unwrap();
    assert_eq!(limits, NO_LIMIT);
}

#[test]
fn the_overlap_command_writes_the_report_and_fails_above_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let model = [
        line([0, 0, 0], IDENTITY, "3005.dat"),
        line([10, 0, 0], IDENTITY, "3005.dat"),
        line([0, -24, 0], IDENTITY, "3005p01.dat"),
    ]
    .concat();
    build(dir.path(), &model);
    let mut pins: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
    )
    .unwrap();
    pins["models"]["files"] = json!([ { "name": "model.ldr", "sha256": "" } ]);
    write_files(
        dir.path(),
        &[
            ("pins.json", &pins.to_string()),
            ("limits.json", r#"{ "overlap_percent": 50.0 }"#),
        ],
    );
    let run = |limits: &str| {
        Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
            .args([
                "overlap",
                "--build",
                "build",
                "--models",
                "models",
                "--pins",
                "pins.json",
            ])
            .args(["--limits", limits])
            .current_dir(dir.path())
            .output()
            .unwrap()
    };
    let output = run("limits.json");
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 models: 1 of 1 pairs checked share a cube, 100.00%; 0 pairs and 1 parts skipped; limit 50%\n"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("the share of checked pairs that share a cube is above the committed limit")
    );
    assert_eq!(overlap::read(&dir.path().join("build")).unwrap().checked, 1);
    fs::write(dir.path().join("limits.json"), r#"{ "overlap_percent": null }"#).unwrap();
    let output = run("limits.json");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).ends_with("; no limit yet\n"));
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test set_overlap
```

Expected: it does not compile: `checks` has no `overlap` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/checks.rs
<<<<<<< find
pub mod models;
=======
pub mod models;
pub mod overlap;
>>>>>>> replace
```

```rust path=src/checks/overlap.rs
//! CHK-7: the solid grids checked on real set models. In each model, every pair of placed parts
//! whose boxes meet and whose grids line up cube for cube is checked, and the share of those pairs
//! that share a cube is reported. It fails the build only above the limit committed in the limits
//! file; with no limit committed, it reports and does not fail.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::models;
use crate::connections::meta::{multiply, turn};
use crate::grids::convert::{GRIDS_FOLDER, LIST_FILE};
use crate::grids::fill::Grid;
use crate::grids::overlap::{Placement, align, shared};
use crate::ldraw::file::Point;
use crate::tables::renames::{self, RENAMES_FILE, Rename};

/// The file, inside the build's folder, that the check writes.
pub const REPORT_FILE: &str = "overlap.json";
/// The committed limits file, at the repository's root.
pub const LIMITS_FILE: &str = "limits.json";
/// Why a placed part is skipped when its name, after the renames, is no published part: a printed,
/// sticker or unknown file.
pub const NOT_PUBLISHED: &str = "not a published part";
/// Why a placed part is skipped when it is published without a grid.
pub const NO_GRID: &str = "its grid is withheld";
/// Why a pair of parts whose boxes meet is skipped when their grids do not line up.
pub const NOT_ALIGNED: &str = "the two grids do not line up";

/// The committed limits.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// The highest share of checked pairs that may overlap, in percent; none until the first build's
    /// share is measured and a limit committed. It is stated even then, as `null`.
    #[serde(deserialize_with = "Option::deserialize")]
    pub overlap_percent: Option<f64>,
}

/// Reads the committed limits.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold the limits.
pub fn read_limits(path: &Path) -> Result<Limits> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} does not hold the limits", path.display()))
}

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// The share of checked pairs that share a cube, in percent; 0 when none was checked.
    pub percent: f64,
    /// How many pairs were checked.
    pub checked: u64,
    /// The pairs that share a cube, by model and the two parts' names.
    pub overlapping: Vec<Overlap>,
    /// The limit the share was held to, when one is committed.
    pub limit: Option<f64>,
    /// The pairs whose boxes meet that were not checked, counted by why.
    pub skipped_pairs: BTreeMap<String, u64>,
    /// The placed parts left out of every pair, counted by why.
    pub skipped_parts: BTreeMap<String, u64>,
    /// Each model, and what was found in it.
    pub models: Vec<ModelOutcome>,
}

/// Two parts that share a cube where a model places them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Overlap {
    /// The model's file name.
    pub model: String,
    /// The two parts' names, sorted.
    pub parts: [String; 2],
    /// How many times the model places the two so.
    pub pairs: u64,
}

/// What was found in one model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelOutcome {
    /// The model's file name.
    pub name: String,
    /// How many parts it places.
    pub placed: usize,
    /// How many pairs were checked.
    pub checked: u64,
    /// How many of them share a cube.
    pub overlapping: u64,
    /// Why the model could not be checked, when it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

impl Report {
    /// Whether the build fails: a limit is committed and the share is above it (RUN-2).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.limit.is_some_and(|limit| self.percent > limit)
    }

    /// How many pairs share a cube.
    #[must_use]
    pub fn overlapping_pairs(&self) -> u64 {
        self.overlapping.iter().map(|overlap| overlap.pairs).sum()
    }
}

/// A placed part with a grid: its grid, and where it is placed.
struct Solid {
    name: String,
    placement: Placement,
    grid: Arc<Grid>,
    low: Point,
    high: Point,
}

/// Checks the set models `names`, kept in `models`, with the grids and the renames table in `build`,
/// held to `limits`. A model that cannot be read is listed with why, and the rest are checked.
///
/// # Errors
///
/// Fails when the build's grid list, renames table or a grid it lists cannot be read.
pub fn check(build: &Path, models: &Path, names: &[String], limits: Limits) -> Result<Report> {
    let renames: HashMap<String, Rename> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| (rename.name.clone(), rename))
        .collect();
    let listed = listed(build)?;
    let mut grids: HashMap<String, Arc<Grid>> = HashMap::new();
    let mut report = Report {
        limit: limits.overlap_percent,
        ..Report::default()
    };
    let mut overlapping: BTreeMap<(String, [String; 2]), u64> = BTreeMap::new();
    for model in names {
        let path = models.join(model);
        let placed = fs::read(&path)
            .with_context(|| format!("reading {}", path.display()))
            .and_then(|bytes| models::read(&String::from_utf8_lossy(&bytes)));
        let mut outcome = ModelOutcome {
            name: model.clone(),
            placed: 0,
            checked: 0,
            overlapping: 0,
            problem: None,
        };
        let placed = match placed {
            Ok(placed) => placed,
            Err(error) => {
                outcome.problem = Some(format!("{error:#}"));
                report.models.push(outcome);
                continue;
            }
        };
        outcome.placed = placed.len();
        let mut solids = Vec::new();
        for part in placed {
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
                    continue;
                }
            };
            *report.skipped_parts.entry(skipped.to_owned()).or_default() += 1;
        }
        for (i, a) in solids.iter().enumerate() {
            for b in &solids[i + 1..] {
                if !(0..3).all(|axis| a.low[axis] <= b.high[axis] && b.low[axis] <= a.high[axis]) {
                    continue;
                }
                let Some(aligned) = align(&a.placement, &b.placement) else {
                    *report.skipped_pairs.entry(NOT_ALIGNED.to_owned()).or_default() += 1;
                    continue;
                };
                outcome.checked += 1;
                if shared(&a.grid, &b.grid, &aligned) > 0 {
                    outcome.overlapping += 1;
                    let mut parts = [a.name.clone(), b.name.clone()];
                    parts.sort();
                    *overlapping.entry((model.clone(), parts)).or_default() += 1;
                }
            }
        }
        report.checked += outcome.checked;
        report.models.push(outcome);
    }
    report.overlapping = overlapping
        .into_iter()
        .map(|((model, parts), pairs)| Overlap { model, parts, pairs })
        .collect();
    report.percent = percent(report.overlapping_pairs(), report.checked);
    Ok(report)
}

/// `part` as a share of `whole`, in percent; 0 when `whole` is 0.
#[must_use]
pub fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "counts of parts and pairs are far below 2^52, where f64 stops being exact"
    )]
    let share = 100.0 * part as f64 / whole as f64;
    share
}

/// Writes the report into the build's folder, as JSON.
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

/// Reads the report a check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold a report.
pub fn read(build: &Path) -> Result<Report> {
    let path = build.join(REPORT_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not an overlap report", path.display()))
}

/// Each part the grids command listed, by name, and whether it has a grid.
fn listed(build: &Path) -> Result<HashMap<String, bool>> {
    #[derive(Deserialize)]
    struct Listed {
        name: String,
        grid: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct List {
        parts: Vec<Listed>,
    }
    let path = build.join(LIST_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List =
        serde_json::from_str(&text).with_context(|| format!("{} is not a list of parts", path.display()))?;
    Ok(list
        .parts
        .into_iter()
        .map(|part| (part.name, part.grid.is_some()))
        .collect())
}

fn read_grid(build: &Path, name: &str) -> Result<Grid> {
    let path = build.join(GRIDS_FOLDER).join(format!("{name}.grid"));
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Grid::from_bytes(&bytes).with_context(|| format!("reading {}", path.display()))
}

/// Where the part a rename leads to sits, when the old part is placed at `at`.
fn moved(at: &Placement, rename: &Rename) -> Placement {
    let offset = turn(&at.rotation, &rename.position);
    Placement {
        position: [0, 1, 2].map(|axis| at.position[axis] + offset[axis]),
        rotation: multiply(&at.rotation, &rename.rotation),
    }
}

/// A placed part with its grid, and its box in the model's coordinates: the grid's box grown by
/// the layer of cubes the fill took off, so it holds the part's shape, placed.
fn solid(name: String, placement: Placement, grid: Arc<Grid>) -> Solid {
    let low = grid.origin.map(|value| f64::from(value) - 1.5);
    let high = [0, 1, 2].map(|axis| f64::from(grid.origin[axis]) + f64::from(grid.size[axis]) + 0.5);
    let mut placed_low = [f64::INFINITY; 3];
    let mut placed_high = [f64::NEG_INFINITY; 3];
    for corner in 0..8 {
        let point = [0, 1, 2].map(|axis| {
            if corner & (1 << axis) == 0 {
                low[axis]
            } else {
                high[axis]
            }
        });
        let turned = turn(&placement.rotation, &point);
        for axis in 0..3 {
            let value = placement.position[axis] + turned[axis];
            placed_low[axis] = placed_low[axis].min(value);
            placed_high[axis] = placed_high[axis].max(value);
        }
    }
    Solid {
        name,
        placement,
        grid,
        low: placed_low,
        high: placed_high,
    }
}
```

```json path=limits.json
{
  "overlap_percent": null
}
```

```rust edit path=src/main.rs
<<<<<<< find
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
=======
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::overlap;
>>>>>>> replace
<<<<<<< find
    #[command(subcommand)]
    References(ReferencesCommand),
}
=======
    #[command(subcommand)]
    References(ReferencesCommand),
    /// Check the solid grids on the set models, and write what was found into the build's folder.
    /// Fails when a limit is committed and the share of checked pairs that share a cube is above it.
    Overlap {
        /// The folder the grids and tables commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The folder holding the set models, as the sources release keeps them.
        #[arg(long)]
        models: PathBuf,
        /// The pins file, which names the set models.
        #[arg(long)]
        pins: PathBuf,
        /// The committed limits.
        #[arg(long, default_value = overlap::LIMITS_FILE)]
        limits: PathBuf,
    },
}
>>>>>>> replace
<<<<<<< find
        Command::References(command) => references(command),
    }
}
=======
        Command::References(command) => references(command),
        Command::Overlap {
            build,
            models,
            pins,
            limits,
        } => {
            if overlap_check(&build, &models, &pins, &limits)?.fails() {
                bail!("{ABOVE_LIMIT}");
            }
            Ok(())
        }
    }
}

/// Why the build fails when the overlap check does (RUN-2).
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";

fn overlap_check(build: &Path, models: &Path, pins_file: &Path, limits: &Path) -> Result<overlap::Report> {
    let names: Vec<String> = pins::read_pins(pins_file)?
        .models
        .files
        .into_iter()
        .map(|file| file.name)
        .collect();
    let report = overlap::check(build, models, &names, overlap::read_limits(limits)?)?;
    overlap::write(&report, build)?;
    for model in &report.models {
        if let Some(problem) = &model.problem {
            eprintln!("{}: not checked: {problem}", model.name);
        }
    }
    let skipped = |counts: &BTreeMap<String, u64>| counts.values().sum::<u64>();
    println!(
        "{} models: {} of {} pairs checked share a cube, {:.2}%; {} pairs and {} parts skipped; {}",
        report.models.len(),
        report.overlapping_pairs(),
        report.checked,
        report.percent,
        skipped(&report.skipped_pairs),
        skipped(&report.skipped_parts),
        report
            .limit
            .map_or_else(|| "no limit yet".to_owned(), |limit| format!("limit {limit}%"))
    );
    Ok(report)
}
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
stale, and is reported instead, until it is remade (see `references/README.md`).
=======
stale, and is reported instead, until it is remade (see `references/README.md`).

From the folder the `grids` and `tables` commands wrote into, the folder holding the set models from
the sources release, and the pins file, which names them:

```sh
cargo run --release -- overlap --build <folder> --models <sources> --pins sources/pins.json
```

It places the parts of each set model where the model places them, through the renames table, and
checks every pair whose boxes meet and whose solid grids line up cube for cube: one turned from the
other by quarter turns, and moved by whole LDU. What it found goes in `<folder>/overlap.json`: the
share of checked pairs that share a cube, the pairs that do, and the pairs and parts it skipped, by
why. It fails only when `limits.json` sets a limit and the share is above it; `limits.json` sets none
until the first release's share is measured.
>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test set_overlap
```

Expected: 8 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/set_overlap.rs src/checks.rs src/checks/overlap.rs limits.json src/main.rs README.md
git commit -m "feat(checks): check the solid grids on the set models"
```

Expected: one commit.

### Task 3: Record the check results in the index

**Implements:** OUT-1b, CHK-8

**Test:** `cargo test --locked --test results --test index --test changes --test credits --test package`

**Files:** `tests/results.rs`, `tests/index.rs`, `tests/changes.rs`, `tests/credits.rs`, `tests/package.rs`, `src/checks.rs`, `src/checks/results.rs`, `src/package/index.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: Task 2's `checks::overlap::{read, percent, Overlap}`; `tables::catalog::CATALOG_FILE` from plan 5; `package::index::{Index, Previous, build}` from plan 6.
- Produces: `checks::results::{Checks, OverlapResult, Coverage, read, coverage}`; `Index::checks` and `Previous::checks`; `index::build(build, version, pins, checks)`. The `package` command now reads `<build>/overlap.json`. Task 4 sets the run report against `Previous::checks`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/results.rs
//! OUT-1b and CHK-8: a build's check results are the overlap check's pairs and share and the share of
//! the catalog's part numbers that reach a published shape.

use brick_part_data::checks::overlap::{self, Overlap, Report};
use brick_part_data::checks::results::{self, Checks, Coverage, OverlapResult, coverage};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}

#[test]
fn coverage_is_the_share_of_part_numbers_the_catalog_gives_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001", "file": "3001", "matched": "mapping" },
        { "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" },
        { "number": "3002" },
        { "number": "bb0001" },
    ] });
    write_files(dir.path(), &[("catalog.json", &catalog.to_string())]);
    assert_eq!(
        coverage(&dir.path().join("catalog.json")).unwrap(),
        Coverage {
            percent: 50.0,
            reached: 2,
            parts: 4
        }
    );
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert_eq!(coverage(&dir.path().join("catalog.json")).unwrap().percent, 0.0);
    write_files(dir.path(), &[("catalog.json", r#"{ "colors": [] }"#)]);
    assert!(
        coverage(&dir.path().join("catalog.json"))
            .unwrap_err()
            .to_string()
            .ends_with("has no list of parts")
    );
}

#[test]
fn reads_what_the_overlap_check_and_the_tables_command_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let report = Report {
        percent: 25.0,
        checked: 4,
        overlapping: vec![overlap("10030-1.mpd", "3001", "3003")],
        limit: Some(1.1),
        ..Report::default()
    };
    overlap::write(&report, dir.path()).unwrap();
    write_files(
        dir.path(),
        &[(
            "catalog.json",
            r#"{ "parts": [ { "number": "3001", "file": "3001" } ] }"#,
        )],
    );
    assert_eq!(
        results::read(dir.path()).unwrap(),
        Checks {
            overlap: OverlapResult {
                percent: 25.0,
                checked: 4,
                overlapping: vec![overlap("10030-1.mpd", "3001", "3003")],
            },
            coverage: Coverage {
                percent: 100.0,
                reached: 1,
                parts: 1
            },
        }
    );
}

#[test]
fn refuses_a_build_the_overlap_check_has_not_run_on() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("catalog.json", r#"{ "parts": [] }"#)]);
    assert!(format!("{:#}", results::read(dir.path()).unwrap_err()).contains("overlap.json"));
}
```

```rust edit path=tests/index.rs
<<<<<<< find
use brick_part_data::package::index::{self, FORMAT_VERSION, OutputFile};
=======
use brick_part_data::checks::results::{Checks, Coverage};
use brick_part_data::package::index::{self, FORMAT_VERSION, OutputFile};
>>>>>>> replace
<<<<<<< find
fn grids() -> Value {
=======
fn checks() -> Checks {
    Checks {
        coverage: Coverage {
            percent: 50.0,
            reached: 1,
            parts: 2,
        },
        ..Checks::default()
    }
}

fn grids() -> Value {
>>>>>>> replace
<<<<<<< find
    let index = index::build(dir.path(), Version::parse("1.0.0").unwrap(), &pins()).unwrap();
=======
    let index = index::build(dir.path(), Version::parse("1.0.0").unwrap(), &pins(), checks()).unwrap();
>>>>>>> replace
<<<<<<< find
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
=======
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
    assert_eq!(
        written["checks"],
        json!({ "overlap": { "percent": 0.0, "checked": 0, "overlapping": [] },
                "coverage": { "percent": 50.0, "reached": 1, "parts": 2 } })
    );
    let previous = index::read_previous(&dir.path().join("index.json")).unwrap();
    assert_eq!(previous.checks, checks());
>>>>>>> replace
<<<<<<< find
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "3002 is in shapes.json but not in grids.json");
=======
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "3002 is in shapes.json but not in grids.json");
>>>>>>> replace
<<<<<<< find
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "3003 is in grids.json but not in shapes.json");
=======
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "3003 is in grids.json but not in shapes.json");
>>>>>>> replace
<<<<<<< find
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "grids.json lists 3001 twice");
=======
    let error = index::build(dir.path(), version, &pins(), checks())
        .unwrap_err()
        .to_string();
    assert_eq!(error, "grids.json lists 3001 twice");
>>>>>>> replace
<<<<<<< find
    let mut earlier = serde_json::to_value(pins()).unwrap();
    let index = json!({ "format_version": 1, "version": "1.2.0", "sources": earlier.clone(), "added_later": true,
=======
    let mut earlier = serde_json::to_value(pins()).unwrap();
    let checks = json!({ "overlap": { "percent": 1.0, "checked": 100,
                                       "overlapping": [ { "model": "m.mpd", "parts": ["3001", "3003"], "pairs": 1 } ] },
                         "coverage": { "percent": 50.0, "reached": 1, "parts": 2 } });
    let index = json!({ "format_version": 1, "version": "1.2.0", "sources": earlier.clone(), "added_later": true,
                        "checks": checks,
>>>>>>> replace
<<<<<<< find
    assert_eq!(previous.parts[0].grid.as_deref(), Some("g1"));
=======
    assert_eq!(previous.parts[0].grid.as_deref(), Some("g1"));
    assert_eq!(previous.checks.overlap.overlapping[0].parts, ["3001", "3003"]);
    assert_eq!(previous.checks.coverage.reached, 1);
>>>>>>> replace
```

```rust edit path=tests/changes.rs
<<<<<<< find
use brick_part_data::package::changes::{self, Changed};
=======
use brick_part_data::checks::results::Checks;
use brick_part_data::package::changes::{self, Changed};
>>>>>>> replace
<<<<<<< find
        sources: read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
=======
        sources: read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
        checks: Checks::default(),
>>>>>>> replace
<<<<<<< find
        "format_version": 1, "version": "1.0.0", "sources": {},
=======
        "format_version": 1, "version": "1.0.0", "sources": {},
        "checks": serde_json::to_value(Checks::default()).unwrap(),
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
use brick_part_data::ldraw::library::Library;
=======
use brick_part_data::checks::results::Checks;
use brick_part_data::ldraw::library::Library;
>>>>>>> replace
<<<<<<< find
        sources: pins(),
        parts: vec![
=======
        sources: pins(),
        checks: Checks::default(),
        parts: vec![
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
=======
const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// The committed limits, which set none yet.
const LIMITS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/limits.json");
>>>>>>> replace
<<<<<<< find
/// Runs the shapes, connections, grids and tables commands into `out`, on `threads` threads.
fn build(dir: &Path, out: &str, threads: &str) {
    let steps: [&[&str]; 4] = [
=======
/// Runs the shapes, connections, grids, tables and overlap commands into `out`, on `threads`
/// threads. The pins name set models this folder does not keep, so the overlap check reads none.
fn build(dir: &Path, out: &str, threads: &str) {
    let steps: [&[&str]; 5] = [
>>>>>>> replace
<<<<<<< find
            &format!("{out}/shapes.json"),
            "--out",
            out,
        ],
    ];
=======
            &format!("{out}/shapes.json"),
            "--out",
            out,
        ],
        &[
            "overlap",
            "--build",
            out,
            "--models",
            "models",
            "--pins",
            "pins.json",
            "--limits",
            LIMITS,
        ],
    ];
>>>>>>> replace
<<<<<<< find
    assert_eq!(index["parts"][0]["credits"], json!({ "CC BY 4.0": ["Alice", "Dave"] }));
=======
    assert_eq!(index["parts"][0]["credits"], json!({ "CC BY 4.0": ["Alice", "Dave"] }));
    assert_eq!(
        index["checks"],
        json!({ "overlap": { "percent": 0.0, "checked": 0, "overlapping": [] },
                "coverage": { "percent": 100.0, "reached": 1, "parts": 1 } })
    );
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test results --test index --test changes --test credits --test package
```

Expected: it does not compile: `checks` has no `results` module, and `Index` has no field `checks`.

- [ ] **Step 3: Write the code**

```rust edit path=src/checks.rs
<<<<<<< find
pub mod overlap;
=======
pub mod overlap;
pub mod results;
>>>>>>> replace
```

```rust path=src/checks/results.rs
//! The check results a build records in its index, for the next build to compare against: the
//! pairs that share a cube on the set models and their share (CHK-7), and the share of the catalog's
//! part numbers that reach a published shape (CHK-8) (OUT-1b). Their names and meaning are kept in
//! every format version (OUT-1c).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checks::overlap::{self, Overlap, percent};
use crate::tables::catalog::CATALOG_FILE;

/// The check results of a build.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Checks {
    /// The solid grids on the set models (CHK-7).
    pub overlap: OverlapResult,
    /// The catalog's part numbers that reach a published shape (CHK-8).
    pub coverage: Coverage,
}

/// What CHK-7 found, as a later build compares it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OverlapResult {
    /// The share of checked pairs that share a cube, in percent.
    pub percent: f64,
    /// How many pairs were checked.
    pub checked: u64,
    /// The pairs that share a cube.
    pub overlapping: Vec<Overlap>,
}

/// How many of the catalog's part numbers reach a published shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    /// Their share, in percent.
    pub percent: f64,
    /// How many reach one.
    pub reached: u64,
    /// How many part numbers the catalog holds.
    pub parts: u64,
}

/// Reads the check results of the build in `build`: what the overlap check and the tables command
/// wrote there.
///
/// # Errors
///
/// Fails when the overlap report or the catalog table cannot be read.
pub fn read(build: &Path) -> Result<Checks> {
    let report = overlap::read(build)?;
    Ok(Checks {
        overlap: OverlapResult {
            percent: report.percent,
            checked: report.checked,
            overlapping: report.overlapping,
        },
        coverage: coverage(&build.join(CATALOG_FILE))?,
    })
}

/// The share of the part numbers in the catalog table at `path` that reach a published shape: those
/// the table gives a file.
///
/// # Errors
///
/// Fails when the file cannot be read or holds no list of parts.
pub fn coverage(path: &Path) -> Result<Coverage> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", path.display()))?;
    let Some(parts) = table["parts"].as_array() else {
        bail!("{} has no list of parts", path.display());
    };
    let reached = u64::try_from(parts.iter().filter(|part| part.get("file").is_some()).count())?;
    let parts = u64::try_from(parts.len())?;
    Ok(Coverage {
        percent: percent(reached, parts),
        reached,
        parts,
    })
}
```

```rust edit path=src/package/index.rs
<<<<<<< find
//! description, its credits, each of its files with their checksums, and why it lacks any output
//! (OUT-1, OUT-1a, OUT-1c, OUT-2).
=======
//! description, its credits, each of its files with their checksums, and why it lacks any output,
//! and the check results a later build compares against (OUT-1, OUT-1a, OUT-1b, OUT-1c, OUT-2).
>>>>>>> replace
<<<<<<< find
use crate::connections::convert as connections;
=======
use crate::checks::results::Checks;
use crate::connections::convert as connections;
>>>>>>> replace
<<<<<<< find
    /// Each source's version and checksums, as the pins file gives them (OUT-1a).
    pub sources: Pins,
=======
    /// Each source's version and checksums, as the pins file gives them (OUT-1a).
    pub sources: Pins,
    /// The check results a later build compares against (OUT-1b).
    pub checks: Checks,
>>>>>>> replace
<<<<<<< find
/// `build`, for release `version` of the sources `pins`.
///
/// # Errors
///
/// Fails when a list is missing or does not read, or when the three do not list the same parts.
pub fn build(build: &Path, version: Version, pins: &Pins) -> Result<Index> {
=======
/// `build`, for release `version` of the sources `pins`, with the build's check results.
///
/// # Errors
///
/// Fails when a list is missing or does not read, or when the three do not list the same parts.
pub fn build(build: &Path, version: Version, pins: &Pins, checks: Checks) -> Result<Index> {
>>>>>>> replace
<<<<<<< find
        sources: pins.clone(),
        parts,
=======
        sources: pins.clone(),
        checks,
        parts,
>>>>>>> replace
<<<<<<< find
    /// Its sources, as its pins file gave them.
    pub sources: serde_json::Value,
=======
    /// Its sources, as its pins file gave them.
    pub sources: serde_json::Value,
    /// Its check results (OUT-1b).
    pub checks: Checks,
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::overlap;
=======
use brick_part_data::checks::{overlap, results};
>>>>>>> replace
<<<<<<< find
    let index = index::build(build, version, &pins)?;
=======
    let index = index::build(build, version, &pins, results::read(build)?)?;
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
From the folder those four commands wrote into, the unpacked LDraw library and Shadow Library, the
pins file, and the release's version:
=======
From the folder those four commands and the `overlap` command below wrote into, the unpacked LDraw
library and Shadow Library, the pins file, and the release's version:
>>>>>>> replace
<<<<<<< find
authors and licenses, and why it lacks any output; it also records the converter's commit, the Rust
toolchain and the pins it was built from.
=======
authors and licenses, and why it lacks any output; it also records the converter's commit, the Rust
toolchain and the pins it was built from, and the check results the next release compares against:
the overlap check's share and pairs, and the share of Rebrickable's part numbers that reach a shape.
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test results --test index --test changes --test credits --test package
```

Expected: results 3, index 6, changes 3, credits 4 and package 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/results.rs tests/index.rs tests/changes.rs tests/credits.rs tests/package.rs src/checks.rs src/checks/results.rs src/package/index.rs src/main.rs README.md
git commit -m "feat(package): record the check results in the index"
```

Expected: one commit.

### Task 4: Write the run report

**Implements:** RUN-3, CHK-8

**Test:** `cargo test --locked --test run_report`

**Files:** `tests/run_report.rs`, `src/checks.rs`, `src/checks/report.rs`

**Interfaces:**
- Consumes: Task 2's `checks::overlap::{read, Report, Overlap}`; Task 3's `checks::results::{coverage, Coverage}` and `Previous::checks`; `references::check::{Report, REPORT_FILE}` from plan 7; the lists of plans 2 to 5 and the change list of plan 6, by their file names.
- Produces: `checks::report::{REPORT_FILE, RunReport, Sources, Counts, Failed, OffPoint, References, CoverageAgainst, OverlapAgainst, Largest, Run, processor, peak_memory, build, write}`, with `Run::measure`: `build(build, previous, run) -> Result<RunReport>` and `write(report, out)`. Task 5 writes it beside the archive; plan 9's review page reads it.

- [ ] **Step 1: Write the failing test**

```rust path=tests/run_report.rs
//! RUN-3: the run report gives the sources, the counts, every failed part, what each check found
//! against the release before, the largest files, and how the run went.

use std::path::Path;

use brick_part_data::checks::overlap::{self, Overlap, Report};
use brick_part_data::checks::report::{self, Failed, Largest, OffPoint, Run, peak_memory, processor};
use brick_part_data::package::index::Previous;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn pins() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}

fn run() -> Run {
    Run {
        seconds: 61.5,
        processor: Some("A processor".to_owned()),
        threads: 4,
        peak_memory_bytes: Some(1024),
    }
}

/// A build of three parts: 3001 with every output, 3002 too big for a grid and given no connection
/// points, 3003 whose shape failed; with what every step and check wrote.
fn build(dir: &Path) {
    let index = json!({ "format_version": 1, "version": "1.1.0", "sources": pins(), "parts": [
        { "name": "3001", "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
          "grid": { "file": "grids/3001.grid" } },
        { "name": "3002", "shape": { "file": "shapes/3002.glb" },
          "missing": { "connections": "the Shadow Library gives it no connection points",
                       "grid": "its grid would have 200000000 cubes, more than the 120000000 allowed" } },
        { "name": "3003", "missing": { "shape": "a reference loop", "connections": "a reference loop",
                                       "grid": "a reference loop" } },
    ] });
    let shapes = json!({ "parts": [
        { "name": "3001", "shape": { "step": 0.015_625, "zero_area": 2, "duplicates": 1 } },
        { "name": "3002", "shape": { "step": 0.031_25, "zero_area": 0, "duplicates": 3 } },
        { "name": "3003", "missing": "a reference loop" },
    ] });
    let grids = json!({ "parts": [
        { "name": "3001", "grid": { "suspect": true } }, { "name": "3002" }, { "name": "3003" },
    ] });
    let connections = json!({ "parts": [
        { "name": "3001", "connections": { "updated_after_shadow": "2026-11",
          "off_part": [ { "point": 3, "reason": "more than 8 LDU from the part's surface" } ] } },
        { "name": "3002" }, { "name": "3003" },
    ] });
    let tables = json!({ "left_out": [ { "name": "4000", "reason": "its chain comes back on itself" } ],
                         "dropped": [] });
    let changes = json!({ "previous": "1.0.0", "added": ["3003"], "removed": [], "renamed": [],
                          "changed": [ { "name": "3001", "outputs": ["grid"] } ], "dropped_renames": [] });
    let references = json!({ "shapes": [
        { "part": "3001", "made_by": "the spikes' Python converter" },
        { "part": "3002", "made_by": "the converter at abc", "stale": ["stud.dat"], "problem": "CHK-2: moved" },
    ], "points": [], "placements": [] });
    let catalog = json!({ "parts": [ { "number": "3001", "file": "3001" }, { "number": "x" } ] });
    write_files(
        dir,
        &[
            ("index.json", &index.to_string()),
            ("shapes.json", &shapes.to_string()),
            ("grids.json", &grids.to_string()),
            ("connections.json", &connections.to_string()),
            ("tables.json", &tables.to_string()),
            ("changes.json", &changes.to_string()),
            ("references.json", &references.to_string()),
            ("catalog.json", &catalog.to_string()),
            ("shapes/3001.glb", "1234567890"),
            ("shapes/3002.glb", "12345678901234567890"),
            ("connections/3001.json", "{}"),
            ("grids/3001.grid", "12345"),
        ],
    );
    let report = Report {
        percent: 50.0,
        checked: 4,
        overlapping: vec![
            overlap("10030-1.mpd", "3001", "3001"),
            overlap("10030-1.mpd", "3001", "3002"),
        ],
        ..Report::default()
    };
    overlap::write(&report, dir).unwrap();
}

fn previous() -> Previous {
    serde_json::from_value(json!({
        "format_version": 1, "version": "1.0.0", "sources": pins(), "parts": [],
        "checks": { "overlap": { "percent": 25.0, "checked": 4,
                                 "overlapping": [ { "model": "10030-1.mpd", "parts": ["3001", "3001"], "pairs": 1 } ] },
                    "coverage": { "percent": 40.0, "reached": 2, "parts": 5 } }
    }))
    .unwrap()
}

#[test]
fn reports_the_counts_and_every_failed_part() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), Some(&previous()), run()).unwrap();
    assert_eq!(report.version, "1.1.0");
    assert_eq!(report.previous.as_deref(), Some("1.0.0"));
    assert_eq!(report.sources.release, "sources-2026-12-15-1");
    assert_eq!(report.sources.ldraw, "2026-11");
    assert_eq!(
        report.sources.shadow,
        "commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of 2026-09-10, covering LDraw up to 2026-08"
    );
    assert_eq!(
        (
            report.counts.parts,
            report.counts.shapes,
            report.counts.connections,
            report.counts.grids
        ),
        (3, 2, 1, 1)
    );
    let failed = |part: &str, output: &str, reason: &str| Failed {
        part: part.to_owned(),
        output: output.to_owned(),
        reason: reason.to_owned(),
    };
    assert_eq!(
        report.failed,
        [
            failed(
                "3002",
                "grid",
                "its grid would have 200000000 cubes, more than the 120000000 allowed"
            ),
            failed("3003", "shape", "a reference loop"),
            failed("3003", "connections", "a reference loop"),
            failed("3003", "grid", "a reference loop"),
        ]
    );
}

#[test]
fn reports_what_each_check_found() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), Some(&previous()), run()).unwrap();
    assert_eq!(report.suspect_grids, ["3001"]);
    assert_eq!(report.coarser_steps, [("3002".to_owned(), 0.031_25)].into());
    assert_eq!(
        report.dropped_triangles,
        [("duplicates".to_owned(), 4), ("zero_area".to_owned(), 2)].into()
    );
    assert_eq!(
        report.points_off_part,
        [OffPoint {
            part: "3001".to_owned(),
            point: 3,
            reason: "more than 8 LDU from the part's surface".to_owned()
        }]
    );
    assert_eq!(
        report.updated_after_shadow,
        [("3001".to_owned(), "2026-11".to_owned())].into()
    );
    assert_eq!(report.renames_left_out[0]["name"], "4000");
    assert_eq!(report.changes["added"], 1);
    assert_eq!(report.changes["changed"], 1);
    assert_eq!(report.changes["removed"], 0);
    assert_eq!(report.references.made_by_python, [1, 2]);
    assert_eq!(
        report.references.report.stale_parts().into_iter().collect::<Vec<_>>(),
        ["3002"]
    );
}

#[test]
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
        first.overlap.new.is_empty(),
        "the first release has nothing to set its overlaps against"
    );
}

#[test]
fn lists_the_largest_files_and_how_the_run_went() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let report = report::build(dir.path(), None, run()).unwrap();
    let largest = |file: &str, bytes: u64| Largest {
        file: file.to_owned(),
        bytes,
    };
    assert_eq!(
        report.largest,
        [
            largest("shapes/3002.glb", 20),
            largest("shapes/3001.glb", 10),
            largest("grids/3001.grid", 5),
            largest("connections/3001.json", 2),
        ]
    );
    assert_eq!(report.run, run());
    report::write(&report, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("run-report.json")).unwrap()).unwrap();
    assert_eq!(
        written["run"],
        json!({ "seconds": 61.5, "processor": "A processor", "threads": 4, "peak_memory_bytes": 1024 })
    );
    assert_eq!(written["coverage"]["percent"], 50.0);
    assert_eq!(written["overlap"]["checked"], 4);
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

#[test]
fn reads_the_processor_and_the_peak_memory_from_proc() {
    let cpuinfo = "processor\t: 0\nvendor_id\t: Some\nmodel name\t: A 16-core processor\n\nprocessor\t: 1\n\
                   model name\t: A 16-core processor\n";
    assert_eq!(processor(cpuinfo).as_deref(), Some("A 16-core processor"));
    assert_eq!(processor("processor\t: 0\n"), None);
    let status = "Name:\tbrick-part-data\nVmPeak:\t  900000 kB\nVmHWM:\t  123456 kB\nVmRSS:\t   1000 kB\n";
    assert_eq!(peak_memory(status), Some(123_456 * 1024));
    assert_eq!(peak_memory("Name:\tx\n"), None);
    let run = Run::measure(std::time::Instant::now());
    assert!(run.threads >= 1);
    if cfg!(target_os = "linux") {
        assert!(run.processor.is_some() && run.peak_memory_bytes.is_some());
    }
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test run_report
```

Expected: it does not compile: `checks` has no `report` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/checks.rs
<<<<<<< find
pub mod overlap;
=======
pub mod overlap;
pub mod report;
>>>>>>> replace
```

```rust path=src/checks/report.rs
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
pub const REPORT_FILE: &str = "run-report.json";
/// How many of the largest files the report lists.
const LARGEST: usize = 10;
/// The finest step between a shape's stored positions, in LDU: a shape with a coarser one is listed.
const FINEST_STEP: f64 = 1.0 / 64.0;

/// The run report.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunReport {
    /// The release version.
    pub version: String,
    /// The version of the release before, none for the first release.
    pub previous: Option<String>,
    /// Each source's version.
    pub sources: Sources,
    /// How many parts were converted, and how many have each output.
    pub counts: Counts,
    /// Every output a part lacks for a failure, with why (RUN-2). A part the Shadow Library gives no
    /// connection points is not one.
    pub failed: Vec<Failed>,
    /// The parts whose grids are suspect (OUT-5a).
    pub suspect_grids: Vec<String>,
    /// The parts too big for a step of 1/64 LDU, with the step their shapes use (OUT-3).
    pub coarser_steps: BTreeMap<String, f64>,
    /// How many resolved triangles the shapes dropped, by why (CHK-1).
    pub dropped_triangles: BTreeMap<String, u64>,
    /// Every connection point off its part (CHK-4).
    pub points_off_part: Vec<OffPoint>,
    /// The parts with connection points whose own file was updated after the update the Shadow
    /// Library covers, by part, with that update (CHK-4a).
    pub updated_after_shadow: BTreeMap<String, String>,
    /// The files left out of the renames table, with why, as the tables command wrote them (TBL-4).
    pub renames_left_out: Vec<serde_json::Value>,
    /// The change list in short: how many parts it lists of each kind (PKG-4).
    pub changes: BTreeMap<String, usize>,
    /// What the reference checks found (CHK-2, CHK-2a, CHK-5, CHK-6).
    pub references: References,
    /// The share of the catalog's part numbers that reach a published shape, against the release
    /// before (CHK-8).
    pub coverage: CoverageAgainst,
    /// What the overlap check found, against the release before (CHK-7).
    pub overlap: OverlapAgainst,
    /// The largest of the parts' files.
    pub largest: Vec<Largest>,
    /// How the run went.
    pub run: Run,
}

/// The version of each source, from the pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sources {
    /// The sources release.
    pub release: String,
    /// The last LDraw update the library holds.
    pub ldraw: String,
    /// The Shadow Library's commit, its date and the last LDraw update it covers.
    pub shadow: String,
    /// The day Rebrickable's files were downloaded.
    pub rebrickable: String,
    /// The day the set models were downloaded.
    pub models: String,
}

/// How many parts were converted, and how many have each output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// Every converted part.
    pub parts: usize,
    /// Those with a shape.
    pub shapes: usize,
    /// Those with connection points.
    pub connections: usize,
    /// Those with a solid grid.
    pub grids: usize,
}

/// An output a part lacks, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failed {
    /// The part.
    pub part: String,
    /// The output: `shape`, `connections` or `grid`.
    pub output: String,
    /// Why it lacks it.
    pub reason: String,
}

/// A connection point off its part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OffPoint {
    /// The part.
    pub part: String,
    /// The point's place in the part's list.
    pub point: u64,
    /// Why it is off the part.
    pub reason: String,
}

/// What the reference checks found.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct References {
    /// Each reference and placement, as the reference checks wrote them.
    #[serde(flatten)]
    pub report: references::Report,
    /// How many shape references the spikes' Python converter still made, of how many (CHK-2a).
    pub made_by_python: [usize; 2],
}

/// The coverage, and the release before's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CoverageAgainst {
    /// This build's.
    #[serde(flatten)]
    pub coverage: Coverage,
    /// The release before's share, in percent.
    pub previous_percent: Option<f64>,
}

/// What the overlap check found, and what is new since the release before.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OverlapAgainst {
    /// What it found.
    #[serde(flatten)]
    pub report: overlap::Report,
    /// The release before's share, in percent.
    pub previous_percent: Option<f64>,
    /// The overlapping pairs the release before did not have; none for the first release.
    pub new: Vec<Overlap>,
}

/// One of the largest files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Largest {
    /// Its path inside the archive's folder.
    pub file: String,
    /// Its size in bytes.
    pub bytes: u64,
}

/// How the run went: its wall time, the processor and threads it ran on, and its peak memory.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
    /// The wall time, in seconds.
    pub seconds: f64,
    /// The processor, when it could be told.
    pub processor: Option<String>,
    /// How many threads the conversion ran on.
    pub threads: usize,
    /// The most memory the program held at once, in bytes, when it could be told.
    pub peak_memory_bytes: Option<u64>,
}

impl Run {
    /// How the run that started at `started` has gone so far. The processor and the peak memory are
    /// read from Linux's `/proc`, and are none elsewhere.
    #[must_use]
    pub fn measure(started: Instant) -> Self {
        Self {
            seconds: started.elapsed().as_secs_f64(),
            processor: fs::read_to_string("/proc/cpuinfo")
                .ok()
                .and_then(|text| processor(&text)),
            threads: rayon::current_num_threads(),
            peak_memory_bytes: fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|text| peak_memory(&text)),
        }
    }
}

/// The processor's name, from the text of Linux's `/proc/cpuinfo`: its first `model name`.
#[must_use]
pub fn processor(cpuinfo: &str) -> Option<String> {
    cpuinfo.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == "model name").then(|| value.trim().to_owned())
    })
}

/// The most memory the process has held at once, in bytes, from the text of Linux's
/// `/proc/self/status`: its `VmHWM` line, in kB.
#[must_use]
pub fn peak_memory(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kilobytes.checked_mul(1024)
}

/// The index as the run report reads it.
#[derive(Deserialize)]
struct IndexView {
    version: String,
    sources: Pins,
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    shape: Option<FileView>,
    connections: Option<FileView>,
    grid: Option<FileView>,
    #[serde(default)]
    missing: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct FileView {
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
    let (python, shapes) = references.made_by_python();
    let overlap = overlap::read(build)?;
    let tables: serde_json::Value = read(&build.join(renames::REPORT_FILE))?;
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let mut report = RunReport {
        version: index.version,
        previous: previous.map(|previous| previous.version.clone()),
        sources: Sources {
            release: sources.release,
            ldraw: sources.ldraw.version,
            shadow: format!(
                "commit {} of {}, covering LDraw up to {}",
                sources.shadow.commit, sources.shadow.date, sources.shadow.covers
            ),
            rebrickable: sources.rebrickable.version,
            models: sources.models.version,
        },
        counts: Counts::default(),
        failed: Vec::new(),
        suspect_grids: Vec::new(),
        coarser_steps: BTreeMap::new(),
        dropped_triangles: BTreeMap::new(),
        points_off_part: Vec::new(),
        updated_after_shadow: BTreeMap::new(),
        renames_left_out: tables["left_out"].as_array().cloned().unwrap_or_default(),
        changes: ["added", "removed", "renamed", "changed", "dropped_renames"]
            .into_iter()
            .map(|kind| (kind.to_owned(), changes[kind].as_array().map_or(0, Vec::len)))
            .collect(),
        references: References {
            report: references,
            made_by_python: [python, shapes],
        },
        coverage: CoverageAgainst {
            coverage: results::coverage(&build.join(CATALOG_FILE))?,
            previous_percent: previous.map(|previous| previous.checks.coverage.percent),
        },
        overlap: OverlapAgainst {
            new: previous.map_or_else(Vec::new, |previous| new_overlaps(previous, &overlap.overlapping)),
            previous_percent: previous.map(|previous| previous.checks.overlap.percent),
            report: overlap,
        },
        largest: Vec::new(),
        run,
    };
    let files = count_parts(index.parts, &mut report);
    report.largest = largest(build, files)?;
    read_lists(build, &mut report)?;
    Ok(report)
}

/// The overlapping pairs in `now` that the release before, `previous`, did not have.
fn new_overlaps(previous: &Previous, now: &[Overlap]) -> Vec<Overlap> {
    let before: BTreeSet<(&str, &[String; 2])> = previous
        .checks
        .overlap
        .overlapping
        .iter()
        .map(|overlap| (overlap.model.as_str(), &overlap.parts))
        .collect();
    now.iter()
        .filter(|overlap| !before.contains(&(overlap.model.as_str(), &overlap.parts)))
        .cloned()
        .collect()
}

/// Counts the parts with each output into `report`, and lists every output each part lacks for a
/// failure. Returns the parts' files.
fn count_parts(parts: Vec<PartView>, report: &mut RunReport) -> Vec<String> {
    let mut files = Vec::new();
    for part in parts {
        report.counts.parts += 1;
        for (output, file, count) in [
            ("shape", &part.shape, &mut report.counts.shapes),
            ("connections", &part.connections, &mut report.counts.connections),
            ("grid", &part.grid, &mut report.counts.grids),
        ] {
            if let Some(file) = file {
                *count += 1;
                files.push(file.file.clone());
            } else if let Some(reason) = part.missing.get(output).filter(|reason| *reason != NO_POINTS) {
                report.failed.push(Failed {
                    part: part.name.clone(),
                    output: output.to_owned(),
                    reason: reason.clone(),
                });
            }
        }
    }
    files
}

/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, and the points off their parts and the
/// parts updated after the Shadow Library.
fn read_lists(build: &Path, report: &mut RunReport) -> Result<()> {
    for part in listed(build, shapes::LIST_FILE)? {
        let shape = &part["shape"];
        if let Some(step) = shape["step"].as_f64().filter(|step| *step > FINEST_STEP) {
            report.coarser_steps.insert(name(&part), step);
        }
        for dropped in ["zero_area", "duplicates"] {
            *report.dropped_triangles.entry(dropped.to_owned()).or_default() += shape[dropped].as_u64().unwrap_or(0);
        }
    }
    for part in listed(build, grids::LIST_FILE)? {
        if part["grid"]["suspect"].as_bool() == Some(true) {
            report.suspect_grids.push(name(&part));
        }
    }
    for part in listed(build, connections::LIST_FILE)? {
        let points = &part["connections"];
        for off in points["off_part"].as_array().into_iter().flatten() {
            report.points_off_part.push(OffPoint {
                part: name(&part),
                point: off["point"].as_u64().unwrap_or_default(),
                reason: off["reason"].as_str().unwrap_or_default().to_owned(),
            });
        }
        if let Some(update) = points["updated_after_shadow"].as_str() {
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
    }
    Ok(())
}

/// Writes the report into `out`, the folder the archive is written into, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(report: &RunReport, out: &Path) -> Result<()> {
    let path = out.join(REPORT_FILE);
    let mut text = serde_json::to_string_pretty(report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// The `LARGEST` largest of `files` inside `build`, largest first.
fn largest(build: &Path, files: Vec<String>) -> Result<Vec<Largest>> {
    let mut sized = Vec::with_capacity(files.len());
    for file in files {
        let path = build.join(&file);
        let bytes = fs::metadata(&path)
            .with_context(|| format!("reading {}", path.display()))?
            .len();
        sized.push(Largest { file, bytes });
    }
    sized.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.file.cmp(&b.file)));
    sized.truncate(LARGEST);
    Ok(sized)
}

/// The parts a step listed in its list file.
fn listed(build: &Path, file: &str) -> Result<Vec<serde_json::Value>> {
    let list: serde_json::Value = read(&build.join(file))?;
    Ok(list["parts"].as_array().cloned().unwrap_or_default())
}

fn name(part: &serde_json::Value) -> String {
    part["name"].as_str().unwrap_or_default().to_owned()
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test run_report
```

Expected: 6 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/run_report.rs src/checks.rs src/checks/report.rs
git commit -m "feat(checks): write the run report of a build"
```

Expected: one commit.

### Task 5: Build a whole release in one command

**Implements:** RUN-1, RUN-2, RUN-3

**Test:** `cargo test --locked --test build`

**Files:** `tests/build.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: every command's function in `src/main.rs`; `sources::pins::{read_pins, Pins::verify, LDRAW_FILE, SHADOW_FILE}` and `sources::archive::{unpack_zip, Limits}` from plan 1; `package::index::{read_previous, INDEX_FILE}` and `package::version::check` from plan 6; Task 4's `checks::report::{build, write, Run}`.
- Produces: the command `build --sources --pins --version [--previous] [--references] [--limits] --work --out`, which writes `<out>/part-data-<version>.zip`, `<out>/SHA256SUMS` and `<out>/run-report.json`, and fails, once they are written, when the reference checks or the overlap check fail. Plan 10's workflow runs it.

The `references check` command's printing moves into a function both it and `build` call, and `package`'s version check into one `build` also calls before any work; neither changes what the command does.

- [ ] **Step 1: Write the failing test**

```rust path=tests/build.rs
//! RUN-1, RUN-2 and RUN-3: the build command makes a release from the kept sources in one run, writes
//! the run report beside its archive, and fails only once all is written, when a reference check or
//! the overlap check fails; it refuses sources that do not match their pins before any work.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::sources::pins::{sha256_bytes, sha256_file};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write no link into an archive")]
mod common;
use common::{Entry, write_files, write_gz, write_zip};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
const REBRICKABLE: [&str; 5] = [
    "parts.csv.gz",
    "colors.csv.gz",
    "part_mappings.csv.gz",
    "color_mappings.csv.gz",
    "part_relationships.csv.gz",
];

/// The faces of a closed box from `low` to `high`, as LDraw quads.
fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    [
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y1} {z0} {x0} {y1} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x1} {y0} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"),
    ]
    .join("\n")
        + "\n"
}

/// The 1x2 brick's file.
fn small() -> String {
    part("Brick  1 x  2", &cuboid([-20, 0, -10], [20, 24, 10]))
}

fn part(description: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
         0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// The kept sources in `dir/sources`, as a sources release keeps them, with their pins: an LDraw
/// library of a 2x2 brick, a 1x2 brick and a redirect to the 2x2; a Shadow Library that gives the
/// 2x2 a stud; Rebrickable's files; and a set model that stacks two 2x2 bricks, one through the
/// redirect, and puts the 1x2 inside the lower one. Also empty references and no limit.
fn sources(dir: &Path) {
    let sources = dir.join("sources");
    fs::create_dir_all(&sources).unwrap();
    let brick = part("Brick  2 x  2", &cuboid([-20, 0, -20], [20, 24, 20]));
    let small = small();
    let moved = part("~Moved to 3003", &format!("1 16 0 0 0 {IDENTITY} 3003.dat\n"));
    write_zip(
        &sources.join("complete.zip"),
        &[
            Entry::File("ldraw/parts/3003.dat", brick.as_bytes()),
            Entry::File("ldraw/parts/3004.dat", small.as_bytes()),
            Entry::File("ldraw/parts/3003old.dat", moved.as_bytes()),
            Entry::Folder("ldraw/p/"),
            Entry::File(
                "ldraw/LDConfig.ldr",
                b"0 LDraw.org Configuration File\n0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n",
            ),
            Entry::File("ldraw/CAlicense.txt", b"Attribution 2.0\n"),
            Entry::File("ldraw/CAlicense4.txt", b"Attribution 4.0 International\n"),
        ],
    );
    write_zip(
        &sources.join("shadow-library.zip"),
        &[
            Entry::File(
                "LDCadShadowLibrary-abc/parts/3003.dat",
                b"0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n",
            ),
            Entry::File(
                "LDCadShadowLibrary-abc/LICENSE.md",
                b"Attribution-ShareAlike 4.0 International\n",
            ),
        ],
    );
    let texts = [
        "part_num,name\n3003,Brick 2 x 2\n3004,Brick 1 x 2\n",
        "id,name\n4,Red\n",
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3003old,True\n",
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
        "rel_type,child_part_num,parent_part_num\n",
    ];
    for (name, text) in REBRICKABLE.iter().zip(texts) {
        write_gz(&sources.join(name), text);
    }
    let model = format!(
        "0 A model\n1 4 0 0 0 {IDENTITY} 3003.dat\n1 4 0 -24 0 {IDENTITY} 3003old.dat\n\
         1 4 0 0 0 {IDENTITY} 3004.dat\n"
    );
    write_files(
        dir,
        &[
            ("sources/model.ldr", &model),
            ("references/placements.json", r#"{ "pairs": [] }"#),
            ("limits.json", r#"{ "overlap_percent": null }"#),
        ],
    );
    fs::create_dir_all(dir.join("references/shapes")).unwrap();
    fs::create_dir_all(dir.join("references/points")).unwrap();
    let pinned = |name: &str| json!({ "name": name, "sha256": sha256_file(&sources.join(name)).unwrap() });
    let pins = json!({
        "release": "sources-2026-12-15-1",
        "ldraw": { "version": "2026-11", "files": [pinned("complete.zip")] },
        "shadow": { "commit": "abc", "date": "2026-09-10", "covers": "2026-08", "files": [pinned("shadow-library.zip")] },
        "rebrickable": { "version": "2026-12-15", "files": REBRICKABLE.map(pinned) },
        "models": { "version": "2026-12-15", "files": [pinned("model.ldr")] },
    });
    write_files(dir, &[("pins.json", &pins.to_string())]);
}

fn build(dir: &Path, version: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args([
            "build",
            "--sources",
            "sources",
            "--pins",
            "pins.json",
            "--version",
            version,
        ])
        .args(["--work", "work", "--out", "release"])
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap()
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn builds_a_release_and_its_run_report_from_the_kept_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "1.0.0");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let release = dir.path().join("release");
    for file in ["part-data-1.0.0.zip", "SHA256SUMS", "run-report.json"] {
        assert!(release.join(file).is_file(), "{file}");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "1 models: 1 of 3 pairs checked share a cube, 33.33%; 0 pairs and 0 parts skipped; no limit yet\n"
        ),
        "{stdout}"
    );
    assert!(stdout.contains("1.0.0: built in "), "{stdout}");
    let index = json(&dir.path().join("work/build/index.json"));
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
    assert_eq!(
        index["checks"]["overlap"]["overlapping"],
        json!([ { "model": "model.ldr", "parts": ["3003", "3004"], "pairs": 1 } ])
    );
    assert_eq!(
        index["checks"]["coverage"],
        json!({ "percent": 100.0, "reached": 2, "parts": 2 })
    );
    let report = json(&release.join("run-report.json"));
    assert_eq!(report["version"], "1.0.0");
    assert_eq!(
        report["counts"],
        json!({ "parts": 2, "shapes": 2, "connections": 1, "grids": 2 })
    );
    assert_eq!(report["failed"], json!([]));
    assert_eq!(report["overlap"]["percent"], index["checks"]["overlap"]["percent"]);
    assert_eq!(report["run"]["threads"], 2);
    assert!(report["run"]["seconds"].as_f64().unwrap() > 0.0);
}

#[test]
fn fails_once_all_is_written_when_a_check_fails() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let reference = json!({ "part": "3004", "made_by": "a test", "credits": {}, "triangles": [],
                            "ldraw": { "3004.dat": sha256_bytes(small().as_bytes()) } });
    write_files(
        dir.path(),
        &[
            ("limits.json", r#"{ "overlap_percent": 30.0 }"#),
            ("references/shapes/3004.json", &reference.to_string()),
        ],
    );
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "the build fails: a part differs from its reference, or a placement is wrong; the share of checked \
             pairs that share a cube is above the committed limit"
        ),
        "{stderr}"
    );
    let release = dir.path().join("release");
    assert!(release.join("part-data-1.0.0.zip").is_file());
    assert_eq!(json(&release.join("run-report.json"))["overlap"]["limit"], 30.0);
}

#[test]
fn refuses_before_any_work_sources_that_do_not_match_their_pins() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    write_files(dir.path(), &[("sources/model.ldr", "0 Changed\n")]);
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the sources do not match their pins"));
    assert!(!dir.path().join("work").exists());
}

#[test]
fn refuses_before_any_work_a_version_out_of_order() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = build(dir.path(), "1.1.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("version 1.1.0: "));
    assert!(!dir.path().join("work").exists());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test build
```

Expected: it fails: the program has no `build` command, so every test sees it exit with clap's usage error.

- [ ] **Step 3: Write the code**

```rust edit path=src/main.rs
<<<<<<< find
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::{overlap, results};
=======
use std::process::ExitCode;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::report::{self as run_report, Run};
use brick_part_data::checks::{overlap, results};
>>>>>>> replace
<<<<<<< find
use brick_part_data::sources::pins::{self, PinInputs};
=======
use brick_part_data::sources::pins::{self, PinInputs, Pins};
>>>>>>> replace
<<<<<<< find
use clap::{Parser, Subcommand};
=======
use clap::{Args, Parser, Subcommand};
>>>>>>> replace
<<<<<<< find
        #[arg(long, default_value = overlap::LIMITS_FILE)]
        limits: PathBuf,
    },
}
=======
        #[arg(long, default_value = overlap::LIMITS_FILE)]
        limits: PathBuf,
    },
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report beside it. Fails, once all is
    /// written, when a part differs from a reference that is not stale, a placement is wrong, or the
    /// share of overlapping pairs is above the committed limit.
    Build(BuildArgs),
}

#[derive(Args)]
struct BuildArgs {
    /// The folder holding the kept sources, as the sources release keeps them.
    #[arg(long)]
    sources: PathBuf,
    /// The pins file of those sources.
    #[arg(long)]
    pins: PathBuf,
    /// The release version, MAJOR.MINOR.PATCH.
    #[arg(long)]
    version: String,
    /// The unpacked archive of the release before this one: the folder holding its index and renames
    /// table. None for the first release.
    #[arg(long)]
    previous: Option<PathBuf>,
    /// The folder of references.
    #[arg(long, default_value = "references")]
    references: PathBuf,
    /// The committed limits.
    #[arg(long, default_value = overlap::LIMITS_FILE)]
    limits: PathBuf,
    /// A missing or empty folder to unpack the sources and build the parts in.
    #[arg(long)]
    work: PathBuf,
    /// The folder to write the archive, its `SHA256SUMS` and the run report into.
    #[arg(long)]
    out: PathBuf,
}
>>>>>>> replace
<<<<<<< find
            Ok(())
        }
    }
}

/// Why the build fails when the overlap check does (RUN-2).
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
=======
            Ok(())
        }
        Command::Build(args) => build_release(&args),
    }
}

/// Why the build fails when the overlap check does (RUN-2).
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
/// Why the build fails when the reference checks do (RUN-2).
const DIFFERS: &str = "a part differs from its reference, or a placement is wrong";

fn build_release(args: &BuildArgs) -> Result<()> {
    let started = Instant::now();
    let pins = pins::read_pins(&args.pins)?;
    pins.verify(&args.sources)?;
    let previous_index = args.previous.as_ref().map(|folder| folder.join(index::INDEX_FILE));
    let previous = previous_index.as_deref().map(index::read_previous).transpose()?;
    release_version(&args.version, &pins, previous.as_ref())?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
        bail!("{} is not empty", args.work.display());
    }
    let library = args.work.join("library");
    archive::unpack_zip(&args.sources.join(pins::LDRAW_FILE), &library, Limits::SOURCES)?;
    let shadow_folder = args.work.join("shadow");
    archive::unpack_zip(&args.sources.join(pins::SHADOW_FILE), &shadow_folder, Limits::SOURCES)?;
    let (ldraw, shadow) = (library.join("ldraw"), only_folder(&shadow_folder)?);
    let build = args.work.join("build");
    shapes(&ldraw, &build, &[])?;
    connections(&ldraw, &shadow, &args.pins, &build, &[])?;
    grids(&ldraw, &build, &[])?;
    let previous_renames = args.previous.as_ref().map(|folder| folder.join(renames::RENAMES_FILE));
    let shape_list = build.join(convert::LIST_FILE);
    tables(&ldraw, &args.sources, &shape_list, previous_renames.as_deref(), &build)?;
    let references = references_check(&build, &ldraw, &shadow, &args.references)?;
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    package(
        &build,
        &ldraw,
        &shadow,
        &args.pins,
        &args.version,
        previous_index.as_deref(),
        &args.out,
    )?;
    let report = run_report::build(&build, previous.as_ref(), Run::measure(started))?;
    run_report::write(&report, &args.out)?;
    println!(
        "{}: built in {:.0} s on {} threads, at most {}; the run report is {}",
        report.version,
        report.run.seconds,
        report.run.threads,
        report.run.peak_memory_bytes.map_or_else(
            || "an unknown amount of memory".to_owned(),
            |bytes| format!("{} MB", bytes / 1_000_000)
        ),
        args.out.join(run_report::REPORT_FILE).display()
    );
    let failures: Vec<&str> = [(references.fails(), DIFFERS), (overlap.fails(), ABOVE_LIMIT)]
        .into_iter()
        .filter_map(|(fails, why)| fails.then_some(why))
        .collect();
    if !failures.is_empty() {
        bail!("the build fails: {}", failures.join("; "));
    }
    Ok(())
}

/// The one folder an archive unpacked into `dir`, as GitHub's archive of a commit holds its files.
fn only_folder(dir: &Path) -> Result<PathBuf> {
    let entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<std::io::Result<_>>()?;
    match entries.as_slice() {
        [entry] if entry.file_type()?.is_dir() => Ok(entry.path()),
        _ => bail!("{} holds more than one folder", dir.display()),
    }
}

/// The release version, checked to follow the release before, whose index is `previous` (PKG-3).
fn release_version(version: &str, pins: &Pins, previous: Option<&index::Previous>) -> Result<Version> {
    let version = Version::parse(version)?;
    let before = match previous {
        Some(previous) => Some(version::Previous {
            version: Version::parse(&previous.version)?,
            sources_changed: previous.sources_differ(pins)?,
        }),
        None => None,
    };
    version::check(version, index::FORMAT_VERSION, before)?;
    Ok(version)
}
>>>>>>> replace
<<<<<<< find
            let report =
                references_check::check(&build, &Library::open(&ldraw)?, &Library::open(&shadow)?, &references)?;
            references_check::write(&report, &build)?;
            for (kind, outcome) in report
                .shapes
                .iter()
                .map(|outcome| ("shape", outcome))
                .chain(report.points.iter().map(|outcome| ("connection points", outcome)))
            {
                if !outcome.stale.is_empty() {
                    eprintln!(
                        "{}: {kind} reference stale, made from files changed since: {}",
                        outcome.part,
                        outcome.stale.join(", ")
                    );
                }
                if let Some(problem) = &outcome.problem {
                    eprintln!("{}: {kind}: {problem}", outcome.part);
                }
            }
            for pair in &report.placements {
                if let Some(problem) = &pair.problem {
                    eprintln!("{}: {problem}", pair.name);
                }
            }
            let (python, shapes) = report.made_by_python();
            println!(
                "{shapes} shapes, {} connection points and {} placements compared; {} stale; \
                 {python} of {shapes} shape references made by the spikes' Python converter",
                report.points.len(),
                report.placements.len(),
                report.stale_parts().len()
            );
            if report.fails() {
                bail!("a part differs from its reference, or a placement is wrong");
=======
            if references_check(&build, &ldraw, &shadow, &references)?.fails() {
                bail!("{DIFFERS}");
>>>>>>> replace
<<<<<<< find
fn package(
    build: &Path,
=======
fn references_check(build: &Path, ldraw: &Path, shadow: &Path, references: &Path) -> Result<references_check::Report> {
    let report = references_check::check(build, &Library::open(ldraw)?, &Library::open(shadow)?, references)?;
    references_check::write(&report, build)?;
    for (kind, outcome) in report
        .shapes
        .iter()
        .map(|outcome| ("shape", outcome))
        .chain(report.points.iter().map(|outcome| ("connection points", outcome)))
    {
        if !outcome.stale.is_empty() {
            eprintln!(
                "{}: {kind} reference stale, made from files changed since: {}",
                outcome.part,
                outcome.stale.join(", ")
            );
        }
        if let Some(problem) = &outcome.problem {
            eprintln!("{}: {kind}: {problem}", outcome.part);
        }
    }
    for pair in &report.placements {
        if let Some(problem) = &pair.problem {
            eprintln!("{}: {problem}", pair.name);
        }
    }
    let (python, shapes) = report.made_by_python();
    println!(
        "{shapes} shapes, {} connection points and {} placements compared; {} stale; \
         {python} of {shapes} shape references made by the spikes' Python converter",
        report.points.len(),
        report.placements.len(),
        report.stale_parts().len()
    );
    Ok(report)
}

fn package(
    build: &Path,
>>>>>>> replace
<<<<<<< find
    let version = Version::parse(version)?;
    let pins = pins::read_pins(pins_file)?;
    let previous = previous.map(index::read_previous).transpose()?;
    let before = match &previous {
        Some(previous) => Some(version::Previous {
            version: Version::parse(&previous.version)?,
            sources_changed: previous.sources_differ(&pins)?,
        }),
        None => None,
    };
    version::check(version, index::FORMAT_VERSION, before)?;
=======
    let pins = pins::read_pins(pins_file)?;
    let previous = previous.map(index::read_previous).transpose()?;
    let version = release_version(version, &pins, previous.as_ref())?;
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
Rebrickable's part and color numbers to them, packages it all as a release, and checks a build against
references committed in `references/`. From an unpacked LDraw library, all parts, or one:
=======
Rebrickable's part and color numbers to them, packages it all as a release, checks a build against
references committed in `references/` and its solid grids on real set models, and builds a whole
release in one run, with a report of it. From an unpacked LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
until the first release's share is measured.
=======
until the first release's share is measured.

To build a whole release in one run, from the folder holding the kept sources, as the sources release
keeps them, and the pins file:

```sh
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 \
  --work <empty folder> --out <release>
```

It checks every source against its pins and the version against the release before, unpacks the
libraries into `<empty folder>`, runs each command above on every part, and packages the release into
`<release>`, beside `run-report.json`: the sources, how many parts have each output, every part that
failed one and why, what each check found set against the release before, the ten largest files, and
the run's wall time, processor, threads and peak memory. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
all is written, when a part differs from a reference that is not stale, a placement is wrong, or the
share of overlapping pairs is above the limit.
>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test build
```

Expected: 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/build.rs src/main.rs README.md
git commit -m "feat(build): build a whole release in one command"
```

Expected: one commit.

### Task 6: Build a release from the pinned sources

**Implements:** CHK-7, CHK-8, OUT-1b, RUN-1, RUN-2, RUN-3

**Check:** On the pinned sources release, one `build` command makes release 1.0.0, writes its run report beside the archive, and exits 0, since no limit is committed yet. It prints `13 models: 391 of 127463 pairs checked share a cube, 0.31%; 64041 pairs and 4590 parts skipped; no limit yet`, then `7821 parts; the first release`, the archive's path with `22003 files`, and `1.0.0: built in` the wall time, on the runner's threads, with its peak memory. The owner opens `run-report.json`: `counts` gives 7821 parts, 7821 shapes, 6461 with connection points and 7711 with grids; `failed` lists 110 grids, 34993c01 and 35011c01 as too big and the rest empty; `coverage` is 41.87%, 27,252 of 65,090; `overlap` gives the share, the 178 overlaps, the skipped pairs and parts by why, and no new overlaps; `references` says 61 of 61 shape references made by the Python converter; `largest` lists ten files, the largest grids first; `run` names the processor, the threads and the peak memory. `index.json` in the work folder carries the same coverage and overlaps under `checks`. Then a second build as 1.0.1, given the first release's unpacked archive with `--previous`, lists no changes and no new overlaps, and sets the coverage and the share against the first's. The commands, from the repository root, with `$D` an empty folder outside the repository and about 6 GB free:

```sh
cargo build --release --locked
B=./target/release/brick-part-data
gh release download sources-2026-12-15-1 --dir "$D/sources"
$B build --sources "$D/sources" --pins sources/pins.json --version 1.0.0 --work "$D/work" --out "$D/release"
jq -c '.counts, (.failed | length), .coverage, [.overlap.checked, .overlap.percent, (.overlap.overlapping | length)]' \
  "$D/release/run-report.json"
jq -c '.checks.coverage, .checks.overlap.checked' "$D/work/build/index.json"
mkdir "$D/previous" && unzip -q "$D/release/part-data-1.0.0.zip" -d "$D/previous"
$B build --sources "$D/sources" --pins sources/pins.json --version 1.0.1 --previous "$D/previous/part-data-1.0.0" \
  --work "$D/work-1.0.1" --out "$D/release-1.0.1"
jq -c '.previous, .changes, (.overlap.new | length), .overlap.previous_percent, .coverage.previous_percent' \
  "$D/release-1.0.1/run-report.json"
```

Expected: both builds exit 0. The first `jq` prints `{"parts":7821,"shapes":7821,"connections":6461,"grids":7711}`, `110`, `{"percent":41.868182516515596,"reached":27252,"parts":65090}` and `[127463,0.3067556859637699,178]`; the second, the same coverage and `127463`. The last prints `"1.0.0"`, `{"added":0,"changed":0,"dropped_renames":0,"removed":0,"renamed":0}`, `0`, `0.3067556859637699` and `41.8681825165156`, the first's share and coverage.
