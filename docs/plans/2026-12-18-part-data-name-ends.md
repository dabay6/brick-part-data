# Convert obsolete, rename-target and printed-only parts, and work out where every name ends: implementation plan

**Goal:** Convert, beside plain parts and plain assemblies, the obsolete `~` parts, the `~` parts a rename leads to and the printed parts with no plain part, mark which a parts picker offers, and work out, for every name a design can use, the part it draws as itself, as a rename or as the plain part of a print, or why it draws none.

**Architecture:** The classifier tests a file's description in the spec's new order, with the "without pattern" exception, and gains the print-code rule. A new module, `tables::names`, reads every file's kind once and works out, in NAM-2a's three steps, which files are selected for conversion and where each name ends; it builds on the renames table the `renames` module already leads to the end of every chain. The `shapes`, `connections` and `grids` commands convert what it selects, the shapes list and the index carry `pick`, and the `tables` command writes every name's end, once the shapes say which parts have one, to `names.json`, a working file of the build that the next plan turns into the lookup.

**Spec:** docs/specs/2026-12-17-names-that-reach-a-shape-design.md

**Implements:** NAM-1, NAM-2, NAM-2a, NAM-3, KND-1 to KND-6, PTP-1, PTP-2, CHK-16

This is the first of three stacked plans for the spec, by the owner's choice, each its own pull request: this one (which files are converted and where each name ends), then `lookup.json` and format 2 (LKP-1 to LKP-6, FMT-1, FMT-2, CHK-10, CHK-11, CHK-14), then one print-to-plain route for the Rebrickable table and the checks (PTP-3, PTP-4, CHK-12, CHK-13, CHK-15, CHK-17). No release is built from this plan: 2.0.0 is built after the third.

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed (REP-1). This plan adds no crate and no Node tool.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked` and `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written; LDraw's own descriptions are quoted as LDraw spells them, inside `cspell:disable` where they need it.
- NAM-1: a name is a file name in the library's `parts/` folder (not `s/`, `textures/` or `p/`), or an old name in the renames table, TBL-5's carried ones included, lower case, without `.dat`.
- NAM-2: each name ends at exactly one of exact, stand-in (the only kind, "plain part of a print") or no shape with one of `sticker`, `flexible-section`, `not-converted`, `failed`. A chain ending at a part with no shape ends at `failed`.
- NAM-2a: selection works in three steps, each using only what the steps before it settled.
- KND-2: a `Part` or `Shortcut` file is a redirect, then a sticker, then printed, then a helper, then plain or assembly by its type; other types keep their kinds.
- KND-3: a print code is `p` and 2 to 4 letters or digits at the end of the name, optionally followed by `c` and two digits, which the plain name keeps.
- KND-4: `pick` is false for a part converted by KND-1 items 1 or 2, true otherwise; `kind` stays `plain` for a `Part` and `assembly` for a `Shortcut`.
- OUT-1: the format version stays 1 in this plan; the next plan raises it to 2 (FMT-1). `pick` is a field a format-1 reader ignores (OUT-9).
- OUT-1c: the fields a later build reads from an earlier index keep their names and meaning; `pick` is not one of them.
- No product name in any name, path or file name; no machine, person's computer or other project's repository or work item named in anything committed (LIC-3, the spec's anti-goals).

## Decisions

- **The name endings live in a new module, `tables::names`,** beside `tables::renames`, whose finished table they build on (the spec's "Left to the builder" points there). It reads each file's kind once, selects in NAM-2a's three steps, then works out every name's end. Selection and ends come out of one function, so the shapes step and the lookup cannot disagree on what was selected. Session's call.
- **Ends are worked out twice over the same selection: before the shapes are built, as if every selected part gets a shape, and after, with `failed` for the parts that got none** (`Names::after_shapes`). Selection must come before the shapes; `failed` can only come after. Session's call.
- **The renames table is built first in a build,** ahead of the shapes, as the spec's "Left to the builder" says, and the `shapes`, `connections` and `grids` commands take it with a new `--renames` flag. Run on their own without the flag, they build the renames table from the library alone, with nothing carried forward, so `cargo run -- shapes --ldraw ...` keeps working as the README shows. Session's call.
- **The `tables` command writes every name's end to `names.json` in its output folder,** after the catalog table, and prints a line counting the ends by kind. `names.json` is a working file of the build, not in the archive: the next plan writes the lookup from it. Its entries name their end (`exact`, `renamed`, `stand_in`, `no_shape`) with the part, position, rotation and color spelled out, for the owner to read during this plan's live check. Session's call.
- **The shapes list carries `pick` and `converted_by`** (`obsolete`, `rename_target` or `printed_only`, the first of KND-1's items that applies; absent for a plain part or assembly). The index takes `pick` from it; `converted_by` is for the run report's counts in the next plan (CHK-14). An index built from a shapes list without `pick` reads it as true. Session's call.
- **A part's `kind` is read from its `!LDRAW_ORG` type, `Shortcut` or not,** no longer from `Kind::Assembly`, since an obsolete or helper `Shortcut` is now converted and is not of kind `Assembly` (KND-4).
- **KND-2a's exception is tested word by word:** an occurrence of "pattern" or "sticker" does not count when "without " or "no " comes right before it and "no" starts a word. A plain text replace of "no pattern" would wrongly unmake "Piano Pattern" (`60601p04`, a real print), which the known cases pin. The pinned library (`complete.zip`, update 2026-11) was searched as KND-2a asks: the only descriptions the words catch wrongly are the 27 "without Pattern" ones (`92241` and the Fabuland heads `u586` and kin); no description says "no pattern", "without sticker" or "no sticker". "Plain Pattern" (`973p1f`) and "Patternn" (`98138pn5`) are prints and stay prints. Session's call, as KND-2a leaves the list to the builder.
- **The print code is the last `p` that leaves 2 to 4 letters or digits,** tried first with an assembly suffix `c` and two digits cut off and kept, then without one. This is what the spec measured with (the rule `(.*)p[0-9a-z]{2,4}(c\d\d)?`, greedy). A name that is only a print code (`p01`) has no plain name.
- **KND-6's not-converted helper fragment is `10040` (`~Motor Pull Back  8 x  4 x  0.667 - Top`), not `~Winch  2 x  4 x  2 Base`:** the winch base is `3750`, and `103a` is `~Moved to 3750`, so the winch base is a rename target that KND-1 item 2 converts. The tests keep `3750` as the rename-target case. Session's call.
- **A rename that leads to a print, and a print whose plain name is a rename, combine their placements as TBL-4 combines a chain** (`Placed::then`, the same arithmetic as `Step::then`): position plus the turned inner position, rotation times inner rotation, and the color nearer the part when both fix one (NAM-2).
- **`Kind::is_converted` keeps its meaning, "always converted",** with its doc saying so; whether any other file is converted is now NAM-2a's to say. The previous `shapes::convert::converted_parts`, which the selection replaces, is removed.

## Review focus

- **A print or sticker that is also obsolete or `~`** (KND-2's new order). The old classifier made every `~` file a helper first; now `20460p00` is a print and `4150c07` a sticker. Pinned by the known cases in `tests/ldraw.rs` (Task 1) and by `tests/names.rs`'s ends for `20460p00` (stand-in) and `4150c07` (`sticker`) (Task 2).
- **"Piano Pattern" and the like** (a negation word inside another word). Pinned by `60601p04` in the known cases (Task 1).
- **A print whose plain name is another print, which step 3 might select first.** Selection reads only what steps 1 and 2 settled, so `809p01` goes to its own shape. Pinned in `tests/names.rs` (Task 2).
- **A rename to a print, and a print through a rename, placed and colored right.** Pinned by `4000`, `3001p01red`, `73200bpx1` and `73200bpx1old` in `tests/names.rs` (Task 2): an alias with a quarter turn, then a redirect with another, end at a half turn 15 LDU along x.
- **A carried rename (TBL-5) whose old name is in no library file** (NAM-1). `3660old`, carried from a previous table, ends at `3660a` in `tests/names.rs` (Task 2).
- **A selected part whose shape fails, and every name ending at it** (NAM-2's `failed`). Pinned by `ends_at_failed_every_name_whose_part_has_no_shape` (Task 2). The real build's `failed` ends show in the live check (Task 4).
- **The three commands selecting the same files.** Each works the selection out from the same renames table; `tests/build.rs` (Task 3) checks the index of a whole build, whose builder refuses three lists that do not name the same parts.
- **Whether the new parts, run on the real library, fail the existing checks:** the overlap check (CHK-7) still reads the renames table only, so a model naming an obsolete part through a redirect is now checked with that part's grid, and the reference checks are unchanged. Neither can be pinned by a test; the live check (Task 4) reports what a build of the pinned sources shows.

### Task 1: The classifier tests the description in the new order, with the "without pattern" exception, and finds a print's plain name

**Implements:** KND-2, KND-2a, KND-3, KND-5

**Test:** `cargo test --locked --test ldraw`

**Files:** `tests/ldraw.rs`, `src/ldraw/classify.rs`, `src/ldraw/file.rs`

**Interfaces:**
- Consumes: `ldraw::file::Header`, as today.
- Produces: `Kind::of` in KND-2's order with KND-2a's exception; `ldraw::classify::is_obsolete(description: &str) -> bool`; `ldraw::classify::plain_name(name: &str) -> Option<String>`; `Header::category` without a leading `~`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/ldraw.rs
<<<<<<< find
//! CNV-2 and CNV-3: reading LDraw files, finding them whatever their case or separator, and telling
//! which are converted.

use brick_part_data::ldraw::classify::Kind;
=======
//! CNV-2, CNV-3, KND-2, KND-2a, KND-3 and KND-5: reading LDraw files, finding them whatever their case
//! or separator, telling what kind each is and which are always converted, telling an obsolete file,
//! and cutting a print's code from its name.

use brick_part_data::ldraw::classify::{Kind, is_obsolete, plain_name};
>>>>>>> replace
<<<<<<< find
#[test]
fn reads_a_category_line_and_an_original_tag() {
=======
#[test]
fn takes_a_helper_files_category_without_its_tilde() {
    let header = Header::read("0 ~Slope Brick 45  2 x  2 Inverted (Obsolete)\n0 !LDRAW_ORG Part UPDATE 2025-03\n");
    assert_eq!(header.category(), "Slope");
    let header = Header::read("0 ~Winch  2 x  4 x  2 Base\n0 !LDRAW_ORG Part\n0 !CATEGORY ~Winch\n");
    assert_eq!(header.category(), "~Winch", "a category line is kept as it is");
}

#[test]
fn reads_a_category_line_and_an_original_tag() {
>>>>>>> replace
<<<<<<< find
/// A file of each kind CNV-2 names, with its description and type as LDraw's library has them.
const KNOWN: [(&str, &str, &str, Kind); 15] = [
=======
/// A file of each kind CNV-2 and KND-2 name, with its description and type as LDraw's library has
/// them: among them, files the new order makes a print or a sticker though they start with `~`, and
/// descriptions KND-2a's words must and must not catch.
const KNOWN: [(&str, &str, &str, Kind); 22] = [
>>>>>>> replace
<<<<<<< find
    (
        "10040",
        "~Motor Pull Back  8 x  4 x  0.667 - Top",
        "Part UPDATE 2024-11",
        Kind::Helper,
    ),
=======
    (
        "10040",
        "~Motor Pull Back  8 x  4 x  0.667 - Top",
        "Part UPDATE 2024-11",
        Kind::Helper,
    ),
    (
        "3660a",
        "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
        "Part UPDATE 2025-03",
        Kind::Helper,
    ),
    (
        "20460p00",
        "~Minifig Leg Left with White Lower Leg Pattern (Obsolete)",
        "Part UPDATE 2023-03",
        Kind::Printed,
    ),
    (
        "4150c07",
        "~Tile  2 x  2 Round with Lifepreserver Sticker (Shortcut) (Obsolete)",
        "Shortcut UPDATE 2025-09",
        Kind::Sticker,
    ),
    (
        "92241",
        "Figure Friends Girl Torso without Pattern",
        "Part UPDATE 2012-03",
        Kind::Plain,
    ),
    (
        "u586",
        "~Figure Fabuland Bird Head without Pattern",
        "Part UPDATE 2024-02",
        Kind::Helper,
    ),
    (
        "60601p04",
        "Glass for Window  1 x  2 x  2 without Sill with Woman Playing Piano Pattern",
        "Part UPDATE 2022-04",
        Kind::Printed,
    ),
    (
        "809",
        "Baseplate 24 x 40 with Rounded Corners, Driveways and Set EU360/US580 Dot Pattern",
        "Part UPDATE 2015-01",
        Kind::Printed,
    ),
>>>>>>> replace
<<<<<<< find
        assert_eq!(
            kind.is_converted(),
            matches!(kind, Kind::Plain | Kind::Assembly),
            "{name}"
        );
    }
}
=======
        assert_eq!(
            kind.is_converted(),
            matches!(kind, Kind::Plain | Kind::Assembly),
            "{name}"
        );
    }
}

#[test]
fn tells_an_obsolete_file_by_its_description() {
    assert!(is_obsolete(
        "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)"
    ));
    assert!(is_obsolete("~Technic Axle  4 (obsolete)"));
    assert!(!is_obsolete("~Winch  2 x  4 x  2 Base"));
    assert!(!is_obsolete("Obsolete Brick"));
}

#[test]
fn cuts_the_print_code_from_a_name_and_keeps_the_assembly_suffix() {
    for (name, plain) in [
        ("3001p01", Some("3001")),
        ("973p1a", Some("973")),
        ("3626bp01", Some("3626b")),
        ("73200bpx1", Some("73200b")),
        ("98138pn5", Some("98138")),
        ("4493pw1", Some("4493")),
        ("u9496p01c01", Some("u9496c01")),
        ("809", None),
        ("3001", None),
        ("u9496c01", None),
        ("p01", None),
        ("3001p1", None),
        ("3001p12345", None),
    ] {
        assert_eq!(plain_name(name).as_deref(), plain, "{name}");
    }
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test ldraw`
Expected: FAIL to compile: `is_obsolete` and `plain_name` are not in `ldraw::classify`.

- [ ] **Step 3: Classify in the new order, and add the obsolete test and the print-code rule**

```rust path=src/ldraw/classify.rs
//! What kind each file in `parts/` is, by its header: plain parts and plain assemblies, which are
//! always converted, and prints, stickers, helper files and renames, which are converted only when
//! NAM-2a selects them (CNV-2, KND-2, KND-2a); whether a file is obsolete (KND-1); and a print's plain
//! name (KND-3).

use crate::ldraw::file::Header;

/// What kind of file a file in `parts/` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A plain part: type `Part`.
    Plain,
    /// A plain assembly: type `Shortcut`.
    Assembly,
    /// A printed part: its description says "pattern" (KND-2a).
    Printed,
    /// A sticker: its description says "sticker" (KND-2a).
    Sticker,
    /// A helper file: its description starts with `~`, and it is no redirect, sticker or print.
    Helper,
    /// A redirect: its description starts with `~Moved to`.
    Redirect,
    /// `Part Alias` or `Shortcut Alias`: the same part under a second number.
    Alias,
    /// `Part Physical_Colour` or `Shortcut Physical_Colour`: a part fixed in one color.
    PhysicalColor,
    /// `Part Flexible_Section`: a piece of a bendable part.
    FlexibleSection,
    /// Any other type, or none.
    Other,
}

impl Kind {
    /// The kind of a file, from its header: its whole `!LDRAW_ORG` type, then, for a `Part` or a
    /// `Shortcut`, its description, in this order: a redirect, a sticker, a print, a helper file, else
    /// a plain part or assembly by its type (KND-2).
    #[must_use]
    pub fn of(header: &Header) -> Self {
        let description = header.description.as_str();
        match header.file_type.as_str() {
            "Part" | "Shortcut" if description.starts_with("~Moved to") => Self::Redirect,
            "Part" | "Shortcut" if says(description, "sticker") => Self::Sticker,
            "Part" | "Shortcut" if says(description, "pattern") => Self::Printed,
            "Part" | "Shortcut" if description.starts_with('~') => Self::Helper,
            "Part" => Self::Plain,
            "Shortcut" => Self::Assembly,
            "Part Alias" | "Shortcut Alias" => Self::Alias,
            "Part Physical_Colour" | "Shortcut Physical_Colour" => Self::PhysicalColor,
            "Part Flexible_Section" => Self::FlexibleSection,
            _ => Self::Other,
        }
    }

    /// Whether files of this kind are always converted: plain parts and plain assemblies. A file of
    /// any other kind is converted only when NAM-2a selects it.
    #[must_use]
    pub fn is_converted(self) -> bool {
        matches!(self, Self::Plain | Self::Assembly)
    }
}

/// Whether `description` says `word`, case ignored, anywhere but right after "without " or "no ",
/// where "no" starts a word (KND-2a). "Patterned" says "pattern"; "without Pattern" does not;
/// "Piano Pattern" does.
fn says(description: &str, word: &str) -> bool {
    let lower = description.to_lowercase();
    lower.match_indices(word).any(|(at, _)| {
        let before = &lower[..at];
        !["without ", "no "].into_iter().any(|negation| {
            before
                .strip_suffix(negation)
                .is_some_and(|rest| !rest.chars().next_back().is_some_and(char::is_alphanumeric))
        })
    })
}

/// Whether a description marks its file obsolete: it contains "(Obsolete)", case ignored (KND-1).
#[must_use]
pub fn is_obsolete(description: &str) -> bool {
    description.to_lowercase().contains("(obsolete)")
}

/// The plain name of a part name that carries a print code: the name with its print code removed
/// and any assembly suffix kept, such as `3001` for `3001p01` and `u9496c01` for `u9496p01c01`; none
/// when the name carries no print code (KND-3). A print code is `p` and 2 to 4 letters or digits at
/// the end of the name, or right before an assembly suffix, `c` and two digits; where several `p`s
/// could start one, the last does.
#[must_use]
pub fn plain_name(name: &str) -> Option<String> {
    if !name.is_ascii() {
        return None;
    }
    let with_suffix = name
        .len()
        .checked_sub(3)
        .map(|at| name.split_at(at))
        .filter(|(_, suffix)| {
            suffix
                .strip_prefix('c')
                .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
        })
        .and_then(|(stem, suffix)| without_print_code(stem).map(|plain| format!("{plain}{suffix}")));
    with_suffix.or_else(|| without_print_code(name).map(str::to_owned))
}

/// `stem` without the print code that ends it, when one does and something is left.
fn without_print_code(stem: &str) -> Option<&str> {
    (3..=5)
        .filter_map(|length| stem.len().checked_sub(length))
        .find_map(|at| {
            let (plain, code) = stem.split_at(at);
            let rest = code.strip_prefix('p')?;
            (!plain.is_empty() && rest.bytes().all(|byte| byte.is_ascii_alphanumeric())).then_some(plain)
        })
}
```

```rust edit path=src/ldraw/file.rs
<<<<<<< find
    /// The part's category: the `!CATEGORY` line, or the description's first word when there is none.
    #[must_use]
    pub fn category(&self) -> &str {
        match &self.category {
            Some(category) => category,
            None => self.description.split_whitespace().next().unwrap_or_default(),
        }
    }
=======
    /// The part's category: the `!CATEGORY` line, or the description's first word when there is none,
    /// without a leading `~` (KND-5).
    #[must_use]
    pub fn category(&self) -> &str {
        if let Some(category) = &self.category {
            category
        } else {
            let word = self.description.split_whitespace().next().unwrap_or_default();
            word.strip_prefix('~').unwrap_or(word)
        }
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test ldraw`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/ldraw.rs src/ldraw/classify.rs src/ldraw/file.rs
git commit -m "feat(ldraw): classify prints and stickers before helper files"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 2: Select the files to convert and work out where every name ends

**Implements:** NAM-1, NAM-2, NAM-2a, NAM-3, KND-1, KND-4, KND-6, PTP-1, PTP-2, CHK-16

**Test:** `cargo test --locked --test names`

**Files:** `tests/names.rs`, `src/tables/names.rs`, `src/tables.rs`

**Interfaces:**
- Consumes: `Kind::of`, `is_obsolete` and `plain_name` (Task 1); `ldraw::library::Library`; the renames table as `tables::renames::build` returns it (`Rename`, each led to the end of its chain, with TBL-5's carried renames); `connections::meta::{Matrix, multiply, turn}`.
- Produces: `tables::names`, with `NAMES_FILE` (`names.json`); `Item` (`Obsolete`, `RenameTarget`, `PrintedOnly`; JSON `obsolete`, `rename_target`, `printed_only`); `Selected { key: String, by: Option<Item> }` with `pick() -> bool`; `Reason` (`Sticker`, `FlexibleSection`, `NotConverted`, `Failed`; JSON `sticker`, `flexible-section`, `not-converted`, `failed`); `Placed { part, position, rotation, color }`; `End` (`Exact`, `Renamed(Placed)`, `StandIn(Placed)`, `NoShape { reason }`; JSON tagged by `end`: `exact`, `renamed`, `stand_in`, `no_shape`); `Names { selected: Vec<Selected>, ends: BTreeMap<String, End> }` with `after_shapes(&BTreeSet<String>) -> BTreeMap<String, End>`; `Counts { exact, renamed, stand_in, no_shape }` and `count(&BTreeMap<String, End>) -> Counts`; `work_out(&Library, &[Rename]) -> Result<Names>`; `write(&BTreeMap<String, End>, &Path) -> Result<()>`; `read(&Path) -> Result<BTreeMap<String, End>>`.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/names.rs
//! NAM-1 to NAM-3, KND-1, KND-4, KND-6, PTP-1, PTP-2 and CHK-16: which files are selected for
//! conversion, and where every name a design can use ends: at a part drawn as itself, at a part drawn
//! in its place as a rename or as the plain part of a print, placed and colored as its chain says, or
//! at no shape with a reason.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::tables::names::{self, Counts, End, Item, Names, Placed, Reason, Selected};
use brick_part_data::tables::renames::{self, Rename, RenameKind};
use serde_json::{Value, json};

#[expect(
    dead_code,
    reason = "these tests write folders of files, never a zip archive or a gzip file"
)]
mod common;
use common::write_files;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y, as LDraw writes it: `0 0 1 0 1 0 -1 0 0`.
const QUARTER: [f64; 9] = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0];
/// Two quarter turns about y.
const HALF: [f64; 9] = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
const ORIGIN: [f64; 3] = [0.0; 3];

fn file(description: &str, file_type: &str, body: &str) -> String {
    format!("0 {description}\n0 Author: Alice\n0 !LDRAW_ORG {file_type} UPDATE 2026-08\n{body}")
}

/// A file that places `to` once, at `at`, turned by `turn`, in `color`: a rename's one reference.
fn places(color: u32, at: &str, turn: &str, to: &str) -> String {
    format!("1 {color} {at} {turn} {to}\n")
}

// LDraw's own descriptions, in its British spelling.
// cspell:disable
const UNTURNED: &str = "1 0 0 0 1 0 0 0 1";
const TURNED: &str = "0 0 1 0 1 0 -1 0 0";
const FACE: &str = "4 16 0 0 0 1 0 0 1 1 0 0 1 0\n";

/// Plain parts and assemblies, obsolete and other helper files, a sticker and a flexible section.
fn parts() -> Vec<(&'static str, String)> {
    vec![
        ("3001", file("Brick  2 x  4", "Part", FACE)),
        (
            "3660a",
            file(
                "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
                "Part",
                FACE,
            ),
        ),
        ("3750", file("~Winch  2 x  4 x  2 Base", "Part", FACE)),
        ("10040", file("~Motor Pull Back  8 x  4 x  0.667 - Top", "Part", FACE)),
        ("20460", file("~Minifig Leg Left Dual Mould (Obsolete)", "Part", FACE)),
        (
            "4150c07",
            file(
                "~Tile  2 x  2 Round with Lifepreserver Sticker (Shortcut) (Obsolete)",
                "Shortcut",
                FACE,
            ),
        ),
        ("92241", file("Figure Friends Girl Torso without Pattern", "Part", FACE)),
        (
            "u9496c01",
            file("Sail 15 x 22 Triangular with  8 Holes (Formed Shape 1)", "Part", FACE),
        ),
        ("73200", file("Minifig Hips and Legs", "Shortcut", FACE)),
        ("4493", file("~Animal Horse Body Left", "Part", FACE)),
        (
            "14301k01",
            file("~Hose Flexible 11.5L End Segment", "Part Flexible_Section", FACE),
        ),
    ]
}

/// Printed files: with a plain part, through a rename or not; with none; and helper prints.
fn prints() -> Vec<(&'static str, String)> {
    vec![
        (
            "3001p01",
            file("Brick  2 x  4 with Three Black Rectangles Pattern", "Part", FACE),
        ),
        (
            "20460p00",
            file(
                "~Minifig Leg Left with White Lower Leg Pattern (Obsolete)",
                "Part",
                FACE,
            ),
        ),
        (
            "809",
            file(
                "Baseplate 24 x 40 with Rounded Corners, Driveways and Set EU360/US580 Dot Pattern",
                "Part",
                FACE,
            ),
        ),
        (
            "809p01",
            file("Baseplate 24 x 40 with Dot Pattern and Road Pattern", "Part", FACE),
        ),
        (
            "u572p01",
            file(
                "Sheet Cardboard 60 x 68 Baseplate with Wild West Scene Pattern",
                "Part",
                FACE,
            ),
        ),
        (
            "u9496p01c01",
            file(
                "Sail 15 x 22 Triangular with 8 Holes with Thick Stripes on White Background Pattern (Formed Shape 1)",
                "Part",
                FACE,
            ),
        ),
        (
            "73200bpx1",
            file("Minifig Hips and Legs with Black Belt Pattern", "Shortcut", FACE),
        ),
        (
            "4493pw1",
            file(
                "~Animal Horse Body Left with Green Blanket and Red Hand Pattern",
                "Part",
                FACE,
            ),
        ),
    ]
}

/// Redirects, an alias and a physical-color file, two that loop, leading to parts and to prints.
fn renamed() -> Vec<(&'static str, String)> {
    vec![
        (
            "3001p01red",
            file(
                "Brick  2 x  4 with Three Black Rectangles Pattern Red",
                "Part Physical_Colour",
                &places(4, "0 0 0", UNTURNED, "3001p01.dat"),
            ),
        ),
        (
            "4000",
            file(
                "~Moved to 3001p01",
                "Part",
                &places(16, "0 -8 0", UNTURNED, "3001p01.dat"),
            ),
        ),
        (
            "3660",
            file("~Moved to 3660a", "Part", &places(16, "0 0 0", UNTURNED, "3660a.dat")),
        ),
        (
            "103a",
            file("~Moved to 3750", "Part", &places(16, "0 0 0", UNTURNED, "3750.dat")),
        ),
        (
            "73200b",
            file(
                "=Minifig Hips and Legs (Standing)",
                "Shortcut Alias",
                &places(16, "0 0 10", TURNED, "73200.dat"),
            ),
        ),
        (
            "73200bpx1old",
            file(
                "~Moved to 73200bpx1",
                "Part",
                &places(16, "5 0 0", TURNED, "73200bpx1.dat"),
            ),
        ),
        (
            "loop1",
            file("~Moved to loop2", "Part", &places(16, "0 0 0", UNTURNED, "loop2.dat")),
        ),
        (
            "loop2",
            file("~Moved to loop1", "Part", &places(16, "0 0 0", UNTURNED, "loop1.dat")),
        ),
    ]
}
// cspell:enable

/// An LDraw library in `dir` holding a case of each kind of name, with LDraw's own descriptions, and
/// a subpart, which is no name.
fn library(dir: &Path) -> Library {
    let files: Vec<(String, String)> = [parts(), prints(), renamed()]
        .into_iter()
        .flatten()
        .map(|(name, text)| (format!("ldraw/parts/{name}.dat"), text))
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    write_files(
        dir,
        &[(
            "ldraw/parts/s/3001s01.dat",
            &file("~Brick  2 x  4 Side", "Subpart", FACE),
        )],
    );
    Library::open(&dir.join("ldraw")).unwrap()
}

/// The name endings of the library in `dir`, with the renames table built from it and a previous
/// release's table that holds `3660old`, a redirect to `3660` whose file LDraw has deleted.
fn worked_out(dir: &Path) -> Names {
    let library = library(dir);
    let previous = [Rename {
        name: "3660old".to_owned(),
        kind: RenameKind::Redirect,
        to: "3660".to_owned(),
        position: ORIGIN,
        rotation: IDENTITY,
        color: None,
    }];
    let table = renames::build(&library, &previous).unwrap();
    names::work_out(&library, &table.renames).unwrap()
}

fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

fn no_shape(reason: Reason) -> End {
    End::NoShape { reason }
}

#[test]
fn selects_plain_parts_obsolete_and_rename_target_helpers_and_printed_only_parts() {
    let dir = tempfile::tempdir().unwrap();
    let names = worked_out(dir.path());
    let selected: Vec<(&str, Option<Item>, bool)> = names
        .selected
        .iter()
        .map(|part| (part.key.as_str(), part.by, part.pick()))
        .collect();
    assert_eq!(
        selected,
        [
            ("20460.dat", Some(Item::Obsolete), false),
            ("3001.dat", None, true),
            ("3660a.dat", Some(Item::Obsolete), false),
            ("3750.dat", Some(Item::RenameTarget), false),
            ("73200.dat", None, true),
            ("809.dat", Some(Item::PrintedOnly), true),
            ("809p01.dat", Some(Item::PrintedOnly), true),
            ("92241.dat", None, true),
            ("u572p01.dat", Some(Item::PrintedOnly), true),
            ("u9496c01.dat", None, true),
        ]
    );
    let obsolete_print = Selected {
        key: "x.dat".to_owned(),
        by: Some(Item::Obsolete),
    };
    assert!(!obsolete_print.pick());
}

#[test]
fn ends_every_name_at_a_shape_a_stand_in_or_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let ends = worked_out(dir.path()).ends;
    let expected = BTreeMap::from([
        ("10040", no_shape(Reason::NotConverted)),
        ("103a", End::Renamed(placed("3750", ORIGIN, IDENTITY, None))),
        ("14301k01", no_shape(Reason::FlexibleSection)),
        ("20460", End::Exact),
        ("20460p00", End::StandIn(placed("20460", ORIGIN, IDENTITY, None))),
        ("3001", End::Exact),
        ("3001p01", End::StandIn(placed("3001", ORIGIN, IDENTITY, None))),
        ("3001p01red", End::StandIn(placed("3001", ORIGIN, IDENTITY, Some(4)))),
        ("3660", End::Renamed(placed("3660a", ORIGIN, IDENTITY, None))),
        ("3660a", End::Exact),
        ("3660old", End::Renamed(placed("3660a", ORIGIN, IDENTITY, None))),
        ("3750", End::Exact),
        ("4000", End::StandIn(placed("3001", [0.0, -8.0, 0.0], IDENTITY, None))),
        ("4150c07", no_shape(Reason::Sticker)),
        ("4493", no_shape(Reason::NotConverted)),
        ("4493pw1", no_shape(Reason::NotConverted)),
        ("73200", End::Exact),
        ("73200b", End::Renamed(placed("73200", [0.0, 0.0, 10.0], QUARTER, None))),
        (
            "73200bpx1",
            End::StandIn(placed("73200", [0.0, 0.0, 10.0], QUARTER, None)),
        ),
        (
            "73200bpx1old",
            End::StandIn(placed("73200", [15.0, 0.0, 0.0], HALF, None)),
        ),
        ("809", End::Exact),
        ("809p01", End::Exact),
        ("92241", End::Exact),
        ("loop1", no_shape(Reason::NotConverted)),
        ("loop2", no_shape(Reason::NotConverted)),
        ("u572p01", End::Exact),
        ("u9496c01", End::Exact),
        ("u9496p01c01", End::StandIn(placed("u9496c01", ORIGIN, IDENTITY, None))),
    ]);
    let expected: BTreeMap<String, End> = expected.into_iter().map(|(name, end)| (name.to_owned(), end)).collect();
    assert_eq!(ends, expected);
    assert!(!ends.contains_key("s/3001s01"), "a subpart is not a name");
    assert_eq!(
        names::count(&ends),
        Counts {
            exact: 10,
            renamed: 4,
            stand_in: 7,
            no_shape: 7,
        }
    );
}

#[test]
fn ends_at_failed_every_name_whose_part_has_no_shape() {
    let dir = tempfile::tempdir().unwrap();
    let names = worked_out(dir.path());
    let published: BTreeSet<String> = names
        .selected
        .iter()
        .map(|part| part.key.trim_end_matches(".dat").to_owned())
        .filter(|name| name != "3660a" && name != "20460")
        .collect();
    let ends = names.after_shapes(&published);
    for name in ["3660", "3660a", "3660old", "20460", "20460p00"] {
        assert_eq!(ends[name], no_shape(Reason::Failed), "{name}");
    }
    assert_eq!(ends["3001p01"], names.ends["3001p01"]);
    assert_eq!(ends["4150c07"], no_shape(Reason::Sticker));
    assert_eq!(ends.len(), names.ends.len());
}

#[test]
fn writes_and_reads_the_name_endings() {
    let dir = tempfile::tempdir().unwrap();
    let ends = worked_out(dir.path()).ends;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    names::write(&ends, &out).unwrap();
    let path = out.join(names::NAMES_FILE);
    assert_eq!(names::read(&path).unwrap(), ends);
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written["names"]["3660a"], json!({ "end": "exact" }));
    assert_eq!(
        written["names"]["3001p01red"],
        json!({ "end": "stand_in", "part": "3001", "position": [0.0, 0.0, 0.0],
                "rotation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "color": 4 })
    );
    assert_eq!(
        written["names"]["14301k01"],
        json!({ "end": "no_shape", "reason": "flexible-section" })
    );
}
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test names`
Expected: FAIL to compile: `tables::names` does not exist.

- [ ] **Step 3: Write the name endings**

```rust edit path=src/tables.rs
<<<<<<< find
//! The tables: the renames table, leading every renamed, aliased or fixed-color LDraw file to the part
//! it stands for, and the catalog table, from the catalog's part and color numbers to LDraw's (TBL-1
//! to TBL-5).

pub mod catalog;
pub mod renames;
=======
//! The tables: the renames table, leading every renamed, aliased or fixed-color LDraw file to the part
//! it stands for, the catalog table, from the catalog's part and color numbers to LDraw's (TBL-1 to
//! TBL-5), and where every name a design can use ends (NAM-1 to NAM-3).

pub mod catalog;
pub mod names;
pub mod renames;
>>>>>>> replace
```

```rust path=src/tables/names.rs
//! Which files are converted, and where every name a design can use ends: every file directly in the
//! library's `parts/` folder and every old name in the renames table ends at a part drawn as itself,
//! at a part drawn in its place, as a rename or as the plain part of a print, placed and colored as
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::{Matrix, multiply, turn};
use crate::ldraw::classify::{Kind, is_obsolete, plain_name};
use crate::ldraw::file::{Color, Header, Point};
use crate::ldraw::library::{Library, part_name};
use crate::tables::renames::Rename;

/// Where every name ends, inside the output folder.
pub const NAMES_FILE: &str = "names.json";

/// No turn.
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// Why a file that is not a plain part or plain assembly is converted (KND-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// A `~` file marked "(Obsolete)" (KND-1 item 1).
    Obsolete,
    /// A `~` file a chain of renames leads to (KND-1 item 2).
    RenameTarget,
    /// A printed file with no plain part, whose description does not start with `~` (KND-1 item 3).
    PrintedOnly,
}

/// A file selected for conversion (NAM-2a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    /// Its key, such as `3660a.dat`.
    pub key: String,
    /// Why it is converted, when it is not a plain part or plain assembly: the first of KND-1's items
    /// that applies.
    pub by: Option<Item>,
}

impl Selected {
    /// Whether a parts picker offers it: false for a part converted by KND-1 items 1 or 2, true
    /// otherwise (KND-4).
    #[must_use]
    pub fn pick(&self) -> bool {
        !matches!(self.by, Some(Item::Obsolete | Item::RenameTarget))
    }
}

/// Why a name draws no shape (NAM-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// A sticker.
    Sticker,
    /// A piece of a bendable part.
    FlexibleSection,
    /// A helper fragment, or any other file left out on purpose.
    NotConverted,
    /// The part it ends at is converted, but has no shape because its build failed (RUN-2).
    Failed,
}

/// The part a name draws in its place, and how the chain to it places it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    /// The part's name; its own end is exact.
    pub part: String,
    /// Where the part sits in the name's coordinates, in LDU.
    pub position: Point,
    /// How the part is turned in the name's coordinates, row by row.
    pub rotation: Matrix,
    /// The color the chain fixes the part in, when it fixes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl Placed {
    /// `part` where the name itself sits: at the origin, unturned, in no fixed color. A print adds no
    /// position or rotation of its own (PTP-2).
    fn at_origin(part: String) -> Self {
        Self {
            part,
            position: [0.0; 3],
            rotation: IDENTITY,
            color: None,
        }
    }

    /// The part a rename leads to, placed as the renames table places it.
    fn of(rename: &Rename) -> Self {
        Self {
            part: rename.to.clone(),
            position: rename.position,
            rotation: rename.rotation,
            color: rename.color,
        }
    }

    /// `next`, as this placement places it: `next`'s part, moved and turned by both, in the color
    /// nearer the part when both fix one, as TBL-4 combines a chain of renames (NAM-2).
    fn then(&self, next: &Self) -> Self {
        let turned = turn(&self.rotation, &next.position);
        Self {
            part: next.part.clone(),
            position: [0, 1, 2].map(|axis| self.position[axis] + turned[axis]),
            rotation: multiply(&self.rotation, &next.rotation),
            color: next.color.or(self.color),
        }
    }
}

/// Where a name ends (NAM-2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "end", rename_all = "snake_case")]
pub enum End {
    /// A converted part with a shape, drawn as itself.
    Exact,
    /// A rename: drawn as another part, placed and colored as its chain says.
    Renamed(Placed),
    /// A stand-in of the kind "plain part of a print": drawn as the plain part, placed and colored as
    /// its chain says.
    StandIn(Placed),
    /// No shape.
    NoShape {
        /// Why.
        reason: Reason,
    },
}

/// The files selected for conversion, and where each name ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names {
    /// The files selected for conversion, sorted by key.
    pub selected: Vec<Selected>,
    /// Every name of NAM-1, and where it ends, if every selected file gets a shape.
    pub ends: BTreeMap<String, End>,
}

impl Names {
    /// Every name's end once the shapes are built: a name whose end is a part with no shape ends at
    /// `failed`, whatever led to it (NAM-2). `published` holds the names of the parts with a shape.
    #[must_use]
    pub fn after_shapes(&self, published: &BTreeSet<String>) -> BTreeMap<String, End> {
        self.ends
            .iter()
            .map(|(name, end)| {
                let part = match end {
                    End::Exact => Some(name),
                    End::Renamed(placed) | End::StandIn(placed) => Some(&placed.part),
                    End::NoShape { .. } => None,
                };
                let end = if part.is_some_and(|part| !published.contains(part)) {
                    End::NoShape { reason: Reason::Failed }
                } else {
                    end.clone()
                };
                (name.clone(), end)
            })
            .collect()
    }
}

/// How many names end each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// At a part drawn as itself.
    pub exact: usize,
    /// At a part drawn in its place as a rename.
    pub renamed: usize,
    /// At the plain part of a print.
    pub stand_in: usize,
    /// At no shape.
    pub no_shape: usize,
}

/// How many of `ends` end each way.
#[must_use]
pub fn count(ends: &BTreeMap<String, End>) -> Counts {
    let mut counts = Counts::default();
    for end in ends.values() {
        let count = match end {
            End::Exact => &mut counts.exact,
            End::Renamed(_) => &mut counts.renamed,
            End::StandIn(_) => &mut counts.stand_in,
            End::NoShape { .. } => &mut counts.no_shape,
        };
        *count += 1;
    }
    counts
}

/// What selection reads of a file in `parts/`.
struct Found {
    /// Its kind (KND-2).
    kind: Kind,
    /// Whether its description starts with `~`.
    helper: bool,
    /// Whether its description says "(Obsolete)".
    obsolete: bool,
}

/// Selects the files to convert and works out where every name ends, from the files directly in the
/// library's `parts/` folder and the renames table `renames`, each led to the end of its chain, with
/// the previous release's renames carried forward (NAM-1, NAM-2a).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn work_out(library: &Library, renames: &[Rename]) -> Result<Names> {
    let files: HashMap<String, Found> = library
        .parts()
        .par_iter()
        .map(|key| {
            let header = Header::read(&library.text(key)?);
            let found = Found {
                kind: Kind::of(&header),
                helper: header.description.starts_with('~'),
                obsolete: is_obsolete(&header.description),
            };
            Ok((part_name(key).to_owned(), found))
        })
        .collect::<Result<_>>()?;
    Ok(select(&files, renames))
}

/// The files selected for conversion and where each name ends, from what each file in `parts/` is, by
/// name, and the renames table, in NAM-2a's three steps.
fn select(files: &HashMap<String, Found>, renames: &[Rename]) -> Names {
    let by_name: HashMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let targets: HashSet<&str> = renames.iter().map(|rename| rename.to.as_str()).collect();
    let mut selected: HashMap<&str, Option<Item>> = HashMap::new();
    for (name, file) in files {
        match file.kind {
            kind if kind.is_converted() => {
                selected.insert(name.as_str(), None);
            }
            Kind::Helper if file.obsolete => {
                selected.insert(name.as_str(), Some(Item::Obsolete));
            }
            _ => {}
        }
    }
    for target in &targets {
        if files.get(*target).is_some_and(|file| file.kind == Kind::Helper) {
            selected.entry(*target).or_insert(Some(Item::RenameTarget));
        }
    }
    let mut prints: HashMap<&str, Placed> = HashMap::new();
    let mut alone: Vec<(&str, Item)> = Vec::new();
    for (name, file) in files.iter().filter(|(_, file)| file.kind == Kind::Printed) {
        let plain = plain_name(name).map(|plain| match by_name.get(plain.as_str()) {
            Some(rename) => Placed::of(rename),
            None => Placed::at_origin(plain),
        });
        match plain.filter(|plain| selected.contains_key(plain.part.as_str())) {
            Some(plain) => {
                prints.insert(name.as_str(), plain);
            }
            None if !file.helper => alone.push((name.as_str(), Item::PrintedOnly)),
            None if file.obsolete => alone.push((name.as_str(), Item::Obsolete)),
            None if targets.contains(name.as_str()) => alone.push((name.as_str(), Item::RenameTarget)),
            None => {}
        }
    }
    for (name, by) in alone {
        selected.insert(name, Some(by));
    }
    let own = |name: &str| -> End {
        if selected.contains_key(name) {
            return End::Exact;
        }
        if let Some(plain) = prints.get(name) {
            return End::StandIn(plain.clone());
        }
        let reason = match files.get(name).map(|file| file.kind) {
            Some(Kind::Sticker) => Reason::Sticker,
            Some(Kind::FlexibleSection) => Reason::FlexibleSection,
            _ => Reason::NotConverted,
        };
        End::NoShape { reason }
    };
    let mut ends: BTreeMap<String, End> = files
        .keys()
        .filter(|name| !by_name.contains_key(name.as_str()))
        .map(|name| (name.clone(), own(name)))
        .collect();
    for rename in renames {
        let placed = Placed::of(rename);
        let end = match own(&rename.to) {
            End::Exact => End::Renamed(placed),
            End::StandIn(plain) => End::StandIn(placed.then(&plain)),
            end => end,
        };
        ends.insert(rename.name.clone(), end);
    }
    let mut selected: Vec<Selected> = selected
        .into_iter()
        .map(|(name, by)| Selected {
            key: format!("{name}.dat"),
            by,
        })
        .collect();
    selected.sort_by(|a, b| a.key.cmp(&b.key));
    Names { selected, ends }
}

/// Writes where every name ends as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(ends: &BTreeMap<String, End>, out: &Path) -> Result<()> {
    let path = out.join(NAMES_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "names": ends }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads where every name ends, as a build wrote it.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold the names' ends.
pub fn read(path: &Path) -> Result<BTreeMap<String, End>> {
    #[derive(Deserialize)]
    struct Table {
        names: BTreeMap<String, End>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} does not hold the names' ends", path.display()))?;
    Ok(table.names)
}
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test names`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/names.rs src/tables/names.rs src/tables.rs
git commit -m "feat(tables): work out which files convert and where each name ends"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 3: Convert what is selected, mark it for picking, and write every name's end in a build

**Implements:** KND-1, KND-4, NAM-1, NAM-2, NAM-2a

**Test:** `cargo test --locked --test shapes --test index --test tables --test build --test changes --test credits`

**Files:** `tests/shapes.rs`, `tests/index.rs`, `tests/tables.rs`, `tests/build.rs`, `tests/changes.rs`, `tests/credits.rs`, `src/shapes/convert.rs`, `src/package/index.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: `tables::names::{work_out, Names, Selected, Item, End, write}` (Task 2); `tables::renames::{build, read, write, write_report, Renames, Rename}`; `tables::catalog::{build, published, write, CatalogFiles}`.
- Produces: `shapes::convert::keys_for(&Library, &[String], &[Rename]) -> Result<Vec<Selected>>`, replacing `converted_parts`; `shapes::convert::convert(&Library, &[Selected], &Path)`; `PartShape` gains `pick: bool` and `converted_by: Option<Item>`, and `kind` is read from the file's type; `IndexPart` gains `pick: bool`, read from the shapes list, true when the list leaves it out; the `shapes`, `connections` and `grids` commands gain `--renames <file>`; the `tables` command writes `names.json` and prints `<n> names: <a> exact, <b> renamed, <c> stand-in, <d> no shape`; the `build` command writes the renames table before the shapes.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/shapes.rs
<<<<<<< find
//! RUN-1, RUN-2 and CNV-2: the shapes command converts every plain part and assembly, writes each
//! shape that passes its checks, and lists every part with its shape or why it has none.
=======
//! RUN-1, RUN-2, CNV-2, KND-1 and KND-4: the shapes command converts every file selected for
//! conversion, writes each shape that passes its checks, and lists every part with its shape or why
//! it has none, and whether a parts picker offers it.
>>>>>>> replace
<<<<<<< find
            (
                "ldraw/parts/3001p11.dat",
                &part("Brick  2 x  4 with Pattern", "Part", &box_body),
            ),
=======
            (
                "ldraw/parts/3001p11.dat",
                &part("Brick  2 x  4 with Pattern", "Part", &box_body),
            ),
            (
                "ldraw/parts/3660a.dat",
                &part(
                    "~Slope Brick 45  2 x  2 Inverted without Inner Stopper Ring (Obsolete)",
                    "Part",
                    &box_body,
                ),
            ),
            (
                "ldraw/parts/3750.dat",
                &part("~Winch  2 x  4 x  2 Base", "Part", &box_body),
            ),
>>>>>>> replace
<<<<<<< find
#[test]
fn converts_every_plain_part_and_assembly_and_lists_them() {
=======
#[test]
fn converts_every_selected_file_and_lists_them() {
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 shapes written, 1 parts without a shape\n"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("loop: no shape: a reference loop"));

    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3001", "73983", "loop"], "the printed part is not converted");

    let brick = &parts[0];
    assert_eq!(brick["kind"], "plain");
=======
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3 shapes written, 1 parts without a shape\n"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("loop: no shape: a reference loop"));

    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["3001", "3660a", "73983", "loop"],
        "the print with a plain part and the helper no rename leads to are not converted"
    );

    let brick = &parts[0];
    assert_eq!(brick["kind"], "plain");
    assert_eq!(brick["pick"], true);
    assert!(brick.get("converted_by").is_none());
    let obsolete = &parts[1];
    assert_eq!(obsolete["kind"], "plain");
    assert_eq!(obsolete["pick"], false);
    assert_eq!(obsolete["converted_by"], "obsolete");
    assert_eq!(obsolete["category"], "Slope");
>>>>>>> replace
<<<<<<< find
    assert_eq!(parts[1]["kind"], "assembly");
    assert!(parts[2].get("shape").is_none());
    assert_eq!(parts[2]["missing"], "a reference loop: s/a.dat -> s/a.dat");
=======
    assert_eq!(parts[2]["kind"], "assembly");
    assert!(parts[3].get("shape").is_none());
    assert_eq!(parts[3]["missing"], "a reference loop: s/a.dat -> s/a.dat");
>>>>>>> replace
<<<<<<< find
    let printed = run(&args("3001p11"));
    assert!(!printed.status.success());
    assert!(String::from_utf8_lossy(&printed.stderr).contains("not a plain part or assembly"));
    assert!(!run(&args("9999")).status.success());
}
=======
    let printed = run(&args("3001p11"));
    assert!(!printed.status.success());
    assert!(String::from_utf8_lossy(&printed.stderr).contains("is not selected for conversion"));
    assert!(!run(&args("9999")).status.success());
}

#[test]
fn converts_the_helper_files_the_renames_table_leads_to() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let renames = dir.path().join("renames.json");
    fs::write(
        &renames,
        r#"{ "renames": [ { "name": "103a", "kind": "redirect", "to": "3750",
                            "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] } ] }"#,
    )
    .unwrap();
    let ldraw = dir.path().join("ldraw");
    let out = dir.path().join("out");
    let output = run(&[
        "shapes",
        "--ldraw",
        ldraw.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--renames",
        renames.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&out);
    let winch = parts.iter().find(|part| part["name"] == "3750").unwrap();
    assert_eq!(winch["pick"], false);
    assert_eq!(winch["converted_by"], "rename_target");
    assert_eq!(winch["shape"]["file"], "shapes/3750.glb");
}
>>>>>>> replace
```

```rust edit path=tests/index.rs
<<<<<<< find
//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8 and OUT-9: the index gives the format version, what built it,
//! and every part from the three lists, with its credits, its files and their checksums, whether its
//! grid is suspect, and why it lacks any; a later build reads an earlier index's lasting fields
//! whatever else it holds.
=======
//! OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-8, OUT-9 and KND-4: the index gives the format version, what built
//! it, and every part from the three lists, with whether a parts picker offers it, its credits, its
//! files and their checksums, whether its grid is suspect, and why it lacks any; a later build reads
//! an earlier index's lasting fields whatever else it holds.
>>>>>>> replace
<<<<<<< find
        { "name": "3002", "kind": "plain", "description": "Brick  2 x  3", "category": "Brick",
=======
        { "name": "3002", "kind": "plain", "pick": false, "description": "Brick  2 x  3", "category": "Brick",
>>>>>>> replace
<<<<<<< find
        json!({ "name": "3001", "kind": "assembly", "description": "Brick  2 x  4", "category": "Brick",
                "credits": { "CC BY 4.0": ["Alice"] },
=======
        json!({ "name": "3001", "kind": "assembly", "pick": true, "description": "Brick  2 x  4",
                "category": "Brick", "credits": { "CC BY 4.0": ["Alice"] },
>>>>>>> replace
<<<<<<< find
    assert!(written["parts"][1].get("grid").is_none());
    assert_eq!(
        written["parts"][1]["missing"],
=======
    assert!(written["parts"][1].get("grid").is_none());
    assert_eq!(written["parts"][1]["pick"], false);
    assert_eq!(
        written["parts"][1]["missing"],
>>>>>>> replace
```

```rust edit path=tests/tables.rs
<<<<<<< find
//! TBL-1 to TBL-5 from the command line: the tables command writes the renames table, the catalog
//! table and what it left out, and carries forward the previous release's renames.
=======
//! TBL-1 to TBL-5, NAM-1 and NAM-2 from the command line: the tables command writes the renames table,
//! the catalog table, what it left out and where every name ends, and carries forward the previous
//! release's renames.
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
=======
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 renames, 1 left out, 0 dropped; 1 of 2 catalog part numbers reach a shape\n\
         3 names: 1 exact, 1 renamed, 0 stand-in, 1 no shape\n"
    );
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        read(&out.join("tables.json")),
        json!({ "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }], "dropped": [] })
    );
}
=======
    assert_eq!(
        read(&out.join("tables.json")),
        json!({ "left_out": [{ "name": "9999", "reason": "it places 2 files, not one" }], "dropped": [] })
    );
    let names = read(&out.join("names.json"));
    assert_eq!(names["names"]["3001"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3001old"]["end"], "renamed");
    assert_eq!(names["names"]["3001old"]["part"], "3001");
    assert_eq!(
        names["names"]["9999"],
        json!({ "end": "no_shape", "reason": "not-converted" })
    );
}
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n"
    );
=======
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 renames, 1 left out, 1 dropped; 1 of 2 catalog part numbers reach a shape\n\
         4 names: 1 exact, 2 renamed, 0 stand-in, 1 no shape\n"
    );
>>>>>>> replace
<<<<<<< find
    assert_eq!(renames["renames"][1]["name"], "4000");
    assert_eq!(renames["renames"][1]["to"], "3001");
=======
    assert_eq!(renames["renames"][1]["name"], "4000");
    assert_eq!(renames["renames"][1]["to"], "3001");
    assert_eq!(read(&out.join("names.json"))["names"]["4000"]["part"], "3001");
>>>>>>> replace
```

```rust edit path=tests/build.rs
<<<<<<< find
    let index = json(&dir.path().join("work/build/index.json"));
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
=======
    let index = json(&dir.path().join("work/build/index.json"));
    assert_eq!(index["parts"][0]["pick"], true);
    let names = json(&dir.path().join("work/build/names.json"));
    assert_eq!(names["names"]["3003"], json!({ "end": "exact" }));
    assert_eq!(names["names"]["3003old"]["part"], "3003");
    assert_eq!(index["checks"]["overlap"]["checked"], 3);
>>>>>>> replace
```

```rust edit path=tests/changes.rs
<<<<<<< find
        name: name.to_owned(),
        kind: "plain".to_owned(),
        description: String::new(),
=======
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick: true,
        description: String::new(),
>>>>>>> replace
```

```rust edit path=tests/credits.rs
<<<<<<< find
        name: name.to_owned(),
        kind: "plain".to_owned(),
        description: String::new(),
=======
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick: true,
        description: String::new(),
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test shapes --test index --test tables --test build --test changes --test credits`
Expected: FAIL: `tests/changes.rs` and `tests/credits.rs` do not compile (`IndexPart` has no field `pick`), and the other tests fail on the counts, `pick`, `names.json` and `--renames`.

- [ ] **Step 3: Convert what is selected, carry `pick` into the index, and write the names' ends**

```rust edit path=src/shapes/convert.rs
<<<<<<< find
//! Converting parts to shapes: resolve, build the mesh, write the GLB, read it back and check it, for
//! every plain part and plain assembly, on every core (CNV-1, CNV-2, RUN-2).
=======
//! Converting parts to shapes: resolve, build the mesh, write the GLB, read it back and check it, for
//! every file selected for conversion, on every core (CNV-1, CNV-2, KND-1, KND-4, RUN-2).
>>>>>>> replace
<<<<<<< find
use crate::ldraw::classify::Kind;
use crate::ldraw::file::Header;
=======
use crate::ldraw::file::Header;
>>>>>>> replace
<<<<<<< find
use crate::sources::pins::sha256_bytes;
=======
use crate::sources::pins::sha256_bytes;
use crate::tables::names::{self, Item, Selected};
use crate::tables::renames::Rename;
>>>>>>> replace
<<<<<<< find
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a plain part, `assembly` for a plain assembly.
    pub kind: String,
=======
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a `Part`, `assembly` for a `Shortcut` (KND-4).
    pub kind: String,
    /// Whether a parts picker offers it (KND-4).
    pub pick: bool,
    /// Why it is converted, when it is not a plain part or plain assembly (KND-1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_by: Option<Item>,
>>>>>>> replace
<<<<<<< find
/// The keys of the plain parts and plain assemblies in `parts/`, sorted (CNV-2).
///
/// # Errors
///
/// Fails when a file in `parts/` cannot be read.
pub fn converted_parts(library: &Library) -> Result<Vec<String>> {
    let kinds: Vec<(String, Kind)> = library
        .parts()
        .par_iter()
        .map(|key| Ok((key.clone(), Kind::of(&Header::read(&library.text(key)?)))))
        .collect::<Result<_>>()?;
    Ok(kinds
        .into_iter()
        .filter(|(_, kind)| kind.is_converted())
        .map(|(key, _)| key)
        .collect())
}

/// The keys of the parts to convert: the parts named, such as `3001`, or every plain part and plain
/// assembly when none is named.
///
/// # Errors
///
/// Fails when a name is not a file in `parts/`, or names a file that is not converted, or a file
/// cannot be read.
pub fn keys_for(library: &Library, names: &[String]) -> Result<Vec<String>> {
    if names.is_empty() {
        return converted_parts(library);
    }
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        let key = format!("{}.dat", Library::key(name));
        if !library.parts().contains(&key) {
            bail!("{name} is not a file in the library's parts folder");
        }
        let kind = Kind::of(&Header::read(&library.text(&key)?));
        if !kind.is_converted() {
            bail!("{name} is not a plain part or assembly ({kind:?}), so it is not converted");
        }
        keys.push(key);
    }
    Ok(keys)
}

/// Converts each part under `keys`, in parallel, writing each shape that passes its checks to the
/// shapes folder in `out`. A part whose shape fails is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a shape cannot be written.
pub fn convert(library: &Library, keys: &[String], out: &Path) -> Result<Vec<PartShape>> {
    let folder = out.join(SHAPES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    keys.par_iter()
        .map(|key| convert_part(library, &resolver, key, out))
        .collect()
}
=======
/// The files to convert: the parts named, such as `3001`, or, when none is named, every file NAM-2a
/// selects, with the renames table `renames`, sorted by key.
///
/// # Errors
///
/// Fails when a name is not a file in `parts/`, or names a file that is not selected for conversion,
/// or a file cannot be read.
pub fn keys_for(library: &Library, names: &[String], renames: &[Rename]) -> Result<Vec<Selected>> {
    let selected = names::work_out(library, renames)?.selected;
    if names.is_empty() {
        return Ok(selected);
    }
    let mut chosen = Vec::with_capacity(names.len());
    for name in names {
        let key = format!("{}.dat", Library::key(name));
        if !library.parts().contains(&key) {
            bail!("{name} is not a file in the library's parts folder");
        }
        match selected.iter().find(|part| part.key == key) {
            Some(part) => chosen.push(part.clone()),
            None => bail!("{name} is not selected for conversion (NAM-2a), so it is not converted"),
        }
    }
    Ok(chosen)
}

/// Converts each part in `parts`, in parallel, writing each shape that passes its checks to the
/// shapes folder in `out`. A part whose shape fails is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a shape cannot be written.
pub fn convert(library: &Library, parts: &[Selected], out: &Path) -> Result<Vec<PartShape>> {
    let folder = out.join(SHAPES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    parts
        .par_iter()
        .map(|part| convert_part(library, &resolver, part, out))
        .collect()
}
>>>>>>> replace
<<<<<<< find
fn convert_part(library: &Library, resolver: &Resolver, key: &str, out: &Path) -> Result<PartShape> {
    let header = Header::read(&library.text(key)?);
    let name = part_name(key).to_owned();
    let mut part = PartShape {
        kind: if Kind::of(&header) == Kind::Assembly {
            "assembly"
        } else {
            "plain"
        }
        .to_owned(),
=======
fn convert_part(library: &Library, resolver: &Resolver, selected: &Selected, out: &Path) -> Result<PartShape> {
    let key = selected.key.as_str();
    let header = Header::read(&library.text(key)?);
    let name = part_name(key).to_owned();
    let mut part = PartShape {
        kind: if header.file_type == "Shortcut" {
            "assembly"
        } else {
            "plain"
        }
        .to_owned(),
        pick: selected.pick(),
        converted_by: selected.by,
>>>>>>> replace
```

```rust edit path=src/package/index.rs
<<<<<<< find
//! The index: the format version, what the build came from, and every converted part with its
//! description, its credits, each of its files with their checksums, whether its grid is suspect, and
//! why it lacks any output, and the check results a later build compares against (OUT-1, OUT-1a,
//! OUT-1b, OUT-1c, OUT-2, OUT-8).
=======
//! The index: the format version, what the build came from, and every converted part with whether a
//! parts picker offers it, its description, its credits, each of its files with their checksums,
//! whether its grid is suspect, and why it lacks any output, and the check results a later build
//! compares against (OUT-1, OUT-1a, OUT-1b, OUT-1c, OUT-2, OUT-8, KND-4).
>>>>>>> replace
<<<<<<< find
    /// Its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a plain part, `assembly` for a plain assembly.
    pub kind: String,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The authors of every LDraw file its shape reaches, under each license those files carry
=======
    /// Its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a `Part`, `assembly` for a `Shortcut` (KND-4).
    pub kind: String,
    /// Whether a parts picker offers it: false for an obsolete part or a helper file a rename leads to
    /// (KND-4).
    pub pick: bool,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The authors of every LDraw file its shape reaches, under each license those files carry
>>>>>>> replace
<<<<<<< find
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    description: String,
=======
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default = "offered")]
    pick: bool,
    #[serde(default)]
    description: String,
>>>>>>> replace
<<<<<<< find
#[derive(Deserialize)]
struct ListedShape {
=======
/// Whether a listed part is offered for picking when its list does not say: yes.
fn offered() -> bool {
    true
}

#[derive(Deserialize)]
struct ListedShape {
>>>>>>> replace
<<<<<<< find
        parts.push(IndexPart {
            name,
            kind: listed.kind,
            description: listed.description,
=======
        parts.push(IndexPart {
            name,
            kind: listed.kind,
            pick: listed.pick,
            description: listed.description,
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::sources::pins::{self, PinInputs, Pins};
use brick_part_data::tables::{catalog, renames};
use clap::{Args, Parser, Subcommand};
=======
use brick_part_data::sources::pins::{self, PinInputs, Pins};
use brick_part_data::tables::catalog;
use brick_part_data::tables::names::{self, Selected};
use brick_part_data::tables::renames::{self, Rename, Renames};
use clap::{Args, Parser, Subcommand};
>>>>>>> replace
<<<<<<< find
    /// Convert plain parts and plain assemblies into checked GLB shapes, and list them.
    Shapes {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the shapes and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part to convert, by name, such as 3001; repeat for more. Every plain part and assembly
        /// when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Gather each plain part's and assembly's connection points from the Shadow Library, check them
    /// against its shape, and list them.
=======
    /// Convert the files selected for conversion (plain parts and assemblies, obsolete parts, the
    /// helper files a rename leads to, and printed parts with no plain part) into checked GLB shapes,
    /// and list them.
    Shapes {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the shapes and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part to convert, by name, such as 3001; repeat for more. Every file selected for
        /// conversion when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Gather each converted part's connection points from the Shadow Library, check them against its
    /// shape, and list them.
>>>>>>> replace
<<<<<<< find
        /// The folder to write the connection points and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every plain part and assembly when none is
        /// given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Fill each plain part's and assembly's shape into a solid grid of 1 LDU cubes, and list them.
    Grids {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the grids and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every plain part and assembly when none is
        /// given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Write the renames table and the catalog table, from the LDraw library and Rebrickable's files.
=======
        /// The folder to write the connection points and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every file selected for conversion when
        /// none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Fill each converted part's shape into a solid grid of 1 LDU cubes, and list them.
    Grids {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the grids and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every file selected for conversion when
        /// none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Write the renames table, the catalog table and where every name a design can use ends, from
    /// the LDraw library, Rebrickable's files and the shapes list.
>>>>>>> replace
<<<<<<< find
        Command::Shapes { ldraw, out, parts } => shapes(&ldraw, &out, &parts),
        Command::Connections {
            ldraw,
            shadow,
            pins,
            out,
            parts,
        } => connections(&ldraw, &shadow, &pins, &out, &parts),
        Command::Grids { ldraw, out, parts } => grids(&ldraw, &out, &parts),
=======
        Command::Shapes {
            ldraw,
            out,
            parts,
            renames,
        } => shapes(&ldraw, &out, &parts, renames.as_deref()),
        Command::Connections {
            ldraw,
            shadow,
            pins,
            out,
            parts,
            renames,
        } => connections(&ldraw, &shadow, &pins, &out, &parts, renames.as_deref()),
        Command::Grids {
            ldraw,
            out,
            parts,
            renames,
        } => grids(&ldraw, &out, &parts, renames.as_deref()),
>>>>>>> replace
<<<<<<< find
    let (ldraw, shadow) = (library.join("ldraw"), only_folder(&shadow_folder)?);
    let build = args.work.join("build");
    shapes(&ldraw, &build, &[])?;
    connections(&ldraw, &shadow, &args.pins, &build, &[])?;
    grids(&ldraw, &build, &[])?;
    let previous_renames = args.previous.as_ref().map(|folder| folder.join(renames::RENAMES_FILE));
    let shape_list = build.join(convert::LIST_FILE);
    tables(&ldraw, &args.sources, &shape_list, previous_renames.as_deref(), &build)?;
=======
    let (ldraw, shadow) = (library.join("ldraw"), only_folder(&shadow_folder)?);
    let build = args.work.join("build");
    let files = Library::open(&ldraw)?;
    let previous_renames = args.previous.as_ref().map(|folder| folder.join(renames::RENAMES_FILE));
    let table = renames_table(&files, previous_renames.as_deref(), &build)?;
    let renames_file = build.join(renames::RENAMES_FILE);
    shapes(&ldraw, &build, &[], Some(&renames_file))?;
    connections(&ldraw, &shadow, &args.pins, &build, &[], Some(&renames_file))?;
    grids(&ldraw, &build, &[], Some(&renames_file))?;
    let shape_list = build.join(convert::LIST_FILE);
    catalog_table(&args.sources, &shape_list, &table, &build)?;
    names_table(&files, &table.renames, &shape_list, &build)?;
>>>>>>> replace
<<<<<<< find
fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
    let library = Library::open(ldraw)?;
    let previous = previous.map(renames::read).transpose()?.unwrap_or_default();
    let table = renames::build(&library, &previous)?;
    let catalog = catalog::build(
        &catalog::CatalogFiles::read(rebrickable)?,
        &table.renames,
        &catalog::published(shapes)?,
    );
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    renames::write(&table.renames, out)?;
    catalog::write(&catalog, out)?;
    renames::write_report(&table, out)?;
    for left in &table.left_out {
        eprintln!("{}: left out of the renames: {}", left.name, left.reason);
    }
    for dropped in &table.dropped {
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    let reached = catalog.parts.iter().filter(|part| part.file.is_some()).count();
=======
fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
    let library = Library::open(ldraw)?;
    let table = renames_table(&library, previous, out)?;
    catalog_table(rebrickable, shapes, &table, out)?;
    names_table(&library, &table.renames, shapes, out)
}

/// Writes into `out` the renames table of `library`, with the renames of the previous release's table
/// at `previous` carried forward, and what it left out and dropped (TBL-4, TBL-5).
fn renames_table(library: &Library, previous: Option<&Path>, out: &Path) -> Result<Renames> {
    let previous = previous.map(renames::read).transpose()?.unwrap_or_default();
    let table = renames::build(library, &previous)?;
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    renames::write(&table.renames, out)?;
    renames::write_report(&table, out)?;
    for left in &table.left_out {
        eprintln!("{}: left out of the renames: {}", left.name, left.reason);
    }
    for dropped in &table.dropped {
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    Ok(table)
}

/// Writes into `out` the catalog table, from Rebrickable's files in `rebrickable`, the renames
/// `table` and the shapes list at `shapes` (TBL-1 to TBL-3).
fn catalog_table(rebrickable: &Path, shapes: &Path, table: &Renames, out: &Path) -> Result<()> {
    let catalog = catalog::build(
        &catalog::CatalogFiles::read(rebrickable)?,
        &table.renames,
        &catalog::published(shapes)?,
    );
    catalog::write(&catalog, out)?;
    let reached = catalog.parts.iter().filter(|part| part.file.is_some()).count();
>>>>>>> replace
<<<<<<< find
        catalog.parts.len()
    );
    Ok(())
}

fn grids(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
=======
        catalog.parts.len()
    );
    Ok(())
}

/// Writes into `out` where every name of `library` and the renames `renames` ends, once the shapes
/// list at `shapes` says which parts have a shape (NAM-1, NAM-2).
fn names_table(library: &Library, renames: &[Rename], shapes: &Path, out: &Path) -> Result<()> {
    let ends = names::work_out(library, renames)?.after_shapes(&catalog::published(shapes)?);
    names::write(&ends, out)?;
    let counts = names::count(&ends);
    println!(
        "{} names: {} exact, {} renamed, {} stand-in, {} no shape",
        ends.len(),
        counts.exact,
        counts.renamed,
        counts.stand_in,
        counts.no_shape
    );
    Ok(())
}

/// The files to convert: those `names` names, or every file selected for conversion, with the renames
/// table at `renames`, or one worked out from `library` alone when none is given (NAM-2a).
fn selected(library: &Library, names: &[String], renames: Option<&Path>) -> Result<Vec<Selected>> {
    let renames = match renames {
        Some(path) => renames::read(path)?,
        None => renames::build(library, &[])?.renames,
    };
    convert::keys_for(library, names, &renames)
}

fn grids(ldraw: &Path, out: &Path, names: &[String], renames: Option<&Path>) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys: Vec<String> = selected(&library, names, renames)?
        .into_iter()
        .map(|part| part.key)
        .collect();
>>>>>>> replace
<<<<<<< find
fn connections(ldraw: &Path, shadow: &Path, pins_file: &Path, out: &Path, names: &[String]) -> Result<()> {
    let covers_name = pins::read_pins(pins_file)?.shadow.covers;
    let covers = pins::parse_update_name(&covers_name)
        .with_context(|| format!("the pins file's Shadow Library covers `{covers_name}`, not YYYY-RR"))?;
    let library = Library::open(ldraw)?;
    let shadow = Library::open(shadow)?;
    let keys = convert::keys_for(&library, names)?;
=======
fn connections(
    ldraw: &Path,
    shadow: &Path,
    pins_file: &Path,
    out: &Path,
    names: &[String],
    renames: Option<&Path>,
) -> Result<()> {
    let covers_name = pins::read_pins(pins_file)?.shadow.covers;
    let covers = pins::parse_update_name(&covers_name)
        .with_context(|| format!("the pins file's Shadow Library covers `{covers_name}`, not YYYY-RR"))?;
    let library = Library::open(ldraw)?;
    let shadow = Library::open(shadow)?;
    let keys: Vec<String> = selected(&library, names, renames)?
        .into_iter()
        .map(|part| part.key)
        .collect();
>>>>>>> replace
<<<<<<< find
fn shapes(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
    let parts = convert::convert(&library, &keys, out)?;
=======
fn shapes(ldraw: &Path, out: &Path, names: &[String], renames: Option<&Path>) -> Result<()> {
    let library = Library::open(ldraw)?;
    let parts = convert::convert(&library, &selected(&library, names, renames)?, out)?;
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
The converter keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
=======
The converter keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies, its obsolete parts, the helper files a rename leads to and
its printed parts that have no plain part into GLB shapes, each checked against the LDraw files it
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
>>>>>>> replace
<<<<<<< find
The shapes go in `<folder>/shapes/`, and `<folder>/shapes.json` lists every part converted, with
its shape's checksums and credits, or why it has none.
=======
The shapes go in `<folder>/shapes/`, and `<folder>/shapes.json` lists every part converted, with
its shape's checksums and credits, or why it has none, and whether a parts picker offers it: not an
obsolete part, nor a helper file converted only because a rename leads to it. Which helper files a
rename leads to comes from the renames table: give the one the `tables` command wrote with
`--renames <folder>/renames.json`, as the `build` command does, or the command works one out from the
library alone. The `connections` and `grids` commands below take `--renames` the same way.
>>>>>>> replace
<<<<<<< find
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason.
=======
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason. `<folder>/names.json` says where every name a design can use ends:
at a part drawn as itself, at a part drawn in its place as a rename or as the plain part of a
print, with how it is placed and colored, or at no shape, with why.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test shapes --test index --test tables --test build --test changes --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS: the `connections`, `grids`, `package`, `references` and other command tests select the same plain parts they did, since their libraries hold no obsolete, rename-target or printed-only file.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add tests/shapes.rs tests/index.rs tests/tables.rs tests/build.rs tests/changes.rs tests/credits.rs \
  src/shapes/convert.rs src/package/index.rs src/main.rs README.md
git commit -m "feat(shapes): convert every selected file and mark it for picking"
```
Expected: the format and check report nothing to fix; the commit is made.

### Task 4: A build of the pinned sources converts the new parts and ends every name

**Implements:** NAM-1, NAM-2, KND-1, KND-4

**Check:** From the kept sources of the current pins (`sources-2026-12-15-1`, downloaded with `gh release download`), run `cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 --work <empty folder> --out <folder>`, with no `--previous`, so the version is the first release's and nothing is published. The build may end failing on the overlap limit or a reference: every file is written first. In `<work>/build/names.json`: `3660` is `renamed` to `3660a` and `3660a` is `exact`; `3001p01` is a `stand_in` for `3001`; `u9496p01c01` is a `stand_in` for `u9496c01`; `92241` and `809` are `exact`; `4150c07` is `no_shape` with `sticker`; `10040` is `no_shape` with `not-converted`; every name of the 25,235 files directly in `parts/` and every rename is there. In `<work>/build/shapes.json`: `3660a` has `"pick": false` and `"converted_by": "obsolete"`, `3750` has `"converted_by": "rename_target"`, `809` has `"pick": true` and `"converted_by": "printed_only"`, and `92241` has a shape. In `<work>/build/index.json`, every part has `pick`. The `tables` line prints the count of names by end, and the shapes line how many more shapes were written than 1.0.0's 7,821; the owner notes both, and the overlap share against 1.0.1's, for the next plan's run report.

**Interfaces:**
- Consumes: the `build` command (Task 3), the classifier (Task 1) and the name endings (Task 2), on the pinned LDraw library.
- Produces: nothing; the owner's check.
