# Part-data converter, plan 10 of 10: building and drafting a release on GitHub: implementation plan

**Goal:** Build a data release on GitHub when the owner starts it with a version, and make it a draft holding the archive, `SHA256SUMS`, the run report and the review page, which lists those files, for the owner to look over and publish by hand.

**Architecture:** A new workflow, `.github/workflows/build.yml`, with two jobs. `build` only reads: it checks the version, fetches the sources release the pins name and the latest published data release, bundles the viewer, builds the converter and runs the `build` command that plans 1 to 9 made, which already checks the version against PKG-3 and the release before; it hands the four files on as an artifact. `release`, the one job that can write, checks the archive against its checksum, refuses while a draft data release waits or the release before has changed, and makes the draft. The review page gains the list of the files the draft must hold, read from the `SHA256SUMS` beside it.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** RUN-4, RUN-5, RUN-6, RUN-7

Plan 10 of 10 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 reference checks, 8 the overlap check on set models, the coverage, the index's check results and the run report, 9 the review page, 10 publishing. This plan carries RUN-4, RUN-5, RUN-6 for the data release, and RUN-7, as plan 9 set out. The sources workflow's half of RUN-6 and its input rules came with plan 1. The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no crate and no Node tool.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`, `npm run viewer:types` and `npm run viewer:test`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- Every workflow grants nothing by default, each job names its permissions, every action is pinned to a full commit with its version beside it, and no command has a workflow value pasted into it (`tests/workflows.rs`).
- American spelling in everything written.
- RUN-4: a build is started by hand on a GitHub Actions workflow, with the release version as its only input, passed to every step as an environment variable and matching `MAJOR.MINOR.PATCH` in digits. It refuses a version that already has a release, one that breaks PKG-3 against the index of the latest published data release (tagged `v…`; sources releases are never compared), and any build while a draft data release exists. With no data release yet, the version is `<format version>.0.0`. At most one build runs at a time; one more may wait, and starting a third replaces the waiting one.
- RUN-5: the draft release is made only once every asset is built and checked, holding the archive, `SHA256SUMS`, the run report and the review page; the review page lists the assets the draft must hold. Only the owner publishes the draft, by hand; a draft can be deleted instead. A published release is never edited. Where GitHub offers immutable releases, the repository turns them on.
- RUN-6: only the jobs that make a release, delete an unmerged sources release, or open the pins pull request may write to the repository.
- RUN-7: the build runs on a standard GitHub-hosted Linux runner for public repositories (4 processors and 16 GB of memory), fits its memory with a margin, and the peak is measured there.
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed. Rebrickable's name is never a name of a release or a file in one (LIC-3).

## Decisions

- **The draft check is in the job that makes the draft.** GitHub lists a draft release only to a token that can write, and the build job only reads (RUN-6), so it cannot see one. The `release` job, which can, refuses while any draft tagged `v…` exists, before it makes anything. A build started while a draft waits therefore runs to the end and is then refused, making nothing; the owner publishes or deletes the draft and starts it again. Giving the build job write access, to refuse sooner, would break RUN-6. Session's call.
- **The release before is the one GitHub marks latest,** read from `gh release list` as the published, non-pre-release release marked `isLatest`. Sources releases are pre-releases, so GitHub never marks one latest. A latest release whose tag is not `v` and a version refuses the build. The `release` job reads it again and refuses when it is no longer the one the build compared against, as when the owner published a draft during the build: the change list and the carried renames would be against the wrong release. Session's call.
- **The published-release check is made twice:** in the build job, from the published releases it can see, so a version already published is refused before the long build; and in the `release` job, from every release, drafts included. Session's call.
- **The release before is checked and unpacked as the converter unpacks a source:** its archive and `SHA256SUMS` are downloaded, `sha256sum --check` checks one against the other, and `sources unpack` unpacks it with the same refusals and limits (SRC-6). `build --previous` takes the folder it unpacks into, `part-data-<version>`. Session's call.
- **The artifact between the jobs is the `--out` folder,** which holds exactly the four files (`tests/build.rs` checks it). The `release` job checks the archive against `SHA256SUMS` again before attaching anything, and attaches the four files by name. A build that fails still uploads what it wrote, so the owner can read its run report, but the `release` job runs only after a build that passed. Session's call.
- **The draft is tagged `v<version>`, titled `Part data <version>`, and targets the commit the build ran on,** the commit the index records (OUT-1a); GitHub makes the tag when the owner publishes. Its notes say how to check the archive and where the change list and run report are. Session's call.
- **The review page lists the assets from `SHA256SUMS`,** which names the archive with its SHA-256, then `SHA256SUMS`, `run-report.json` and `review.html`. The archive's checksum on the page lets the owner match the draft's archive, whose SHA-256 GitHub shows beside each asset, to the one the page was made with. `review::write` reads it from `--out`, where `package` wrote it, so the `build` command does not change. Session's call.
- **Immutable releases are a repository setting,** which no file in the repository can turn on: CONTRIBUTING.md says the setting is on and why, and Task 3 is the owner turning it on. GitHub lets an immutable release be deleted and never reuses its tag, which the sources workflow's removal of an unmerged sources release relies on (SRC-3). Session's call.
- **The build job has 180 minutes.** Plan 9's run on 16 threads took 84 s with a peak of 2.6 GB; the runner has 4 processors, so the build should take minutes, and compiling the converter about as long. The limit stops a hung run from holding the one build slot for GitHub's default of 6 hours. Session's call.
- During planning, the plan's blocks were not run on GitHub: a hand-started workflow can be started only once it is on the default branch. The workflow's first run, for 1.0.0, is the live check of RUN-4, RUN-5 and RUN-7 (Task 3).

## Review focus

- **The workflow on GitHub.** No test runs it: `tests/workflows.rs` checks its shape (its one input, its queue, its runner, its writer, the draft made with the four files), not its commands. Its first run, once the stack is on the default branch, is Task 3. The likeliest failures there are a `gh` or `jq` command written wrong, and the runner's disk or memory.
- **Peak memory on the runner (RUN-7).** Measured only by that first run's run report, against the runner's 16 GB.
- **The drafts a read-only token cannot see.** The decision above rests on GitHub hiding drafts from a token without write access; if it does not, the build job's own check sees nothing more, and the `release` job's check still holds.
- **The sources workflow with immutable releases on.** `gh release create` with assets makes a draft, uploads them and then publishes, which immutable releases allow; the next sources update shows whether it does.
- **Text from the version input.** It reaches commands only through `VERSION`, and is checked against `^[0-9]+\.[0-9]+\.[0-9]+$` before any use; `tests/workflows.rs` checks that no `run` holds `${{`.

### Task 1: The review page lists the files the draft release must hold

**Implements:** RUN-5

**Test:** `cargo test --locked --test review && npm run viewer:types`

**Files:** `tests/review.rs`, `src/checks/review.rs`, `review/types/asset.type.ts`, `review/types/data.type.ts`, `review/viewer.ts`, `README.md`

**Interfaces:**
- Consumes: `SHA256SUMS` in `--out`, as `package::archive::write` writes it (plan 6): one line, `<sha256>  part-data-<version>.zip`; `checks::report::REPORT_FILE` (plan 8); `checks::review::REVIEW_FILE` (plan 9).
- Produces: the page's JSON gains `assets`, each `{ name, sha256 }`, `sha256` null for a file `SHA256SUMS` does not list; `review::write` fails when `SHA256SUMS` in `out` cannot be read or a line of it is not a checksum and a name. The viewer lists the assets above the parts. Task 2's workflow attaches exactly those files.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/review.rs
<<<<<<< find
//! CHK-9: the review page is one HTML file holding each sampled part's shape, connection points and
//! grid, the color table and the viewer, with all text from the sources escaped.
=======
//! CHK-9 and RUN-5: the review page is one HTML file holding each sampled part's shape, connection
//! points and grid, the color table, the files the draft release must hold, and the viewer, with all
//! text from the sources escaped.
>>>>>>> replace
<<<<<<< find
            ("grids/3001.grid", "cubes"),
        ],
=======
            ("grids/3001.grid", "cubes"),
            ("SHA256SUMS", "5e1f  part-data-1.0.0.zip\n"),
        ],
>>>>>>> replace
<<<<<<< find
    let data = data(&page);
    assert_eq!(data["version"], "1.0.0");
=======
    let data = data(&page);
    assert_eq!(data["version"], "1.0.0");
    assert_eq!(
        data["assets"],
        json!([
            { "name": "part-data-1.0.0.zip", "sha256": "5e1f" },
            { "name": "SHA256SUMS", "sha256": null },
            { "name": "run-report.json", "sha256": null },
            { "name": "review.html", "sha256": null },
        ])
    );
>>>>>>> replace
<<<<<<< find
#[test]
fn refuses_a_viewer_that_could_end_its_script_early() {
=======
#[test]
fn refuses_a_sums_file_that_is_not_checksums_and_names() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    write_files(dir.path(), &[("SHA256SUMS", "nonsense\n")]);
    let error = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], "", dir.path()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "SHA256SUMS holds a line that is not a checksum and a name: nonsense"
    );
}

#[test]
fn refuses_a_viewer_that_could_end_its_script_early() {
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

Run: `cargo test --locked --test review`
Expected: FAIL: `writes_each_sampled_part_with_its_files_and_the_colors` (`data["assets"]` is null) and `refuses_a_sums_file_that_is_not_checksums_and_names` (the page is written).

- [ ] **Step 3: Write the code**

```rust edit path=src/checks/review.rs
<<<<<<< find
//! inside its JSON, with every character that could end the script escaped, and the viewer writes it
//! into the page as text, never as HTML.
=======
//! inside its JSON, with every character that could end the script escaped, and the viewer writes it
//! into the page as text, never as HTML. The page also lists the files the draft release must hold
//! (RUN-5), so the owner can check the draft against it before publishing.
>>>>>>> replace
<<<<<<< find
use crate::checks::sample::Sampled;
use crate::package::colors::COLORS_FILE;
=======
use crate::checks::report::REPORT_FILE;
use crate::checks::sample::Sampled;
use crate::package::archive::SUMS_FILE;
use crate::package::colors::COLORS_FILE;
>>>>>>> replace
<<<<<<< find
struct Data<'a> {
    version: &'a str,
    colors: Value,
    parts: Vec<Part<'a>>,
}
=======
struct Data<'a> {
    version: &'a str,
    assets: Vec<Asset>,
    colors: Value,
    parts: Vec<Part<'a>>,
}

/// A file the draft release must hold, with its SHA-256 when `SHA256SUMS` lists it.
#[derive(Serialize)]
struct Asset {
    name: String,
    sha256: Option<String>,
}
>>>>>>> replace
<<<<<<< find
/// Fails when a sampled part is not in the index, a file of the build cannot be read, the viewer's
/// script could end its script element, or the page cannot be written.
pub fn write(build: &Path, version: &str, sample: &[Sampled], viewer: &str, out: &Path) -> Result<PathBuf> {
=======
/// Fails when `SHA256SUMS` in `out` cannot be read or holds a line that is not a checksum and a name,
/// a sampled part is not in the index, a file of the build cannot be read, the viewer's script could
/// end its script element, or the page cannot be written.
pub fn write(build: &Path, version: &str, sample: &[Sampled], viewer: &str, out: &Path) -> Result<PathBuf> {
    let assets = assets(out)?;
>>>>>>> replace
<<<<<<< find
    let data = Data { version, colors, parts };
=======
    let data = Data {
        version,
        assets,
        colors,
        parts,
    };
>>>>>>> replace
<<<<<<< find
nav small { display: block; color: #555; }
=======
nav small { display: block; color: #555; }
nav section { padding: 0 0.6rem; border-bottom: 1px solid #ccc; }
nav li { overflow-wrap: anywhere; }
>>>>>>> replace
<<<<<<< find
/// The file `file` of the build in `build`, gzipped, in base64.
=======
/// The files the draft release must hold (RUN-5): each file `SHA256SUMS` in `out` lists, with its
/// SHA-256, then `SHA256SUMS` itself, the run report and the review page.
fn assets(out: &Path) -> Result<Vec<Asset>> {
    let sums = read_text(&out.join(SUMS_FILE))?;
    let mut assets = Vec::new();
    for line in sums.lines() {
        let (sha256, name) = line
            .split_once("  ")
            .with_context(|| format!("{SUMS_FILE} holds a line that is not a checksum and a name: {line}"))?;
        assets.push(Asset {
            name: name.to_owned(),
            sha256: Some(sha256.to_owned()),
        });
    }
    assets.extend([SUMS_FILE, REPORT_FILE, REVIEW_FILE].map(|name| Asset {
        name: name.to_owned(),
        sha256: None,
    }));
    Ok(assets)
}

/// The file `file` of the build in `build`, gzipped, in base64.
>>>>>>> replace
```

```ts path=review/types/asset.type.ts
/** A file the draft release must hold, with its SHA-256 when `SHA256SUMS` lists it. */
export type Asset = {
  name: string;
  sha256: string | null;
};
```

```ts edit path=review/types/data.type.ts
<<<<<<< find
import type { Part } from "./part.type.ts";
=======
import type { Asset } from "./asset.type.ts";
import type { Part } from "./part.type.ts";
>>>>>>> replace
<<<<<<< find
  version: string;
  colors: Color[];
=======
  version: string;
  assets: Asset[];
  colors: Color[];
>>>>>>> replace
```

```ts edit path=review/viewer.ts
<<<<<<< find
/** Lists the parts, each a button that shows it, and shows the first. */
function list(): void {
=======
/**
 * The files the draft release must hold, to check the draft against before publishing it.
 *
 * @returns The list, after a line saying what it is.
 */
function assetList(): HTMLElement {
  const section = document.createElement("section");
  const items = document.createElement("ul");
  items.append(
    ...data.assets.map((asset) => text("li", asset.sha256 ? `${asset.name}, SHA-256 ${asset.sha256}` : asset.name)),
  );
  section.append(text("p", `The draft release holds these ${data.assets.length} files and no others:`), items);
  return section;
}

/** Lists the files the draft release must hold, then the parts, each a button that shows it, and shows the first. */
function list(): void {
>>>>>>> replace
<<<<<<< find
  nav.replaceChildren(text("h2", document.title), ...buttons);
=======
  nav.replaceChildren(text("h2", document.title), assetList(), ...buttons);
>>>>>>> replace
```

```md edit path=README.md
<<<<<<< find
double-clicking that draws a sample of the parts, their connection points and their solid grids, for
looking over before the release is published.
=======
double-clicking that draws a sample of the parts, their connection points and their solid grids, and
lists the files the draft release must hold, for looking over before the release is published.
>>>>>>> replace
```

- [ ] **Step 4: Run the test, and see it pass**

Run: `cargo test --locked --test review && npm run viewer:types`
Expected: PASS: 9 tests, and the type check prints nothing.

- [ ] **Step 5: Run every gate**

Run: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell && npm run viewer:types && npm run viewer:test && npm run viewer`
Expected: each passes; `tests/build.rs` still finds the four files in `--out`, since the page reads the `SHA256SUMS` the build wrote there.

- [ ] **Step 6: Commit**

```bash
git add tests/review.rs src/checks/review.rs review/types/asset.type.ts review/types/data.type.ts review/viewer.ts README.md
git commit -m "feat(review): list the files the draft release must hold"
```
Expected: one commit.

### Task 2: The build workflow, which makes the draft release

**Implements:** RUN-4, RUN-5, RUN-6, RUN-7

**Test:** `cargo test --locked --test workflows`

**Files:** `tests/workflows.rs`, `.github/workflows/build.yml`, `README.md`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the `build` command (plans 1 to 9), with `--sources`, `--pins`, `--version`, `--previous`, `--work` and `--out`, which refuses a version that breaks PKG-3 against `--previous`'s index, and writes `part-data-<version>.zip`, `SHA256SUMS`, `run-report.json` and `review.html` into `--out`; `sources unpack` (plan 1); `sources/pins.json`'s `release`, the sources release's tag; `npm run viewer` (plan 9).
- Produces: the **Build a release** workflow, `build.yml`, with the jobs `build` (reads) and `release` (writes), and a draft release `v<version>` holding the four files.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/workflows.rs
<<<<<<< find
//! RUN-6 and SRC-7: every workflow grants nothing by default, each job names its permissions, only
//! the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
=======
//! RUN-4 to RUN-7 and SRC-7: every workflow grants nothing by default, each job names its permissions,
//! only the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
//! A build is started by hand with the version alone, one at a time, on a standard hosted runner, and
//! its draft release is made only after it, with every asset.
>>>>>>> replace
<<<<<<< find
const WRITERS: [(&str, &str); 3] = [
=======
const WRITERS: [(&str, &str); 4] = [
    ("build.yml", "release"),
>>>>>>> replace
<<<<<<< find
fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
=======
fn workflow(name: &str) -> Yaml {
    workflows()
        .into_iter()
        .find(|(found, _)| found == name)
        .map_or_else(|| panic!("no workflow {name}"), |(_, workflow)| workflow)
}

fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
>>>>>>> replace
<<<<<<< find
    assert_eq!(names, ["ci.yml", "sources-closed.yml", "sources.yml"]);
}
=======
    assert_eq!(names, ["build.yml", "ci.yml", "sources-closed.yml", "sources.yml"]);
}

#[test]
fn a_build_is_started_by_hand_with_the_version_alone() {
    let build = workflow("build.yml");
    let triggers: Vec<&str> = build["on"]
        .as_hash()
        .unwrap()
        .keys()
        .map(|key| key.as_str().unwrap())
        .collect();
    assert_eq!(triggers, ["workflow_dispatch"]);
    let inputs: Vec<&str> = build["on"]["workflow_dispatch"]["inputs"]
        .as_hash()
        .unwrap()
        .keys()
        .map(|key| key.as_str().unwrap())
        .collect();
    assert_eq!(inputs, ["version"]);
}

#[test]
fn one_build_runs_at_a_time_and_one_more_waits() {
    let build = workflow("build.yml");
    assert_eq!(build["concurrency"]["group"].as_str(), Some("build"));
    assert_eq!(build["concurrency"]["cancel-in-progress"].as_bool(), Some(false));
}

#[test]
fn every_build_job_runs_on_a_standard_hosted_linux_runner() {
    let build = workflow("build.yml");
    for (job_name, job) in jobs(&build) {
        assert_eq!(job["runs-on"].as_str(), Some("ubuntu-24.04"), "job {job_name}");
    }
}

#[test]
fn the_draft_release_is_made_after_the_build_with_every_asset() {
    let build = workflow("build.yml");
    let release = &build["jobs"]["release"];
    assert_eq!(release["needs"].as_str(), Some("build"));
    let commands: String = release["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect();
    assert!(commands.contains("gh release create \"v$VERSION\" --draft"));
    for asset in [
        "\"part-data-$VERSION.zip\"",
        "SHA256SUMS",
        "run-report.json",
        "review.html",
    ] {
        assert!(commands.contains(asset), "the draft does not hold {asset}");
    }
}
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

Run: `cargo test --locked --test workflows`
Expected: FAIL: `the_workflows_exist` lists no `build.yml`, and the four new tests panic with `no workflow build.yml`.

- [ ] **Step 3: Write the code**

```yaml path=.github/workflows/build.yml
# Builds a data release and makes it a draft for the owner to look over and publish (RUN-4, RUN-5).
# Started by hand, with the release's version as its only input. The build only reads; only the job
# that makes the draft can write (RUN-6). Both run on GitHub's standard Linux runner (RUN-7).
name: Build a release

on:
  workflow_dispatch:
    inputs:
      version:
        description: The release version, MAJOR.MINOR.PATCH
        required: true
        type: string

permissions: {}

# One build runs at a time and one more waits; starting another replaces the one waiting.
concurrency:
  group: build
  cancel-in-progress: false

jobs:
  build:
    name: Build and check the release
    runs-on: ubuntu-24.04
    timeout-minutes: 180
    permissions:
      contents: read
    outputs:
      previous: ${{ steps.previous.outputs.tag }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      # A token that only reads sees no drafts: the release job checks for them.
      - name: Check the version and find the release before
        id: previous
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          VERSION: ${{ inputs.version }}
        run: |
          [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "the version must be MAJOR.MINOR.PATCH in digits, like 1.0.0"; exit 1; }
          releases="$(gh release list --limit 1000 --exclude-drafts --json tagName,isLatest)"
          jq --exit-status --arg tag "v$VERSION" 'all(.tagName != $tag)' <<< "$releases" > /dev/null || { echo "v$VERSION already has a release"; exit 1; }
          latest="$(jq --raw-output '.[] | select(.isLatest) | .tagName' <<< "$releases")"
          [[ -z "$latest" || "$latest" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "the latest release, $latest, is not a data release"; exit 1; }
          echo "tag=$latest" >> "$GITHUB_OUTPUT"

      - name: Fetch the sources
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
        run: |
          sources="$(jq --raw-output .release sources/pins.json)"
          [[ "$sources" =~ ^sources-[0-9]{4}-[0-9]{2}-[0-9]{2}-[0-9]+$ ]] || { echo "the pins name no sources release: $sources"; exit 1; }
          gh release download "$sources" --dir sources-release

      - name: Fetch the release before
        if: steps.previous.outputs.tag != ''
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          PREVIOUS: ${{ steps.previous.outputs.tag }}
        run: |
          gh release download "$PREVIOUS" --pattern "part-data-${PREVIOUS#v}.zip" --pattern SHA256SUMS --dir previous
          (cd previous && sha256sum --check --strict SHA256SUMS)

      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
        with:
          node-version: 22.18.0
          package-manager-cache: false

      - name: Bundle the review page's viewer
        run: |
          npm ci --no-audit --no-fund
          npm run viewer

      - name: Build the converter
        run: cargo build --release --locked

      - name: Build the release
        env:
          VERSION: ${{ inputs.version }}
          PREVIOUS: ${{ steps.previous.outputs.tag }}
        run: |
          converter=./target/release/brick-part-data
          previous=()
          if [[ -n "$PREVIOUS" ]]; then
            "$converter" sources unpack --archive "previous/part-data-${PREVIOUS#v}.zip" --dest previous/unpacked
            previous=(--previous "previous/unpacked/part-data-${PREVIOUS#v}")
          fi
          "$converter" build --sources sources-release --pins sources/pins.json --version "$VERSION" \
            --work work --out out "${previous[@]}"

      # Kept after a failed build too, so its run report can be read; the release job runs only after
      # a build that passed.
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: success() || failure()
        with:
          name: release
          path: out/
          if-no-files-found: warn
          retention-days: 7

  release:
    name: Make the draft release
    needs: build
    runs-on: ubuntu-24.04
    permissions:
      contents: write
    steps:
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: release
          path: out

      - name: Check the archive against its checksum
        working-directory: out
        run: sha256sum --check --strict SHA256SUMS

      # GitHub lists drafts only to a token that can write, so this job is the one that sees them.
      - name: Make the draft release
        working-directory: out
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          VERSION: ${{ inputs.version }}
          PREVIOUS: ${{ needs.build.outputs.previous }}
        run: |
          releases="$(gh release list --limit 1000 --json tagName,isDraft,isLatest)"
          drafts="$(jq --raw-output '[.[] | select(.isDraft and (.tagName | test("^v"))) | .tagName] | join(", ")' <<< "$releases")"
          [[ -z "$drafts" ]] || { echo "a draft data release is waiting, $drafts: publish or delete it, then build again"; exit 1; }
          jq --exit-status --arg tag "v$VERSION" 'all(.tagName != $tag)' <<< "$releases" > /dev/null || { echo "v$VERSION already has a release"; exit 1; }
          latest="$(jq --raw-output '.[] | select(.isLatest) | .tagName' <<< "$releases")"
          [[ "$latest" == "$PREVIOUS" ]] || { echo "the latest release is now ${latest:-none}, not ${PREVIOUS:-none} as when the build started: build again"; exit 1; }
          gh release create "v$VERSION" --draft --target "$GITHUB_SHA" --title "Part data $VERSION" \
            --notes "Part data $VERSION. Check the archive with: sha256sum --check SHA256SUMS. The archive's README.md says what is where and under which license, and its changes.json lists what changed since the release before; run-report.json says how the build went." \
            "part-data-$VERSION.zip" SHA256SUMS run-report.json review.html
```

```md edit path=README.md
<<<<<<< find
The converter is being built. So far it keeps an exact copy of every source it reads, converts
=======
The converter keeps an exact copy of every source it reads, converts
>>>>>>> replace
<<<<<<< find
references committed in `references/` and its solid grids on real set models, and builds a whole
release in one run, with a report of it. From an unpacked LDraw library, all parts, or one:
=======
references committed in `references/` and its solid grids on real set models, builds a whole
release in one run, with a report of it, and makes each release on GitHub as a draft for the owner to
publish. From an unpacked LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
share of overlapping pairs is above the limit.
=======
share of overlapping pairs is above the limit.

A release is built on GitHub by the **Build a release** workflow, started by hand with the release's
version as its only input. It fetches the sources release the pins name and the latest published
release, runs `build` on GitHub's standard Linux runner, and makes a draft release `v<version>` holding
the archive, its `SHA256SUMS`, `run-report.json` and `review.html`. Nothing is published until the
owner has looked over the review page; CONTRIBUTING.md says how.
>>>>>>> replace
```

```md edit path=CONTRIBUTING.md
<<<<<<< find
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.
=======
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.

## Releasing

A data release is built by the **Build a release** workflow, started by hand from the Actions tab with the
release's version, `MAJOR.MINOR.PATCH`, as its only input. MAJOR is the index's format version; MINOR goes up
when the pins change, and PATCH when only the converter does; the first release is `1.0.0`. The workflow
refuses a version that already has a release or does not follow the latest published release, and makes
nothing while a draft data release is waiting. One build runs at a time; one more may wait, and starting a
third replaces the one waiting.

The build only reads the repository. When it passes, its second job, the only one that can write, makes a
draft release `v<version>` holding four files: `part-data-<version>.zip`, `SHA256SUMS`, `run-report.json` and
`review.html`. A build that fails makes no release; its files are kept with the run for seven days.

To publish a draft:

1. Download `review.html` from the draft and open it. Check that the draft holds exactly the files the page
   lists, the archive with the SHA-256 the page gives, then look over the parts.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, and
   the run's peak memory.
3. Publish the draft, or delete it. A published release is never edited: no file is replaced and no tag moved.

The repository has release immutability turned on in its settings (General, Releases), so GitHub refuses any
change to a published release's files or tag. A release can still be deleted, as the sources workflow does to
the sources release of a pins pull request closed without merging, and its tag is never used again.
>>>>>>> replace
```

- [ ] **Step 4: Run the test, and see it pass**

Run: `cargo test --locked --test workflows`
Expected: PASS: 9 tests.

- [ ] **Step 5: Run every gate**

Run: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell && npm run viewer:types && npm run viewer:test`
Expected: each passes.

- [ ] **Step 6: Commit**

```bash
git add tests/workflows.rs .github/workflows/build.yml README.md CONTRIBUTING.md
git commit -m "ci(release): build a release by hand and make it a draft"
```
Expected: one commit.

### Task 3: The owner builds the first release on GitHub

**Implements:** RUN-4, RUN-5, RUN-7

**Check:** On this branch: `npm run viewer`, then a local `build` of 1.0.0 into an empty folder, and `review.html` from it lists `part-data-1.0.0.zip` with the SHA-256 that `SHA256SUMS` gives, then `SHA256SUMS`, `run-report.json` and `review.html`. Once the stack is on the default branch, before 1.0.0 is published: release immutability is on in the repository's settings (General, Releases); **Build a release** run with `1.0` refuses it; run with `1.0.0`, it makes a draft `v1.0.0` holding exactly the four files the draft's `review.html` lists, the archive with the SHA-256 the page gives; the run report's peak memory leaves a margin under the runner's 16 GB (RUN-7); and a second run with `1.0.0` while the draft waits is refused by its release job, making nothing.

- [ ] **Step 1: Build locally and open the page**

```bash
npm run viewer
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 --work <empty folder> --out <release>
cat <release>/SHA256SUMS
```
Expected: the build passes; `review.html` from `<release>`, opened by double-clicking, lists the four files above the parts, the archive with the SHA-256 `SHA256SUMS` prints.

- [ ] **Step 2: Once the stack is on the default branch, build 1.0.0 on GitHub**

```bash
gh workflow run build.yml --field version=1.0
gh workflow run build.yml --field version=1.0.0
```
Expected: the first run fails at its first step, saying the version must be MAJOR.MINOR.PATCH; the second makes a draft `v1.0.0` with the four files, and its run report's `run.peak_memory_bytes` is well under 16 GB.
