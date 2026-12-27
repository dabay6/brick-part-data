# A small file for searching the parts: implementation plan

**Goal:** Each release holds a small `search.json`, so that a program finds a part by its LDraw number, a number LDraw replaced, or Rebrickable's number, printed ones included.

**Architecture:** A new module, `src/package/search.rs`, makes the file from what `package` already has: the index, the lookup and the catalog table. `package` writes it beside `lookup.json` and packs it, the run report counts what it holds, and the release's readme says how to search with it. The lookup, the catalog table and every other file stay as they are.

**Spec:** docs/specs/2026-12-27-parts-search-file-design.md

**Implements:** FND-1 to FND-13

## Global constraints

- Nothing about the other files changes: `lookup.json` and `catalog.json` come out as before, but for the version in the lookup (FND-10).
- The format version stays 2 (FND-11).
- No new failing check: a build fails for `search.json` only when a file cannot be read or written (FND-7).
- No new crate.
- Every gate passes: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npx --no-install dabay6-commit-config check`, `npm run viewer:types` and `npm run viewer:test`.

## Decisions

Each is my call, on what the spec leaves to the builder.

- **The code goes in its own module, and the catalog table is read by a new `read` in `src/tables/catalog.rs`,** into the `CatalogPart` it was written from. `read` in `src/package/drawn.rs` also reads tables of format-1 releases and drops `shown_plain`, so it stays as it is.
- **An old name whose part is not to pick is left out of its number's list, not the whole number,** so `3660` leads only to `3660b`, as FND-9 says.
- **The run report's counts are `search_parts`, `search_numbers` and `search_without_print`,** and the sizes are `growth.search`, with `raw`, `gzip` and `brotli`, as `growth.lookup` has them.
- **`package` prints one line for the file,** after the lookup's: `8046 parts, 2279 numbers and 23474 numbers without their print in search.json`. `build` prints it too, since it packages the same way. Its line of sizes stays the lookup's alone; the run report has the search file's.
- **The source statement reads** "The numbers are sourced in part from Rebrickable, https://rebrickable.com/."

I ran this code in a scratch copy, on the index, lookup and catalog table of release 2.0.6. It gave the trial file's parts, numbers and prints exactly: 8,046, 2,279 and 23,474.

## Review focus

- A number Rebrickable and LDraw lead to the same part is listed once: `lists_both_parts_of_a_number_the_two_sources_lead_apart_rebrickable_first`, Task 1.
- A number leads to one part to pick and one not to pick: `leaves_out_a_number_that_leads_to_no_part_to_pick`, Task 1.
- A print whose plain name is itself a replaced one is listed under the part that name leads to: `groups_the_numbers_of_prints_drawn_plain_under_their_part`, Task 1.
- A part's own number in capitals does not lead to itself, and two numbers that become the same are one: `writes_every_number_in_lower_case`, Task 1.
- The table read back is the one a build writes, where `file`, `matched` and `shown_plain` are often left out: `writes_the_file_on_one_line_from_the_catalog_table_a_build_wrote`, Task 1, and the whole `package` run in Task 2.

### Task 1: Make the search file

**Implements:** FND-1 to FND-6, FND-9

**Test:** `cargo test --locked --test search`

**Files:**
- Create: `src/package/search.rs`, `tests/search.rs`
- Change: `src/package.rs`, `src/tables/catalog.rs`

**Interfaces:**
- Consumes: `Index` and `IndexPart` (`src/package/index.rs`), `Lookup` (`src/package/lookup.rs`), `CatalogPart` (`src/tables/catalog.rs`).
- Produces: `search::build(&Index, &Lookup, &[CatalogPart]) -> Search`, `search::write(&Search, &Path) -> Result<()>`, `Search::numbers_without_print(&self) -> usize`, `search::SEARCH_FILE`, and `catalog::read(&Path) -> Result<Vec<CatalogPart>>`.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/search.rs
//! FND-1 to FND-6: the search file gives each part to pick its description, each number that leads to
//! such a part under another name its parts, and each plain part the numbers of the prints drawn as it,
//! on one line of JSON; and a number that leads to no part to pick is nowhere in it.

use std::collections::BTreeMap;
use std::fs;

use brick_part_data::checks::results::Checks;
use brick_part_data::package::index::{Build, FORMAT_VERSION, Index, IndexPart, OutputFile};
use brick_part_data::package::lookup::Lookup;
use brick_part_data::package::search::{self, SEARCH_FILE, Search};
use brick_part_data::tables::catalog::{self, CATALOG_FILE, CatalogPart, Matched};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{json, names, pins, write_files};

/// A part with a shape, or without one, that a parts picker offers when `pick`.
fn part(name: &str, description: &str, pick: bool, shape: bool) -> IndexPart {
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick,
        description: description.to_owned(),
        category: String::new(),
        credits: None,
        shape: shape.then(|| OutputFile {
            file: format!("shapes/{name}.glb"),
            sha256: "a".to_owned(),
            content_sha256: "b".to_owned(),
        }),
        connections: None,
        grid: None,
        missing: BTreeMap::new(),
    }
}

fn index(parts: Vec<IndexPart>) -> Index {
    Index {
        format_version: FORMAT_VERSION,
        version: "2.0.7".to_owned(),
        build: Build::of_this_program(),
        sources: pins(),
        checks: Checks::default(),
        parts,
    }
}

/// The lookup whose `names` are a JSON object.
fn lookup(names: Value) -> Lookup {
    Lookup {
        format_version: FORMAT_VERSION,
        version: "2.0.7".to_owned(),
        names: serde_json::from_value(names).unwrap(),
    }
}

/// A part number of the catalog table that Rebrickable maps to `file`.
fn mapped(number: &str, file: &str) -> CatalogPart {
    CatalogPart {
        number: number.to_owned(),
        file: Some(file.to_owned()),
        matched: Some(Matched::Mapping),
        shown_plain: false,
    }
}

/// A print's part number that the catalog table gives the name of its plain part, `file`.
fn shown_plain(number: &str, file: &str) -> CatalogPart {
    CatalogPart {
        shown_plain: true,
        ..mapped(number, file)
    }
}

/// The search file of parts to pick called `picks`, each with a shape, the lookup's `names` and `catalog`.
fn search(picks: &[&str], names: Value, catalog: &[CatalogPart]) -> Search {
    let parts = picks.iter().map(|name| part(name, "", true, true)).collect();
    search::build(&index(parts), &lookup(names), catalog)
}

/// The map from each number to its parts, as the search file holds it.
fn leads(leads: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    leads
        .iter()
        .map(|(number, parts)| {
            (
                (*number).to_owned(),
                parts.iter().map(|&part| part.to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn describes_each_part_to_pick_with_single_spaces() {
    let index = index(vec![
        part("2412b", "Tile  1 x  2 Grille with Groove", true, true),
        part("3660a", "Slope Brick 45  2 x  2 Inverted", false, true),
        part("9999", "Brick  9 x  9", true, false),
    ]);
    let names = json!({ "2412b": "s", "3660a": "s-", "9999": ["n", "failed"] });
    let search = search::build(&index, &lookup(names), &[]);
    assert_eq!(
        search.parts,
        BTreeMap::from([("2412b".to_owned(), "Tile 1 x 2 Grille with Groove".to_owned())]),
        "neither the part not to pick nor the one with no shape"
    );
}

#[test]
fn leads_rebrickable_numbers_and_replaced_names_to_their_parts() {
    let search = search(
        &["96910", "10128p02", "3002"],
        json!({ "96910": "scg", "10128p02": "s", "3002": "scg", "3002old": ["r", "3002"],
                "3002red": ["r", "3002", [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], 4] }),
        &[
            mapped("10128pr0001", "10128p02"),
            mapped("3002", "3002old"),
            mapped("3002x", "3002old"),
            mapped("99563", "96910"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[
            ("10128pr0001", &["10128p02"]),
            ("3002old", &["3002"]),
            ("3002red", &["3002"]),
            ("3002x", &["3002"]),
            ("99563", &["96910"]),
        ]),
        "a print that is drawn is a number like another, and 3002 is the name of its own part"
    );
    assert_eq!(search.without_print, BTreeMap::new());
}

#[test]
fn lists_both_parts_of_a_number_the_two_sources_lead_apart_rebrickable_first() {
    let search = search(
        &["3665a", "3665b", "4738a", "4738b", "3002"],
        json!({ "3665": ["r", "3665a"], "3665a": "s", "3665b": "s", "4738a": "s", "4738b": "s",
                "3002": "s", "3002old": ["r", "3002"] }),
        &[
            mapped("3002old", "3002"),
            mapped("3665", "3665b"),
            mapped("4738a", "4738b"),
            mapped("4738b", "4738a"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[
            ("3002old", &["3002"]),
            ("3665", &["3665b", "3665a"]),
            ("4738a", &["4738b"]),
            ("4738b", &["4738a"]),
        ]),
        "3002old, which both lead to one part, lists it once"
    );
}

#[test]
fn groups_the_numbers_of_prints_drawn_plain_under_their_part() {
    let search = search(
        &["3626c", "36069a"],
        json!({ "3626c": "s", "3626cp01": ["p", "3626c"], "3626cold": ["r", "3626c"], "36069a": "s" }),
        &[
            mapped("3626cpr0002", "3626cp01"),
            shown_plain("3626cpr0001", "3626c"),
            shown_plain("3626cpr0003", "3626cold"),
            shown_plain("36069a", "36069a"),
        ],
    );
    assert_eq!(
        search.without_print,
        BTreeMap::from([
            ("36069a".to_owned(), names(&["36069a"])),
            (
                "3626c".to_owned(),
                names(&["3626cpr0001", "3626cpr0002", "3626cpr0003"])
            ),
        ]),
        "a number equal to its part's name is still that of a print"
    );
    assert_eq!(search.numbers, leads(&[("3626cold", &["3626c"])]));
    assert_eq!(search.numbers_without_print(), 4);
}

#[test]
fn leaves_out_a_number_that_leads_to_no_part_to_pick() {
    let index = index(vec![
        part("3660a", "", false, true),
        part("3660b", "", true, true),
        part("4522", "", false, true),
        part("9999", "", true, false),
    ]);
    let names = json!({ "3660": ["r", "3660a"], "3660a": "s-", "3660b": "s", "4522": "s-", "4522p01": ["p", "4522"],
                        "9999": ["n", "failed"], "4150c07": ["n", "sticker"] });
    let none = CatalogPart {
        number: "none".to_owned(),
        file: None,
        matched: None,
        shown_plain: false,
    };
    let catalog = [
        mapped("3660", "3660b"),
        mapped("4522", "4522"),
        mapped("4522pr0001", "4522p01"),
        mapped("9999x", "9999"),
        shown_plain("9999pr0001", "9999"),
        mapped("4150", "4150c07"),
        mapped("gone", "not-in-the-lookup"),
        none,
    ];
    let search = search::build(&index, &lookup(names), &catalog);
    assert_eq!(
        search.numbers,
        leads(&[("3660", &["3660b"])]),
        "3660 leads to 3660a too, which is not to pick"
    );
    assert_eq!(search.without_print, BTreeMap::new());
}

#[test]
fn writes_every_number_in_lower_case() {
    let search = search(
        &["1021b", "3001", "3002"],
        json!({ "1021b": "s", "3001": "s", "3002": "s" }),
        &[
            mapped("1021B", "1021b"),
            mapped("77X", "3002"),
            mapped("77x", "3001"),
            shown_plain("3001PR0001", "3001"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[("77x", &["3002", "3001"])]),
        "1021B is its part's own name, and the two that become 77x are one number"
    );
    assert_eq!(
        search.without_print,
        BTreeMap::from([("3001".to_owned(), names(&["3001pr0001"]))])
    );
}

#[test]
fn writes_the_file_on_one_line_from_the_catalog_table_a_build_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let table = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001pr0001", "file": "3001", "matched": "mapping", "shown_plain": true },
        { "number": "3001x", "file": "3001", "matched": "number" },
        { "number": "none" },
    ] });
    write_files(dir.path(), &[(CATALOG_FILE, &table.to_string())]);
    let catalog = catalog::read(&dir.path().join(CATALOG_FILE)).unwrap();
    let index = index(vec![part("3001", "Brick  2 x  4", true, true)]);
    let search = search::build(&index, &lookup(json!({ "3001": "s" })), &catalog);
    search::write(&search, dir.path()).unwrap();
    let path = dir.path().join(SEARCH_FILE);
    assert_eq!(
        json(&path),
        json!({ "format_version": 2, "version": "2.0.7",
                "source": "The numbers are sourced in part from Rebrickable, https://rebrickable.com/.",
                "parts": { "3001": "Brick 2 x 4" }, "numbers": { "3001x": ["3001"] },
                "without_print": { "3001": ["3001pr0001"] } })
    );
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.ends_with("}\n"), "{text}");
}

#[test]
fn refuses_a_catalog_table_that_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[(CATALOG_FILE, "[]")]);
    let error = format!("{:#}", catalog::read(&dir.path().join(CATALOG_FILE)).unwrap_err());
    assert!(error.contains("catalog.json is not a catalog table"), "{error}");
}
```

- [ ] **Step 2: Run them to see them fail**

```sh
cargo test --locked --test search
```

Expected: it does not compile, since there is no `search` module in `package` and no `read` in `catalog`.

- [ ] **Step 3: Write the module, and read the catalog table back**

```rust path=src/package/search.rs
//! The search file: the parts a person can pick, each with its description, and the numbers that lead to
//! them, so a program that searches the parts reads one small file and not the index and the catalog
//! table (FND-1 to FND-6).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::Value;

use crate::package::index::Index;
use crate::package::lookup::Lookup;
use crate::tables::catalog::CatalogPart;

/// The search file, inside the output folder and at the top of the archive.
pub const SEARCH_FILE: &str = "search.json";
/// The statement the file carries, as Rebrickable's terms ask (LIC-2).
const SOURCE: &str = "The numbers are sourced in part from Rebrickable, https://rebrickable.com/.";

/// The search file of a build (FND-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Search {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// Where the numbers come from.
    pub source: &'static str,
    /// The name of every part to pick, with its description (FND-2, FND-5).
    pub parts: BTreeMap<String, String>,
    /// Each number that leads to parts of other names, with those parts, Rebrickable's first (FND-3).
    pub numbers: BTreeMap<String, Vec<String>>,
    /// The name of each plain part that is drawn in place of its prints, with the prints' numbers (FND-4).
    pub without_print: BTreeMap<String, BTreeSet<String>>,
}

impl Search {
    /// How many numbers lead to a part shown without its print (FND-8).
    #[must_use]
    pub fn numbers_without_print(&self) -> usize {
        self.without_print.values().map(BTreeSet::len).sum()
    }
}

/// How a name leads to the part it draws.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    /// It is the part's own name.
    Itself,
    /// It is a name the part replaced.
    Renamed,
    /// It is a print, drawn as its plain part.
    StandIn,
}

/// The search file of a build, from its `index`, its `lookup` and the part numbers of its catalog table,
/// `catalog`. A part to pick is one a parts picker offers and that has a shape. Every number is in lower
/// case, and one that leads to no part to pick is left out (FND-1 to FND-6).
#[must_use]
pub fn build(index: &Index, lookup: &Lookup, catalog: &[CatalogPart]) -> Search {
    let parts: BTreeMap<String, String> = index
        .parts
        .iter()
        .filter(|part| part.pick && part.shape.is_some())
        .map(|part| (part.name.clone(), single_spaced(&part.description)))
        .collect();
    let mut numbers = BTreeMap::new();
    let mut without_print: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for listed in catalog {
        let end = listed.file.as_deref().and_then(|file| end(&lookup.names, file));
        let Some((route, part)) = end.filter(|(_, part)| parts.contains_key(*part)) else {
            continue;
        };
        let number = listed.number.to_lowercase();
        if listed.shown_plain || route == Route::StandIn {
            without_print.entry(part.to_owned()).or_default().insert(number);
        } else if number != part {
            lead(&mut numbers, number, part);
        }
    }
    for name in lookup.names.keys() {
        if let Some((Route::Renamed, part)) = end(&lookup.names, name)
            && parts.contains_key(part)
        {
            lead(&mut numbers, name.clone(), part);
        }
    }
    Search {
        format_version: lookup.format_version,
        version: lookup.version.clone(),
        source: SOURCE,
        parts,
        numbers,
        without_print,
    }
}

/// `text` with each run of spaces written as one: LDraw pads its numbers with a second (FND-2).
fn single_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The part `name` draws by its entry in the lookup's `names`, and how it leads there; none when it has
/// no shape or the lookup does not hold it (LKP-2).
fn end<'a>(names: &'a BTreeMap<String, Value>, name: &'a str) -> Option<(Route, &'a str)> {
    let entry = names.get(name)?;
    if entry.is_string() {
        return Some((Route::Itself, name));
    }
    let route = match entry[0].as_str()? {
        "r" => Route::Renamed,
        "p" => Route::StandIn,
        _ => return None,
    };
    Some((route, entry[1].as_str()?))
}

/// Adds `part` to those `number` leads to, once (FND-3).
fn lead(numbers: &mut BTreeMap<String, Vec<String>>, number: String, part: &str) {
    let parts = numbers.entry(number).or_default();
    if !parts.iter().any(|given| given == part) {
        parts.push(part.to_owned());
    }
}

/// Writes the search file as JSON on one line, as small as it can be.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(search: &Search, out: &Path) -> Result<()> {
    let path = out.join(SEARCH_FILE);
    let mut text = serde_json::to_string(search)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
```

```rust edit path=src/tables/catalog.rs
<<<<<<< find
use serde::Serialize;
=======
use serde::{Deserialize, Serialize};
>>>>>>> replace
<<<<<<< find
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Matched {
=======
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matched {
>>>>>>> replace
<<<<<<< find
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogPart {
=======
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogPart {
>>>>>>> replace
<<<<<<< find
    #[serde(skip_serializing_if = "std::ops::Not::not")]
=======
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
>>>>>>> replace
<<<<<<< find
    let table = serde_json::json!({ "source": SOURCE, "parts": catalog.parts, "colors": catalog.colors });
    let mut text = serde_json::to_string_pretty(&table)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
=======
    let table = serde_json::json!({ "source": SOURCE, "parts": catalog.parts, "colors": catalog.colors });
    let mut text = serde_json::to_string_pretty(&table)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads the part numbers of a catalog table, as a build wrote it.
///
/// # Errors
///
/// Fails when the file cannot be read, or is not a catalog table.
pub fn read(path: &Path) -> Result<Vec<CatalogPart>> {
    #[derive(Deserialize)]
    struct Table {
        parts: Vec<CatalogPart>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} is not a catalog table", path.display()))?;
    Ok(table.parts)
}
>>>>>>> replace
```

```rust edit path=src/package.rs
<<<<<<< find
pub mod lookup;
=======
pub mod lookup;
pub mod search;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test search --test catalog
yak stack format && yak stack check
git add src/package.rs src/package/search.rs src/tables/catalog.rs tests/search.rs
git commit -m "feat(package): make a small file for searching the parts"
```

Expected: every test passes, no problem is reported, and one commit holds the four files.

### Task 2: Write it in every release

**Implements:** FND-7, FND-8, FND-11

**Test:** `cargo test --locked --test package --test build`

**Files:**
- Change: `src/main.rs`, `src/package/archive.rs`, `tests/package.rs`, `tests/build.rs`

**Interfaces:**
- Consumes: everything Task 1 produces.
- Produces: `search.json` in the build's folder and at the top of the archive, and the line `package` prints.

- [ ] **Step 1: Change the tests**

```rust edit path=tests/package.rs
<<<<<<< find
//! PKG-1, PKG-2, PKG-4, PTP-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10 and CHK-11 from the command
//! line: the package command writes a build's index, lookup, color table, change list, credits,
//! readme and license texts,
=======
//! PKG-1, PKG-2, PKG-4, PTP-4, OUT-8, RUN-1, REP-2, LKP-1, FMT-1, CHK-10, CHK-11, FND-7, FND-8 and FND-11
//! from the command line: the package command writes a build's index, lookup, search file, color table,
//! change list, credits, readme and license texts,
>>>>>>> replace
<<<<<<< find
3 names in lookup.json\n\
=======
3 names in lookup.json\n\
             2 parts, 1 numbers and 0 numbers without their print in search.json\n\
>>>>>>> replace
<<<<<<< find
17 files, SHA-256
=======
18 files, SHA-256
>>>>>>> replace
<<<<<<< find
        "lookup.json",
        "colors.json",
=======
        "lookup.json",
        "search.json",
        "colors.json",
>>>>>>> replace
<<<<<<< find
    let colors = json(&dir.path().join("out/colors.json"));
=======
    assert_eq!(
        json(&dir.path().join("out/search.json")),
        json!({ "format_version": 2, "version": "2.0.0",
                "source": "The numbers are sourced in part from Rebrickable, https://rebrickable.com/.",
                "parts": { "3003": "Brick 2 x 2", "3004": "Brick 1 x 2" },
                "numbers": { "3003old": ["3003"] }, "without_print": {} })
    );
    let colors = json(&dir.path().join("out/colors.json"));
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
"archive_files": 18,
=======
"archive_files": 19,
>>>>>>> replace
<<<<<<< find
part-data-2.0.0.zip: 18 files,
=======
part-data-2.0.0.zip: 19 files,
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

```sh
cargo test --locked --test package --test build
```

Expected: `packs_a_build_into_one_archive_beside_its_checksum` and `builds_a_release_and_its_run_report_from_the_kept_sources` fail, the first on the printed line and the second on the number of files; every other test passes.

- [ ] **Step 3: Write, pack and print it**

```rust edit path=src/package/archive.rs
<<<<<<< find
use crate::package::lookup::LOOKUP_FILE;
=======
use crate::package::lookup::LOOKUP_FILE;
use crate::package::search::SEARCH_FILE;
>>>>>>> replace
<<<<<<< find
pub const CONTENTS: [&str; 13] = [
=======
pub const CONTENTS: [&str; 14] = [
>>>>>>> replace
<<<<<<< find
    LOOKUP_FILE,
    COLORS_FILE,
=======
    LOOKUP_FILE,
    SEARCH_FILE,
    COLORS_FILE,
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    archive as release, changes, colors, credits, drawn, index, joints as package_joints, lookup,
=======
    archive as release, changes, colors, credits, drawn, index, joints as package_joints, lookup, search,
>>>>>>> replace
<<<<<<< find
    /// Package a build as a release: write its index, lookup, color table, change list, credits,
    /// readme and license texts into the build's folder, then the archive and its `SHA256SUMS`. Fails,
=======
    /// Package a build as a release: write its index, lookup, search file, color table, change list,
    /// credits, readme and license texts into the build's folder, then the archive and its `SHA256SUMS`. Fails,
>>>>>>> replace
<<<<<<< find
    lookup::write(&lookup, build)?;
=======
    lookup::write(&lookup, build)?;
    let search = search::build(&index, &lookup, &catalog::read(&build.join(catalog::CATALOG_FILE))?);
    search::write(&search, build)?;
>>>>>>> replace
<<<<<<< find
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
=======
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
    println!(
        "{} parts, {} numbers and {} numbers without their print in {}",
        search.parts.len(),
        search.numbers.len(),
        search.numbers_without_print(),
        search::SEARCH_FILE
    );
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test package --test build
yak stack format && yak stack check
git add src/main.rs src/package/archive.rs tests/package.rs tests/build.rs
git commit -m "feat(package): put the search file in every release"
```

Expected: every test passes, no problem is reported, and one commit holds the four files.

### Task 3: Count it in the run report

**Implements:** FND-8

**Test:** `cargo test --locked --test run_report --test build`

**Files:**
- Change: `src/checks/report.rs`, `tests/run_report.rs`, `tests/build.rs`, `CONTRIBUTING.md`, `README.md`

**Interfaces:**
- Consumes: `search::SEARCH_FILE` and the `search.json` that Task 2 writes.
- Produces: `Counts::search_parts`, `Counts::search_numbers`, `Counts::search_without_print` and `Growth::search` in `run-report.json`.

- [ ] **Step 1: Change the tests**

```rust edit path=tests/run_report.rs
<<<<<<< find
//! RUN-3, PTP-4, CHK-12 to CHK-14, TCK-3, TRL-5: the run report
=======
//! RUN-3, PTP-4, CHK-12 to CHK-14, TCK-3, TRL-5, FND-8: the run report
>>>>>>> replace
<<<<<<< find
/// A build of three parts: 3001, printed
=======
/// What the build's search file holds: two parts to pick, three numbers and five numbers of prints.
const SEARCH: &str = r#"{ "parts": { "3001": "Brick 2 x 4", "3002": "Brick 2 x 3" },
    "numbers": { "3001old": ["3001"], "3002a": ["3002", "3001"], "3002b": ["3002"] },
    "without_print": { "3001": ["3001pr0001", "3001pr0002"],
                       "3002": ["3002pr0001", "3002pr0002", "3002pr0003"] } }"#;

/// A build of three parts: 3001, printed
>>>>>>> replace
<<<<<<< find
            ("lookup.json", &json!({ "names": names }).to_string()),
=======
            ("lookup.json", &json!({ "names": names }).to_string()),
            ("search.json", SEARCH),
>>>>>>> replace
<<<<<<< find
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
=======
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
    let Sizes { raw, gzip, brotli } = growth.search;
    let written = std::fs::metadata(dir.path().join("search.json")).unwrap().len();
    assert_eq!(raw, written);
    assert!(gzip > 0 && gzip < raw, "{gzip} of {raw}");
    assert!(brotli > 0 && brotli < raw, "{brotli} of {raw}");
>>>>>>> replace
<<<<<<< find
fn counts_the_files_of_the_archive_and_the_names_of_the_lookup() {
=======
fn counts_the_files_of_the_archive_the_names_of_the_lookup_and_what_the_search_file_holds() {
>>>>>>> replace
<<<<<<< find
        json!({ "parts": 3, "shapes": 2, "connections": 1, "grids": 1, "archive_files": 3, "lookup_names": 20 })
=======
        json!({ "parts": 3, "shapes": 2, "connections": 1, "grids": 1, "archive_files": 3, "lookup_names": 20,
                "search_parts": 2, "search_numbers": 3, "search_without_print": 5 })
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2, "archive_files": 19, "lookup_names": 4 })
=======
        json!({ "parts": 2, "shapes": 2, "connections": 2, "grids": 2, "archive_files": 19, "lookup_names": 4,
                "search_parts": 2, "search_numbers": 1, "search_without_print": 0 })
>>>>>>> replace
<<<<<<< find
    assert_eq!(report["growth"]["lookup"]["raw"], lookup);
=======
    assert_eq!(report["growth"]["lookup"]["raw"], lookup);
    let search = fs::metadata(dir.path().join("work/build/search.json")).unwrap().len();
    assert_eq!(report["growth"]["search"]["raw"], search);
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

```sh
cargo test --locked --test run_report --test build
```

Expected: `tests/run_report.rs` does not compile, since `Growth` has no field `search`.

- [ ] **Step 3: Count and measure the file, and say so where a draft is checked**

```rust edit path=src/checks/report.rs
<<<<<<< find
use crate::package::lookup::LOOKUP_FILE;
=======
use crate::package::lookup::LOOKUP_FILE;
use crate::package::search::SEARCH_FILE;
>>>>>>> replace
<<<<<<< find
/// How much the release grew: the lookup's size, the archive's size and the wall time against the
/// release before's, how many parts KND-1 newly converts and how many of those have connection
/// points, and which printed parts are converted as their own shape (CHK-14).
=======
/// How much the release grew: the lookup's size and the search file's, the archive's size and the wall
/// time against the release before's, how many parts KND-1 newly converts and how many of those have
/// connection points, and which printed parts are converted as their own shape (CHK-14, FND-8).
>>>>>>> replace
<<<<<<< find
    pub lookup: Sizes,
=======
    pub lookup: Sizes,
    /// The search file's size.
    pub search: Sizes,
>>>>>>> replace
<<<<<<< find
    pub lookup_names: usize,
=======
    pub lookup_names: usize,
    /// How many parts to pick the search file holds (FND-8).
    pub search_parts: usize,
    /// How many numbers its `numbers` leads to parts (FND-8).
    pub search_numbers: usize,
    /// How many numbers the lists of its `without_print` hold (FND-8).
    pub search_without_print: usize,
>>>>>>> replace
<<<<<<< find
/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
=======
/// What the search file holds, as far as the run report counts it.
#[derive(Deserialize)]
struct SearchView {
    parts: BTreeMap<String, String>,
    numbers: BTreeMap<String, Vec<String>>,
    without_print: BTreeMap<String, Vec<String>>,
}

/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
>>>>>>> replace
<<<<<<< find
    read_lists(build, &mut report)?;
    Ok(report)
}
=======
    read_lists(build, &mut report)?;
    read_search(build, &mut report)?;
    Ok(report)
}

/// Reads into `report` how many parts and numbers the search file holds, and its size (FND-8).
fn read_search(build: &Path, report: &mut RunReport) -> Result<()> {
    let path = build.join(SEARCH_FILE);
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let search: SearchView = serde_json::from_slice(&bytes).with_context(|| format!("reading {}", path.display()))?;
    report.counts.search_parts = search.parts.len();
    report.counts.search_numbers = search.numbers.len();
    report.counts.search_without_print = search.without_print.values().map(Vec::len).sum();
    report.growth.search = sizes(&bytes)?;
    Ok(())
}
>>>>>>> replace
```

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
`counts` gives the number of files in
   the archive and of names in `lookup.json`, for anyone who checks a release by them.
=======
`counts` gives the number of files in
   the archive and of names in `lookup.json`, for anyone who checks a release by them. It also gives what
   `search.json` holds: `search_parts`, the parts to pick; `search_numbers`, the numbers that lead to them; and
   `search_without_print`, the numbers of prints that lead to a plain part. A fall in one after a sources update
   means that a search finds less than before. `growth.search` gives the file's size, which stands for the time a
   program takes to read it.
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
size of `lookup.json` as it is, with gzip and with brotli, how many parts are converted because they are
obsolete, a helper file a rename leads to, or printed with no plain part, and how many of those have
=======
size of `lookup.json` and of `search.json` as they are, with gzip and with brotli, how many parts and numbers
`search.json` holds, how many parts are converted because they are obsolete, a helper file a rename leads to,
or printed with no plain part, and how many of those have
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test run_report --test build
yak stack format && yak stack check
git add src/checks/report.rs tests/run_report.rs tests/build.rs CONTRIBUTING.md README.md
git commit -m "feat(report): count what the search file holds"
```

Expected: every test passes, no problem is reported, and one commit holds the five files.

### Task 4: Tell a reader how to search

**Implements:** FND-12, FND-13

**Test:** `cargo test --locked --test credits`

**Files:**
- Change: `src/package/credits.rs`, `tests/credits.rs`, `README.md`

**Interfaces:**
- Consumes: the file's layout, from Task 1.
- Produces: the readme's part "Searching for a part", and the file's entries in the license list and in `CREDITS.md`.

- [ ] **Step 1: Check which release is the last without the file**

```sh
gh release list --limit 1
```

Expected: 2.0.6 is the latest. When a later one has come out, the readme and its test name that one instead, as an amendment with this step as its reason.

- [ ] **Step 2: Change the tests**

```rust edit path=tests/credits.rs
<<<<<<< find
//! treats what it does not know, how it opens a design through the lookup, and what a suspect grid
//! is (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2).
=======
//! treats what it does not know, how it opens a design through the lookup, how it searches for a part, and
//! what a suspect grid is (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FND-12, FND-13).
>>>>>>> replace
<<<<<<< find
        "`renames.json`, `lookup.json`, `changes.json` and `index.json`.",
=======
        "`renames.json`, `lookup.json`, `changes.json` and `index.json`, and the parts' names, their descriptions and the replaced numbers in `search.json`.",
>>>>>>> replace
<<<<<<< find
        "The data is sourced from Rebrickable",
=======
        "mappings in `catalog.json`, and the other numbers in `search.json`. The data is sourced from Rebrickable",
>>>>>>> replace
<<<<<<< find
#[test]
fn the_readme_says_how_a_shaft_a_hole_and_a_clip_are_read() {
=======
#[test]
fn the_readme_says_how_a_reader_searches_for_a_part() {
    let readme = credits::readme(Version::parse("2.0.7").unwrap(), &Fits::default());
    for expected in [
        "## Searching for a part\n\nA program in which a person searches for a part to place reads `search.json`.",
        "It needs `index.json` only for\na part's category and credits.",
        // What the three maps hold.
        "- `parts`: the name of every part to offer, with its description.",
        "- `numbers`: each number that leads to parts of other names, with the list of those parts.",
        "both\n  are listed, Rebrickable's first.",
        "- `without_print`: the name of a plain part, with the list of Rebrickable's numbers for its prints",
        // How a number is found, and in which order.
        "To find one, write what the person typed in lower case. Take the parts whose\nlist in `without_print` holds it, then those `numbers` gives for it, then the part of that name in `parts`,\neach part once.",
        "Show a part that came from `without_print` as lacking its print.",
        // How words are.
        "To find words, look for them in the descriptions, ignoring case.",
        "Release 2.0.6 and those before it have no `search.json`.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(!readme.contains("parts pickers"), "{readme}");
    assert!(readme.find("## Opening a design").unwrap() < readme.find("## Searching for a part").unwrap());
    assert!(readme.find("## Searching for a part").unwrap() < readme.find("## What is where").unwrap());
}

#[test]
fn the_readme_says_how_a_shaft_a_hole_and_a_clip_are_read() {
>>>>>>> replace
<<<<<<< find
        "- `lookup.json`: every name a design can use, and what it draws (see above).",
=======
        "- `lookup.json`: every name a design can use, and what it draws (see above).",
        "- `search.json`: every part to offer in a search with its description, and the numbers that lead to it",
>>>>>>> replace
<<<<<<< find
        "- `catalog.json`: data sourced from Rebrickable",
=======
        "- `catalog.json`: data sourced from Rebrickable",
        "- `search.json`: the parts' names, their descriptions and the replaced numbers come from LDraw files, and are\n  under those files' licenses, as `index.json` is; the other numbers are sourced from Rebrickable, under its\n  terms.",
>>>>>>> replace
```

- [ ] **Step 3: Run them to see them fail**

```sh
cargo test --locked --test credits
```

Expected: the new test and the two changed ones, on the credits and on what is where, fail for the missing text; every other test passes.

- [ ] **Step 4: Write the texts**

```rust edit path=src/package/credits.rs
<<<<<<< find
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `lookup.json`, `changes.json` and `index.json`. Each part's authors and \
         licenses are in `index.json` and in its shape's copyright field.",
=======
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `lookup.json`, `changes.json` and `index.json`, and the parts' names, their \
         descriptions and the replaced numbers in `search.json`. Each part's authors and licenses are in \
         `index.json` and in its shape's copyright field.",
>>>>>>> replace
<<<<<<< find
         part and color numbers and their mappings in `catalog.json`. The data is sourced from \
         Rebrickable, under its terms, https://rebrickable.com/terms/.",
=======
         part and color numbers and their mappings in `catalog.json`, and the other numbers in \
         `search.json`. The data is sourced from Rebrickable, under its terms, \
         https://rebrickable.com/terms/.",
>>>>>>> replace
<<<<<<< find
/// The readme's part on every point's directions and place in its part's list:
=======
/// The readme's part on searching for a part: what the search file holds, how a reader finds a part by a number
/// or by words, and which releases have no such file (FND-12).
const SEARCHING: &str = "\
## Searching for a part

A program in which a person searches for a part to place reads `search.json`. It needs `index.json` only for
a part's category and credits. `search.json` holds `format_version`, `version`, `source`, which says where the
numbers come from, and three maps:

- `parts`: the name of every part to offer, with its description. A part with no shape is not in it.
- `numbers`: each number that leads to parts of other names, with the list of those parts. It is one of
  Rebrickable's part numbers, or a number LDraw has replaced. When the two lead it to different parts, both
  are listed, Rebrickable's first.
- `without_print`: the name of a plain part, with the list of Rebrickable's numbers for its prints that this
  release draws as that plain part.

Every number is in lower case. To find one, write what the person typed in lower case. Take the parts whose
list in `without_print` holds it, then those `numbers` gives for it, then the part of that name in `parts`,
each part once. A number can bring up more than one: `4738a` is a chest with slots in LDraw, and one without
them at Rebrickable. Show a part that came from `without_print` as lacking its print.

To find words, look for them in the descriptions, ignoring case. How words are matched is up to the reader.

Release 2.0.6 and those before it have no `search.json`.";

/// The readme's part on every point's directions and place in its part's list:
>>>>>>> replace
<<<<<<< find
/// the format version and what it does not know, how a reader opening a design goes through the lookup, how
/// exact a point's directions are, how a shaft, a hole and a clip are read, what the entries of a hinge and a ball
/// hold, what a tube point is, how tires, wheels, glass and frames join by the points `fits` tells of, how the other
/// made-to-fit points join, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9,
=======
/// the format version and what it does not know, how a reader opening a design goes through the lookup, how one
/// searches for a part, how exact a point's directions are, how a shaft, a hole and a clip are read, what the
/// entries of a hinge and a ball hold, what a tube point is, how tires, wheels, glass and frames join by the
/// points `fits` tells of, how the other made-to-fit points join, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9,
>>>>>>> replace
<<<<<<< find
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a, GSS-1, GSS-5).
=======
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a, GSS-1, GSS-5, FND-12, FND-13).
>>>>>>> replace
<<<<<<< find
`renames.json`, which are for builds, change lists, parts pickers and credits. A part the design file
carries itself
=======
`renames.json`, which are for builds, change lists, a part's category and credits. A part the design file
carries itself
>>>>>>> replace
<<<<<<< find
cache them by the release's `version`.

## What is where

- `lookup.json`: every name a design can use, and what it draws (see above).
=======
cache them by the release's `version`.

{SEARCHING}

## What is where

- `lookup.json`: every name a design can use, and what it draws (see above).
- `search.json`: every part to offer in a search with its description, and the numbers that lead to it (see
  above).
>>>>>>> replace
<<<<<<< find
- `catalog.json`: data sourced from Rebrickable, under its terms.
=======
- `catalog.json`: data sourced from Rebrickable, under its terms.
- `search.json`: the parts' names, their descriptions and the replaced numbers come from LDraw files, and are
  under those files' licenses, as `index.json` is; the other numbers are sourced from Rebrickable, under its
  terms.
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
turns it into the release's `lookup.json`, which is what a program opening a design reads: the
renames table and the index are for builds, change lists, parts pickers and credits. The archive's
readme says how a reader goes through the lookup.
=======
turns it into the release's `lookup.json`, which is what a program opening a design reads: the
renames table and the index are for builds, change lists, a part's category and credits. A program that
searches the parts reads the release's `search.json`, which `package` makes too. The archive's readme says
how a reader goes through each.
>>>>>>> replace
<<<<<<< find
It writes the index, the lookup, the joints, the color table, the change list, the credits, a readme and
the license texts into `<folder>`,
=======
It writes the index, the lookup, the search file, the joints, the color table, the change list, the credits,
a readme and the license texts into `<folder>`,
>>>>>>> replace
<<<<<<< find
or no shape, with why. The command fails, once all is written, when the lookup lacks a name a design can
use, holds a name that leads to no part drawn as itself, or does not agree with the index on a part's
files. The index gives every part's files with their checksums, whether its grid is suspect, its authors
=======
or no shape, with why. The search file, `search.json`, gives every part to pick its description, and leads
Rebrickable's part numbers and the numbers LDraw has replaced to those parts; the numbers of prints that are
drawn as their plain part are listed apart, by that part. The command fails, once all is written, when the
lookup lacks a name a design can use, holds a name that leads to no part drawn as itself, or does not agree
with the index on a part's files. The index gives every part's files with their checksums, whether its grid
is suspect, its authors
>>>>>>> replace
```

- [ ] **Step 5: Run every gate, then commit**

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
command npm run viewer:types
command npm run viewer:test
yak stack format && yak stack check
git add src/package/credits.rs tests/credits.rs README.md
command npx --no-install dabay6-commit-config check
git commit -m "docs: say how to search the parts of a release"
```

Expected: each passes, and one commit holds the three files.

### Task 5: Live check

**Implements:** FND-10

**Check:** A whole release, version 2.0.7, is built on this computer with the `build` command, from the sources that `sources/pins.json` names and with the latest published release, 2.0.6, unpacked as the release before. It is a check only and is not published. The `search.json` in its archive is then read. In `numbers`, `99563` leads to `96910`; `3665` to `3665b`, then `3665a`; `4738a` to `4738b`, and `4738b` to `4738a`; and `10128pr0001` to `10128p02`. In `without_print`, `3626cpr0001` is listed under `3626c`. The run report counts 8,046 parts, 2,279 numbers and 23,474 numbers without their print. Set against 2.0.6, `catalog.json` is the same, and `lookup.json` differs only in its version. The owner needs to run nothing: the evidence gives each result, and the reason for any that differs. They can open the archive's `README.md` and read "Searching for a part", to see whether it tells the designer's builder enough. Seeing `99563` found in the designer waits for the next release, and for the designer's own work.

**Interfaces:**
- Consumes: everything the earlier tasks made.
- Produces: nothing in the repository; the evidence file and the owner's check.
