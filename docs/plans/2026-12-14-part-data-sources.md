# Part-data converter, plan 1 of 7: the Rust project and pinned sources: implementation plan

**Goal:** Start the Rust project with its gates (formatting, lints, tests, spelling), and keep an exact, checksummed copy of every source the converter will read in a sources release of this repository, made by a hand-started workflow that opens a pull request pinning it.

**Architecture:** One Rust crate, `brick-part-data`, with a library (`src/lib.rs`) holding the logic and a command-line program (`src/main.rs`) that every workflow calls, so the same commands run locally (RUN-1). The project's gates follow the organization's other Rust project: rustfmt at 120 columns, clippy's pedantic group and `missing_docs` with `-D warnings`, every dependency pinned with `=`, actions pinned to full commits, Dependabot moving each pin, and cspell with a project word list. The sources workflow downloads with `curl` in a job that cannot write, and the program checks the archives, reads the versions and writes the pins, readme and `SHA256SUMS`; separate jobs make the release and open the pull request. Later plans read sources only through `sources verify` and `sources unpack`.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** SRC-1 to SRC-7, LIC-1, REP-1, RUN-6

Plan 1 of 7 stacked pull requests (decided by the owner): 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 publishing. RUN-6 is implemented here for the sources workflows; plan 7 gives the data release job the same rule. REP-1's toolchain file and `Cargo.lock` come here; its content-checksum definition is checked by REP-2 in plan 6. The converter is written fresh; the Rust spike is a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1 in `rust-toolchain.toml`, with `Cargo.lock` committed (REP-1). Every dependency is pinned to one exact version with `=`.
- The converter's code is MIT-licensed, with `LICENSE` at the root (LIC-1).
- The gates, all passing on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` with clippy's pedantic group and `missing_docs` at `warn`, `cargo test --locked`, and `npm run spell`. `unsafe_code` is denied and `unwrap_used` warns outside tests. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`, never with a crate-wide `allow`.
- American spelling in everything written from here on; cspell flags British spellings.
- No product name in any name, path or file name; no machine, personal computer or the application's repository named in anything committed.
- Sources releases are tagged `sources-YYYY-MM-DD-N`, N counting from 1 within the day and never reused, and are pre-releases (SRC-3).
- Rebrickable's files are `parts.csv.gz`, `colors.csv.gz`, `part_mappings.csv.gz`, `color_mappings.csv.gz` and `part_relationships.csv.gz`, fetched only from `https://cdn.rebrickable.com/media/downloads/`, never its web pages or API (SRC-5).
- Set models are kept only when their header names a CC BY license (SRC-3).
- Unpacking refuses absolute paths, `..` parts and link entries, and caps unpacked size and entry count (SRC-6).
- Every workflow grants nothing by default; only the jobs that make a release, delete an unmerged sources release, or open the pins pull request may write (RUN-6), and downloads are fetched and checked in a job that cannot (SRC-7). Every action is pinned to a full commit, its version in a comment.
- Workflow inputs reach commands only through environment variables, and are checked against a pattern (RUN-4's rule, applied to the sources workflow).

## Decisions

- The formatting, lint, pinning and Dependabot settings copy the organization's other Rust project (`rustfmt.toml`, `[lints]` in `Cargo.toml`, `=` pins with a comment on each dependency, SHA-pinned actions, `.gitattributes`, CONTRIBUTING's gates and lint rules), with a test pinning the settings. Owner's call.
- Where the project's Rust rules ask more than the other project does, the rules win: the lints table also denies `unsafe_code` and warns on `unwrap_used` and `undocumented_unsafe_blocks`, `clippy.toml` lets tests unwrap, test files are `tests/<name>.rs` with no `[[test]]` tables, and the modules are grouped by area under `src/sources/`. Session's call, from the plan-time read.
- `clippy.toml` lists LDraw and LDCad as names for the pedantic `doc_markdown` lint, rather than putting every mention in backticks. Owner's call.
- cspell checks spelling with a project word list, `.cspell/brick-part-data.txt`, and the organization's list of British spellings to flag. Owner's call.
- cspell is pinned to 10.3.3 in a private `package.json` with `package-lock.json`, the only Node in the project, so CI, Dependabot and the plan check all find it. Session's call.
- The approved design spec is written in British spelling and cannot be rewritten, so `cspell.json` skips that one file. Session's call.
- The crate and program are named `brick-part-data`, after the repository. Session's call.
- The program downloads nothing: the workflow downloads with `curl` (three retries, ten seconds apart), and the program checks what is on disk. This keeps every test offline. Session's call.
- The pins file is `sources/pins.json`, and the set-model list is `sources/models.txt`, starting from the 13 models the overlap spike used. Session's call.
- A sources release's assets are flat: `complete.zip`, `shadow-library.zip`, the five Rebrickable files, the set models, `README.md` and `SHA256SUMS`. Session's call.
- The LDraw library's version is the newest `UPDATE YYYY-RR` tag any `.dat` file in it names. Session's call.
- The Shadow Library's ref is resolved to its full commit and date through GitHub's public API, and its archive is GitHub's zip of that commit. Session's call.
- LDraw writes CC BY 2.0 as "CCAL version 2.0"; the license check accepts it, and the 13 models all carry it. Session's call.
- Unpack limits: 200,000 entries and 4 GiB, well above the real sources. Session's call.
- A set model without a CC BY license is left out of the pins and the release, and named in the run's log. Session's call.
- The license names `dabay6`, the organization that owns the repository, as copyright holder. Session's call.

## Review focus

- **The real LDraw archive.** Tests use small zips; nothing here opens the 137 MB `complete.zip`. The live check (Task 6) pins a real download, which shows the archive check, the version read and the time they take.
- **GitHub Actions creating pull requests.** The `pull-request` job needs the repository setting "Allow GitHub Actions to create and approve pull requests". A pull request opened by the workflow's token does not start CI; closing and reopening it does. Not testable here; the owner's first run shows it.
- **Upstream addresses.** `https://library.ldraw.org/library/updates/complete.zip`, `https://library.ldraw.org/library/omr/<model>` and the Rebrickable addresses were checked to answer on 2026-12-14; a change breaks only the sources workflow, loudly.
- **An archive whose headers understate its size.** `walk` reads one byte past the limit, so it is caught; `refuses_an_archive_over_the_size_limit` covers the honest case only.
- **The action commits.** Each pinned commit was checked against its tag on 2026-12-15; `every_action_is_pinned_to_a_full_commit` checks the shape only.

### Task 1: Start the Rust project and its gates

**Implements:** LIC-1, REP-1

**Test:** `cargo test --locked --test settings`

**Files:** `tests/settings.rs`, `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `.gitignore`, `.gitattributes`, `LICENSE`, `CONTRIBUTING.md`, `package.json`, `cspell.json`, `.cspell/brick-part-data.txt`, `.github/dependabot.yml`, `src/lib.rs`, `README.md`, `Cargo.lock` and `package-lock.json` (generated)

**Interfaces:**
- Consumes: nothing.
- Produces: the crate `brick-part-data`, its pinned dependencies and toolchain, and the four gates every later task passes.

- [ ] **Step 1: Write the failing test**

```rust path=tests/settings.rs
//! The formatting and lint settings CONTRIBUTING.md describes: rustfmt's width, clippy's pedantic group, the
//! compiler's `missing_docs`, the panic and unsafe lints, every dependency pinned to one exact version, the spell
//! checker's word list, and Dependabot moving each pin.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn rustfmt_reads_the_edition_and_a_120_column_width() {
    assert_eq!(read("rustfmt.toml"), "edition = \"2024\"\nmax_width = 120\n");
}

#[test]
fn cargo_toml_turns_on_pedantic_missing_docs_and_the_panic_and_unsafe_lints() {
    assert!(read("Cargo.toml").contains(concat!(
        "\n[lints.rust]\nmissing_docs = \"warn\"\nunsafe_code = \"deny\"\n\n",
        "[lints.clippy]\npedantic = { level = \"warn\", priority = -1 }\n",
        "undocumented_unsafe_blocks = \"warn\"\nunwrap_used = \"warn\"\n",
    )));
}

#[test]
fn every_dependency_is_pinned_to_one_exact_version() {
    let manifest = read("Cargo.toml");
    let mut table = "";
    for line in manifest.lines() {
        if line.starts_with('[') {
            table = line;
            continue;
        }
        if !matches!(table, "[dependencies]" | "[dev-dependencies]") || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let version = line
            .split_once("version = \"")
            .or_else(|| line.split_once("= \""))
            .map(|(_, rest)| rest);
        assert!(
            version.is_some_and(|v| v.starts_with('=')),
            "not pinned with `=`: {line}"
        );
    }
}

#[test]
fn dependabot_moves_the_crates_the_spell_checker_the_actions_and_the_toolchain() {
    let config = read(".github/dependabot.yml");
    for ecosystem in ["cargo", "npm", "github-actions", "rust-toolchain"] {
        assert!(
            config.contains(&format!("- package-ecosystem: {ecosystem}\n")),
            "dependabot does not move {ecosystem}"
        );
    }
}

#[test]
fn cspell_reads_the_project_word_list_and_pins_its_own_version() {
    let config = read("cspell.json");
    assert!(config.contains("\"path\": \"./.cspell/brick-part-data.txt\""));
    assert!(read("package.json").contains("\"cspell\": \"10.3.3\""));
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test settings
```

Expected: fails, `could not find Cargo.toml`.

- [ ] **Step 3: Write the project files**

```toml path=Cargo.toml
[package]
name = "brick-part-data"
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
description = "Converts openly licensed brick part libraries into files a web page can draw and fit together"
license = "MIT"
repository = "https://github.com/dabay6/brick-part-data"
publish = false

[dependencies]
# Carries each error up with what was being done when it happened, for the message the program prints.
anyhow = "=1.0.105"
# Reads the program's commands and their flags.
clap = { version = "=4.6.10", features = ["derive"] }
# Describes the pins file's fields, so they can be read and written.
serde = { version = "=1.0.230", features = ["derive"] }
# Reads and writes the pins file, which is JSON.
serde_json = "=1.0.157"
# The SHA-256 checksum of each pinned file (spec SRC-2).
sha2 = "=0.11.3"
# Reads the LDraw library and the Shadow Library, which come as zip files (spec SRC-6).
zip = { version = "=9.9.0", default-features = false, features = ["deflate"] }

[dev-dependencies]
# A new, empty folder for each test that writes files. Never part of the binary.
tempfile = "=3.27.0"
# Reads the workflows, to check what each job may do (spec RUN-6). Never part of the binary.
yaml-rust2 = { version = "=0.13.2", default-features = false }

[lints.rust]
missing_docs = "warn"
unsafe_code = "deny"

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
undocumented_unsafe_blocks = "warn"
unwrap_used = "warn"
```

```toml path=rust-toolchain.toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
```

```toml path=rustfmt.toml
edition = "2024"
max_width = 120
```

```toml path=clippy.toml
# Names clippy should read as words in doc comments, not as code to put in backticks. `..` keeps clippy's own list.
doc-valid-idents = ["LDraw", "LDCad", ".."]
# Test code may unwrap; the crate's own code may not (Cargo.toml's `unwrap_used`).
allow-unwrap-in-tests = true
```

```gitignore path=.gitignore
/target
node_modules/
```

```gitattributes path=.gitattributes
# Normalize line endings to LF on checkout for all text files, so LF-strict tools don't trip on Windows.
* text=auto eol=lf

# Explicit overrides for known binary types.
*.zip binary
*.gz binary
*.glb binary
```

```text path=LICENSE
MIT License

Copyright (c) 2026 dabay6

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

````markdown path=CONTRIBUTING.md
# Contributing

## What you need

- Rust, at the one exact version `rust-toolchain.toml` names. With `rustup` installed, `cargo` fetches that
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check only. Run `npm ci` once to install it.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. cspell is pinned the same way in `package.json`, with `package-lock.json` committed.

## The gates

Four commands. All four pass before a change is reviewable, and CI runs them on every pull request.

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
npm run spell
```

### Lints

`Cargo.toml` turns on clippy's pedantic group and the compiler's `missing_docs`, both at `warn`, denies
`unsafe_code`, and warns on `unwrap_used` and `undocumented_unsafe_blocks`; the lint gate's `-D warnings` fails
on every warning. A warning is fixed. Where the fix would read worse than the code
it replaces, the lint is silenced on the smallest item that covers it, with
`#[expect(clippy::<lint>, reason = "<why>")]`, never with an `allow` for the whole crate. An expectation that
stops firing is a warning of its own, so none is left behind.

`clippy.toml` lists the names clippy's `doc_markdown` lint should read as words, such as LDraw, rather than as
code to put in backticks, and lets test code unwrap.

A Rust update that brings new pedantic lints, such as Dependabot's `rust-toolchain` pull request, fails the
lint gate until it fixes them in that same pull request.

### Formatting

`rustfmt.toml` sets the edition and a width of 120 columns.

### Spelling

cspell checks every file Git does not ignore, in American English. `cspell.json` flags British spellings and
gives the American one. A word cspell does not know is corrected, or, when it is a real name or term, added to
`.cspell/brick-part-data.txt`, one word a line in alphabetical order. The converter's approved design spec,
which an approval keeps as it was written, is the one file skipped.
````

```json path=package.json
{
  "name": "brick-part-data-checks",
  "private": true,
  "description": "The spelling check, the only tool here not written in Rust (CONTRIBUTING.md).",
  "license": "MIT",
  "engines": {
    "node": ">=22.18.0"
  },
  "scripts": {
    "spell": "cspell --no-progress --gitignore --dot \"**\""
  },
  "devDependencies": {
    "cspell": "10.3.3"
  }
}
```

<!-- cspell:disable: this block lists the British spellings cspell rejects -->

```json path=cspell.json
{
  "version": "0.2",
  "language": "en",
  "dictionaries": [
    "brick-part-data"
  ],
  "dictionaryDefinitions": [
    {
      "name": "brick-part-data",
      "path": "./.cspell/brick-part-data.txt",
      "addWords": true
    }
  ],
  "ignorePaths": [
    ".git",
    ".git/**",
    ".claude/**",
    ".worktrees/**",
    "**/node_modules/**",
    "/target/**",
    "package-lock.json",
    "Cargo.lock",
    ".cspell/**",
    "cspell.json",
    "docs/specs/2026-12-14-part-data-converter-design.md"
  ],
  "flagWords": [
    "acknowledgement->acknowledgment",
    "amongst->among",
    "artefact->artifact",
    "artefacts->artifacts",
    "calibre->caliber",
    "cancelled->canceled",
    "cancelling->canceling",
    "catalogue->catalog",
    "centre->center",
    "centred->centered",
    "centres->centers",
    "dreamt->dreamed",
    "endeavour->endeavor",
    "enrol->enroll",
    "favour->favor",
    "favoured->favored",
    "favourite->favorite",
    "favours->favors",
    "fibre->fiber",
    "flavour->flavor",
    "fulfil->fulfill",
    "grey->gray",
    "harbour->harbor",
    "honour->honor",
    "honoured->honored",
    "honours->honors",
    "instal->install",
    "judgement->judgment",
    "labelled->labeled",
    "labelling->labeling",
    "labour->labor",
    "learnt->learned",
    "litre->liter",
    "metre->meter",
    "metres->meters",
    "modelled->modeled",
    "modelling->modeling",
    "plough->plow",
    "programme->program",
    "rumour->rumor",
    "signalled->signaled",
    "signalling->signaling",
    "spelt->spelled",
    "storey->story",
    "synthesise->synthesize",
    "synthesised->synthesized",
    "theatre->theater",
    "totalling->totaling",
    "tyre->tire",
    "whilst->while"
  ]
}
```


<!-- cspell:enable -->

```text path=.cspell/brick-part-data.txt
autotests
ccal
checksummed
clippy
dabay
eprintln
hexdigit
idents
ldcad
ldraw
mapfile
melkert
println
rebrickable
rustup
serde
usize
writeln
```

```yaml path=.github/dependabot.yml
# Pull requests that move each pin, opened without anyone asking. CI decides whether one can merge; none
# merges by itself. A Rust update that brings new lints fixes them in its own pull request (CONTRIBUTING.md).
version: 2
updates:
  - package-ecosystem: cargo
    directory: /
    schedule:
      interval: weekly
  - package-ecosystem: npm
    directory: /
    schedule:
      interval: weekly
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
  - package-ecosystem: rust-toolchain
    directory: /
    schedule:
      interval: weekly
```

```rust path=src/lib.rs
//! Converts openly licensed brick part libraries into files a web page can draw and fit together.
```


<!-- cspell:disable: the find text below holds the British spelling it replaces -->

```markdown edit path=README.md
<<<<<<< find
The converted data will be published as versioned downloads, each with the licences and credits
=======
The converted data will be published as versioned downloads, each with the licenses and credits
>>>>>>> replace
```

<!-- cspell:enable -->
- [ ] **Step 4: Generate the lock files**

```sh
cargo generate-lockfile && npm install --no-audit --no-fund
```

Expected: writes `Cargo.lock` and `package-lock.json`, and installs cspell 10.3.3 under `node_modules/`.

- [ ] **Step 5: Run the test and the gates to see them pass**

```sh
cargo test --locked --test settings && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && npm run spell
```

Expected: 5 passed, no formatting change, no clippy warning, and `Issues found: 0`.

- [ ] **Step 6: Commit**

```sh
git add tests/settings.rs Cargo.toml Cargo.lock rust-toolchain.toml rustfmt.toml clippy.toml .gitignore .gitattributes LICENSE CONTRIBUTING.md package.json package-lock.json cspell.json .cspell .github/dependabot.yml src/lib.rs README.md
git commit -m "build: start the Rust project with its gates"
```

Expected: one commit.

### Task 2: Check and unpack archives safely

**Implements:** SRC-6

**Test:** `cargo test --locked --lib --test archive`

**Files:** `tests/common/mod.rs`, `tests/archive.rs`, `src/sources/archive/tests.rs`, `src/sources/archive.rs`, `src/sources.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: the crate from Task 1.
- Produces: the module `sources`, and in it `sources::archive::Limits` (with `Limits::SOURCES`), `archive::check_zip(&Path, Limits) -> Result<Vec<PathBuf>>` and `archive::unpack_zip(&Path, &Path, Limits) -> Result<Vec<PathBuf>>`. Its path check, `safe_path`, is private, with its unit test in `src/sources/archive/tests.rs`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/common/mod.rs
//! What the integration tests share: writing a zip archive to test against.

use std::fs;
use std::io::Write;
use std::path::Path;

use zip::write::SimpleFileOptions;

/// One entry of a test archive.
pub enum Entry<'a> {
    /// A file and its bytes.
    File(&'a str, &'a [u8]),
    /// A folder.
    Folder(&'a str),
    /// A link and the path it points to.
    Link(&'a str, &'a str),
}

/// Writes a zip archive holding `entries`, in order, at `path`.
pub fn write_zip(path: &Path, entries: &[Entry]) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let options = SimpleFileOptions::default();
    for entry in entries {
        match entry {
            Entry::File(name, bytes) => {
                writer.start_file(*name, options).unwrap();
                writer.write_all(bytes).unwrap();
            }
            Entry::Folder(name) => writer.add_directory(*name, options).unwrap(),
            Entry::Link(name, target) => writer.add_symlink(*name, *target, options).unwrap(),
        }
    }
    writer.finish().unwrap();
}
```

```rust path=tests/archive.rs
//! SRC-6: unpacking refuses unsafe entries and oversized archives, and writes nothing when it does.

use std::fs;
use std::path::{Path, PathBuf};

use brick_part_data::sources::archive::{self, Limits};

mod common;
use common::{Entry, write_zip};

const ROOMY: Limits = Limits {
    max_entries: 100,
    max_bytes: 1024,
};

fn make_zip(dir: &Path, entries: &[Entry]) -> PathBuf {
    let path = dir.join("test.zip");
    write_zip(&path, entries);
    path
}

#[test]
fn unpacks_files_and_folders_into_an_empty_folder() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[
            Entry::Folder("ldraw/"),
            Entry::File("ldraw/parts/3001.dat", b"0 Brick  2 x  4\n"),
            Entry::File("ldraw/LDConfig.ldr", b"0 colors\n"),
        ],
    );
    let dest = dir.path().join("out");
    let files = archive::unpack_zip(&zip, &dest, ROOMY).unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(
        fs::read_to_string(dest.join("ldraw/parts/3001.dat")).unwrap(),
        "0 Brick  2 x  4\n"
    );
}

#[test]
fn refuses_a_parent_folder_part_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[Entry::File("ok.dat", b"1"), Entry::File("parts/../../evil.dat", b"2")],
    );
    let dest = dir.path().join("out");
    let error = archive::unpack_zip(&zip, &dest, ROOMY).unwrap_err();
    assert!(error.to_string().contains("`..`"), "{error}");
    assert!(!dest.exists());
}

#[test]
fn refuses_a_link_entry() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::Link("parts/link.dat", "/etc/passwd")]);
    let error = archive::check_zip(&zip, ROOMY).unwrap_err();
    assert!(error.to_string().contains("link"), "{error}");
}

#[test]
fn refuses_an_archive_over_the_entry_limit() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::File("a.dat", b"1"), Entry::File("b.dat", b"2")]);
    let limits = Limits {
        max_entries: 1,
        max_bytes: 1024,
    };
    assert!(archive::check_zip(&zip, limits).is_err());
}

#[test]
fn refuses_an_archive_over_the_size_limit() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[Entry::File("a.dat", &[b'x'; 6]), Entry::File("b.dat", &[b'y'; 6])],
    );
    let limits = Limits {
        max_entries: 10,
        max_bytes: 10,
    };
    let error = archive::check_zip(&zip, limits).unwrap_err();
    assert!(error.to_string().contains("more than 10 bytes"), "{error}");
}

#[test]
fn refuses_a_folder_that_is_not_empty() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::File("a.dat", b"1")]);
    let dest = dir.path().join("out");
    fs::create_dir(&dest).unwrap();
    fs::write(dest.join("already.txt"), "here").unwrap();
    assert!(archive::unpack_zip(&zip, &dest, ROOMY).is_err());
}
```

```rust path=src/sources/archive/tests.rs
use std::path::PathBuf;

use super::safe_path;

#[test]
fn refuses_absolute_paths_and_drive_letters() {
    assert!(safe_path("/etc/passwd").is_err());
    assert!(safe_path("\\windows\\evil").is_err());
    assert!(safe_path("C:/evil.dat").is_err());
    assert!(safe_path("").is_err());
    assert_eq!(
        safe_path("ldraw\\parts\\s\\3001s01.dat").unwrap(),
        PathBuf::from("ldraw/parts/s/3001s01.dat")
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --lib --test archive
```

Expected: fails to build: `brick_part_data` has no module `sources`.

- [ ] **Step 3: Write the code**

```rust path=src/sources/archive.rs
//! Reading and unpacking source archives safely (SRC-6).

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// How much an archive may hold before it is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most entries, files and folders together.
    pub max_entries: usize,
    /// The most bytes all files hold once unpacked.
    pub max_bytes: u64,
}

impl Limits {
    /// Limits well above the real sources: LDraw's complete library is about 137 MB zipped and holds
    /// about 60,000 entries.
    pub const SOURCES: Self = Self {
        max_entries: 200_000,
        max_bytes: 4 * 1024 * 1024 * 1024,
    };
}

/// Reads every entry of a zip archive without writing anything, and returns each file's path inside
/// it.
///
/// # Errors
///
/// Fails when the archive cannot be read as a zip file, when an entry's path is absolute or has a `..`
/// part, when an entry is a link, or when the archive is over a limit.
pub fn check_zip(archive: &Path, limits: Limits) -> Result<Vec<PathBuf>> {
    walk(archive, limits, None)
}

/// Unpacks a zip archive into `dest`, which must be missing or empty, after checking the whole
/// archive first, so a refused archive writes nothing.
///
/// # Errors
///
/// Fails when `check_zip` refuses the archive, when `dest` holds anything, or when a file cannot be
/// written.
pub fn unpack_zip(archive: &Path, dest: &Path, limits: Limits) -> Result<Vec<PathBuf>> {
    check_zip(archive, limits)?;
    if dest.exists() {
        let mut entries = fs::read_dir(dest).with_context(|| format!("reading {}", dest.display()))?;
        if entries.next().is_some() {
            bail!("{} is not empty", dest.display());
        }
    }
    fs::create_dir_all(dest).with_context(|| format!("creating {}", dest.display()))?;
    walk(archive, limits, Some(dest))
}

/// The path an archive entry unpacks to, relative to the destination. Refuses an absolute path, a
/// drive letter and any `..` part; `\` counts as a separator, as in LDraw's own archives.
///
/// # Errors
///
/// Fails on an absolute path, a drive letter, a `..` part, or a name with no part left.
fn safe_path(name: &str) -> Result<PathBuf> {
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/') || normalized.as_bytes().get(1) == Some(&b':') {
        bail!("{name}: an absolute path is refused");
    }
    let mut path = PathBuf::new();
    for part in normalized.split('/') {
        match part {
            "" | "." => {}
            ".." => bail!("{name}: a `..` part is refused"),
            _ => path.push(part),
        }
    }
    if path.as_os_str().is_empty() {
        bail!("an entry with an empty name is refused");
    }
    Ok(path)
}

fn walk(archive: &Path, limits: Limits, dest: Option<&Path>) -> Result<Vec<PathBuf>> {
    let file = fs::File::open(archive).with_context(|| format!("opening {}", archive.display()))?;
    let mut zip =
        zip::ZipArchive::new(file).with_context(|| format!("reading {} as a zip archive", archive.display()))?;
    if zip.len() > limits.max_entries {
        bail!(
            "{} holds {} entries, over the limit of {}",
            archive.display(),
            zip.len(),
            limits.max_entries
        );
    }
    let mut total: u64 = 0;
    let mut paths = Vec::with_capacity(zip.len());
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let name = entry.name()?.into_owned();
        let relative = safe_path(&name)?;
        if entry.is_symlink() {
            bail!("{name}: a link entry is refused");
        }
        if entry.is_dir() {
            if let Some(dest) = dest {
                fs::create_dir_all(dest.join(&relative))?;
            }
            continue;
        }
        // Read one byte past what is left, so an entry whose header understates its size is still
        // caught.
        let mut capped = (&mut entry).take((limits.max_bytes - total).saturating_add(1));
        let written = match dest {
            Some(dest) => {
                let target = dest.join(&relative);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out = fs::File::create(&target).with_context(|| format!("creating {}", target.display()))?;
                io::copy(&mut capped, &mut out)?
            }
            None => io::copy(&mut capped, &mut io::sink())?,
        };
        total += written;
        if total > limits.max_bytes {
            bail!("{} unpacks to more than {} bytes", archive.display(), limits.max_bytes);
        }
        paths.push(relative);
    }
    Ok(paths)
}

#[cfg(test)]
mod tests;
```

```rust path=src/sources.rs
//! The sources the converter reads: checking and unpacking their archives, and pinning each kept copy
//! (SRC-1 to SRC-7).

pub mod archive;
```

```rust edit path=src/lib.rs
<<<<<<< find
//! Converts openly licensed brick part libraries into files a web page can draw and fit together.
=======
//! Converts openly licensed brick part libraries into files a web page can draw and fit together.

pub mod sources;
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --lib --test archive
```

Expected: 1 passed in the library, 6 passed in `archive`.

- [ ] **Step 5: Commit**

```sh
git add tests/common/mod.rs tests/archive.rs src/sources/archive/tests.rs src/sources/archive.rs src/sources.rs src/lib.rs
git commit -m "feat(sources): check and unpack source archives safely"
```

Expected: one commit.

### Task 3: Pin and verify the sources

**Implements:** SRC-1, SRC-2, SRC-3, SRC-5

**Test:** `cargo test --locked --lib --test pins`

**Files:** `tests/pins.rs`, `src/sources/pins/tests.rs`, `src/sources/pins.rs`, `src/sources.rs`

**Interfaces:**
- Consumes: `archive::check_zip`, `archive::Limits::SOURCES` from Task 2, and the tests' shared `common::write_zip`.
- Produces: `sources::pins::Pins` (with `files`, `verify`, `release_readme`), `pins::Source`, `pins::ShadowSource`, `pins::PinnedFile`, `pins::PinInputs`, `pins::Pinned`, `pins::pin`, `pins::write_pinned`, `pins::read_pins`, `pins::sha256sums`, `pins::sha256_file`, `pins::ldraw_version`, `pins::read_models`, `pins::next_sources_tag`, and the constants `LDRAW_FILE`, `SHADOW_FILE`, `REBRICKABLE_FILES`. The header readers (`update_of`, `parse_update_name`, `model_license_ok`) and the input checks (`check_*`) are private, with their unit tests in `src/sources/pins/tests.rs`. Plans 2 on read `Pins` with `read_pins` from `sources/pins.json` and call `verify` before a build.

- [ ] **Step 1: Write the failing test**

```rust path=tests/pins.rs
//! SRC-2, SRC-3 and SRC-5: pinning a download, checking it later, and naming its release.

use std::fs;
use std::path::Path;

use brick_part_data::sources::pins::{self, PinInputs, Pins};

mod common;
use common::{Entry, write_zip};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// A download as the sources workflow leaves it, with two set models, one of them not CC BY.
fn download(dir: &Path) -> PinInputs {
    write_zip(
        &dir.join(pins::LDRAW_FILE),
        &[
            Entry::Folder("ldraw/"),
            Entry::File(
                "ldraw/parts/3001.dat",
                b"0 Brick  2 x  4\n0 !LDRAW_ORG Part UPDATE 2004-02\n",
            ),
            Entry::File(
                "ldraw/parts/3003.dat",
                b"0 Brick  2 x  2\n0 !LDRAW_ORG Part UPDATE 2026-03\n",
            ),
            Entry::File("ldraw/p/stud.dat", b"0 Stud\n0 !LDRAW_ORG Primitive UPDATE 2025-11\n"),
            Entry::File("ldraw/CAreadme.txt", b"license\n"),
        ],
    );
    write_zip(
        &dir.join(pins::SHADOW_FILE),
        &[Entry::File("LDCadShadowLibrary-main/parts/3001.dat", b"0 shadow\n")],
    );
    for name in pins::REBRICKABLE_FILES {
        fs::write(dir.join(name), format!("data of {name}")).unwrap();
    }
    fs::write(
        dir.join("10030-1.mpd"),
        "0 Name: 10030 - main.ldr\n0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n",
    )
    .unwrap();
    fs::write(
        dir.join("99999-1.mpd"),
        "0 Name: 99999 - main.ldr\n0 !LICENSE All rights reserved\n",
    )
    .unwrap();
    PinInputs {
        release: "sources-2026-12-15-1".into(),
        date: "2026-12-15".into(),
        shadow_commit: COMMIT.into(),
        shadow_date: "2026-09-10".into(),
        shadow_covers: "2026-03".into(),
        models: vec!["10030-1.mpd".into(), "99999-1.mpd".into()],
    }
}

#[test]
fn pins_a_download_with_versions_and_checksums() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pinned = pins::pin(dir.path(), &inputs).unwrap();
    let pins = &pinned.pins;

    assert_eq!(pins.release, "sources-2026-12-15-1");
    assert_eq!(pins.ldraw.version, "2026-03");
    assert_eq!(pins.shadow.commit, COMMIT);
    assert_eq!(pins.shadow.covers, "2026-03");
    assert_eq!(pins.rebrickable.version, "2026-12-15");
    assert_eq!(pins.rebrickable.files.len(), 5);
    assert_eq!(pins.models.files.len(), 1);
    assert_eq!(pins.models.files[0].name, "10030-1.mpd");
    assert_eq!(pinned.dropped_models, vec!["99999-1.mpd".to_owned()]);

    let expected = pins::sha256_file(&dir.path().join("parts.csv.gz")).unwrap();
    let parts = pins
        .rebrickable
        .files
        .iter()
        .find(|f| f.name == "parts.csv.gz")
        .unwrap();
    assert_eq!(parts.sha256, expected);
    assert_eq!(parts.sha256.len(), 64);
}

#[test]
fn the_pins_file_round_trips_and_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    let json = serde_json::to_string_pretty(&pins).unwrap();
    let read: Pins = serde_json::from_str(&json).unwrap();
    assert_eq!(read, pins);
    read.verify(dir.path()).unwrap();
}

#[test]
fn verify_names_every_changed_or_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    fs::write(dir.path().join("colors.csv.gz"), "changed").unwrap();
    fs::remove_file(dir.path().join("10030-1.mpd")).unwrap();
    let error = pins.verify(dir.path()).unwrap_err().to_string();
    assert!(error.contains("colors.csv.gz: checksum"), "{error}");
    assert!(error.contains("10030-1.mpd: missing"), "{error}");
}

#[test]
fn pinning_refuses_bad_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let bad = [
        PinInputs {
            shadow_commit: "main; rm -rf /".into(),
            ..inputs.clone()
        },
        PinInputs {
            shadow_covers: "2026-3".into(),
            ..inputs.clone()
        },
        PinInputs {
            date: "15/12/2026".into(),
            ..inputs.clone()
        },
        PinInputs {
            release: "v1.0.0".into(),
            ..inputs.clone()
        },
    ];
    for inputs in bad {
        assert!(pins::pin(dir.path(), &inputs).is_err());
    }
}

#[test]
fn pinning_refuses_an_unsafe_archive() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    write_zip(
        &dir.path().join(pins::SHADOW_FILE),
        &[Entry::Link("parts/link.dat", "/etc/passwd")],
    );
    assert!(pins::pin(dir.path(), &inputs).is_err());
}

#[test]
fn the_sha256sums_file_lists_every_kept_file() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    let sums = pins::sha256sums(&pins);
    assert_eq!(sums.lines().count(), 8);
    assert!(sums.contains("  complete.zip\n"));
    assert!(!sums.contains("99999-1.mpd"));
}

#[test]
fn the_release_readme_names_each_source_and_the_rebrickable_statement() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let readme = pins::pin(dir.path(), &inputs).unwrap().pins.release_readme();
    assert!(readme.contains("https://library.ldraw.org"));
    assert!(readme.contains("CC BY-SA 4.0"));
    assert!(readme.contains(COMMIT));
    assert!(readme.contains("Data sourced from Rebrickable."));
    assert!(readme.contains("10030-1.mpd"));
}

#[test]
fn numbers_sources_tags_past_every_existing_one() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        pins::next_sources_tag("2026-12-15", &none).unwrap(),
        "sources-2026-12-15-1"
    );
    let existing = vec![
        "sources-2026-12-15-1".to_owned(),
        "sources-2026-12-15-3".to_owned(),
        "sources-2026-12-14-7".to_owned(),
        "v1.0.0".to_owned(),
    ];
    assert_eq!(
        pins::next_sources_tag("2026-12-15", &existing).unwrap(),
        "sources-2026-12-15-4"
    );
    assert!(pins::next_sources_tag("tomorrow", &none).is_err());
}

#[test]
fn refuses_a_tag_number_past_the_highest_there_is() {
    let existing = vec![format!("sources-2026-12-15-{}", u32::MAX)];
    assert!(pins::next_sources_tag("2026-12-15", &existing).is_err());
}

#[test]
fn reads_the_model_list_skipping_comments_and_blank_lines() {
    let text = "# Official set models\n10030-1.mpd\n\n  42100-1.mpd  \n";
    assert_eq!(pins::read_models(text), ["10030-1.mpd", "42100-1.mpd"]);
}
```

```rust path=src/sources/pins/tests.rs
use super::{check_release_tag, model_license_ok, parse_update_name, update_of};

#[test]
fn reads_the_update_an_ldraw_header_names() {
    assert_eq!(
        update_of("0 Brick\n0 !LDRAW_ORG Part UPDATE 2026-03\n"),
        Some((2026, 3))
    );
    assert_eq!(update_of("0 Brick\n0 !LDRAW_ORG Part\n"), None);
    assert_eq!(parse_update_name("2026-3"), None);
    assert!(parse_update_name("2025-12") < parse_update_name("2026-01"));
}

#[test]
fn accepts_only_cc_by_model_licenses() {
    assert!(model_license_ok(
        "0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n"
    ));
    assert!(model_license_ok(
        "0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n"
    ));
    assert!(!model_license_ok("0 !LICENSE Not redistributable\n"));
    assert!(!model_license_ok("0 Name: model.ldr\n"));
}

#[test]
fn checks_the_shape_of_release_tags() {
    assert!(check_release_tag("sources-2026-12-15-12").is_ok());
    assert!(check_release_tag("sources-2026-12-15").is_err());
    assert!(check_release_tag("sources-2026-12-15-").is_err());
    assert!(check_release_tag("sources-2026-12-15-1x").is_err());
    assert!(check_release_tag("sources-2026-12-1é-1").is_err());
    assert!(check_release_tag("sources-é").is_err());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --lib --test pins
```

Expected: fails to build: `sources` has no module `pins`.

- [ ] **Step 3: Write the code**

```rust path=src/sources/pins.rs
//! The pins file: which kept copy of each source a build reads, and its checksums (SRC-1 to SRC-5).

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::sources::archive::{self, Limits};

/// The file name the LDraw library is kept under in a sources release.
pub const LDRAW_FILE: &str = "complete.zip";
/// The file name the Shadow Library is kept under in a sources release.
pub const SHADOW_FILE: &str = "shadow-library.zip";
/// Rebrickable's Downloads files the build reads (SRC-5).
pub const REBRICKABLE_FILES: [&str; 5] = [
    "parts.csv.gz",
    "colors.csv.gz",
    "part_mappings.csv.gz",
    "color_mappings.csv.gz",
    "part_relationships.csv.gz",
];

/// What a build reads, and from where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pins {
    /// The tag of the sources release that keeps every file below.
    pub release: String,
    /// The LDraw parts library; its version is the newest LDraw update it holds, as `YYYY-RR`.
    pub ldraw: Source,
    /// The LDCad Shadow Library.
    pub shadow: ShadowSource,
    /// Rebrickable's Downloads files; their version is the day they were downloaded.
    pub rebrickable: Source,
    /// The official set models CHK-7 reads; their version is the day they were downloaded.
    pub models: Source,
}

/// One source: its version and its files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// The source's version: an LDraw update, or the day it was downloaded.
    pub version: String,
    /// The source's kept files.
    pub files: Vec<PinnedFile>,
}

/// The Shadow Library: the commit it is, that commit's date, and the last LDraw update it covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadowSource {
    /// The full commit, 40 lower-case hexadecimal digits.
    pub commit: String,
    /// The commit's date, `YYYY-MM-DD`.
    pub date: String,
    /// The last LDraw update it covers, `YYYY-RR`.
    pub covers: String,
    /// The kept archive of that commit.
    pub files: Vec<PinnedFile>,
}

/// One kept file and its SHA-256, in lower-case hexadecimal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedFile {
    /// The file's name in the sources release.
    pub name: String,
    /// The file's SHA-256.
    pub sha256: String,
}

/// What the sources workflow knows when it pins a download.
#[derive(Clone, Debug)]
pub struct PinInputs {
    /// The sources release's tag, `sources-YYYY-MM-DD-N`.
    pub release: String,
    /// The day of the download, `YYYY-MM-DD`.
    pub date: String,
    /// The Shadow Library's full commit.
    pub shadow_commit: String,
    /// That commit's date, `YYYY-MM-DD`.
    pub shadow_date: String,
    /// The last LDraw update the Shadow Library covers, `YYYY-RR`.
    pub shadow_covers: String,
    /// The set models' file names, as `sources/models.txt` lists them.
    pub models: Vec<String>,
}

/// What pinning a download gives: the pins, and the set models left out for their license.
#[derive(Clone, Debug)]
pub struct Pinned {
    /// The pins of every kept file.
    pub pins: Pins,
    /// The set models left out because their header names no CC BY license.
    pub dropped_models: Vec<String>,
}

impl Pins {
    /// Every kept file, in the order the pins list them.
    pub fn files(&self) -> impl Iterator<Item = &PinnedFile> {
        self.ldraw
            .files
            .iter()
            .chain(&self.shadow.files)
            .chain(&self.rebrickable.files)
            .chain(&self.models.files)
    }

    /// Checks that `dir` holds every kept file with its pinned checksum, and names every one that
    /// is missing or differs.
    ///
    /// # Errors
    ///
    /// Fails when any kept file is missing, cannot be read, or has another checksum.
    pub fn verify(&self, dir: &Path) -> Result<()> {
        let mut problems = Vec::new();
        for file in self.files() {
            let path = dir.join(&file.name);
            if !path.is_file() {
                problems.push(format!("{}: missing", file.name));
                continue;
            }
            let actual = sha256_file(&path)?;
            if actual != file.sha256 {
                problems.push(format!("{}: checksum {actual}, pinned {}", file.name, file.sha256));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            bail!("the sources do not match their pins:\n{}", problems.join("\n"))
        }
    }

    /// The readme of the sources release: each source with its link, version and license, and the
    /// statement Rebrickable's terms ask for.
    #[must_use]
    pub fn release_readme(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "# Sources {}\n", self.release);
        text.push_str(
            "Exact copies of the sources the part-data converter reads, kept so that every build \
             can be repeated. Nothing here is changed from what each source published.\n\n",
        );
        let _ = writeln!(
            text,
            "- `{LDRAW_FILE}`: the LDraw parts library, https://library.ldraw.org, up to update {}. \
             CC BY 4.0, some files CC BY 2.0; see `CAreadme.txt` inside.",
            self.ldraw.version
        );
        let _ = writeln!(
            text,
            "- `{SHADOW_FILE}`: the LDCad Shadow Library, \
             https://github.com/RolandMelkert/LDCadShadowLibrary, commit {} of {}, covering LDraw \
             up to update {}. CC BY-SA 4.0.",
            self.shadow.commit, self.shadow.date, self.shadow.covers
        );
        let _ = writeln!(
            text,
            "- `{}`: downloaded on {} from https://rebrickable.com/downloads/. Data sourced from \
             Rebrickable.",
            REBRICKABLE_FILES.join("`, `"),
            self.rebrickable.version
        );
        let models: Vec<&str> = self.models.files.iter().map(|f| f.name.as_str()).collect();
        let _ = writeln!(
            text,
            "- `{}`: official set models from LDraw's Official Model Repository, \
             https://library.ldraw.org/omr, downloaded on {}. Each under the CC BY license its \
             header names; used only to check the converter, never published with its data.",
            models.join("`, `"),
            self.models.version
        );
        text
    }
}

/// Pins a fresh download in `dir`: checks the archives (SRC-6), reads the LDraw library's version,
/// keeps only the set models whose header names a CC BY license (SRC-3), and checksums each file.
///
/// # Errors
///
/// Fails when an input is not in its shape, when an archive is refused, when the LDraw library names
/// no update, or when a file is missing or cannot be read.
pub fn pin(dir: &Path, inputs: &PinInputs) -> Result<Pinned> {
    check_release_tag(&inputs.release)?;
    check_date(&inputs.date)?;
    check_commit(&inputs.shadow_commit)?;
    check_date(&inputs.shadow_date)?;
    check_update_name(&inputs.shadow_covers)?;

    let ldraw_path = dir.join(LDRAW_FILE);
    archive::check_zip(&ldraw_path, Limits::SOURCES)?;
    archive::check_zip(&dir.join(SHADOW_FILE), Limits::SOURCES)?;
    let version = ldraw_version(&ldraw_path)?;

    let mut model_files = Vec::new();
    let mut dropped_models = Vec::new();
    for name in &inputs.models {
        let path = dir.join(name);
        let text = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        if model_license_ok(&String::from_utf8_lossy(&text)) {
            model_files.push(pinned(dir, name)?);
        } else {
            dropped_models.push(name.clone());
        }
    }

    let pins = Pins {
        release: inputs.release.clone(),
        ldraw: Source {
            version,
            files: vec![pinned(dir, LDRAW_FILE)?],
        },
        shadow: ShadowSource {
            commit: inputs.shadow_commit.clone(),
            date: inputs.shadow_date.clone(),
            covers: inputs.shadow_covers.clone(),
            files: vec![pinned(dir, SHADOW_FILE)?],
        },
        rebrickable: Source {
            version: inputs.date.clone(),
            files: REBRICKABLE_FILES
                .iter()
                .map(|name| pinned(dir, name))
                .collect::<Result<_>>()?,
        },
        models: Source {
            version: inputs.date.clone(),
            files: model_files,
        },
    };
    Ok(Pinned { pins, dropped_models })
}

/// Writes what pinning gives: the pins file at `out_pins`, and the sources release's `README.md` and
/// `SHA256SUMS` in `dir`.
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn write_pinned(pins: &Pins, dir: &Path, out_pins: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(pins)? + "\n";
    write(out_pins, &json)?;
    write(&dir.join("README.md"), &pins.release_readme())?;
    write(&dir.join("SHA256SUMS"), &sha256sums(pins))
}

/// Reads a pins file.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold pins.
pub fn read_pins(path: &Path) -> Result<Pins> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {} as a pins file", path.display()))
}

/// The lines of a `SHA256SUMS` file for every kept file, as `sha256sum --check` reads them.
#[must_use]
pub fn sha256sums(pins: &Pins) -> String {
    pins.files().fold(String::new(), |mut text, file| {
        let _ = writeln!(text, "{}  {}", file.sha256, file.name);
        text
    })
}

/// The SHA-256 of a file, in lower-case hexadecimal.
///
/// # Errors
///
/// Fails when the file cannot be opened or read.
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

/// The newest LDraw update any part or primitive file in the library names on its `!LDRAW_ORG`
/// line, as `YYYY-RR`.
///
/// # Errors
///
/// Fails when the archive cannot be read as a zip file, or when no `.dat` file in it names an update.
pub fn ldraw_version(archive: &Path) -> Result<String> {
    let file = fs::File::open(archive).with_context(|| format!("opening {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut newest: Option<(u16, u16)> = None;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        if !entry.name()?.to_ascii_lowercase().ends_with(".dat") {
            continue;
        }
        let mut head = Vec::new();
        (&mut entry).take(4096).read_to_end(&mut head)?;
        io::copy(&mut entry, &mut io::sink())?;
        if let Some(update) = update_of(&String::from_utf8_lossy(&head)) {
            newest = newest.max(Some(update));
        }
    }
    match newest {
        Some((year, release)) => Ok(format!("{year:04}-{release:02}")),
        None => bail!("{} names no LDraw update", archive.display()),
    }
}

/// The update an LDraw file's `!LDRAW_ORG` line names, such as `UPDATE 2026-03`, as (year, number).
#[must_use]
fn update_of(text: &str) -> Option<(u16, u16)> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("0 !LDRAW_ORG"))?;
    let mut words = line.split_whitespace();
    words.find(|word| *word == "UPDATE")?;
    parse_update_name(words.next()?)
}

/// Parses an update name, `YYYY-RR`, as (year, number).
#[must_use]
fn parse_update_name(name: &str) -> Option<(u16, u16)> {
    let (year, release) = name.split_once('-')?;
    if year.len() != 4 || release.len() != 2 {
        return None;
    }
    if !year.bytes().chain(release.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((year.parse().ok()?, release.parse().ok()?))
}

/// Whether a set model's header names a CC BY license. LDraw writes CC BY 2.0 as "CCAL version
/// 2.0".
#[must_use]
fn model_license_ok(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("0 !LICENSE"))
        .any(|line| line.contains("CC BY") || line.contains("CCAL version 2.0"))
}

/// The next free sources release tag for `date`: `sources-<date>-<n>`, one past the highest number
/// any existing tag of that date has, so a number is never used twice.
///
/// # Errors
///
/// Fails when `date` is not written `YYYY-MM-DD`, or when an existing tag holds the highest number there is.
pub fn next_sources_tag(date: &str, existing: &[String]) -> Result<String> {
    check_date(date)?;
    let prefix = format!("sources-{date}-");
    let highest = existing
        .iter()
        .filter_map(|tag| tag.trim().strip_prefix(&prefix)?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    let Some(next) = highest.checked_add(1) else {
        bail!("{prefix}{highest} is the highest number a sources release can have")
    };
    Ok(format!("{prefix}{next}"))
}

/// The set models' file names in the text of `sources/models.txt`: one a line, skipping blank lines and lines
/// that start with `#`.
#[must_use]
pub fn read_models(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Refuses anything but a date written `YYYY-MM-DD`.
///
/// # Errors
///
/// Fails on any other text.
fn check_date(date: &str) -> Result<()> {
    let bytes = date.as_bytes();
    let shape = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    if shape {
        Ok(())
    } else {
        bail!("`{date}` is not a date written YYYY-MM-DD")
    }
}

/// Refuses anything but a full git commit, 40 lower-case hexadecimal digits.
///
/// # Errors
///
/// Fails on any other text.
fn check_commit(commit: &str) -> Result<()> {
    let shape = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if shape {
        Ok(())
    } else {
        bail!("`{commit}` is not a full git commit")
    }
}

/// Refuses anything but an LDraw update name, `YYYY-RR`.
///
/// # Errors
///
/// Fails on any other text.
fn check_update_name(name: &str) -> Result<()> {
    match parse_update_name(name) {
        Some(_) => Ok(()),
        None => bail!("`{name}` is not an LDraw update written YYYY-RR"),
    }
}

/// Refuses anything but a sources release tag, `sources-YYYY-MM-DD-N`.
///
/// # Errors
///
/// Fails on any other text.
fn check_release_tag(tag: &str) -> Result<()> {
    let valid = tag
        .strip_prefix("sources-")
        .and_then(|rest| rest.split_at_checked(10))
        .is_some_and(|(date, number)| {
            check_date(date).is_ok()
                && number
                    .strip_prefix('-')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    if valid {
        Ok(())
    } else {
        bail!("`{tag}` is not a sources release tag")
    }
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

fn pinned(dir: &Path, name: &str) -> Result<PinnedFile> {
    Ok(PinnedFile {
        name: name.to_owned(),
        sha256: sha256_file(&dir.join(name))?,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

#[cfg(test)]
mod tests;
```

```rust edit path=src/sources.rs
<<<<<<< find
pub mod archive;
=======
pub mod archive;
pub mod pins;
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --lib --test pins
```

Expected: 4 passed in the library, 10 passed in `pins`.

- [ ] **Step 5: Commit**

```sh
git add tests/pins.rs src/sources/pins/tests.rs src/sources/pins.rs src/sources.rs
git commit -m "feat(sources): pin each source with its version and checksum"
```

Expected: one commit.

### Task 4: The sources commands

**Implements:** SRC-2, SRC-6

**Test:** `cargo test --locked --test cli`

**Files:** `tests/cli.rs`, `src/main.rs`

**Interfaces:**
- Consumes: `archive::unpack_zip` from Task 2; `pins::pin`, `pins::write_pinned`, `pins::read_pins`, `pins::read_models`, `pins::next_sources_tag` and `Pins::verify` from Task 3. `main.rs` only parses the command, calls the library and prints.
- Produces: the program `brick-part-data` with `sources next-tag --date --tags`, `sources pin --dir --release --date --shadow-commit --shadow-date --shadow-covers --models --out-pins` (writes the pins file, and `README.md` and `SHA256SUMS` into `--dir`), `sources verify --pins --dir`, and `sources unpack --archive --dest`. Each exits non-zero with `error: ...` on stderr when it refuses.

- [ ] **Step 1: Write the failing test**

```rust path=tests/cli.rs
//! RUN-1: the sources commands, run as the workflows run them.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

use zip::write::SimpleFileOptions;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn write_zip(path: &Path, name: &str, contents: &str) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    writer.start_file(name, SimpleFileOptions::default()).unwrap();
    writer.write_all(contents.as_bytes()).unwrap();
    writer.finish().unwrap();
}

#[test]
fn next_tag_reads_existing_tags_from_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let tags = dir.path().join("tags.txt");
    fs::write(&tags, "sources-2026-12-15-1\nsources-2026-12-15-2\n").unwrap();
    let output = run(&[
        "sources",
        "next-tag",
        "--date",
        "2026-12-15",
        "--tags",
        tags.to_str().unwrap(),
    ]);
    assert!(output.status.success());
    assert_eq!(text(&output), "sources-2026-12-15-3\n");
}

#[test]
fn pin_then_verify_a_download() {
    let dir = tempfile::tempdir().unwrap();
    let dl = dir.path().join("dl");
    fs::create_dir(&dl).unwrap();
    write_zip(
        &dl.join("complete.zip"),
        "ldraw/parts/3001.dat",
        "0 Brick  2 x  4\n0 !LDRAW_ORG Part UPDATE 2026-03\n",
    );
    write_zip(&dl.join("shadow-library.zip"), "lib/3001.dat", "0 shadow\n");
    for name in [
        "parts.csv.gz",
        "colors.csv.gz",
        "part_mappings.csv.gz",
        "color_mappings.csv.gz",
        "part_relationships.csv.gz",
    ] {
        fs::write(dl.join(name), name).unwrap();
    }
    fs::write(
        dl.join("10030-1.mpd"),
        "0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n",
    )
    .unwrap();
    let models = dir.path().join("models.txt");
    fs::write(&models, "# set models\n10030-1.mpd\n\n").unwrap();
    let pins = dir.path().join("pins.json");

    let output = run(&[
        "sources",
        "pin",
        "--dir",
        dl.to_str().unwrap(),
        "--release",
        "sources-2026-12-15-1",
        "--date",
        "2026-12-15",
        "--shadow-commit",
        "0123456789abcdef0123456789abcdef01234567",
        "--shadow-date",
        "2026-09-10",
        "--shadow-covers",
        "2026-03",
        "--models",
        models.to_str().unwrap(),
        "--out-pins",
        pins.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(dl.join("README.md").is_file());
    assert_eq!(fs::read_to_string(dl.join("SHA256SUMS")).unwrap().lines().count(), 8);

    let verify = |dir: &Path| {
        run(&[
            "sources",
            "verify",
            "--pins",
            pins.to_str().unwrap(),
            "--dir",
            dir.to_str().unwrap(),
        ])
    };
    assert!(verify(&dl).status.success());
    fs::write(dl.join("parts.csv.gz"), "changed").unwrap();
    let failed = verify(&dl);
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("parts.csv.gz: checksum"));
}

#[test]
fn unpack_refuses_an_unsafe_archive() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("bad.zip");
    write_zip(&archive, "../evil.dat", "x");
    let dest = dir.path().join("out");
    let output = run(&[
        "sources",
        "unpack",
        "--archive",
        archive.to_str().unwrap(),
        "--dest",
        dest.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(!dir.path().join("evil.dat").exists());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test cli
```

Expected: fails to build: `CARGO_BIN_EXE_brick-part-data` is not set, as there is no program yet.

- [ ] **Step 3: Write the code**

```rust path=src/main.rs
//! The command-line program: one command for every step, run the same way locally and in the
//! workflows (RUN-1).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keep and check the sources a build reads.
    #[command(subcommand)]
    Sources(SourcesCommand),
}

#[derive(Subcommand)]
enum SourcesCommand {
    /// Print the next free sources release tag for a day.
    NextTag {
        /// The day, YYYY-MM-DD.
        #[arg(long)]
        date: String,
        /// A file listing the existing tags, one a line.
        #[arg(long)]
        tags: PathBuf,
    },
    /// Check a fresh download and write its pins, readme and SHA256SUMS.
    Pin {
        /// The folder holding the downloaded files.
        #[arg(long)]
        dir: PathBuf,
        /// The sources release tag the files will be kept under.
        #[arg(long)]
        release: String,
        /// The day of the download, YYYY-MM-DD.
        #[arg(long)]
        date: String,
        /// The Shadow Library's full commit.
        #[arg(long)]
        shadow_commit: String,
        /// The date of that commit, YYYY-MM-DD.
        #[arg(long)]
        shadow_date: String,
        /// The last LDraw update the Shadow Library covers, YYYY-RR.
        #[arg(long)]
        shadow_covers: String,
        /// The file naming the set models, one a line.
        #[arg(long)]
        models: PathBuf,
        /// Where to write the pins file.
        #[arg(long)]
        out_pins: PathBuf,
    },
    /// Check that a folder holds every pinned file with its pinned checksum.
    Verify {
        /// The pins file.
        #[arg(long)]
        pins: PathBuf,
        /// The folder holding the kept files.
        #[arg(long)]
        dir: PathBuf,
    },
    /// Unpack a zip archive into an empty folder, refusing unsafe entries.
    Unpack {
        /// The archive.
        #[arg(long)]
        archive: PathBuf,
        /// The folder to unpack into; missing or empty.
        #[arg(long)]
        dest: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Sources(command) => sources(command),
    }
}

fn sources(command: SourcesCommand) -> Result<()> {
    match command {
        SourcesCommand::NextTag { date, tags } => {
            let text = read(&tags)?;
            let existing: Vec<String> = text.lines().map(str::to_owned).collect();
            println!("{}", pins::next_sources_tag(&date, &existing)?);
        }
        SourcesCommand::Pin {
            dir,
            release,
            date,
            shadow_commit,
            shadow_date,
            shadow_covers,
            models,
            out_pins,
        } => {
            let models = pins::read_models(&read(&models)?);
            let inputs = PinInputs {
                release,
                date,
                shadow_commit,
                shadow_date,
                shadow_covers,
                models,
            };
            let pinned = pins::pin(&dir, &inputs)?;
            for name in &pinned.dropped_models {
                eprintln!("left out {name}: its header names no CC BY license");
            }
            pins::write_pinned(&pinned.pins, &dir, &out_pins)?;
        }
        SourcesCommand::Verify { pins, dir } => {
            pins::read_pins(&pins)?.verify(&dir)?;
            println!("every pinned file matches");
        }
        SourcesCommand::Unpack { archive, dest } => {
            let files = archive::unpack_zip(&archive, &dest, Limits::SOURCES)?;
            println!("unpacked {} files", files.len());
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test cli
```

Expected: 3 passed.

- [ ] **Step 5: Commit**

```sh
git add tests/cli.rs src/main.rs
git commit -m "feat(sources): add the sources commands"
```

Expected: one commit.

### Task 5: The sources and CI workflows

**Implements:** SRC-1, SRC-3, SRC-4, SRC-5, SRC-7, RUN-6

**Test:** `cargo test --locked --test workflows`

**Files:** `tests/workflows.rs`, `.github/workflows/sources.yml`, `.github/workflows/sources-closed.yml`, `.github/workflows/ci.yml`, `sources/models.txt`

**Interfaces:**
- Consumes: the `sources` commands from Task 4; the gates from Task 1.
- Produces: the hand-started "Update sources" workflow (inputs `shadow_ref`, `shadow_covers`), which makes a `sources-YYYY-MM-DD-N` pre-release and opens a pull request on the branch `sources/<tag>` that adds or changes `sources/pins.json`; the workflow that deletes that release when its pull request is closed unmerged; and CI, which runs the four gates.

- [ ] **Step 1: Write the failing test**

```rust path=tests/workflows.rs
//! RUN-6 and SRC-7: every workflow grants nothing by default, each job names its permissions, only
//! the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.

use std::fs;
use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader};

/// The jobs allowed to write, as (workflow file, job).
const WRITERS: [(&str, &str); 3] = [
    ("sources.yml", "release"),
    ("sources.yml", "pull-request"),
    ("sources-closed.yml", "remove"),
];

fn workflows() -> Vec<(String, Yaml)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut found: Vec<(String, Yaml)> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&path).unwrap();
            let mut docs = YamlLoader::load_from_str(&text).unwrap();
            (name, docs.remove(0))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
    workflow["jobs"]
        .as_hash()
        .unwrap()
        .iter()
        .map(|(name, job)| (name.as_str().unwrap().to_owned(), job))
        .collect()
}

#[test]
fn the_workflows_exist() {
    let names: Vec<String> = workflows().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["ci.yml", "sources-closed.yml", "sources.yml"]);
}

#[test]
fn every_workflow_grants_nothing_by_default() {
    for (name, workflow) in workflows() {
        let permissions = workflow["permissions"].as_hash();
        assert!(
            permissions.is_some_and(yaml_rust2::yaml::Hash::is_empty),
            "{name}: top-level permissions must be {{}}"
        );
    }
}

#[test]
fn only_the_named_jobs_may_write() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            let permissions = job["permissions"]
                .as_hash()
                .unwrap_or_else(|| panic!("{name}: job {job_name} names no permissions"));
            let writes = permissions.values().any(|level| level.as_str() == Some("write"));
            let allowed = WRITERS.contains(&(name.as_str(), job_name.as_str()));
            assert!(!writes || allowed, "{name}: job {job_name} may not write");
        }
    }
}

#[test]
fn no_command_has_a_workflow_value_pasted_into_it() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            for step in job["steps"].as_vec().unwrap() {
                if let Some(run) = step["run"].as_str() {
                    assert!(
                        !run.contains("${{"),
                        "{name}: job {job_name} pastes a workflow value into a command"
                    );
                }
            }
        }
    }
}

#[test]
fn every_action_is_pinned_to_a_full_commit() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for (name, _) in workflows() {
        let text = fs::read_to_string(dir.join(&name)).unwrap();
        for line in text.lines().filter(|line| line.trim_start().starts_with("- uses: ")) {
            let (_, reference) = line
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: no version: {line}"));
            let (commit, version) = reference.split_once(" # v").unwrap_or((reference, ""));
            assert!(
                commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()) && !version.is_empty(),
                "{name}: not pinned to a full commit with its version beside it: {line}"
            );
        }
    }
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test workflows
```

Expected: fails: `.github/workflows` does not exist.

- [ ] **Step 3: Write the workflows and the model list**

```yaml path=.github/workflows/sources.yml
# Keeps an exact copy of every source in a sources release and opens a pull request that pins it
# (SRC-3, SRC-4). Downloads are fetched and checked in a job that cannot write (SRC-7); only the
# jobs that make the release and open the pull request can (RUN-6).
name: Update sources

on:
  workflow_dispatch:
    inputs:
      shadow_ref:
        description: LDCad Shadow Library release tag or commit
        required: true
        type: string
      shadow_covers:
        description: The last LDraw update the Shadow Library covers, YYYY-RR
        required: true
        type: string

permissions: {}

concurrency:
  group: sources
  cancel-in-progress: false

jobs:
  fetch:
    name: Fetch and check the sources
    runs-on: ubuntu-24.04
    permissions:
      contents: read
    outputs:
      release: ${{ steps.tag.outputs.release }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Check the inputs
        env:
          SHADOW_REF: ${{ inputs.shadow_ref }}
          SHADOW_COVERS: ${{ inputs.shadow_covers }}
        run: |
          [[ "$SHADOW_REF" =~ ^[A-Za-z0-9._-]{1,100}$ ]] || { echo "shadow_ref may hold only letters, digits, dots, dashes and underscores"; exit 1; }
          [[ "$SHADOW_COVERS" =~ ^[0-9]{4}-[0-9]{2}$ ]] || { echo "shadow_covers must be written like 2026-03"; exit 1; }

      - name: Build the converter
        run: cargo build --release --locked

      - name: Find the Shadow Library commit
        id: shadow
        env:
          GH_TOKEN: ${{ github.token }}
          SHADOW_REF: ${{ inputs.shadow_ref }}
        run: |
          read -r commit date < <(gh api "repos/RolandMelkert/LDCadShadowLibrary/commits/$SHADOW_REF" --jq '.sha + " " + .commit.committer.date[0:10]')
          echo "commit=$commit" >> "$GITHUB_OUTPUT"
          echo "date=$date" >> "$GITHUB_OUTPUT"

      - name: Download the sources
        env:
          SHADOW_COMMIT: ${{ steps.shadow.outputs.commit }}
        run: |
          mkdir dl
          get() { curl --fail --location --silent --show-error --retry 3 --retry-delay 10 --max-time 1200 --output "dl/$1" "$2"; }
          get complete.zip https://library.ldraw.org/library/updates/complete.zip
          get shadow-library.zip "https://github.com/RolandMelkert/LDCadShadowLibrary/archive/$SHADOW_COMMIT.zip"
          for name in parts colors part_mappings color_mappings part_relationships; do
            get "$name.csv.gz" "https://cdn.rebrickable.com/media/downloads/$name.csv.gz"
          done
          grep -v -e '^#' -e '^$' sources/models.txt | while read -r model; do
            get "$model" "https://library.ldraw.org/library/omr/$model"
            sleep 2
          done

      - name: Name the release
        id: tag
        run: |
          date="$(date -u +%F)"
          git ls-remote --tags origin 'refs/tags/sources-*' | sed 's|.*refs/tags/||' > tags.txt
          echo "date=$date" >> "$GITHUB_OUTPUT"
          echo "release=$(./target/release/brick-part-data sources next-tag --date "$date" --tags tags.txt)" >> "$GITHUB_OUTPUT"

      - name: Pin and check the sources
        env:
          RELEASE: ${{ steps.tag.outputs.release }}
          DATE: ${{ steps.tag.outputs.date }}
          SHADOW_COMMIT: ${{ steps.shadow.outputs.commit }}
          SHADOW_DATE: ${{ steps.shadow.outputs.date }}
          SHADOW_COVERS: ${{ inputs.shadow_covers }}
        run: |
          ./target/release/brick-part-data sources pin --dir dl --release "$RELEASE" --date "$DATE" \
            --shadow-commit "$SHADOW_COMMIT" --shadow-date "$SHADOW_DATE" --shadow-covers "$SHADOW_COVERS" \
            --models sources/models.txt --out-pins pins.json

      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: sources
          path: |
            dl/
            pins.json
          if-no-files-found: error
          retention-days: 7

  release:
    name: Make the sources release
    needs: fetch
    runs-on: ubuntu-24.04
    permissions:
      contents: write
    steps:
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: sources
          path: out

      - name: Check the files the first job pinned
        working-directory: out/dl
        run: sha256sum --check --strict SHA256SUMS

      - name: Make the release
        working-directory: out/dl
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          RELEASE: ${{ needs.fetch.outputs.release }}
        run: |
          mapfile -t files < <(awk '{ print $2 }' SHA256SUMS)
          gh release create "$RELEASE" --prerelease --target "$GITHUB_SHA" --title "Sources $RELEASE" \
            --notes-file README.md README.md SHA256SUMS "${files[@]}"

  pull-request:
    name: Open the pins pull request
    needs: [fetch, release]
    runs-on: ubuntu-24.04
    permissions:
      contents: write
      pull-requests: write
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: sources
          path: out

      - name: Open the pull request
        env:
          GH_TOKEN: ${{ github.token }}
          RELEASE: ${{ needs.fetch.outputs.release }}
          BASE: ${{ github.event.repository.default_branch }}
        run: |
          git switch --create "sources/$RELEASE"
          cp out/pins.json sources/pins.json
          git config user.name "github-actions[bot]"
          git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
          git add sources/pins.json
          git commit --message "build(sources): pin $RELEASE"
          git push origin "sources/$RELEASE"
          gh pr create --base "$BASE" --head "sources/$RELEASE" --title "build(sources): pin $RELEASE" \
            --body "Pins the sources kept in the $RELEASE release. Closing this without merging deletes that release; its tag stays, so its number is never used again."
```

```yaml path=.github/workflows/sources-closed.yml
# Deletes the sources release of a pins pull request closed without merging (SRC-4). The tag stays,
# so its number is never used again (SRC-3).
name: Remove an unused sources release

on:
  pull_request:
    types: [closed]

permissions: {}

jobs:
  remove:
    name: Delete the release
    if: >-
      github.event.pull_request.merged == false
      && startsWith(github.event.pull_request.head.ref, 'sources/sources-')
      && github.event.pull_request.head.repo.full_name == github.repository
    runs-on: ubuntu-24.04
    permissions:
      contents: write
    steps:
      - name: Delete the release
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          HEAD_REF: ${{ github.event.pull_request.head.ref }}
        run: |
          release="${HEAD_REF#sources/}"
          [[ "$release" =~ ^sources-[0-9]{4}-[0-9]{2}-[0-9]{2}-[0-9]+$ ]] || { echo "not a sources release: $release"; exit 1; }
          gh release delete "$release" --yes
```

```yaml path=.github/workflows/ci.yml
# The gates, on every pull request and every push to main: formatting, lints, tests and spelling (CONTRIBUTING.md).
name: CI

on:
  pull_request:
  push:
    branches: [main]

permissions: {}

# A pull request's newer run replaces its older one; runs on main are never canceled.
concurrency:
  group: ci-${{ github.event_name == 'pull_request' && github.ref || github.sha }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}

jobs:
  gates:
    name: Format, lint, test and spell
    runs-on: ubuntu-24.04
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Formatting
        run: cargo fmt --check
      - name: Lint
        run: cargo clippy --all-targets --locked -- -D warnings
      - name: Tests
        run: cargo test --locked
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - name: Spelling
        run: |
          npm ci --no-audit --no-fund
          npm run spell
```

```text path=sources/models.txt
# Official set models from LDraw's Official Model Repository, read only by the overlap check
# (CHK-7). One file name a line; each is fetched from https://library.ldraw.org/library/omr/.
10030-1.mpd
10143-1.mpd
10179-1.mpd
10182-1.mpd
10212-1.mpd
10214-1.mpd
10256-1.mpd
21309-1.mpd
21318-1.mpd
21318-1_Autumn.mpd
42077-1.mpd
42083-1.mpd
42100-1.mpd
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test workflows
```

Expected: 5 passed.

- [ ] **Step 5: Run every gate**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: no formatting change, no clippy warning, 33 tests passed, and `Issues found: 0`.

- [ ] **Step 6: Commit**

```sh
git add tests/workflows.rs .github/workflows sources/models.txt
git commit -m "ci(sources): add the sources and CI workflows"
```

Expected: one commit.

### Task 6: Pin a real download

**Implements:** SRC-2, SRC-3, SRC-6

**Check:** Download the real sources into an empty folder the way the workflow does, then pin and verify them: `pin` exits 0, `pins.json` shows an LDraw version like `2026-03` and all 13 set models kept, `verify` prints `every pinned file matches`, and `unpack` of `complete.zip` into an empty folder writes the library. The commands, from the repository root, with `$D` any empty folder outside the repository and `$COMMIT` and `$DATE` a Shadow Library commit and its date:

```sh
cargo build --release --locked
get() { curl --fail --location --silent --show-error --retry 3 --output "$D/$1" "$2"; }
get complete.zip https://library.ldraw.org/library/updates/complete.zip
get shadow-library.zip "https://github.com/RolandMelkert/LDCadShadowLibrary/archive/$COMMIT.zip"
for n in parts colors part_mappings color_mappings part_relationships; do get "$n.csv.gz" "https://cdn.rebrickable.com/media/downloads/$n.csv.gz"; done
grep -v -e '^#' -e '^$' sources/models.txt | while read -r m; do get "$m" "https://library.ldraw.org/library/omr/$m"; sleep 2; done
./target/release/brick-part-data sources pin --dir "$D" --release sources-2026-12-15-1 --date "$(date -u +%F)" --shadow-commit "$COMMIT" --shadow-date "$DATE" --shadow-covers 2026-03 --models sources/models.txt --out-pins "$D/pins.json"
./target/release/brick-part-data sources verify --pins "$D/pins.json" --dir "$D"
./target/release/brick-part-data sources unpack --archive "$D/complete.zip" --dest "$D/ldraw-unpacked"
```

Expected: `every pinned file matches`, then `unpacked <n> files`.

The workflow itself can be started only once this plan's pull request is merged, since GitHub lists a hand-started workflow from the default branch. Before plan 2's reference files are made, the owner turns on "Allow GitHub Actions to create and approve pull requests", runs "Update sources" once, and merges its pins pull request.
