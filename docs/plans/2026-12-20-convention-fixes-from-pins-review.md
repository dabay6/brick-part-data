# Resolve the five convention findings in code merged from main: implementation plan

**Goal:** Fix the five convention findings a code review left for code already on `main`, and write every copied test helper once, with no change to what the converter, the published data or the review page do.

**Architecture:** The copied test helpers move into `tests/common/mod.rs`, which the test files already include. Two functions move out of `src/main.rs` into the library modules whose types they use. The review page's viewer imports each three.js name it uses, and `CONTRIBUTING.md` states the naming rule with its exception for coordinates.

**Spec:** docs/specs/2026-12-20-convention-fixes-from-pins-review-design.md

**Implements:** VIEW-1 to VIEW-3, HELP-1 to HELP-4, HELP-3a, MAIN-1 to MAIN-4, GATE-1, GATE-2

All of this code was written and run in a scratch copy of the branch first. The formatter, clippy, the whole test suite, the spelling check, and the viewer's type check and tests all pass there.

## Global constraints

- The six gates in `CONTRIBUTING.md` pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types` and `npm run viewer:test`. No new dependency.
- No test that exists today is removed, and no error message, output file or drawn page changes.
- A moved function or helper keeps the body it has today, but for the paths its new place changes.
- American spelling in everything written.

## Decisions

Each is the session's call.

- **The shared helpers keep today's names.** Each test file imports the ones it uses by name, so `run` or `part` is read beside the import that says where it comes from. `read` in two files becomes `json`, and `keys` in one becomes `names`, as the spec's table says.
- **`list` calls `json`** and takes the file's name as its second argument, such as `list(&out, "grids.json")`.
- **The open box in `tests/grids.rs` is the first five of the shared box's six faces.** The top is the last, and the shared helper's comment says so.
- **No `dead_code` reason changes.** Each still says something true. `tests/archive.rs` makes its folders with `fs::create_dir`, not with the shared `write_files`, so its reason holds too.
- **`tests/set_overlap.rs` and `tests/package_joints.rs` use `json` too,** which the spec does not name: each read a file only to parse it (HELP-3a).
- **Task 1's Test line is the whole suite.** The task changes only test code, so there is no new behavior to see fail first. Where the tests that use the helpers are written before the shared module, they fail to compile; where all of it is written at once, they pass, and a ruling records why.
- **Task 3's Test line checks the code as well as running the gates,** since no test covers the viewer: it fails while the namespace import is there or the rule is not written down.

## Review focus

- **A shared helper makes other input than the copy it replaces,** so a test still passes and checks less. Each body is moved as it is; the one made another way, the open box in `tests/grids.rs`, is pinned by `writes_each_parts_grid_in_its_own_folder_and_lists_every_part`, which expects that part to have no solid cube (Task 1).
- **`release_version` stops applying the rules, or compares the wrong sources.** Pinned by `a_release_version_follows_the_release_before_it` (Task 2), and through the program by `lists_what_changed_and_refuses_a_version_out_of_order`.
- **`only_folder` takes a file, or the first of two folders.** Nothing tests this today. Pinned by `finds_the_only_folder_and_refuses_anything_else` (Task 2).
- **A three.js name imported as a type but used as a value.** The page would then fail only when opened. `npm run viewer:types` refuses it, and Task 4 opens the page.

### Task 1: Write each copied test helper once

**Implements:** HELP-1, HELP-2, HELP-3, HELP-3a, HELP-4, GATE-1

**Test:** `cargo test --locked`

**Files:**
- Test: `tests/common/mod.rs`, `tests/balls.rs`, `tests/build.rs`, `tests/changes.rs`, `tests/cli.rs`, `tests/colors.rs`, `tests/connections.rs`, `tests/credits.rs`, `tests/grids.rs`, `tests/index.rs`, `tests/joints.rs`, `tests/lookup.rs`, `tests/names.rs`, `tests/package.rs`, `tests/package_joints.rs`, `tests/reference_files.rs`, `tests/references.rs`, `tests/results.rs`, `tests/run_report.rs`, `tests/set_overlap.rs`, `tests/shapes.rs`, `tests/tables.rs`

**Interfaces:**
- Consumes: nothing new.
- Produces: in `tests/common/mod.rs`, `run(args)`, `command(dir, threads, args)`, `joints(dir, threads)`, `succeeds(output)`, `json(path)`, `list(out, file)`, `part(parts, name)`, `pins()`, `names(names)`, `cuboid(low, high)`, `placed(part, position, rotation, color)` and `overlap(model, a, b)`.

- [ ] **Step 1: Run the whole suite, to know it passes before**

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 2: Put the helpers in the shared module**

```rust edit path=tests/common/mod.rs
<<<<<<< find
//! What the integration tests share: writing a zip archive, or a folder of files, to test against.

=======
//! What the integration tests share: writing a zip archive, or a folder of files, to test against;
//! running the program; reading the JSON it writes; and making the values several of them need.

use std::collections::BTreeSet;
>>>>>>> replace
<<<<<<< find
use std::path::Path;

use zip::write::SimpleFileOptions;
=======
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::checks::overlap::Overlap;
use brick_part_data::sources::pins::{Pins, read_pins};
use brick_part_data::tables::names::Placed;
use serde_json::Value;
use zip::write::SimpleFileOptions;
>>>>>>> replace
<<<<<<< find
    encoder.finish().unwrap();
}
=======
    encoder.finish().unwrap();
}

/// Runs the program with `args`.
pub fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

/// Runs the program in `dir` on `threads` threads, with `args`.
pub fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

/// Runs the joints command in `dir`, on the library in `ldraw` and the build in `out`.
pub fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
}

/// Checks that the program succeeded, and shows what it printed to stderr when it did not.
pub fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// Reads the JSON file at `path`.
pub fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The parts that the list `file`, which a command wrote in `out`, holds.
pub fn list(out: &Path, file: &str) -> Vec<Value> {
    json(&out.join(file))["parts"].as_array().unwrap().clone()
}

/// The part called `name` in `parts`, a list a command wrote.
pub fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

/// The pins the tests use.
pub fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pins.json")).unwrap()
}

/// A set of `names`.
pub fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The faces of a closed box from `low` to `high`, as LDraw quads, the top (low y) last.
pub fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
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

/// `part` as a name draws it: where, how it is turned and in which color.
pub fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

/// One pair of `a` and `b` that overlaps in the set model `model`.
pub fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}
>>>>>>> replace
```

- [ ] **Step 3: Use them, and take out the copies**

```rust edit path=tests/balls.rs
<<<<<<< find
use std::process::{Command, Output};
=======
use std::process::Output;
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{command, joints, json, succeeds, write_files};
>>>>>>> replace
<<<<<<< find
fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
}

fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

=======
>>>>>>> replace
<<<<<<< find
    read(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
=======
    json(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
>>>>>>> replace
<<<<<<< find
    let list = read(&dir.join("out/joints.json"));
=======
    let list = json(&dir.join("out/joints.json"));
>>>>>>> replace
<<<<<<< find
        read(&dir.path().join("out/joints.json"))["balls"].clone()
=======
        json(&dir.path().join("out/joints.json"))["balls"].clone()
>>>>>>> replace
<<<<<<< find
    let report = read(&dir.path().join("out/joints.json"))["by_hand"].clone();
=======
    let report = json(&dir.path().join("out/joints.json"))["by_hand"].clone();
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
use common::{Entry, write_files, write_gz, write_zip};
=======
use common::{Entry, cuboid, json, write_files, write_gz, write_zip};
>>>>>>> replace
<<<<<<< find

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
=======
>>>>>>> replace
<<<<<<< find
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
=======
>>>>>>> replace
```

```rust edit path=tests/changes.rs
<<<<<<< find
use common::write_files;
=======
use common::{json, write_files};
>>>>>>> replace
<<<<<<< find
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("changes.json")).unwrap()).unwrap();
=======
    let written = json(&dir.path().join("changes.json"));
>>>>>>> replace
```

```rust edit path=tests/cli.rs
<<<<<<< find
use std::process::{Command, Output};
=======
use std::process::Output;
>>>>>>> replace
<<<<<<< find
use common::{Entry, write_zip};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}
=======
use common::{Entry, run, write_zip};
>>>>>>> replace
```

```rust edit path=tests/colors.rs
<<<<<<< find
use common::write_files;
=======
use common::{json, write_files};
>>>>>>> replace
<<<<<<< find
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("colors.json")).unwrap()).unwrap();
=======
    let written = json(&dir.path().join("colors.json"));
>>>>>>> replace
```

```rust edit path=tests/connections.rs
<<<<<<< find
use common::write_files;
=======
use common::{json, list, part, write_files};
>>>>>>> replace
<<<<<<< find
    let pins = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap();
    let mut pins: Value = serde_json::from_str(&pins).unwrap();
=======
    let mut pins = json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"));
>>>>>>> replace
<<<<<<< find
fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("connections.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

=======
>>>>>>> replace
<<<<<<< find
    let parts = list(&out);
=======
    let parts = list(&out, "connections.json");
>>>>>>> replace
<<<<<<< find
    let list: Value = serde_json::from_str(&fs::read_to_string(out.join("connections.json")).unwrap()).unwrap();
=======
    let list = json(&out.join("connections.json"));
>>>>>>> replace
<<<<<<< find
    let file: Value = serde_json::from_str(&fs::read_to_string(out.join("connections/3006.json")).unwrap()).unwrap();
=======
    let file = json(&out.join("connections/3006.json"));
>>>>>>> replace
<<<<<<< find
    let parts = list(&dir.path().join("out"));
=======
    let parts = list(&dir.path().join("out"), "connections.json");
>>>>>>> replace
<<<<<<< find
        list(&dir.path().join(out))
=======
        list(&dir.path().join(out), "connections.json")
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
use brick_part_data::sources::pins::{Pins, read_pins};
=======
>>>>>>> replace
<<<<<<< find
use common::write_files;

fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pins.json")).unwrap()
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}
=======
use common::{names, pins, write_files};
>>>>>>> replace
```

```rust edit path=tests/grids.rs
<<<<<<< find
use serde_json::Value;
=======
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{cuboid, list, part, write_files};
>>>>>>> replace
<<<<<<< find

/// The six faces of a closed box from `low` to `high`, as LDraw quads, leaving out the top (low y)
/// when `open`.
fn cuboid(low: [i32; 3], high: [i32; 3], open: bool) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    let mut faces = vec![
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y1} {z0} {x0} {y1} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x1} {y0} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
    ];
    if !open {
        faces.push(format!(
            "4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"
        ));
    }
    faces.join("\n") + "\n"
}
=======
>>>>>>> replace
<<<<<<< find
    let apart = cuboid([0, 0, 0], [4, 4, 4], false) + &cuboid([500, 0, 0], [504, 4, 4], false);
=======
    // The top is the last of a box's six faces.
    let open: String = cuboid([-10, 0, -10], [10, 24, 10])
        .split_inclusive('\n')
        .take(5)
        .collect();
    let apart = cuboid([0, 0, 0], [4, 4, 4]) + &cuboid([500, 0, 0], [504, 4, 4]);
>>>>>>> replace
<<<<<<< find
            (
                "ldraw/parts/3005.dat",
                &part("Brick  1 x  1", &cuboid([-10, 0, -10], [10, 24, 10], true)),
            ),
=======
            ("ldraw/parts/3005.dat", &part("Brick  1 x  1", &open)),
>>>>>>> replace
<<<<<<< find
            (
                "ldraw/p/box.dat",
                &part("Box", &cuboid([-20, 0, -20], [20, 24, 20], false)),
            ),
=======
            ("ldraw/p/box.dat", &part("Box", &cuboid([-20, 0, -20], [20, 24, 20]))),
>>>>>>> replace
<<<<<<< find
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("grids.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
=======
>>>>>>> replace
<<<<<<< find
    let parts = list(&out);
=======
    let parts = list(&out, "grids.json");
>>>>>>> replace
<<<<<<< find
    let parts = list(&dir.path().join("out"));
=======
    let parts = list(&dir.path().join("out"), "grids.json");
>>>>>>> replace
<<<<<<< find
        list(&dir.path().join(out))
=======
        list(&dir.path().join(out), "grids.json")
>>>>>>> replace
```

```rust edit path=tests/index.rs
<<<<<<< find
use brick_part_data::sources::pins::{Pins, read_pins};
=======
>>>>>>> replace
<<<<<<< find
use common::write_files;

fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pins.json")).unwrap()
}
=======
use common::{json, pins, write_files};
>>>>>>> replace
<<<<<<< find
    assert_eq!(names, ["3001", "3002"]);
    index::write(&index, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(
=======
    assert_eq!(names, ["3001", "3002"]);
    index::write(&index, dir.path()).unwrap();
    let written = json(&dir.path().join("index.json"));
    assert_eq!(
>>>>>>> replace
<<<<<<< find
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
=======
    let written = json(&dir.path().join("index.json"));
>>>>>>> replace
```

```rust edit path=tests/joints.rs
<<<<<<< find
use std::process::{Command, Output};
=======
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{command, joints, json, succeeds, write_files};
>>>>>>> replace
<<<<<<< find
fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
}

=======
>>>>>>> replace
<<<<<<< find
    let text = fs::read_to_string(dir.join("out/joints.json")).unwrap();
    let mut list: Value = serde_json::from_str(&text).unwrap();
=======
    let mut list = json(&dir.join("out/joints.json"));
>>>>>>> replace
```

```rust edit path=tests/lookup.rs
<<<<<<< find
use brick_part_data::tables::names::{End, Placed, Reason};
=======
use brick_part_data::tables::names::{End, Reason};
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{placed, write_files};
>>>>>>> replace
<<<<<<< find
    }
}

fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
=======
>>>>>>> replace
```

```rust edit path=tests/names.rs
<<<<<<< find
use brick_part_data::tables::names::{self, Counts, End, Item, Names, Placed, Reason, Selected};
use brick_part_data::tables::renames::{self, Rename, RenameKind};
use serde_json::{Value, json};
=======
use brick_part_data::tables::names::{self, Counts, End, Item, Names, Reason, Selected};
use brick_part_data::tables::renames::{self, Rename, RenameKind};
use serde_json::json;
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{json, placed, write_files};
>>>>>>> replace
<<<<<<< find
fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

=======
>>>>>>> replace
<<<<<<< find
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
=======
    let written = json(&path);
>>>>>>> replace
```

```rust edit path=tests/package.rs
<<<<<<< find
use std::process::{Command, Output};
=======
use std::process::Output;
>>>>>>> replace
<<<<<<< find
use common::{write_files, write_gz};
=======
use common::{command, cuboid, json, write_files, write_gz};
>>>>>>> replace
<<<<<<< find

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
=======
>>>>>>> replace
<<<<<<< find
fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

=======
>>>>>>> replace
<<<<<<< find
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
=======
>>>>>>> replace
```

```rust edit path=tests/package_joints.rs
<<<<<<< find
use serde_json::{Value, json};
=======
use serde_json::json;
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{json, write_files};
>>>>>>> replace
<<<<<<< find
    let text = std::fs::read_to_string(dir.path().join("joints/joints.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
=======
    assert_eq!(
        json(&dir.path().join("joints/joints.json")),
>>>>>>> replace
```

```rust edit path=tests/reference_files.rs
<<<<<<< find
use std::collections::{BTreeMap, BTreeSet};
=======
use std::collections::BTreeMap;
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{names, write_files};
>>>>>>> replace
<<<<<<< find
fn keys(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

=======
>>>>>>> replace
<<<<<<< find
        keys(&["3003.dat", "box.dat", "s/3003s01.dat"])
    );
    assert_eq!(reached(&library, "3004.dat").unwrap(), keys(&["3004.dat"]));
=======
        names(&["3003.dat", "box.dat", "s/3003s01.dat"])
    );
    assert_eq!(reached(&library, "3004.dat").unwrap(), names(&["3004.dat"]));
>>>>>>> replace
<<<<<<< find
    assert_eq!(looked, keys(&["3003.dat", "box.dat", "s/3003s01.dat", "s/studs.dat"]));
=======
    assert_eq!(looked, names(&["3003.dat", "box.dat", "s/3003s01.dat", "s/studs.dat"]));
>>>>>>> replace
```

```rust edit path=tests/references.rs
<<<<<<< find
use common::write_files;
=======
use common::{json, write_files};
>>>>>>> replace
<<<<<<< find
    let report = fs::read_to_string(dir.join("out/references.json")).unwrap();
    (output, serde_json::from_str(&report).unwrap())
=======
    (output, json(&dir.join("out/references.json")))
>>>>>>> replace
<<<<<<< find
    let shape: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/shapes/3003.json")).unwrap()).unwrap();
=======
    let shape = json(&dir.path().join("references/shapes/3003.json"));
>>>>>>> replace
<<<<<<< find
    let points: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("references/points/3003.json")).unwrap()).unwrap();
=======
    let points = json(&dir.path().join("references/points/3003.json"));
>>>>>>> replace
```

```rust edit path=tests/results.rs
<<<<<<< find
use brick_part_data::checks::overlap::{self, NoShape, Overlap, Report};
=======
use brick_part_data::checks::overlap::{self, NoShape, Report};
>>>>>>> replace
<<<<<<< find
use common::write_files;

fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}
=======
use common::{overlap, write_files};
>>>>>>> replace
```

```rust edit path=tests/run_report.rs
<<<<<<< find
use brick_part_data::checks::overlap::{self, NoShape, Overlap, Report};
=======
use brick_part_data::checks::overlap::{self, NoShape, Report};
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{json, overlap, write_files};
>>>>>>> replace
<<<<<<< find
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
=======
    json(&path)
>>>>>>> replace
<<<<<<< find
    assert_eq!(report.run, run());
    report::write(&report, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("run-report.json")).unwrap()).unwrap();
    assert_eq!(
=======
    assert_eq!(report.run, run());
    report::write(&report, dir.path()).unwrap();
    let written = json(&dir.path().join("run-report.json"));
    assert_eq!(
>>>>>>> replace
<<<<<<< find
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("run-report.json")).unwrap()).unwrap();
=======
    let written = json(&dir.path().join("run-report.json"));
>>>>>>> replace
```

```rust edit path=tests/set_overlap.rs
<<<<<<< find
use common::write_files;
=======
use common::{json, write_files};
>>>>>>> replace
<<<<<<< find
    let mut pins: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
    )
    .unwrap();
=======
    let mut pins = json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"));
>>>>>>> replace
```

```rust edit path=tests/shapes.rs
<<<<<<< find
use std::process::{Command, Output};

use serde_json::Value;
=======
>>>>>>> replace
<<<<<<< find
use common::write_files;
=======
use common::{list, run, write_files};
>>>>>>> replace
<<<<<<< find
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("shapes.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

=======
>>>>>>> replace
<<<<<<< find

    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
=======

    let parts = list(&out, "shapes.json");
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
>>>>>>> replace
<<<<<<< find
    assert_eq!(list(&out).len(), 1);
=======
    assert_eq!(list(&out, "shapes.json").len(), 1);
>>>>>>> replace
<<<<<<< find
    let parts = list(&out);
=======
    let parts = list(&out, "shapes.json");
>>>>>>> replace
<<<<<<< find
        list(&out)
=======
        list(&out, "shapes.json")
>>>>>>> replace
```

```rust edit path=tests/tables.rs
<<<<<<< find
use serde_json::{Value, json};
=======
use serde_json::json;
>>>>>>> replace
<<<<<<< find
use common::{write_files, write_gz};
=======
use common::{json, write_files, write_gz};
>>>>>>> replace
<<<<<<< find
fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

=======
>>>>>>> replace
<<<<<<< find
    assert_eq!(read(&out.join("renames.json"))["renames"][0]["to"], "3001");
    let catalog = read(&out.join("catalog.json"));
=======
    assert_eq!(json(&out.join("renames.json"))["renames"][0]["to"], "3001");
    let catalog = json(&out.join("catalog.json"));
>>>>>>> replace
<<<<<<< find
        read(&out.join("tables.json")),
=======
        json(&out.join("tables.json")),
>>>>>>> replace
<<<<<<< find
    let names = read(&out.join("names.json"));
=======
    let names = json(&out.join("names.json"));
>>>>>>> replace
<<<<<<< find
    let renames = read(&out.join("renames.json"));
=======
    let renames = json(&out.join("renames.json"));
>>>>>>> replace
<<<<<<< find
    assert_eq!(read(&out.join("names.json"))["names"]["4000"]["part"], "3001");
    assert_eq!(read(&out.join("tables.json"))["dropped"][0]["name"], "4001");
=======
    assert_eq!(json(&out.join("names.json"))["names"]["4000"]["part"], "3001");
    assert_eq!(json(&out.join("tables.json"))["dropped"][0]["name"], "4001");
>>>>>>> replace
```

- [ ] **Step 4: Run the whole suite again**

Run: `cargo test --locked`
Expected: PASS, with as many tests as in step 1.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add tests
git commit -m "test: write each copied test helper once"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Move two functions out of the main file, with tests of their own

**Implements:** MAIN-1, MAIN-2, MAIN-3, MAIN-4, GATE-1

**Test:** `cargo test --locked --test archive --test index --test package --test build`

**Files:**
- Modify: `src/main.rs`, `src/package/index.rs`, `src/sources/archive.rs`
- Test: `tests/archive.rs`, `tests/index.rs`

**Interfaces:**
- Consumes: `pins()` and `json(path)` from `tests/common/mod.rs` (Task 1); `package::version::{self, Version}`.
- Produces: `package::index::release_version(version: &str, pins: &Pins, previous: Option<&Previous>) -> Result<Version>`; `sources::archive::only_folder(dir: &Path) -> Result<PathBuf>`.

- [ ] **Step 1: Write the failing tests: the only folder, and a version that follows the one before**

```rust edit path=tests/archive.rs
<<<<<<< find
//! SRC-6: unpacking refuses unsafe entries and oversized archives, and writes nothing when it does.
=======
//! SRC-6: unpacking refuses unsafe entries and oversized archives, and writes nothing when it does;
//! and the one folder an unpacked archive holds is found, or refused when there is not exactly one.
>>>>>>> replace
<<<<<<< find
    assert!(archive::unpack_zip(&zip, &dest, ROOMY).is_err());
}
=======
    assert!(archive::unpack_zip(&zip, &dest, ROOMY).is_err());
}

#[test]
fn finds_the_only_folder_and_refuses_anything_else() {
    let dir = tempfile::tempdir().unwrap();
    let refused = format!("{} does not hold exactly one folder", dir.path().display());
    let refusal = || archive::only_folder(dir.path()).unwrap_err().to_string();
    assert_eq!(refusal(), refused, "an empty folder");

    let (first, second) = (dir.path().join("first"), dir.path().join("second"));
    fs::create_dir(&first).unwrap();
    assert_eq!(archive::only_folder(dir.path()).unwrap(), first);

    fs::create_dir(&second).unwrap();
    assert_eq!(refusal(), refused, "two folders");

    fs::remove_dir(&first).unwrap();
    fs::remove_dir(&second).unwrap();
    fs::write(&first, "a file").unwrap();
    assert_eq!(refusal(), refused, "a single file");
}
>>>>>>> replace
```

```rust edit path=tests/index.rs
<<<<<<< find
//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8, OUT-9 and KND-4: the index gives the format version, what built
=======
//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8, OUT-9, KND-4 and PKG-3: the index gives the format version, what built
>>>>>>> replace
<<<<<<< find
//! an earlier index's lasting fields whatever else it holds.
=======
//! an earlier index's lasting fields whatever else it holds, and takes only the version that follows it.
>>>>>>> replace
<<<<<<< find
    assert!(index::read_previous(&dir.path().join("index.json")).is_err());
}

#[test]
fn an_output_file_keeps_its_path_and_both_checksums() {
=======
    assert!(index::read_previous(&dir.path().join("index.json")).is_err());
}

/// The index of release `version`, built from the pins the tests use, as a later build reads it.
fn earlier(version: &str) -> index::Previous {
    index::Previous {
        format_version: FORMAT_VERSION,
        version: version.to_owned(),
        sources: serde_json::to_value(pins()).unwrap(),
        checks: checks(),
        parts: Vec::new(),
    }
}

#[test]
fn a_release_version_follows_the_release_before_it() {
    let (first, patch, minor) = (
        format!("{FORMAT_VERSION}.0.0"),
        format!("{FORMAT_VERSION}.0.1"),
        format!("{FORMAT_VERSION}.1.0"),
    );
    let pins = pins();
    let accepted = |version: &str, previous: Option<&index::Previous>| {
        index::release_version(version, &pins, previous).map(|version| version.to_string())
    };
    assert_eq!(accepted(&first, None).unwrap(), first);

    let same = earlier(&first);
    assert_eq!(accepted(&patch, Some(&same)).unwrap(), patch);
    assert!(
        accepted(&minor, Some(&same)).is_err(),
        "the pins are the same, so only PATCH goes up"
    );

    let changed = index::Previous {
        sources: json!({}),
        ..same
    };
    assert_eq!(accepted(&minor, Some(&changed)).unwrap(), minor);

    let unreadable = accepted(&patch, Some(&earlier("2.0"))).unwrap_err().to_string();
    assert_eq!(unreadable, "`2.0` is not a version MAJOR.MINOR.PATCH in digits");
}

#[test]
fn an_output_file_keeps_its_path_and_both_checksums() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test archive --test index --test package --test build`
Expected: FAIL to compile, since `archive::only_folder` and `index::release_version` do not exist.

- [ ] **Step 3: Move the functions, and call them from the main file**

```rust edit path=src/package/index.rs
<<<<<<< find
use crate::package::version::Version;
=======
use crate::package::version::{self, Version};
>>>>>>> replace
<<<<<<< find
}

/// A list the `shapes`, `connections` or `grids` command wrote in `build`, by part name.
=======
}

/// The release version, checked to follow the release before, whose index is `previous` (PKG-3).
///
/// # Errors
///
/// Fails when `version`, or the version of the release before, is not `MAJOR.MINOR.PATCH`, or when
/// `version` is not the one that follows it.
pub fn release_version(version: &str, pins: &Pins, previous: Option<&Previous>) -> Result<Version> {
    let version = Version::parse(version)?;
    let before = match previous {
        Some(previous) => Some(version::Previous {
            version: Version::parse(&previous.version)?,
            sources_changed: previous.sources_differ(pins)?,
        }),
        None => None,
    };
    version::check(version, FORMAT_VERSION, before)?;
    Ok(version)
}

/// A list the `shapes`, `connections` or `grids` command wrote in `build`, by part name.
>>>>>>> replace
```

```rust edit path=src/sources/archive.rs
<<<<<<< find
    walk(archive, limits, Some(dest))
=======
    walk(archive, limits, Some(dest))
}

/// The one folder an archive unpacked into `dir`, as GitHub's archive of a commit holds its files.
///
/// # Errors
///
/// Fails when `dir` cannot be read, or holds anything but exactly one folder.
pub fn only_folder(dir: &Path) -> Result<PathBuf> {
    let entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<io::Result<_>>()?;
    match entries.as_slice() {
        [entry] if entry.file_type()?.is_dir() => Ok(entry.path()),
        _ => bail!("{} does not hold exactly one folder", dir.display()),
    }
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::package::version::{self, Version};
=======
>>>>>>> replace
<<<<<<< find
use brick_part_data::sources::pins::{self, PinInputs, Pins};
=======
use brick_part_data::sources::pins::{self, PinInputs};
>>>>>>> replace
<<<<<<< find
    let version = release_version(&args.version, &pins, previous.as_ref())?;
=======
    let version = index::release_version(&args.version, &pins, previous.as_ref())?;
>>>>>>> replace
<<<<<<< find
    let (ldraw, shadow) = (library.join("ldraw"), only_folder(&shadow_folder)?);
=======
    let (ldraw, shadow) = (library.join("ldraw"), archive::only_folder(&shadow_folder)?);
>>>>>>> replace
<<<<<<< find
}

/// The one folder an archive unpacked into `dir`, as GitHub's archive of a commit holds its files.
fn only_folder(dir: &Path) -> Result<PathBuf> {
    let entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<std::io::Result<_>>()?;
    match entries.as_slice() {
        [entry] if entry.file_type()?.is_dir() => Ok(entry.path()),
        _ => bail!("{} does not hold exactly one folder", dir.display()),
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
=======
>>>>>>> replace
<<<<<<< find
    let version = release_version(version, &pins, previous.as_ref())?;
=======
    let version = index::release_version(version, &pins, previous.as_ref())?;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test archive --test index --test package --test build`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/main.rs src/package/index.rs src/sources/archive.rs tests/archive.rs tests/index.rs
git commit -m "refactor: move the version and folder checks into the library"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Import three.js by name, and write down the naming rule

**Implements:** VIEW-1, VIEW-2, VIEW-3, GATE-1

**Test:** `! grep -q 'import \* as' review/viewer.ts && grep -q 'one-letter name' CONTRIBUTING.md && npm run viewer:types && npm run viewer:test`

**Files:**
- Modify: `CONTRIBUTING.md`, `review/files.ts`, `review/viewer.ts`

**Interfaces:**
- Consumes: nothing from the tasks before.
- Produces: no code another task uses.

- [ ] **Step 1: Run the check to see it fail**

Run: `! grep -q 'import \* as' review/viewer.ts && grep -q 'one-letter name' CONTRIBUTING.md && npm run viewer:types && npm run viewer:test`
Expected: FAIL: the viewer still has the namespace import.

- [ ] **Step 2: Import each name, and write the rule and its exception**

```ts edit path=review/viewer.ts
<<<<<<< find
import * as THREE from "three";
=======
import {
  Box3,
  BoxGeometry,
  BufferGeometry,
  Color,
  DirectionalLight,
  Group,
  HemisphereLight,
  InstancedMesh,
  Line,
  LineBasicMaterial,
  LineSegments,
  type Material,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  MeshStandardMaterial,
  type Object3D,
  PerspectiveCamera,
  Scene,
  SphereGeometry,
  Vector3,
  WebGLRenderer,
} from "three";
>>>>>>> replace
<<<<<<< find
const renderer = new THREE.WebGLRenderer({ antialias: true });
=======
const renderer = new WebGLRenderer({ antialias: true });
>>>>>>> replace
<<<<<<< find
const scene = new THREE.Scene();
scene.background = new THREE.Color(0xf4f4f4);
scene.add(new THREE.HemisphereLight(0xffffff, 0x808080, 2));
/** The camera the owner turns around the part. */
const camera = new THREE.PerspectiveCamera(40, 1, 1, 100_000);
/** A light that moves with the camera, so the side looked at is lit. */
const light = new THREE.DirectionalLight(0xffffff, 1.5);
=======
const scene = new Scene();
scene.background = new Color(0xf4f4f4);
scene.add(new HemisphereLight(0xffffff, 0x808080, 2));
/** The camera the owner turns around the part. */
const camera = new PerspectiveCamera(40, 1, 1, 100_000);
/** A light that moves with the camera, so the side looked at is lit. */
const light = new DirectionalLight(0xffffff, 1.5);
>>>>>>> replace
<<<<<<< find
const shown = new THREE.Group();
=======
const shown = new Group();
>>>>>>> replace
<<<<<<< find
function paint(shape: THREE.Object3D): void {
  shape.traverse((object) => {
    if (object instanceof THREE.Mesh || object instanceof THREE.LineSegments) {
      const material = object.material as THREE.MeshStandardMaterial | THREE.LineBasicMaterial;
      const { color, opacity } = colorOf(material.name, object instanceof THREE.LineSegments);
=======
function paint(shape: Object3D): void {
  shape.traverse((object) => {
    if (object instanceof Mesh || object instanceof LineSegments) {
      const material = object.material as MeshStandardMaterial | LineBasicMaterial;
      const { color, opacity } = colorOf(material.name, object instanceof LineSegments);
>>>>>>> replace
<<<<<<< find
      if (material instanceof THREE.MeshStandardMaterial) {
=======
      if (material instanceof MeshStandardMaterial) {
>>>>>>> replace
<<<<<<< find
function seeThrough(shape: THREE.Object3D, through: boolean): void {
  shape.traverse((object) => {
    const material = object instanceof THREE.Mesh ? (object.material as THREE.MeshStandardMaterial) : null;
=======
function seeThrough(shape: Object3D, through: boolean): void {
  shape.traverse((object) => {
    const material = object instanceof Mesh ? (object.material as MeshStandardMaterial) : null;
>>>>>>> replace
<<<<<<< find
function markers(points: Point[]): THREE.Group {
  const group = new THREE.Group();
  const ball = new THREE.SphereGeometry(1.5, 12, 8);
=======
function markers(points: Point[]): Group {
  const group = new Group();
  const ball = new SphereGeometry(1.5, 12, 8);
>>>>>>> replace
<<<<<<< find
    const at = new THREE.Vector3(...point.position);
    const marker = new THREE.Mesh(ball, new THREE.MeshBasicMaterial({ color, depthTest: false }));
=======
    const at = new Vector3(...point.position);
    const marker = new Mesh(ball, new MeshBasicMaterial({ color, depthTest: false }));
>>>>>>> replace
<<<<<<< find
    const axis = new THREE.Vector3(turn[1], turn[4], turn[7]).normalize();
    const end = at.clone().addScaledVector(axis, AXIS_LENGTH);
    const line = new THREE.Line(
      new THREE.BufferGeometry().setFromPoints([at, end]),
      new THREE.LineBasicMaterial({ color, depthTest: false }),
=======
    const axis = new Vector3(turn[1], turn[4], turn[7]).normalize();
    const end = at.clone().addScaledVector(axis, AXIS_LENGTH);
    const line = new Line(
      new BufferGeometry().setFromPoints([at, end]),
      new LineBasicMaterial({ color, depthTest: false }),
>>>>>>> replace
<<<<<<< find
  const cubes = new THREE.InstancedMesh(
    new THREE.BoxGeometry(1, 1, 1),
    new THREE.MeshBasicMaterial({ color: 0xff8000, transparent: true, opacity: 0.35, depthWrite: false }),
=======
  const cubes = new InstancedMesh(
    new BoxGeometry(1, 1, 1),
    new MeshBasicMaterial({ color: 0xff8000, transparent: true, opacity: 0.35, depthWrite: false }),
>>>>>>> replace
<<<<<<< find
  const place = new THREE.Matrix4();
=======
  const place = new Matrix4();
>>>>>>> replace
<<<<<<< find
    if (object instanceof THREE.Mesh || object instanceof THREE.Line) {
      object.geometry.dispose();
      (object.material as THREE.Material).dispose();
=======
    if (object instanceof Mesh || object instanceof Line) {
      object.geometry.dispose();
      (object.material as Material).dispose();
>>>>>>> replace
<<<<<<< find
  const box = new THREE.Box3().setFromObject(shown);
=======
  const box = new Box3().setFromObject(shown);
>>>>>>> replace
<<<<<<< find
  const center = box.getCenter(new THREE.Vector3());
  const radius = Math.max(box.getSize(new THREE.Vector3()).length() / 2, 10);
  camera.position.copy(center).add(new THREE.Vector3(1, 0.8, 1.4).normalize().multiplyScalar(radius * 3));
=======
  const center = box.getCenter(new Vector3());
  const radius = Math.max(box.getSize(new Vector3()).length() / 2, 10);
  camera.position.copy(center).add(new Vector3(1, 0.8, 1.4).normalize().multiplyScalar(radius * 3));
>>>>>>> replace
<<<<<<< find
  let cubes: Promise<THREE.InstancedMesh | null> | null = null;
=======
  let cubes: Promise<InstancedMesh | null> | null = null;
>>>>>>> replace
<<<<<<< find
async function load(packed: string): Promise<THREE.Object3D> {
=======
async function load(packed: string): Promise<Object3D> {
>>>>>>> replace
<<<<<<< find
function placeOf(pose: Pose): THREE.Matrix4 {
=======
function placeOf(pose: Pose): Matrix4 {
>>>>>>> replace
<<<<<<< find
  return new THREE.Matrix4().set(
=======
  return new Matrix4().set(
>>>>>>> replace
<<<<<<< find
      if (object instanceof THREE.Mesh && (object.material as THREE.Material).name === `ldraw:${MAIN}`) {
        (object.material as THREE.MeshStandardMaterial).color.set(SECOND_HALF);
=======
      if (object instanceof Mesh && (object.material as Material).name === `ldraw:${MAIN}`) {
        (object.material as MeshStandardMaterial).color.set(SECOND_HALF);
>>>>>>> replace
<<<<<<< find
    const half = new THREE.Group();
=======
    const half = new Group();
>>>>>>> replace
```

```ts edit path=review/files.ts
<<<<<<< find
  return { origin, size, bits: bytes.subarray(HEADER_BYTES, HEADER_BYTES + needed) };
}

=======
  return { origin, size, bits: bytes.subarray(HEADER_BYTES, HEADER_BYTES + needed) };
}

// `x`, `y` and `z` are coordinates along those axes: CONTRIBUTING.md allows these one-letter names.

>>>>>>> replace
```

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.
=======
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.

In this TypeScript, a variable or parameter has a one-letter name only when it is `_` for a value not used, `i`,
`j` or `k` for a loop's index, or `x`, `y` or `z` for a coordinate along that axis.
>>>>>>> replace
```

- [ ] **Step 3: Run the check to see it pass, and bundle the viewer**

Run: `! grep -q 'import \* as' review/viewer.ts && grep -q 'one-letter name' CONTRIBUTING.md && npm run viewer:types && npm run viewer:test`
Expected: PASS.

Run: `npm run viewer`
Expected: it writes `target/review/viewer.js`.

- [ ] **Step 4: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add CONTRIBUTING.md review/files.ts review/viewer.ts
git commit -m "refactor(review): import each three.js name the viewer uses"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 4: The review page looks and works as before

**Implements:** GATE-2

**Check:** Two copies of the review page of release `v2.0.1` are opened side by side in a browser: the published one, whose viewer is what the code on `main` makes, and one whose last script is replaced by the new `target/review/viewer.js`. In the scratch copy the new script had the same size as the old but was not byte for byte the same; bundled without shortening names, the two were the same but for the folder names in comments, so no difference is expected. In both pages, a part draws with its connection points, and ticking its solid grid shows the grid. A hinge and a ball joint draw, and each button moves the second half to the same place in both. The new page gives no error in the browser's console. The builder does this before handing the work over, and the owner before validating it.
