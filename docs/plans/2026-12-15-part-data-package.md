# Part-data converter, plan 6 of 8: the release package: implementation plan

**Goal:** Package a build as a release: an index of every part with its files, checksums, credits and the outputs it lacks; LDraw's color table; a change list against the release before; the credits, a readme and the license texts; all packed with every part's files into one zip archive beside its `SHA256SUMS`, under a version that follows the release before.

**Architecture:** A new area of the library crate, `package`, a module with six children beside `ldraw`, `shapes`, `connections`, `grids` and `tables`. `colors` reads LDraw's `LDConfig.ldr`. `version` reads a release version and checks it against the release before (PKG-3). `index` merges the lists the `shapes`, `connections` and `grids` commands wrote into the index, with what built the program, which a new build script records, and reads back the lasting fields of an earlier index. `changes` compares two indexes through the renames table. `credits` gathers every author and writes the credits and the readme, and copies the license texts from the sources. `archive` packs it all into one zip file and writes its `SHA256SUMS`. A new `package` command runs them on the folder the four earlier commands wrote into (RUN-1).

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** OUT-1, OUT-1a, OUT-1c, OUT-2, OUT-6, PKG-1 to PKG-4, LIC-2, LIC-3, LIC-4, REP-2, RUN-1

Plan 6 of 8 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 checks and the run report, 8 publishing. The owner split the old plan 6 in two while this plan was written, and publishing became plan 8 (see Decisions). Plan 7 carries the reference checks (CHK-2, CHK-2a, CHK-5, CHK-6), CHK-7 on the set models, CHK-8's coverage, the check results OUT-1b adds to the index, the run report (RUN-2, RUN-3) and the review page (CHK-9). Plan 8 carries the build workflow and the draft release (RUN-4, RUN-5, RUN-7, and RUN-6 for the data release). This plan's index records each part's missing outputs and their reasons, which RUN-2 asks of it; plan 7's run report lists them. PKG-3's version rules are checked here; RUN-4's refusals that need GitHub (a version already released, a draft waiting) are plan 8's, and so is fetching the previous release's index and renames table, which this plan reads from files. The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no dependency: the archive is written with `zip` and its `deflate` feature, already in `Cargo.toml`.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written. LDraw's own `!COLOUR` keyword is left to the spelling check's ignore list, as `Physical_Colour` already is.
- Each build writes an index with a format version, a whole number, which changes only when a reader written for the old one would read the new files wrongly; a reader refuses an index whose format version it does not know (OUT-1).
- The index records the converter's commit, whether the working tree had uncommitted changes, the Rust toolchain version, and each source's version and checksums as the pins file gives them (OUT-1a).
- The fields a later build reads from an earlier index (the format version, OUT-1a's, part names, and the content checksums) keep their names and meaning in every format version (OUT-1c).
- The index lists every converted part by LDraw file name without the extension, lower case, with its description and category, whether it is a plain part or an assembly, which of the three outputs it has, the reason for any it lacks, its authors and licenses (LIC-2a), the SHA-256 of each of its files, and each output's content checksum (OUT-2).
- The color table gives, for each LDraw color number in `LDConfig.ldr`, its name, its color, its edge color and its finish (OUT-6).
- A data release is one archive, plus a `SHA256SUMS` file listing the SHA-256 of the archive; the archive unpacks with standard tools (PKG-1). Inside: the index, the color table, the catalog table, the renames table, the change list, the credits, a folder of license texts, a readme saying what is where and which license covers each folder, and one folder each for shapes, connection points and solid grids, each part's file named by its name in the index. The run report is not inside (PKG-2).
- Versions are `MAJOR.MINOR.PATCH`: MAJOR is the format version, MINOR goes up when the sources change, PATCH when only the converter changes; a new MAJOR resets MINOR and PATCH to 0, a new MINOR resets PATCH (PKG-3).
- The change list names parts added, removed, renamed (with any turn), and parts whose shape, connection points or solid grid changed, by content checksum; a name now in the renames table is a rename, not a removal; the first release lists nothing (PKG-4). A carried rename dropped because its part is gone is listed (TBL-5).
- Shapes, solid grids and the color table are under the licenses of the LDraw files they come from; connection points under CC BY-SA 4.0; the catalog table carries the statement that its data is sourced from Rebrickable (LIC-2). The credits name each source with its version, link and license, say which folder each license covers, and list every author of every LDraw file used; Rebrickable's name is never the name of a file or folder in a release (LIC-3). The credits say LEGO is a trademark of the LEGO Group, which does not sponsor, authorize or endorse this data (LIC-4).
- A test converts a sample of parts twice, with different thread counts, and fails when any content checksum differs (REP-2).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- The old plan 6 is split: this plan is the package, plan 7 the checks, the run report and the review page, plan 8 publishing. The stack grows from 7 pull requests to 8. Owner's call, taken while this plan was written: the old plan 6 would have been several times the size of any pull request so far.
- The `package` command reads the folder the `shapes`, `connections`, `grids` and `tables` commands wrote into, given as `--build`; each of them is run with that folder as `--out`. It writes `index.json`, `colors.json`, `changes.json`, `CREDITS.md`, `README.md` and `licenses/` into that folder, then `part-data-<version>.zip` and `SHA256SUMS` into `--out`. The four lists (`shapes.json`, `connections.json`, `grids.json`, `tables.json`) stay out of the archive: they are working files, which plan 7's run report reads. Session's call.
- The index is `{"format_version", "version", "build", "sources", "parts"}`. `build` is `{"commit", "dirty", "toolchain"}`; `sources` is the pins file as it is. Each part gives `name`, `kind` (`plain` or `assembly`), `description`, `category`, `credits` (license to authors, as the shapes list gives them, so absent when the part has no shape), `shape`, `connections` and `grid`, each `{"file", "sha256", "content_sha256"}` when the part has it, and `missing`, from an output's name to the reason, when it lacks any. The three lists must name the same parts, each once; anything else stops the command, since an index that drops a part or an output would publish a part as lacking what it has. Session's call.
- What built the program is recorded when it is compiled, by a build script, not read when the command runs, since the program can run outside its checkout. The commit is `git rev-parse HEAD`; `dirty` is whether `git status --porcelain` prints anything, untracked files included, since a new file can change the build; the toolchain is `$RUSTC --version`. Each is `null` when git or the compiler cannot say, as when building from a copy without git. The script runs again when `src`, the build script, `Cargo.toml` or `Cargo.lock` change, or git's `HEAD`, index, packed refs or current branch's ref, so a commit with no file change still updates it. Session's call.
- The lasting fields of OUT-1c are `format_version`, `version`, `sources`, each part's `name`, and the `content_sha256` of its `shape`, `connections` and `grid`. A build reads an earlier index through these only, ignoring every other field, whatever the earlier format. OUT-1c's last sentence, about a format change that alters what a content checksum covers, has nothing to act on while there is one format: the plan that first makes such a change gives the change list its note. Session's call.
- PKG-3 is checked as the one version that follows: with no release before, `<format>.0.0`; with a release of an older format, `<format>.0.0`; with sources that differ from the release before's (its index's `sources` against this build's pins, compared whole as JSON, so a new sources release always counts), MINOR plus one and PATCH 0; with the same sources, PATCH plus one. A version with a sign, a leading zero, a prefix or a suffix is refused. The command refuses any other version and names the one it expects. Session's call: "goes up" is read as up by one, so the versions leave no gaps.
- `colors.json` is `{"colors": [...]}`, sorted by number: `code`, `name`, `value` and `edge` (`#RRGGBB`, upper case), `alpha` (0 to 255, 255 when not given), `luminance` when given, and `finish`: `solid`, or the finish word in lower case (`chrome`, `pearlescent`, `rubber`, `matte_metallic`, `metal`), or the kind of material (`glitter`, `speckle`, `fabric`). A transparent color is one with `alpha` below 255. A material's own values are not kept. Reading is strict: a definition with no number, color or edge, a word it should not hold, a value that does not read, or a number defined twice stops the command, naming the line, so a change in LDraw's file is seen. Session's call.
- `changes.json` is `{"previous", "added", "removed", "renamed", "changed", "dropped_renames"}`. `renamed` holds the renames table's entry for each old name, with its position, rotation and color; `changed` gives each part's changed outputs by name, where an output gained or lost counts as changed; `dropped_renames` comes from the `dropped` list `tables.json` holds. Session's call.
- The authors in the credits are every author the index gives, those of the rename files still in the library, from which `renames.json` is made, and the author of `LDConfig.ldr`, credited under CC BY 4.0: it names no license, and LIC-2 puts LDraw's data under CC BY 4.0 unless a file says CC BY 2.0. Session's call.
- The license texts are copied from the sources: LDraw's `CAlicense4.txt` and `CAlicense.txt` and the Shadow Library's `LICENSE.md`, as `licenses/CC-BY-4.0.txt`, `licenses/CC-BY-2.0.txt` and `licenses/CC-BY-SA-4.0.md`. No license text is committed here. Session's call.
- The LDraw licenses cover `shapes/`, `grids/`, `colors.json`, `renames.json`, `changes.json` and `index.json`, which hold names, descriptions and authors from LDraw's files; CC BY-SA 4.0 covers `connections/` only; `catalog.json` is under Rebrickable's terms, with its source statement. Session's call.
- The archive is a zip file, `part-data-<version>.zip`, deflate-compressed, every file under one folder, `part-data-<version>/`, so unpacking makes one folder. Files go in a fixed order (readme, credits, index, colors, catalog, renames, changes, then the licenses, shapes, connections and grids folders, each sorted), each dated 1980-01-01, so no time of writing is kept. Zip, since `unzip` and every common system opens it and the crate is already here; a `.tar.gz` would need a new crate. Session's call.
- REP-2's test runs all four commands on made-up parts on 1 and on 8 threads, packages each, and compares every part's three content checksums in the two indexes. Task 7 repeats it on the pinned library. Session's call.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates. On the pinned sources the `package` command took 6.9 s and peaked at 56 MB. It indexed 7,821 parts, 1,379 of them lacking an output (1,360 connection points, 110 grids); read 322 colors; credited 194 authors under CC BY 4.0 and 105 under CC BY 2.0; and wrote a 145 MB archive of 22,003 files, which `unzip -t` and `sha256sum -c` pass. Packaging again as 1.0.1 against that index listed no change; as 1.1.0 it was refused.

## Review focus

- **The version rule's strictness.** The command accepts only the next version (see Decisions); the owner may prefer any larger one. Task 2's tests pin each case.
- **The archive's size.** 145 MB on the pinned library, at the top of PKG-1's 100 to 150 MB: the grids are 990 MB raw and the shapes 207 MB, at deflate's default level. A larger library or a finer grid could pass 150 MB; GitHub's limit is 2 GB.
- **Whose names the credits carry.** Authors of rename files and of `LDConfig.ldr` are added to those the shapes reach, as LIC-3's "every LDraw file used" is read here. Task 7 shows the counts.
- **`LDConfig.ldr` read strictly.** A word LDraw adds to its color definitions stops the build until the reader learns it. Every definition in the pinned library reads.
- **What `dirty` counts.** Untracked files make a build dirty; ignored ones (`target/`, `node_modules/`) do not. Only a build in CI from a clean checkout records `false`, which plan 8's workflow gives.
- **The build script on another checkout.** It reads git's paths through `git rev-parse --git-path`, so a worktree's own `HEAD` is watched; a copy without git builds with `null`s, which no test covers.

### Task 1: Read LDraw's color table

**Implements:** OUT-6

**Test:** `cargo test --locked --test colors`

**Files:** `tests/colors.rs`, `src/lib.rs`, `src/package.rs`, `src/package/colors.rs`, `cspell.json`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `ldraw::file::Color` from plan 2.
- Produces: the module `package`, with `package::find(dir, name) -> Result<PathBuf>`, which finds a file in a folder whatever its case, and `package::colors::{CONFIG_FILE, COLORS_FILE, LdrawColor, read, parse, write}`: `read(ldraw_root) -> Result<Vec<LdrawColor>>` reads `LDConfig.ldr`; `parse(text)` reads its `!COLOUR` lines; `write(&[LdrawColor], out)` writes `<out>/colors.json`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/colors.rs
//! OUT-6: the color table holds every color `LDConfig.ldr` defines, with its name, color, edge color,
//! alpha and finish, and a definition that does not read stops the build.

use brick_part_data::package::colors::{self, LdrawColor};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const CONFIG: &str = "0 LDraw.org Configuration File
0 Name: LDConfig.ldr
0 Author: LDraw.org
0 !LDRAW_ORG Configuration UPDATE 2026-11-09
0 !COLOUR Red                  CODE   4   VALUE #b40000   EDGE #333333
0 !COLOUR Black                CODE   0   VALUE #1B2A34   EDGE #808080
0 !COLOUR Trans_Clear          CODE  47   VALUE #FCFCFC   EDGE #C3C3C3   ALPHA 128
0 !COLOUR Chrome_Gold          CODE 334   VALUE #DFC176   EDGE #C2982E   CHROME
0 !COLOUR Glow_In_Dark_Opaque  CODE  21   VALUE #E0FFB0   EDGE #A4C374   ALPHA 250   LUMINANCE 15
0 !COLOUR Glitter_Trans_Clear  CODE 117   VALUE #EEEEEE   EDGE #BABABA   ALPHA 128   MATERIAL GLITTER VALUE #FFFFFF FRACTION 0.08 VFRACTION 0.1 SIZE 1
";

fn color(code: u32, name: &str, value: &str, edge: &str, alpha: u8, luminance: Option<u8>, finish: &str) -> LdrawColor {
    LdrawColor {
        code,
        name: name.to_owned(),
        value: value.to_owned(),
        edge: edge.to_owned(),
        alpha,
        luminance,
        finish: finish.to_owned(),
    }
}

#[test]
fn reads_every_color_with_its_finish_sorted_by_number() {
    assert_eq!(
        colors::parse(CONFIG).unwrap(),
        [
            color(0, "Black", "#1B2A34", "#808080", 255, None, "solid"),
            color(4, "Red", "#B40000", "#333333", 255, None, "solid"),
            color(21, "Glow_In_Dark_Opaque", "#E0FFB0", "#A4C374", 250, Some(15), "solid"),
            color(47, "Trans_Clear", "#FCFCFC", "#C3C3C3", 128, None, "solid"),
            color(117, "Glitter_Trans_Clear", "#EEEEEE", "#BABABA", 128, None, "glitter"),
            color(334, "Chrome_Gold", "#DFC176", "#C2982E", 255, None, "chrome"),
        ]
    );
}

#[test]
fn refuses_a_definition_that_does_not_read() {
    for (line, problem) in [
        ("0 !COLOUR Red CODE 4 VALUE #B40000", "it has no EDGE"),
        (
            "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333 SPARKLE",
            "`SPARKLE` is not a word",
        ),
        (
            "0 !COLOUR Red CODE 4 VALUE B40000 EDGE #333333",
            "`B40000` is not a color",
        ),
        (
            "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333 ALPHA 300",
            "`300` is not a number",
        ),
        (
            "0 !COLOUR Red CODE four VALUE #B40000 EDGE #333333",
            "`four` is not a number",
        ),
    ] {
        let error = format!("{:#}", colors::parse(&format!("0 Colors\n{line}\n")).unwrap_err());
        assert!(error.contains("line 2 of LDConfig.ldr"), "{error}");
        assert!(error.contains(problem), "{error}");
    }
    let twice = "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n0 !COLOUR Rot CODE 4 VALUE #B40000 EDGE #333333\n";
    assert!(
        colors::parse(twice)
            .unwrap_err()
            .to_string()
            .contains("defines color 4 twice")
    );
}

#[test]
fn finds_the_file_whatever_its_case_and_writes_the_table() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("ldraw/ldconfig.LDR", CONFIG)]);
    let colors = colors::read(&dir.path().join("ldraw")).unwrap();
    assert_eq!(colors.len(), 6);
    colors::write(&colors, dir.path()).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("colors.json")).unwrap()).unwrap();
    assert_eq!(
        written["colors"][2],
        serde_json::json!({ "code": 21, "name": "Glow_In_Dark_Opaque", "value": "#E0FFB0", "edge": "#A4C374",
                            "alpha": 250, "luminance": 15, "finish": "solid" })
    );
    assert!(colors::read(dir.path()).is_err());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test colors
```

Expected: it does not compile: the crate has no `package` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod connections;
pub mod grids;
pub mod ldraw;
pub mod shapes;
pub mod sources;
pub mod tables;
=======
pub mod connections;
pub mod grids;
pub mod ldraw;
pub mod package;
pub mod shapes;
pub mod sources;
pub mod tables;
>>>>>>> replace
```

```rust path=src/package.rs
//! The release package: the index, the color table, the change list, the credits and licenses, and
//! the archive that holds them with every part's files (OUT-1, OUT-2, OUT-6, PKG-1 to PKG-4, LIC-2 to
//! LIC-4).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

pub mod colors;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
///
/// # Errors
///
/// Fails when `dir` cannot be read or holds no such file.
pub fn find(dir: &Path, name: &str) -> Result<PathBuf> {
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
            return Ok(entry.path());
        }
    }
    bail!("{} has no {name}", dir.display())
}
```

```rust path=src/package/colors.rs
//! The color table: every color LDraw's `LDConfig.ldr` defines, by its number, with its name, its
//! color, its edge color, its alpha and its finish, so a reader can draw the shapes without the LDraw
//! library (OUT-6).

use std::fs;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::ldraw::file::Color;
use crate::package::find;

/// The file in the LDraw library's folder that defines its colors.
pub const CONFIG_FILE: &str = "LDConfig.ldr";
/// The color table, inside the output folder.
pub const COLORS_FILE: &str = "colors.json";
/// The finishes a color definition names by one word.
const FINISHES: [&str; 5] = ["CHROME", "PEARLESCENT", "RUBBER", "MATTE_METALLIC", "METAL"];

/// One LDraw color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LdrawColor {
    /// Its number, as the shapes name it.
    pub code: Color,
    /// Its name, such as `Bright_Green`.
    pub name: String,
    /// Its color, `#RRGGBB`.
    pub value: String,
    /// The color of its edge lines, `#RRGGBB`.
    pub edge: String,
    /// How opaque it is, from 0 to 255; 255 unless the definition says otherwise.
    pub alpha: u8,
    /// How much light it gives off, from 0 to 255, when the definition says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luminance: Option<u8>,
    /// Its finish: `solid`, or the finish the definition names in lower case, such as `chrome`,
    /// `metal`, `rubber` or a material such as `glitter`.
    pub finish: String,
}

/// Reads every color from the `LDConfig.ldr` in the LDraw library's folder, `root`.
///
/// # Errors
///
/// Fails when the file is missing or cannot be read, or as [`parse`] does.
pub fn read(root: &Path) -> Result<Vec<LdrawColor>> {
    let path = find(root, CONFIG_FILE)?;
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&String::from_utf8_lossy(&bytes))
}

/// Every color the `!COLOUR` lines of an `LDConfig.ldr` define, sorted by number.
///
/// # Errors
///
/// Fails when a definition lacks its number, color or edge color, holds a word it should not or a
/// value that does not read, naming the line; or when two define the same number.
pub fn parse(text: &str) -> Result<Vec<LdrawColor>> {
    let mut colors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let mut words = line.split_whitespace();
        if words.next() == Some("0") && words.next() == Some("!COLOUR") {
            colors.push(definition(words).with_context(|| format!("line {} of {CONFIG_FILE}", number + 1))?);
        }
    }
    colors.sort_by_key(|color: &LdrawColor| color.code);
    if let Some(pair) = colors.windows(2).find(|pair| pair[0].code == pair[1].code) {
        bail!("{CONFIG_FILE} defines color {} twice", pair[0].code);
    }
    Ok(colors)
}

/// Writes the color table as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(colors: &[LdrawColor], out: &Path) -> Result<()> {
    let path = out.join(COLORS_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "colors": colors }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// One color from the words of its line after `!COLOUR`. A material's own words, after `MATERIAL`
/// and its kind, are not read: its kind is the finish.
fn definition<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<LdrawColor> {
    let name = words.next().context("it names no color")?.to_owned();
    let (mut code, mut value, mut edge, mut luminance) = (None, None, None, None);
    let mut alpha = u8::MAX;
    let mut finish = "solid".to_owned();
    while let Some(word) = words.next() {
        match word {
            "CODE" => code = Some(number(after(&mut words, word)?)?),
            "VALUE" => value = Some(hex(after(&mut words, word)?)?),
            "EDGE" => edge = Some(hex(after(&mut words, word)?)?),
            "ALPHA" => alpha = number(after(&mut words, word)?)?,
            "LUMINANCE" => luminance = Some(number(after(&mut words, word)?)?),
            "MATERIAL" => {
                finish = after(&mut words, word)?.to_lowercase();
                break;
            }
            _ if FINISHES.contains(&word) => finish = word.to_lowercase(),
            _ => bail!("`{word}` is not a word of a color definition"),
        }
    }
    Ok(LdrawColor {
        code: code.context("it has no CODE")?,
        name,
        value: value.context("it has no VALUE")?,
        edge: edge.context("it has no EDGE")?,
        alpha,
        luminance,
        finish,
    })
}

fn after<'a>(words: &mut impl Iterator<Item = &'a str>, word: &str) -> Result<&'a str> {
    words.next().with_context(|| format!("{word} has no value"))
}

fn number<T: FromStr>(text: &str) -> Result<T> {
    text.parse()
        .ok()
        .with_context(|| format!("`{text}` is not a number in range"))
}

/// A color written `#RRGGBB`, in upper case.
fn hex(text: &str) -> Result<String> {
    match text.strip_prefix('#') {
        Some(digits) if digits.len() == 6 && digits.chars().all(|digit| digit.is_ascii_hexdigit()) => {
            Ok(text.to_uppercase())
        }
        _ => bail!("`{text}` is not a color written #RRGGBB"),
    }
}
```

```json edit path=cspell.json
<<<<<<< find
    "/Physical_Colour/g"
=======
    "/Physical_Colour/g",
    "/!COLOUR/g"
>>>>>>> replace
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
invertnext
jessiman
ldcad
ldraw
mapfile
melkert
meshopt
meshoptimizer
powi
println
rebrickable
=======
invertnext
jessiman
ldcad
ldconfig
ldraw
mapfile
melkert
meshopt
meshoptimizer
pearlescent
powi
println
rebrickable
>>>>>>> replace
<<<<<<< find
rustup
serde
usize
writeln
yand
yandr
=======
rustup
serde
usize
vfraction
writeln
yand
yandr
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test colors
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/colors.rs src/lib.rs src/package.rs src/package/colors.rs cspell.json .cspell/brick-part-data.txt
git commit -m "feat(package): read LDraw's color table"
```

Expected: one commit.

### Task 2: Check each release version against the one before

**Implements:** PKG-3

**Test:** `cargo test --locked --test version`

**Files:** `tests/version.rs`, `src/package.rs`, `src/package/version.rs`

**Interfaces:**
- Consumes: nothing new.
- Produces: `package::version::{Version, Previous, check}`: `Version::parse(text) -> Result<Version>`, with `major`, `minor`, `patch` and `Display`; `Previous { version, sources_changed }`; `check(version, format, Option<Previous>) -> Result<()>`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/version.rs
//! PKG-3: release versions are `MAJOR.MINOR.PATCH` in digits; MAJOR is the format version, MINOR goes
//! up with the sources and PATCH with the converter alone, and a new MAJOR or MINOR starts the numbers
//! after it at 0.

use brick_part_data::package::version::{Previous, Version, check};

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn previous(text: &str, sources_changed: bool) -> Previous {
    Previous {
        version: version(text),
        sources_changed,
    }
}

#[test]
fn reads_only_three_whole_numbers_in_digits() {
    assert_eq!(
        version("1.20.3"),
        Version {
            major: 1,
            minor: 20,
            patch: 3
        }
    );
    assert_eq!(version("1.0.10").to_string(), "1.0.10");
    for text in [
        "", "1", "1.0", "1.0.0.0", "v1.0.0", "1.0.0-rc", "1.+2.0", "1. 0.0", "01.0.0", "1..0", "1.0.x",
    ] {
        assert!(Version::parse(text).is_err(), "{text}");
    }
}

#[test]
fn the_first_release_is_the_format_version_dot_zero_dot_zero() {
    assert!(check(version("1.0.0"), 1, None).is_ok());
    let error = check(version("1.1.0"), 1, None).unwrap_err().to_string();
    assert!(
        error.contains("as the first release, the version must be 1.0.0"),
        "{error}"
    );
    let error = check(version("2.0.0"), 1, None).unwrap_err().to_string();
    assert!(error.contains("MAJOR must be the format version, 1"), "{error}");
}

#[test]
fn minor_goes_up_with_the_sources_and_patch_with_the_converter_alone() {
    assert!(check(version("1.3.0"), 1, Some(previous("1.2.4", true))).is_ok());
    assert!(check(version("1.2.5"), 1, Some(previous("1.2.4", false))).is_ok());
    for (text, changed, expected) in [
        ("1.2.5", true, "1.3.0"),
        ("1.3.1", true, "1.3.0"),
        ("1.3.0", false, "1.2.5"),
        ("1.2.4", false, "1.2.5"),
        ("1.2.6", false, "1.2.5"),
    ] {
        let error = check(version(text), 1, Some(previous("1.2.4", changed)))
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("the version must be {expected}")), "{error}");
    }
}

#[test]
fn a_new_format_starts_at_zero_and_an_older_one_is_refused() {
    assert!(check(version("2.0.0"), 2, Some(previous("1.4.2", false))).is_ok());
    assert!(check(version("2.0.0"), 2, Some(previous("1.4.2", true))).is_ok());
    let error = check(version("2.1.0"), 2, Some(previous("1.4.2", true)))
        .unwrap_err()
        .to_string();
    assert!(error.contains("the version must be 2.0.0"), "{error}");
    let error = check(version("1.5.0"), 1, Some(previous("2.0.0", true)))
        .unwrap_err()
        .to_string();
    assert!(error.contains("has a later format version"), "{error}");
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test version
```

Expected: it does not compile: `package` has no `version` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/package.rs
<<<<<<< find
use anyhow::{Context, Result, bail};

pub mod colors;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
///
=======
use anyhow::{Context, Result, bail};

pub mod colors;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
///
>>>>>>> replace
```

```rust path=src/package/version.rs
//! Release versions, `MAJOR.MINOR.PATCH`, and the rules a new one follows from the release before it
//! (PKG-3).

use std::fmt;

use anyhow::{Result, bail};

/// A release version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// The format version of the index (OUT-1).
    pub major: u32,
    /// Goes up when the sources change.
    pub minor: u32,
    /// Goes up when only the converter changes.
    pub patch: u32,
}

impl Version {
    /// Reads `MAJOR.MINOR.PATCH`: three whole numbers in digits, with no sign and no leading zero.
    ///
    /// # Errors
    ///
    /// Fails when the text is not in that form.
    pub fn parse(text: &str) -> Result<Self> {
        let number = |part: &str| -> Option<u32> {
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            (digits && (part == "0" || !part.starts_with('0')))
                .then(|| part.parse().ok())
                .flatten()
        };
        let numbers: Vec<Option<u32>> = text.split('.').map(number).collect();
        match numbers[..] {
            [Some(major), Some(minor), Some(patch)] => Ok(Self { major, minor, patch }),
            _ => bail!("`{text}` is not a version MAJOR.MINOR.PATCH in digits"),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The release before this one: its version, and whether the sources changed since it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Previous {
    /// Its version.
    pub version: Version,
    /// Whether this build's pins differ from the ones it was built from.
    pub sources_changed: bool,
}

/// Checks that `version` is the one PKG-3 gives after `previous`, for an index of format `format`.
/// MAJOR is the format version. With no release before it, the version is `<format>.0.0`. A new
/// MAJOR starts at `.0.0`; else MINOR goes up by one, and PATCH starts at 0, when the sources
/// changed, and only PATCH goes up by one when they did not.
///
/// # Errors
///
/// Fails when `version` is not that version, saying which it should be.
pub fn check(version: Version, format: u32, previous: Option<Previous>) -> Result<()> {
    if version.major != format {
        bail!("version {version}: MAJOR must be the format version, {format}");
    }
    let expected = match previous {
        None => Version {
            major: format,
            minor: 0,
            patch: 0,
        },
        Some(previous) if previous.version.major > format => {
            bail!(
                "version {version}: the release before it, {}, has a later format version",
                previous.version
            )
        }
        Some(previous) if previous.version.major < format => Version {
            major: format,
            minor: 0,
            patch: 0,
        },
        Some(Previous {
            version: before,
            sources_changed: true,
        }) => Version {
            minor: before.minor + 1,
            patch: 0,
            ..before
        },
        Some(Previous {
            version: before,
            sources_changed: false,
        }) => Version {
            patch: before.patch + 1,
            ..before
        },
    };
    if version != expected {
        let after = previous.map_or("as the first release".to_owned(), |previous| {
            format!(
                "after {}, whose sources {}",
                previous.version,
                if previous.sources_changed {
                    "this build changes"
                } else {
                    "this build keeps"
                }
            )
        });
        bail!("version {version}: {after}, the version must be {expected}");
    }
    Ok(())
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test version
```

Expected: 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/version.rs src/package.rs src/package/version.rs
git commit -m "feat(package): check each release version against the one before"
```

Expected: one commit.

### Task 3: Index every part with its files and what built them

**Implements:** OUT-1, OUT-1a, OUT-1c, OUT-2

**Test:** `cargo test --locked --test index`

**Files:** `tests/index.rs`, `build.rs`, `src/package.rs`, `src/package/index.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: the lists `shapes::convert::LIST_FILE`, `connections::convert::LIST_FILE` and `grids::convert::LIST_FILE` from plans 2 to 4, as they write them; `ldraw::resolve::Credits` from plan 2; `sources::pins::Pins` from plan 1; `package::version::Version` from Task 2.
- Produces: the build script, which sets `BUILD_COMMIT`, `BUILD_DIRTY` and `BUILD_TOOLCHAIN` for the crate; `package::index::{FORMAT_VERSION, INDEX_FILE, Index, Build, IndexPart, OutputFile, Previous, PreviousPart, build, write, read_previous}`: `build(build_dir, Version, &Pins) -> Result<Index>`; `write(&Index, out)` writes `<out>/index.json`; `Build::of_this_program()`; `read_previous(path) -> Result<Previous>`, with `Previous::sources_differ(&Pins) -> Result<bool>`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/index.rs
//! OUT-1, OUT-1a, OUT-1c and OUT-2: the index gives the format version, what built it, and every part
//! from the three lists, with its credits, its files and their checksums, and why it lacks any; a
//! later build reads an earlier index's lasting fields whatever else it holds.

use std::path::Path;
use std::process::Command;

use brick_part_data::package::index::{self, FORMAT_VERSION, OutputFile};
use brick_part_data::package::version::Version;
use brick_part_data::sources::pins::{Pins, read_pins};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap()
}

fn output(file: &str, sum: &str) -> Value {
    json!({ "file": file, "sha256": format!("{sum}-file"), "content_sha256": sum, "points": 4 })
}

/// The three lists of a build of 3001, which has every output, and 3002, which has a shape only.
fn lists(dir: &Path, grids: &Value) {
    let shapes = json!({ "parts": [
        { "name": "3002", "kind": "plain", "description": "Brick  2 x  3", "category": "Brick",
          "shape": { "file": "shapes/3002.glb", "sha256": "s2-file", "content_sha256": "s2", "step": 0.015_625,
                     "credits": { "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] } } },
        { "name": "3001", "kind": "assembly", "description": "Brick  2 x  4", "category": "Brick",
          "shape": { "file": "shapes/3001.glb", "sha256": "s1-file", "content_sha256": "s1",
                     "credits": { "CC BY 4.0": ["Alice"] } } },
    ] });
    let connections = json!({ "parts": [
        { "name": "3001", "connections": output("connections/3001.json", "c1") },
        { "name": "3002", "missing": "the Shadow Library gives it no connection points" },
    ] });
    for (name, list) in [
        ("shapes.json", shapes),
        ("connections.json", connections),
        ("grids.json", grids.clone()),
    ] {
        write_files(dir, &[(name, &list.to_string())]);
    }
}

fn grids() -> Value {
    json!({ "parts": [
        { "name": "3001", "grid": output("grids/3001.grid", "g1") },
        { "name": "3002", "missing": "its grid has no solid cube" },
    ] })
}

#[test]
fn lists_every_part_with_its_files_credits_and_what_it_lacks() {
    let dir = tempfile::tempdir().unwrap();
    lists(dir.path(), &grids());
    let index = index::build(dir.path(), Version::parse("1.0.0").unwrap(), &pins()).unwrap();
    assert_eq!(index.format_version, FORMAT_VERSION);
    assert_eq!(index.version, "1.0.0");
    assert_eq!(index.sources, pins());
    let names: Vec<&str> = index.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(names, ["3001", "3002"]);
    index::write(&index, dir.path()).unwrap();
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(
        written["parts"][0],
        json!({ "name": "3001", "kind": "assembly", "description": "Brick  2 x  4", "category": "Brick",
                "credits": { "CC BY 4.0": ["Alice"] },
                "shape": { "file": "shapes/3001.glb", "sha256": "s1-file", "content_sha256": "s1" },
                "connections": { "file": "connections/3001.json", "sha256": "c1-file", "content_sha256": "c1" },
                "grid": { "file": "grids/3001.grid", "sha256": "g1-file", "content_sha256": "g1" } })
    );
    assert_eq!(
        written["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points",
                "grid": "its grid has no solid cube" })
    );
    assert_eq!(
        written["parts"][1]["credits"],
        json!({ "CC BY 2.0": ["Bob"], "CC BY 4.0": ["Alice", "Bob"] })
    );
    assert_eq!(written["format_version"], 1);
    assert_eq!(written["sources"]["release"], "sources-2026-12-15-1");
}

#[test]
fn records_the_commit_and_toolchain_the_program_was_built_from() {
    let build = index::Build::of_this_program();
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert_eq!(
        build.commit.as_deref(),
        Some(String::from_utf8_lossy(&head.stdout).trim())
    );
    assert!(build.dirty.is_some());
    assert!(build.toolchain.unwrap().starts_with("rustc 1.100.1 "));
}

#[test]
fn refuses_lists_that_do_not_hold_the_same_parts() {
    let dir = tempfile::tempdir().unwrap();
    let version = Version::parse("1.0.0").unwrap();
    lists(
        dir.path(),
        &json!({ "parts": [ { "name": "3001", "missing": "none" } ] }),
    );
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "3002 is in shapes.json but not in grids.json");
    let mut more = grids();
    more["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "name": "3003", "missing": "none" }));
    lists(dir.path(), &more);
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "3003 is in grids.json but not in shapes.json");
    let mut twice = grids();
    twice["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "name": "3001", "missing": "none" }));
    lists(dir.path(), &twice);
    let error = index::build(dir.path(), version, &pins()).unwrap_err().to_string();
    assert_eq!(error, "grids.json lists 3001 twice");
}

#[test]
fn reads_the_lasting_fields_of_an_earlier_index_whatever_else_it_holds() {
    let dir = tempfile::tempdir().unwrap();
    let mut earlier = serde_json::to_value(pins()).unwrap();
    let index = json!({ "format_version": 1, "version": "1.2.0", "sources": earlier.clone(), "added_later": true,
                        "parts": [ { "name": "3001", "shape": { "file": "a.glb", "content_sha256": "s1", "new": 1 },
                                     "grid": { "content_sha256": "g1" } } ] });
    write_files(dir.path(), &[("index.json", &index.to_string())]);
    let previous = index::read_previous(&dir.path().join("index.json")).unwrap();
    assert_eq!(previous.version, "1.2.0");
    assert_eq!(previous.parts[0].shape.as_deref(), Some("s1"));
    assert_eq!(previous.parts[0].connections, None);
    assert_eq!(previous.parts[0].grid.as_deref(), Some("g1"));
    assert!(!previous.sources_differ(&pins()).unwrap());
    earlier["rebrickable"]["version"] = "2027-01-01".into();
    let changed = index::Previous {
        sources: earlier,
        ..previous
    };
    assert!(changed.sources_differ(&pins()).unwrap());
    write_files(dir.path(), &[("index.json", r#"{ "version": "1.2.0", "parts": [] }"#)]);
    assert!(index::read_previous(&dir.path().join("index.json")).is_err());
}

#[test]
fn an_output_file_keeps_its_path_and_both_checksums() {
    let file: OutputFile = serde_json::from_value(output("grids/3001.grid", "g1")).unwrap();
    assert_eq!(file.file, "grids/3001.grid");
    assert_eq!(file.sha256, "g1-file");
    assert_eq!(file.content_sha256, "g1");
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test index
```

Expected: it does not compile: `package` has no `index` module.

- [ ] **Step 3: Write the code**

```rust path=build.rs
//! Records what the program is built from, for the index of every build it makes (OUT-1a): the
//! commit, whether the working tree had uncommitted changes, and the Rust toolchain. Each is empty
//! when git or the compiler cannot say.

use std::env;
use std::process::Command;

/// What a command printed, trimmed, when it ran and succeeded.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() {
    let git = |args: &[&str]| output("git", args);
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    let dirty = git(&["status", "--porcelain"]).map_or("", |status| if status.is_empty() { "false" } else { "true" });
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let toolchain = output(&rustc, &["--version"]).unwrap_or_default();
    println!("cargo:rustc-env=BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=BUILD_DIRTY={dirty}");
    println!("cargo:rustc-env=BUILD_TOOLCHAIN={toolchain}");
    for path in ["build.rs", "Cargo.toml", "Cargo.lock", "src"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut watched = vec!["HEAD".to_owned(), "index".to_owned(), "packed-refs".to_owned()];
    watched.extend(git(&["symbolic-ref", "-q", "HEAD"]));
    for name in watched {
        if let Some(path) = git(&["rev-parse", "--git-path", &name]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}
```

```rust edit path=src/package.rs
<<<<<<< find
use anyhow::{Context, Result, bail};

pub mod colors;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
=======
use anyhow::{Context, Result, bail};

pub mod colors;
pub mod index;
pub mod version;

/// The file directly in `dir` whose name is `name`, case ignored, as LDraw matches names (CNV-3).
>>>>>>> replace
```

```rust path=src/package/index.rs
//! The index: the format version, what the build came from, and every converted part with its
//! description, its credits, each of its files with their checksums, and why it lacks any output
//! (OUT-1, OUT-1a, OUT-1c, OUT-2).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::convert as connections;
use crate::grids::convert as grids;
use crate::ldraw::resolve::Credits;
use crate::package::version::Version;
use crate::shapes::convert as shapes;
use crate::sources::pins::Pins;

/// The format version. It changes only when a reader written for the old one would read the new
/// files wrongly; a reader refuses an index whose format version it does not know (OUT-1).
pub const FORMAT_VERSION: u32 = 1;
/// The index, inside the output folder.
pub const INDEX_FILE: &str = "index.json";

/// The index of a build.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Index {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version, `MAJOR.MINOR.PATCH` (PKG-3).
    pub version: String,
    /// What built it (OUT-1a).
    pub build: Build,
    /// Each source's version and checksums, as the pins file gives them (OUT-1a).
    pub sources: Pins,
    /// Every converted part, by name.
    pub parts: Vec<IndexPart>,
}

/// What built the files: the converter's commit, whether its working tree had uncommitted changes,
/// and the Rust toolchain. Each is `None` when it could not be told when the program was built.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Build {
    /// The converter's commit.
    pub commit: Option<String>,
    /// Whether the working tree had uncommitted changes.
    pub dirty: Option<bool>,
    /// The Rust toolchain, as `rustc --version` gives it.
    pub toolchain: Option<String>,
}

impl Build {
    /// What built this program, as its build script recorded it.
    #[must_use]
    pub fn of_this_program() -> Self {
        let given = |value: &str| (!value.is_empty()).then(|| value.to_owned());
        Self {
            commit: given(env!("BUILD_COMMIT")),
            dirty: match env!("BUILD_DIRTY") {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            },
            toolchain: given(env!("BUILD_TOOLCHAIN")),
        }
    }
}

/// One converted part.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IndexPart {
    /// Its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a plain part, `assembly` for a plain assembly.
    pub kind: String,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The authors of every LDraw file its shape reaches, under each license those files carry
    /// (LIC-2a); none when it has no shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<Credits>,
    /// Its shape, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<OutputFile>,
    /// Its connection points, when it has them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<OutputFile>,
    /// Its solid grid, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<OutputFile>,
    /// Why it lacks an output, by the output's name: `shape`, `connections` or `grid`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub missing: BTreeMap<String, String>,
}

/// One of a part's files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputFile {
    /// Its path inside the archive's folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
}

/// A part as the `shapes`, `connections` and `grids` commands list it: only what the index takes.
#[derive(Deserialize)]
struct Listed {
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    category: String,
    shape: Option<ListedShape>,
    connections: Option<OutputFile>,
    grid: Option<OutputFile>,
    missing: Option<String>,
}

#[derive(Deserialize)]
struct ListedShape {
    #[serde(flatten)]
    file: OutputFile,
    credits: Credits,
}

#[derive(Deserialize)]
struct List {
    parts: Vec<Listed>,
}

/// Builds the index from the lists the `shapes`, `connections` and `grids` commands wrote in
/// `build`, for release `version` of the sources `pins`.
///
/// # Errors
///
/// Fails when a list is missing or does not read, or when the three do not list the same parts.
pub fn build(build: &Path, version: Version, pins: &Pins) -> Result<Index> {
    let shape_list = read_list(build, shapes::LIST_FILE)?;
    let mut connection_list = read_list(build, connections::LIST_FILE)?;
    let mut grid_list = read_list(build, grids::LIST_FILE)?;
    for (file, list) in [
        (connections::LIST_FILE, &connection_list),
        (grids::LIST_FILE, &grid_list),
    ] {
        if let Some(name) = shape_list.keys().find(|name| !list.contains_key(*name)) {
            bail!("{name} is in {} but not in {file}", shapes::LIST_FILE);
        }
        if let Some(name) = list.keys().find(|name| !shape_list.contains_key(*name)) {
            bail!("{name} is in {file} but not in {}", shapes::LIST_FILE);
        }
    }
    let mut parts = Vec::with_capacity(shape_list.len());
    for (name, listed) in shape_list {
        let (Some(connections), Some(grid)) = (connection_list.remove(&name), grid_list.remove(&name)) else {
            unreachable!("the three lists were just checked to hold the same names");
        };
        let mut missing = BTreeMap::new();
        for (output, reason) in [
            ("shape", listed.missing),
            ("connections", connections.missing),
            ("grid", grid.missing),
        ] {
            if let Some(reason) = reason {
                missing.insert(output.to_owned(), reason);
            }
        }
        let (credits, shape) = listed.shape.map(|shape| (shape.credits, shape.file)).unzip();
        parts.push(IndexPart {
            name,
            kind: listed.kind,
            description: listed.description,
            category: listed.category,
            credits,
            shape,
            connections: connections.connections,
            grid: grid.grid,
            missing,
        });
    }
    Ok(Index {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        build: Build::of_this_program(),
        sources: pins.clone(),
        parts,
    })
}

/// Writes the index as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(index: &Index, out: &Path) -> Result<()> {
    let path = out.join(INDEX_FILE);
    let mut text = serde_json::to_string_pretty(index)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// The fields a later build reads from an earlier index. They keep their names and meaning in
/// every format version, so a build can read the release before it whatever its format (OUT-1c).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Previous {
    /// Its format version.
    pub format_version: u32,
    /// Its release version.
    pub version: String,
    /// Its sources, as its pins file gave them.
    pub sources: serde_json::Value,
    /// Its parts.
    pub parts: Vec<PreviousPart>,
}

/// A part of an earlier index: its name, and the content checksum of each output it has.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PreviousPart {
    /// Its name.
    pub name: String,
    /// Its shape's content checksum.
    #[serde(default, deserialize_with = "content")]
    pub shape: Option<String>,
    /// Its connection points' content checksum.
    #[serde(default, deserialize_with = "content")]
    pub connections: Option<String>,
    /// Its solid grid's content checksum.
    #[serde(default, deserialize_with = "content")]
    pub grid: Option<String>,
}

fn content<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    struct Content {
        content_sha256: String,
    }
    Ok(Option::<Content>::deserialize(deserializer)?.map(|output| output.content_sha256))
}

impl Previous {
    /// Whether `pins` differ from the sources this index was built from.
    ///
    /// # Errors
    ///
    /// Fails when the pins cannot be turned into JSON, which their strings and lists always can.
    pub fn sources_differ(&self, pins: &Pins) -> Result<bool> {
        Ok(self.sources != serde_json::to_value(pins)?)
    }
}

/// Reads the fields of an earlier index that a later build reads (OUT-1c).
///
/// # Errors
///
/// Fails when the file cannot be read, or lacks one of those fields.
pub fn read_previous(path: &Path) -> Result<Previous> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not an index", path.display()))
}

/// A list the `shapes`, `connections` or `grids` command wrote in `build`, by part name.
fn read_list(build: &Path, file: &str) -> Result<BTreeMap<String, Listed>> {
    let path = build.join(file);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List =
        serde_json::from_str(&text).with_context(|| format!("{} is not a list of parts", path.display()))?;
    let mut parts = BTreeMap::new();
    for part in list.parts {
        if parts.contains_key(&part.name) {
            bail!("{file} lists {} twice", part.name);
        }
        parts.insert(part.name.clone(), part);
    }
    Ok(parts)
}
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
rebrickable
ronly
rrggbb
rustup
serde
usize
=======
rebrickable
ronly
rrggbb
rustc
rustup
serde
usize
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test index
```

Expected: 5 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/index.rs build.rs src/package.rs src/package/index.rs .cspell/brick-part-data.txt
git commit -m "feat(package): index every part with its files and what built them"
```

Expected: one commit.

### Task 4: List what changed since the release before

**Implements:** PKG-4

**Test:** `cargo test --locked --test changes`

**Files:** `tests/changes.rs`, `src/package.rs`, `src/package/changes.rs`

**Interfaces:**
- Consumes: `package::index::{Index, OutputFile, Previous}` from Task 3; `tables::renames::Rename` from plan 5.
- Produces: `package::changes::{CHANGES_FILE, Changes, Changed, compare, read_dropped, write}`: `compare(Option<&Previous>, &Index, renames, dropped) -> Changes`; `read_dropped(path) -> Result<Vec<Rename>>` reads `tables.json`; `write(&Changes, out)` writes `<out>/changes.json`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/changes.rs
//! PKG-4: the change list names the parts added, removed and renamed since the release before, the
//! parts whose outputs changed by content checksum, and the carried renames dropped; the first release
//! lists nothing.

use std::collections::BTreeMap;
use std::path::Path;

use brick_part_data::package::changes::{self, Changed};
use brick_part_data::package::index::{Build, Index, IndexPart, OutputFile, Previous};
use brick_part_data::sources::pins::read_pins;
use brick_part_data::tables::renames::{Rename, RenameKind};
use serde_json::json;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn output(sum: &str) -> OutputFile {
    OutputFile {
        file: format!("{sum}.file"),
        sha256: format!("{sum}-of-the-bytes"),
        content_sha256: sum.to_owned(),
    }
}

fn part(name: &str, shape: &str, connections: Option<&str>, grid: &str) -> IndexPart {
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        description: String::new(),
        category: String::new(),
        credits: None,
        shape: Some(output(shape)),
        connections: connections.map(output),
        grid: Some(output(grid)),
        missing: BTreeMap::new(),
    }
}

/// This release: 3001 unchanged, 3002 with a new grid, 3003 with connection points it lacked, and
/// 3005 new.
fn index() -> Index {
    Index {
        format_version: 1,
        version: "1.1.0".to_owned(),
        build: Build::of_this_program(),
        sources: read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap(),
        parts: vec![
            part("3001", "s1", Some("c1"), "g1"),
            part("3002", "s2", None, "g2-new"),
            part("3003", "s3", Some("c3"), "g3"),
            part("3005", "s5", None, "g5"),
        ],
    }
}

/// The release before: 4000, now a rename, and 4001, gone, besides the parts this one keeps.
fn previous() -> Previous {
    serde_json::from_value(json!({
        "format_version": 1, "version": "1.0.0", "sources": {},
        "parts": [
            { "name": "3001", "shape": { "content_sha256": "s1" }, "connections": { "content_sha256": "c1" },
              "grid": { "content_sha256": "g1" } },
            { "name": "3002", "shape": { "content_sha256": "s2" }, "grid": { "content_sha256": "g2" } },
            { "name": "3003", "shape": { "content_sha256": "s3" }, "grid": { "content_sha256": "g3" } },
            { "name": "4000", "shape": { "content_sha256": "s4" } },
            { "name": "4001", "shape": { "content_sha256": "s6" } },
        ]
    }))
    .unwrap()
}

fn rename(name: &str, to: &str) -> Rename {
    Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: to.to_owned(),
        position: [0.0, -8.0, 0.0],
        rotation: [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
        color: None,
    }
}

#[test]
fn lists_parts_added_removed_renamed_and_changed_since_the_release_before() {
    let renames = [rename("3001old", "3001"), rename("4000", "3001")];
    let dropped = [rename("4002", "4003")];
    let changes = changes::compare(Some(&previous()), &index(), &renames, &dropped);
    assert_eq!(changes.previous.as_deref(), Some("1.0.0"));
    assert_eq!(changes.added, ["3005"]);
    assert_eq!(changes.removed, ["4001"]);
    assert_eq!(changes.renamed, [rename("4000", "3001")]);
    assert_eq!(
        changes.changed,
        [
            Changed {
                name: "3002".to_owned(),
                outputs: vec!["grid".to_owned()]
            },
            Changed {
                name: "3003".to_owned(),
                outputs: vec!["connections".to_owned()]
            },
        ]
    );
    assert_eq!(changes.dropped_renames, dropped);
}

#[test]
fn the_first_release_lists_nothing() {
    let changes = changes::compare(None, &index(), &[rename("4000", "3001")], &[]);
    assert_eq!(changes, changes::Changes::default());
    let dir = tempfile::tempdir().unwrap();
    changes::write(&changes, dir.path()).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("changes.json")).unwrap()).unwrap();
    assert_eq!(
        written,
        json!({ "previous": null, "added": [], "removed": [], "renamed": [], "changed": [], "dropped_renames": [] })
    );
}

#[test]
fn reads_the_renames_the_tables_command_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let report = json!({ "left_out": [ { "name": "9999", "reason": "it places 2 files, not one" } ],
                         "dropped": [ rename("4002", "4003") ] });
    write_files(dir.path(), &[("tables.json", &report.to_string())]);
    assert_eq!(
        changes::read_dropped(&dir.path().join("tables.json")).unwrap(),
        [rename("4002", "4003")]
    );
    write_files(dir.path(), &[("tables.json", "{}")]);
    assert!(changes::read_dropped(&dir.path().join("tables.json")).is_err());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test changes
```

Expected: it does not compile: `package` has no `changes` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/package.rs
<<<<<<< find

use anyhow::{Context, Result, bail};

pub mod colors;
pub mod index;
pub mod version;
=======

use anyhow::{Context, Result, bail};

pub mod changes;
pub mod colors;
pub mod index;
pub mod version;
>>>>>>> replace
```

```rust path=src/package/changes.rs
//! The change list: what changed since the release before this one. Parts added, removed and
//! renamed (with any turn), parts whose shape, connection points or solid grid changed by content
//! checksum, and the carried renames dropped because the part they led to is gone (PKG-4, TBL-5).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::package::index::{Index, OutputFile, Previous};
use crate::tables::renames::Rename;

/// The change list, inside the output folder.
pub const CHANGES_FILE: &str = "changes.json";

/// What changed since the release before.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Changes {
    /// The version of the release before, none for the first release, which lists nothing.
    pub previous: Option<String>,
    /// Parts this release has and the one before did not, by name.
    pub added: Vec<String>,
    /// Parts the release before had that are gone, and not renamed, by name.
    pub removed: Vec<String>,
    /// Parts the release before had that are now renames: each with the part it leads to, and its
    /// position, rotation and color, as the renames table gives them.
    pub renamed: Vec<Rename>,
    /// Parts in both whose outputs changed, by name.
    pub changed: Vec<Changed>,
    /// Renames of the release before not carried forward, since the part each led to is gone.
    pub dropped_renames: Vec<Rename>,
}

/// A part whose outputs changed: gained, lost, or a different content checksum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Changed {
    /// Its name.
    pub name: String,
    /// Which outputs changed: `shape`, `connections` or `grid`.
    pub outputs: Vec<String>,
}

/// Compares this release's index with the one before it. A name the release before had that is
/// gone is a rename when the renames table holds it, and a removal otherwise. `dropped` is the
/// list of the release before's renames that the tables command dropped.
#[must_use]
pub fn compare(previous: Option<&Previous>, index: &Index, renames: &[Rename], dropped: &[Rename]) -> Changes {
    let Some(previous) = previous else {
        return Changes::default();
    };
    let content = |output: Option<&OutputFile>| output.map(|file| file.content_sha256.clone());
    let now: BTreeMap<&str, [Option<String>; 3]> = index
        .parts
        .iter()
        .map(|part| {
            let outputs = [&part.shape, &part.connections, &part.grid].map(|output| content(output.as_ref()));
            (part.name.as_str(), outputs)
        })
        .collect();
    let renames: BTreeMap<&str, &Rename> = renames.iter().map(|rename| (rename.name.as_str(), rename)).collect();
    let before: BTreeSet<&str> = previous.parts.iter().map(|part| part.name.as_str()).collect();
    let mut changes = Changes {
        previous: Some(previous.version.clone()),
        added: now
            .keys()
            .filter(|name| !before.contains(*name))
            .map(|name| (*name).to_owned())
            .collect(),
        dropped_renames: dropped.to_vec(),
        ..Changes::default()
    };
    for part in &previous.parts {
        let Some(outputs) = now.get(part.name.as_str()) else {
            match renames.get(part.name.as_str()) {
                Some(rename) => changes.renamed.push((*rename).clone()),
                None => changes.removed.push(part.name.clone()),
            }
            continue;
        };
        let was = [&part.shape, &part.connections, &part.grid];
        let differ: Vec<String> = ["shape", "connections", "grid"]
            .into_iter()
            .zip(was.into_iter().zip(outputs))
            .filter(|(_, (was, is))| *was != *is)
            .map(|(output, _)| output.to_owned())
            .collect();
        if !differ.is_empty() {
            changes.changed.push(Changed {
                name: part.name.clone(),
                outputs: differ,
            });
        }
    }
    changes.removed.sort();
    changes.renamed.sort_by(|a, b| a.name.cmp(&b.name));
    changes.changed.sort_by(|a, b| a.name.cmp(&b.name));
    changes
}

/// Reads the renames the tables command dropped, from the report it wrote.
///
/// # Errors
///
/// Fails when the file cannot be read or holds no list of dropped renames.
pub fn read_dropped(path: &Path) -> Result<Vec<Rename>> {
    #[derive(Deserialize)]
    struct Report {
        dropped: Vec<Rename>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let report: Report =
        serde_json::from_str(&text).with_context(|| format!("{} lists no dropped renames", path.display()))?;
    Ok(report.dropped)
}

/// Writes the change list as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(changes: &Changes, out: &Path) -> Result<()> {
    let path = out.join(CHANGES_FILE);
    let mut text = serde_json::to_string_pretty(changes)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test changes
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/changes.rs src/package.rs src/package/changes.rs
git commit -m "feat(package): list what changed since the release before"
```

Expected: one commit.

### Task 5: Write the credits, readme and license texts

**Implements:** LIC-2, LIC-3, LIC-4, PKG-2

**Test:** `cargo test --locked --test credits`

**Files:** `tests/credits.rs`, `src/package.rs`, `src/package/credits.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `package::index::{Index, FORMAT_VERSION}` from Task 3, `package::version::Version` from Task 2, `package::find` and `package::colors::CONFIG_FILE` from Task 1, `ldraw::library::Library`, `ldraw::file::Header` and `ldraw::resolve::{Credits, license_names}` from plan 2, `tables::renames::Rename` from plan 5, `sources::pins::Pins` from plan 1.
- Produces: `package::credits::{CREDITS_FILE, README_FILE, LICENSES_FOLDER, write_licenses, authors, write, credits, readme}`: `write_licenses(ldraw, shadow, out)` copies the license texts into `<out>/licenses/`; `authors(&Index, &Library, renames, ldraw) -> Result<Credits>`; `write(out, Version, &Pins, &Credits)` writes `<out>/CREDITS.md` and `<out>/README.md`; `credits(&Pins, &Credits) -> String` and `readme(Version) -> String` give their texts.

- [ ] **Step 1: Write the failing test**

```rust path=tests/credits.rs
//! LIC-2, LIC-3 and LIC-4: the credits name each source with its version, link and license and the
//! files each license covers, list every author of every LDraw file used, and carry the trademark
//! statement; the license texts come from the sources; the readme says what is where.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use brick_part_data::ldraw::library::Library;
use brick_part_data::package::credits;
use brick_part_data::package::index::{Build, Index, IndexPart};
use brick_part_data::package::version::Version;
use brick_part_data::sources::pins::{Pins, read_pins};
use brick_part_data::tables::renames::{Rename, RenameKind};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap()
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// A library with a redirect by Carol and the colors' file by LDraw.org, and a Shadow Library.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3001old.dat",
                "0 ~Moved to 3001\n0 Author: Carol\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
                 0 !LICENSE Licensed under CC BY 2.0 and CC BY 4.0 : see CAreadme.txt\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n",
            ),
            ("ldraw/parts/3001.dat", "0 Brick  2 x  4\n0 Author: Alice\n"),
            (
                "ldraw/LDConfig.ldr",
                "0 LDraw.org Configuration File\n0 Author: LDraw.org\n",
            ),
            ("ldraw/CAlicense4.txt", "Attribution 4.0 International\n"),
            ("ldraw/calicense.TXT", "Attribution 2.0\n"),
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
        ],
    );
}

fn index() -> Index {
    let part = |name: &str, credits: Option<BTreeMap<String, BTreeSet<String>>>| IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        description: String::new(),
        category: String::new(),
        credits,
        shape: None,
        connections: None,
        grid: None,
        missing: BTreeMap::new(),
    };
    Index {
        format_version: 1,
        version: "1.0.0".to_owned(),
        build: Build::of_this_program(),
        sources: pins(),
        parts: vec![
            part(
                "3001",
                Some(BTreeMap::from([("CC BY 4.0".to_owned(), names(&["Alice", "Bob"]))])),
            ),
            part(
                "3002",
                Some(BTreeMap::from([
                    ("CC BY 2.0".to_owned(), names(&["Bob"])),
                    ("CC BY 4.0".to_owned(), names(&["Bob"])),
                ])),
            ),
            part("3003", None),
        ],
    }
}

fn rename(name: &str) -> Rename {
    Rename {
        name: name.to_owned(),
        kind: RenameKind::Redirect,
        to: "3001".to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    }
}

#[test]
fn credits_every_author_of_the_shapes_the_rename_files_and_the_colors() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let ldraw = dir.path().join("ldraw");
    let library = Library::open(&ldraw).unwrap();
    let renames = [rename("3001old"), rename("gone")];
    let authors = credits::authors(&index(), &library, &renames, &ldraw).unwrap();
    assert_eq!(
        authors,
        BTreeMap::from([
            ("CC BY 2.0".to_owned(), names(&["Bob", "Carol"])),
            ("CC BY 4.0".to_owned(), names(&["Alice", "Bob", "Carol", "LDraw.org"])),
        ])
    );
}

#[test]
fn the_credits_name_each_source_its_license_what_it_covers_and_every_author() {
    let authors = BTreeMap::from([
        ("CC BY 2.0".to_owned(), names(&["Bob"])),
        ("CC BY 4.0".to_owned(), names(&["Alice", "Bob"])),
    ]);
    let text = credits::credits(&pins(), &authors);
    for expected in [
        "The LDraw Parts Library, https://library.ldraw.org, up to update 2026-11.",
        "These licenses cover `shapes/`, `grids/`, `colors.json`,",
        "https://github.com/RolandMelkert/LDCadShadowLibrary, commit 9b1131fb1991f8c0bfc072325e4e12f6271aba35 of",
        "under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
        "downloaded on 2026-12-15: the",
        "The data is sourced from Rebrickable",
        "LEGO is a trademark of the LEGO Group, which does not sponsor, authorize or endorse this data.",
        "### CC BY 2.0\n\n- Bob\n\n### CC BY 4.0\n\n- Alice\n- Bob\n",
    ] {
        assert!(text.contains(expected), "{expected}\n---\n{text}");
    }
}

#[test]
fn copies_the_license_texts_from_the_sources() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let out = dir.path().join("out");
    credits::write_licenses(&dir.path().join("ldraw"), &dir.path().join("shadow"), &out).unwrap();
    let read = |name: &str| fs::read_to_string(out.join("licenses").join(name)).unwrap();
    assert_eq!(read("CC-BY-4.0.txt"), "Attribution 4.0 International\n");
    assert_eq!(read("CC-BY-2.0.txt"), "Attribution 2.0\n");
    assert_eq!(read("CC-BY-SA-4.0.md"), "Attribution-ShareAlike 4.0 International\n");
    fs::remove_file(dir.path().join("shadow/LICENSE.md")).unwrap();
    let error = credits::write_licenses(&dir.path().join("ldraw"), &dir.path().join("shadow"), &out).unwrap_err();
    assert!(error.to_string().ends_with("has no LICENSE.md"), "{error}");
}

#[test]
fn the_readme_says_what_is_where_and_which_license_covers_it() {
    let dir = tempfile::tempdir().unwrap();
    credits::write(dir.path(), Version::parse("1.2.3").unwrap(), &pins(), &BTreeMap::new()).unwrap();
    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    for expected in [
        "# Part data 1.2.3\n",
        "This is format version 1. A reader refuses an index whose `format_version` it does\nnot know.",
        "- `shapes/<part>.glb`:",
        "- `connections/`: CC BY-SA 4.0",
        "- `catalog.json`: data sourced from Rebrickable",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(dir.path().join("CREDITS.md").is_file());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test credits
```

Expected: it does not compile: `package` has no `credits` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/package.rs
<<<<<<< find

pub mod changes;
pub mod colors;
pub mod index;
pub mod version;

=======

pub mod changes;
pub mod colors;
pub mod credits;
pub mod index;
pub mod version;

>>>>>>> replace
```

```rust path=src/package/credits.rs
//! The credits, the readme and the license texts of a release: each source with its version, link and
//! license, which license covers which file or folder, every author of every LDraw file used, and the
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::ldraw::file::Header;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::{Credits, license_names};
use crate::package::colors::CONFIG_FILE;
use crate::package::find;
use crate::package::index::{FORMAT_VERSION, Index};
use crate::package::version::Version;
use crate::sources::pins::Pins;
use crate::tables::renames::Rename;

/// The credits, inside the output folder.
pub const CREDITS_FILE: &str = "CREDITS.md";
/// The readme, inside the output folder.
pub const README_FILE: &str = "README.md";
/// The folder of license texts, inside the output folder.
pub const LICENSES_FOLDER: &str = "licenses";
/// The license texts the LDraw library holds, each with the name it is given in the licenses folder.
const LDRAW_LICENSES: [(&str, &str); 2] = [("CAlicense4.txt", "CC-BY-4.0.txt"), ("CAlicense.txt", "CC-BY-2.0.txt")];
/// The license text the Shadow Library holds, with the name it is given in the licenses folder.
const SHADOW_LICENSE: (&str, &str) = ("LICENSE.md", "CC-BY-SA-4.0.md");
/// The license the color table's file is credited under: it states none, and LIC-2 puts the LDraw
/// files' data under CC BY 4.0 unless a file says CC BY 2.0.
const CONFIG_LICENSE: &str = "CC BY 4.0";

/// Copies the license texts from the LDraw library's folder, `ldraw`, and the Shadow Library's,
/// `shadow`, into the licenses folder in `out`.
///
/// # Errors
///
/// Fails when a text is missing or cannot be copied.
pub fn write_licenses(ldraw: &Path, shadow: &Path, out: &Path) -> Result<()> {
    let folder = out.join(LICENSES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let texts = LDRAW_LICENSES.iter().map(|(from, to)| (ldraw, *from, *to)).chain([(
        shadow,
        SHADOW_LICENSE.0,
        SHADOW_LICENSE.1,
    )]);
    for (dir, from, to) in texts {
        let from = find(dir, from)?;
        fs::copy(&from, folder.join(to)).with_context(|| format!("copying {}", from.display()))?;
    }
    Ok(())
}

/// The authors of every LDraw file used, under each license their files carry: the files each part's
/// shape reaches, as the index gives them, each rename file still in the library, and the file that
/// defines the colors, in the LDraw library's folder `ldraw`.
///
/// # Errors
///
/// Fails when a rename file or the colors' file cannot be read.
pub fn authors(index: &Index, library: &Library, renames: &[Rename], ldraw: &Path) -> Result<Credits> {
    let mut authors = Credits::new();
    for credits in index.parts.iter().filter_map(|part| part.credits.as_ref()) {
        for (license, names) in credits {
            authors
                .entry(license.clone())
                .or_default()
                .extend(names.iter().cloned());
        }
    }
    for rename in renames {
        let key = format!("{}.dat", rename.name);
        if !library.contains(&key) {
            continue;
        }
        let header = Header::read(&library.text(&key)?);
        if !header.author.is_empty() {
            for license in license_names(&header.license) {
                authors.entry(license).or_default().insert(header.author.clone());
            }
        }
    }
    let path = find(ldraw, CONFIG_FILE)?;
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let header = Header::read(&String::from_utf8_lossy(&bytes));
    if !header.author.is_empty() {
        authors
            .entry(CONFIG_LICENSE.to_owned())
            .or_default()
            .insert(header.author);
    }
    Ok(authors)
}

/// Writes the credits and the readme into `out`.
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn write(out: &Path, version: Version, pins: &Pins, authors: &Credits) -> Result<()> {
    for (name, text) in [(CREDITS_FILE, credits(pins, authors)), (README_FILE, readme(version))] {
        let path = out.join(name);
        fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// The credits: each source with its version, link and license, which license covers which file or
/// folder, the trademark statement, and every author by license (LIC-3, LIC-4).
#[must_use]
pub fn credits(pins: &Pins, authors: &Credits) -> String {
    let mut text = String::from("# Credits\n\n");
    text.push_str(
        "This data was converted from the sources below by brick-part-data, \
         https://github.com/dabay6/brick-part-data.\n\n## Sources and licenses\n\n",
    );
    let _ = writeln!(
        text,
        "- The LDraw Parts Library, https://library.ldraw.org, up to update {}. Each file is under CC BY \
         4.0, CC BY 2.0, or both, as its header says (`licenses/CC-BY-4.0.txt`, \
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `changes.json` and `index.json`. Each part's authors and licenses are in \
         `index.json` and in its shape's copyright field.",
        pins.ldraw.version
    );
    let _ = writeln!(
        text,
        "- The LDCad Shadow Library, https://github.com/RolandMelkert/LDCadShadowLibrary, commit {} of \
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/` only.",
        pins.shadow.commit, pins.shadow.date
    );
    let _ = writeln!(
        text,
        "- Rebrickable's downloadable data, https://rebrickable.com/downloads/, downloaded on {}: the \
         part and color numbers and their mappings in `catalog.json`. The data is sourced from \
         Rebrickable, under its terms, https://rebrickable.com/terms/.",
        pins.rebrickable.version
    );
    text.push_str(
        "\n## Trademarks\n\nLEGO is a trademark of the LEGO Group, which does not sponsor, authorize or \
         endorse this data.\n\n## Authors of the LDraw files\n\nThe authors of every LDraw file used, as \
         the files' headers name them, under each license their files carry.\n",
    );
    for (license, names) in authors {
        let _ = writeln!(text, "\n### {license}\n");
        for name in names {
            let _ = writeln!(text, "- {name}");
        }
    }
    text
}

/// The readme: what is where in the release, which license covers each file and folder, and how a
/// reader treats the format version (PKG-2).
#[must_use]
pub fn readme(version: Version) -> String {
    format!(
        "# Part data {version}

Brick part shapes, connection points and solid grids, converted from openly licensed part libraries
by brick-part-data, https://github.com/dabay6/brick-part-data. Lengths are in LDraw units (LDU): 1
LDU is 0.4 mm. Every part's files are named by its LDraw file name without `.dat`, in lower case.

This is format version {FORMAT_VERSION}. A reader refuses an index whose `format_version` it does
not know.

## What is where

- `index.json`: the format version, what the build came from, and every part with its description,
  its authors and licenses, each of its files with their checksums, and why it lacks any.
- `shapes/<part>.glb`: each part's shape, a GLB that uses `EXT_meshopt_compression` and
  `KHR_mesh_quantization`.
- `connections/<part>.json`: each part's connection points, in the part's coordinates.
- `grids/<part>.grid`: each part's solid grid of 1 LDU cubes: the center of its first cube as three
  little-endian 32-bit integers, its size in cubes as three little-endian 32-bit unsigned integers,
  then one bit a cube, from the lowest bit of each byte, x fastest, then y, then z.
- `colors.json`: every LDraw color by number, with its color, edge color, alpha and finish.
- `catalog.json`: Rebrickable's part and color numbers, each with the part or LDraw color it is.
- `renames.json`: old LDraw names, each with the part it leads to and how that part is placed.
- `changes.json`: what changed since the release before.
- `CREDITS.md`: the sources, their licenses, and every author.
- `licenses/`: the license texts.

## Licenses

- `shapes/`, `grids/`, `colors.json`, `renames.json`, `changes.json` and `index.json`: CC BY 4.0, or
  CC BY 2.0, or both, as the LDraw files they come from are; `index.json` gives each part's.
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is.
- `catalog.json`: data sourced from Rebrickable, under its terms.
"
    )
}
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
autotests
ccal
checksummed
clippy
=======
autotests
calicense
ccal
checksummed
clippy
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test credits
```

Expected: 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/credits.rs src/package.rs src/package/credits.rs .cspell/brick-part-data.txt
git commit -m "feat(package): write the credits, readme and license texts"
```

Expected: one commit.

### Task 6: Pack a build into a checksummed release archive

**Implements:** PKG-1, PKG-2, REP-2, RUN-1

**Test:** `cargo test --locked --test package`

**Files:** `tests/package.rs`, `src/package.rs`, `src/package/archive.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: everything Tasks 1 to 5 produce; the folders and files of plans 2 to 5 (`SHAPES_FOLDER`, `CONNECTIONS_FOLDER`, `GRIDS_FOLDER`, `CATALOG_FILE`, `RENAMES_FILE`, `REPORT_FILE`, `renames::read`); `sources::pins::{read_pins, sha256_file}` from plan 1.
- Produces: `package::archive::{SUMS_FILE, CONTENTS, Archive, file_name, folder, write}`: `write(build, Version, out) -> Result<Archive>` writes `<out>/part-data-<version>.zip` and `<out>/SHA256SUMS`; and the `package` command: `package --build <folder> --ldraw <dir> --shadow <dir> --pins <file> --version <MAJOR.MINOR.PATCH> [--previous <index.json>] --out <dir>`.

- [ ] **Step 1: Write the failing test**

```rust path=tests/package.rs
//! PKG-1, PKG-2, PKG-4, RUN-1 and REP-2 from the command line: the package command writes a build's
//! index, color table, change list, credits, readme and license texts, packs them with every part's
//! files into one archive beside its `SHA256SUMS`, and gives the same content checksums whatever the
//! thread count.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::sources::pins::sha256_file;
use serde_json::{Value, json};

#[expect(
    dead_code,
    reason = "these tests write folders of files and gzip files, never a zip archive"
)]
mod common;
use common::{write_files, write_gz};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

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

fn part(description: &str, author: &str, license: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: {author}\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
         0 !LICENSE Licensed under {license} : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// Every source a build reads, in `dir`: an LDraw library of two bricks and a redirect, with its
/// colors and license texts; a Shadow Library that gives one brick a stud; Rebrickable's files; and
/// the repository's pins.
fn sources(dir: &Path) {
    write_files(
        dir,
        &[
            (
                "ldraw/parts/3003.dat",
                &part(
                    "Brick  2 x  2",
                    "Alice",
                    "CC BY 4.0",
                    &format!("1 16 0 0 0 {IDENTITY} box.dat\n"),
                ),
            ),
            (
                "ldraw/parts/3004.dat",
                &part(
                    "Brick  1 x  2",
                    "Bob",
                    "CC BY 2.0",
                    &cuboid([-20, 0, -10], [20, 24, 10]),
                ),
            ),
            (
                "ldraw/parts/3003old.dat",
                &part(
                    "~Moved to 3003",
                    "Carol",
                    "CC BY 4.0",
                    &format!("1 16 0 0 0 {IDENTITY} 3003.dat\n"),
                ),
            ),
            (
                "ldraw/p/box.dat",
                &part("Box", "Dave", "CC BY 4.0", &cuboid([-20, 0, -20], [20, 24, 20])),
            ),
            (
                "ldraw/LDConfig.ldr",
                "0 LDraw.org Configuration File\n0 Author: LDraw.org\n\
                 0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n",
            ),
            ("ldraw/CAlicense.txt", "Attribution 2.0\n"),
            ("ldraw/CAlicense4.txt", "Attribution 4.0 International\n"),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
            ("shadow/LICENSE.md", "Attribution-ShareAlike 4.0 International\n"),
        ],
    );
    let rebrickable = dir.join("rebrickable");
    write_gz(&rebrickable.join("parts.csv.gz"), "part_num,name\n3003,Brick 2 x 2\n");
    write_gz(&rebrickable.join("colors.csv.gz"), "id,name\n4,Red\n");
    write_gz(
        &rebrickable.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id\n3003,LD,3003old,True\n",
    );
    write_gz(
        &rebrickable.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,is_export_id\n4,LD,4,True\n",
    );
    write_gz(
        &rebrickable.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n",
    );
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"),
        dir.join("pins.json"),
    )
    .unwrap();
}

fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

/// Runs the shapes, connections, grids and tables commands into `out`, on `threads` threads.
fn build(dir: &Path, out: &str, threads: &str) {
    let steps: [&[&str]; 4] = [
        &["shapes", "--ldraw", "ldraw", "--out", out],
        &[
            "connections",
            "--ldraw",
            "ldraw",
            "--shadow",
            "shadow",
            "--pins",
            "pins.json",
            "--out",
            out,
        ],
        &["grids", "--ldraw", "ldraw", "--out", out],
        &[
            "tables",
            "--ldraw",
            "ldraw",
            "--rebrickable",
            "rebrickable",
            "--shapes",
            &format!("{out}/shapes.json"),
            "--out",
            out,
        ],
    ];
    for args in steps {
        let output = command(dir, threads, args);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}

fn package(dir: &Path, out: &str, version: &str, extra: &[&str]) -> Output {
    let args = [
        "package",
        "--build",
        out,
        "--ldraw",
        "ldraw",
        "--shadow",
        "shadow",
        "--pins",
        "pins.json",
        "--version",
        version,
        "--out",
        &format!("{out}-release"),
    ];
    command(dir, "4", &[&args[..], extra].concat())
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn packs_a_build_into_one_archive_beside_its_checksum() {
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
    let expected: BTreeSet<String> = [
        "README.md",
        "CREDITS.md",
        "index.json",
        "colors.json",
        "catalog.json",
        "renames.json",
        "changes.json",
        "licenses/CC-BY-2.0.txt",
        "licenses/CC-BY-4.0.txt",
        "licenses/CC-BY-SA-4.0.md",
        "shapes/3003.glb",
        "shapes/3004.glb",
        "connections/3003.json",
        "grids/3003.grid",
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
        index["parts"][1]["missing"],
        json!({ "connections": "the Shadow Library gives it no connection points" })
    );
    let colors = json(&dir.path().join("out/colors.json"));
    assert_eq!(colors["colors"][0]["name"], "Red");
    let credits = fs::read_to_string(dir.path().join("out/CREDITS.md")).unwrap();
    assert!(credits.contains("### CC BY 2.0\n\n- Bob\n\n### CC BY 4.0\n\n- Alice\n- Carol\n- Dave\n- LDraw.org\n"));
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
        &[
            (
                "ldraw/parts/3004.dat",
                &part(
                    "Brick  1 x  2",
                    "Bob",
                    "CC BY 2.0",
                    &cuboid([-20, 0, -10], [20, 32, 10]),
                ),
            ),
            (
                "ldraw/parts/3005.dat",
                &part(
                    "Brick  1 x  1",
                    "Bob",
                    "CC BY 4.0",
                    &cuboid([-10, 0, -10], [10, 24, 10]),
                ),
            ),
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

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let checksums = |out: &str, threads: &str| {
        build(dir.path(), out, threads);
        assert!(package(dir.path(), out, "1.0.0", &[]).status.success());
        json(&dir.path().join(out).join("index.json"))["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| {
                let sum = |output: &str| part[output]["content_sha256"].clone();
                (part["name"].clone(), sum("shape"), sum("connections"), sum("grid"))
            })
            .collect::<Vec<_>>()
    };
    let one = checksums("one", "1");
    assert_eq!(one, checksums("eight", "8"));
    assert!(one[0].1.is_string() && one[0].2.is_string() && one[0].3.is_string());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test package
```

Expected: 3 failed: the program has no `package` command.

- [ ] **Step 3: Write the code**

```rust edit path=src/package.rs
<<<<<<< find

use anyhow::{Context, Result, bail};

pub mod changes;
pub mod colors;
pub mod credits;
=======

use anyhow::{Context, Result, bail};

pub mod archive;
pub mod changes;
pub mod colors;
pub mod credits;
>>>>>>> replace
```

```rust path=src/package/archive.rs
//! The release archive: one zip file holding the release's folder, and the `SHA256SUMS` file that
//! lists its checksum (PKG-1, PKG-2).

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::grids::convert::GRIDS_FOLDER;
use crate::package::changes::CHANGES_FILE;
use crate::package::colors::COLORS_FILE;
use crate::package::credits::{CREDITS_FILE, LICENSES_FOLDER, README_FILE};
use crate::package::index::INDEX_FILE;
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::sources::pins::sha256_file;
use crate::tables::catalog::CATALOG_FILE;
use crate::tables::renames::RENAMES_FILE;

/// The file that lists the archive's SHA-256, as `sha256sum --check` reads it.
pub const SUMS_FILE: &str = "SHA256SUMS";
/// What the archive holds, from the output folder, in this order: each file, and each folder whole.
pub const CONTENTS: [&str; 11] = [
    README_FILE,
    CREDITS_FILE,
    INDEX_FILE,
    COLORS_FILE,
    CATALOG_FILE,
    RENAMES_FILE,
    CHANGES_FILE,
    LICENSES_FOLDER,
    SHAPES_FOLDER,
    CONNECTIONS_FOLDER,
    GRIDS_FOLDER,
];

/// The archive's file name for a release, such as `part-data-1.0.0.zip`.
#[must_use]
pub fn file_name(version: Version) -> String {
    format!("{}.zip", folder(version))
}

/// The folder the archive unpacks into, such as `part-data-1.0.0`.
#[must_use]
pub fn folder(version: Version) -> String {
    format!("part-data-{version}")
}

/// A written archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    /// Where it was written.
    pub path: PathBuf,
    /// Its SHA-256.
    pub sha256: String,
    /// How many files it holds.
    pub files: usize,
}

/// Writes the archive of release `version` into `out`, holding [`CONTENTS`] from `build` under the
/// release's folder, compressed with deflate, every file dated 1980-01-01 so no time of writing is
/// kept; then writes `SHA256SUMS` beside it.
///
/// # Errors
///
/// Fails when an entry of [`CONTENTS`] is missing from `build`, or a file cannot be read or written.
pub fn write(build: &Path, version: Version, out: &Path) -> Result<Archive> {
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    let path = out.join(file_name(version));
    let file = File::create(&path).with_context(|| format!("creating {}", path.display()))?;
    let mut writer = ZipWriter::new(BufWriter::new(file));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    let mut files = Vec::new();
    for entry in CONTENTS {
        let from = build.join(entry);
        if from.is_dir() {
            walk(&from, entry, &mut files)?;
        } else if from.is_file() {
            files.push((from, entry.to_owned()));
        } else {
            bail!("{} has no {entry}", build.display());
        }
    }
    let top = folder(version);
    for (from, name) in &files {
        writer
            .start_file(format!("{top}/{name}"), options)
            .with_context(|| format!("adding {name} to {}", path.display()))?;
        let mut reader = File::open(from).with_context(|| format!("reading {}", from.display()))?;
        io::copy(&mut reader, &mut writer).with_context(|| format!("adding {name} to {}", path.display()))?;
    }
    writer
        .finish()
        .and_then(|buffered| buffered.into_inner().map_err(|error| error.into_error().into()))
        .with_context(|| format!("writing {}", path.display()))?;
    let sha256 = sha256_file(&path)?;
    let sums = out.join(SUMS_FILE);
    fs::write(&sums, format!("{sha256}  {}\n", file_name(version)))
        .with_context(|| format!("writing {}", sums.display()))?;
    Ok(Archive {
        path,
        sha256,
        files: files.len(),
    })
}

/// Every file under `dir`, sorted, each with its name inside the archive's folder, `prefix/...`.
fn walk(dir: &Path, prefix: &str, files: &mut Vec<(PathBuf, String)>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<io::Result<_>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &name, files)?;
        } else {
            files.push((entry.path(), name));
        }
    }
    Ok(())
}
```

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::ldraw::library::Library;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs};
=======
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::version::{self, Version};
use brick_part_data::package::{archive as release, changes, colors, credits, index};
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs};
>>>>>>> replace
<<<<<<< find
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the tables into.
        #[arg(long)]
        out: PathBuf,
    },
=======
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the tables into.
        #[arg(long)]
        out: PathBuf,
    },
    /// Package a build as a release: write its index, color table, change list, credits, readme and
    /// license texts into the build's folder, then the archive and its `SHA256SUMS`.
    Package {
        /// The folder the shapes, connections, grids and tables commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The pins file of the sources the build read.
        #[arg(long)]
        pins: PathBuf,
        /// The release version, MAJOR.MINOR.PATCH.
        #[arg(long)]
        version: String,
        /// The index of the release before this one; none for the first release.
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the archive and its `SHA256SUMS` into.
        #[arg(long)]
        out: PathBuf,
    },
>>>>>>> replace
<<<<<<< find
            previous,
            out,
        } => tables(&ldraw, &rebrickable, &shapes, previous.as_deref(), &out),
    }
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
=======
            previous,
            out,
        } => tables(&ldraw, &rebrickable, &shapes, previous.as_deref(), &out),
        Command::Package {
            build,
            ldraw,
            shadow,
            pins,
            version,
            previous,
            out,
        } => package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out),
    }
}

fn package(
    build: &Path,
    ldraw: &Path,
    shadow: &Path,
    pins_file: &Path,
    version: &str,
    previous: Option<&Path>,
    out: &Path,
) -> Result<()> {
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
    let index = index::build(build, version, &pins)?;
    let renames = renames::read(&build.join(renames::RENAMES_FILE))?;
    let dropped = changes::read_dropped(&build.join(renames::REPORT_FILE))?;
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped);
    let authors = credits::authors(&index, &Library::open(ldraw)?, &renames, ldraw)?;
    index::write(&index, build)?;
    colors::write(&colors::read(ldraw)?, build)?;
    changes::write(&changes, build)?;
    credits::write_licenses(ldraw, shadow, build)?;
    credits::write(build, version, &pins, &authors)?;
    let archive = release::write(build, version, out)?;
    match &changes.previous {
        Some(before) => println!(
            "{} parts; since {before}: {} added, {} removed, {} renamed, {} changed, {} renames dropped",
            index.parts.len(),
            changes.added.len(),
            changes.removed.len(),
            changes.renamed.len(),
            changes.changed.len(),
            changes.dropped_renames.len()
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
>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
The converter is being built. So far it keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
solid grid for telling when parts overlap, and writes the tables that lead renamed parts and
Rebrickable's part and color numbers to them. From an unpacked LDraw library, all parts, or one:

```sh
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder>
=======
The converter is being built. So far it keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from, gathers their connection points from the LDCad Shadow Library, fills each shape into a
solid grid for telling when parts overlap, writes the tables that lead renamed parts and
Rebrickable's part and color numbers to them, and packages it all as a release. From an unpacked
LDraw library, all parts, or one:

```sh
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder>
>>>>>>> replace
<<<<<<< find
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason.

The converted data will be published as versioned downloads, each with the licenses and credits
of the libraries it was built from.
=======
color. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason.

From the folder those four commands wrote into, the unpacked LDraw library and Shadow Library, the
pins file, and the release's version:

```sh
cargo run --release -- package --build <folder> --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --version 1.0.0 --out <release>
```

It writes the index, the color table, the change list, the credits, a readme and the license texts
into `<folder>`, then packs them with every part's files into `<release>/part-data-1.0.0.zip`, beside
a `SHA256SUMS` that lists its checksum. The index gives every part's files with their checksums, its
authors and licenses, and why it lacks any output; it also records the converter's commit, the Rust
toolchain and the pins it was built from. The version is `MAJOR.MINOR.PATCH`: MAJOR is the index's
format version, MINOR goes up when the sources change, and PATCH when only the converter does. Given
the previous release's index with `--previous`, the command checks the version follows it and lists
the parts added, removed, renamed and changed since; the first release is `1.0.0`.
>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test package
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/package.rs src/package.rs src/package/archive.rs src/main.rs README.md
git commit -m "feat(package): pack a build into a checksummed release archive"
```

Expected: one commit.

### Task 7: Package the pinned sources' build

**Implements:** OUT-1, OUT-1a, OUT-2, OUT-6, PKG-1, PKG-2, PKG-4, LIC-3, REP-2

**Check:** On the pinned sources release, the four commands build every part and the `package` command packs it as 1.0.0. It exits 0 and prints `7821 parts; the first release`, then the archive's path, `22003 files` and its SHA-256, and `sha256sum -c` and `unzip -t` pass. The owner opens `index.json` in the unpacked folder: `format_version` is 1, `build.commit` is the branch's commit with `dirty` false, `build.toolchain` starts `rustc 1.100.1`, and `sources` is `sources/pins.json`. Part `3001` has a shape, connection points and a grid, each with both checksums, and credits under CC BY 4.0; `34993c01` lacks only its grid, as too big. `colors.json` holds 322 colors: 16, LDraw's main color, is `#FFFF80`, 47 `Trans_Clear` with alpha 128, 334 `Chrome_Gold` with finish `chrome`. `CREDITS.md` names the three sources, says CC BY-SA 4.0 covers `connections/` only, carries the trademark statement, and lists 194 authors under CC BY 4.0 and 105 under CC BY 2.0, `LDraw.org` among them. `changes.json` lists nothing. Packaging the same build again as 1.0.1 with `--previous` on a copy of that index prints `since 1.0.0: 0 added, 0 removed, 0 renamed, 0 changed, 0 renames dropped`, and as 1.1.0 is refused. A second build on one thread gives an index whose content checksums are the same (REP-2 on the real library). The run's wall time and peak memory are noted for plan 8. The commands, from the repository root, with `$D` an empty folder outside the repository:

```sh
cargo build --release --locked
B=./target/release/brick-part-data
gh release download sources-2026-12-15-1 --pattern complete.zip --pattern shadow-library.zip --pattern '*.csv.gz' --dir "$D"
$B sources unpack --archive "$D/complete.zip" --dest "$D/library"
$B sources unpack --archive "$D/shadow-library.zip" --dest "$D/shadow"
SHADOW=$(echo "$D"/shadow/LDCadShadowLibrary-*)
build() {
  $B shapes --ldraw "$D/library/ldraw" --out "$1"
  $B connections --ldraw "$D/library/ldraw" --shadow "$SHADOW" --pins sources/pins.json --out "$1"
  $B grids --ldraw "$D/library/ldraw" --out "$1"
  $B tables --ldraw "$D/library/ldraw" --rebrickable "$D" --shapes "$1/shapes.json" --out "$1"
}
package() {
  $B package --build "$1" --ldraw "$D/library/ldraw" --shadow "$SHADOW" --pins sources/pins.json "${@:2}"
}
build "$D/out"
/usr/bin/time -v $B package --build "$D/out" --ldraw "$D/library/ldraw" --shadow "$SHADOW" --pins sources/pins.json \
  --version 1.0.0 --out "$D/release"
(cd "$D/release" && sha256sum -c SHA256SUMS) && unzip -tq "$D/release/part-data-1.0.0.zip"
unzip -q "$D/release/part-data-1.0.0.zip" -d "$D/unpacked"
cp "$D/out/index.json" "$D/previous.json"
package "$D/out" --version 1.1.0 --previous "$D/previous.json" --out "$D/next"
package "$D/out" --version 1.0.1 --previous "$D/previous.json" --out "$D/next"
RAYON_NUM_THREADS=1 build "$D/one"
package "$D/one" --version 1.0.0 --out "$D/one-release"
diff <(jq -c '.parts[] | [.name, .shape.content_sha256, .connections.content_sha256, .grid.content_sha256]' "$D/out/index.json") \
  <(jq -c '.parts[] | [.name, .shape.content_sha256, .connections.content_sha256, .grid.content_sha256]' "$D/one/index.json")
```

Expected: `7821 parts; the first release` and `22003 files`; `part-data-1.0.0.zip: OK` and `No errors detected`; the 1.1.0 run fails with `after 1.0.0, whose sources this build keeps, the version must be 1.0.1`; the 1.0.1 run prints `7821 parts; since 1.0.0: 0 added, 0 removed, 0 renamed, 0 changed, 0 renames dropped`; `diff` prints nothing.
