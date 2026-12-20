# Compile the converter in a clean checkout: implementation plan

**Goal:** The "Build a release" workflow compiles the converter before it downloads anything, and stops when its checkout is not clean, so a release's `index.json` says `dirty: false`; the four published releases say in their notes that their `dirty: true` is a false alarm.

**Architecture:** In `build.yml`'s `build` job, "Build the converter" moves up to right after the version check, behind a new step that runs `git status --porcelain` and stops the job when it prints anything or fails. `tests/workflows.rs` holds the order, and runs the new step's own script in temporary folders. `build.rs` and the index do not change. The published notes are edited by hand with `gh release edit`, and `CONTRIBUTING.md` says both things.

**Spec:** docs/specs/2026-12-20-release-index-says-dirty-design.md

**Implements:** CLN-1 to CLN-7

One plan, one pull request.

## Global constraints

- `build.rs`, the index's format and the meaning of `dirty` stay as they are.
- Every workflow grants nothing by default, and no `${{ }}` goes in a `run:` command (RUN-6, `tests/workflows.rs`).
- The files and tags of published releases are not touched; only their notes, and only once the owner has said yes to the exact commands (CLN-6).
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell` (American spelling).

## Decisions

- The new step is named "Check that the checkout is clean". It puts what git printed in a variable first, so that under GitHub's `bash -e` a failing git stops the step with its own error. Session's call.
- CLN-4 is one test and CLN-5 is three, one for each outcome, so a failure names the case. Session's call.
- The tests find the clean check by `git status --porcelain` in a step's commands, and the compile by `cargo`, not by the steps' names, so a step can be renamed freely. Session's call.
- The notes are edited (Task 2) before `CONTRIBUTING.md` is changed (Task 3), because CLN-7's sentence about notes is left out if GitHub refuses the edit. Session's call.

## Review focus

- **Git failing, not only a dirty checkout.** `build.rs` then records neither value, and a check that only looks at the output would pass. Task 1's `the_clean_check_stops_when_git_fails` pins it.
- **A second compile after the downloads.** It would set the flag again, in an unclean checkout. Task 1's `the_converter_is_compiled_once_in_a_checked_checkout_before_any_download` refuses a second step that runs `cargo`.
- **The notes already on a release.** `gh release edit` replaces them whole. No test can hold this; Task 2 saves them first and compares afterwards.

### Task 1: Compile before any download, in a checkout checked to be clean

**Implements:** CLN-1, CLN-2, CLN-3, CLN-4, CLN-5

**Test:** `cargo test --locked --test workflows`

**Files:**
- Modify: `tests/workflows.rs`
- Modify: `.github/workflows/build.yml`

**Interfaces:**
- Consumes: nothing from another task.
- Produces: `build.yml` whose `build` job checks the checkout, compiles, and only then downloads; the tests that hold this.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/workflows.rs
<<<<<<< find
//! Every commit message of a pull request is checked.

use std::fs;
use std::path::Path;
=======
//! Every commit message of a pull request is checked. CLN-1 to CLN-5: the converter is compiled before
//! anything is downloaded into the checkout, right after a check that stops when the checkout is not clean.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
>>>>>>> replace
<<<<<<< find
#[test]
fn the_workflows_exist() {
=======
/// The commands of each step of the job that builds a release; empty for a step that runs an action.
fn build_commands() -> Vec<String> {
    workflow("build.yml")["jobs"]["build"]["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .map(|step| step["run"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn checks_the_checkout(commands: &str) -> bool {
    commands.contains("git status --porcelain")
}

/// Runs the clean check's own commands in `dir`, as GitHub runs a step.
fn run_the_clean_check(dir: &Path) -> Output {
    let check = build_commands()
        .into_iter()
        .find(|commands| checks_the_checkout(commands))
        .expect("a step checks that the checkout is clean");
    Command::new("bash")
        .args(["-e", "-c", &check])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn make_a_repository(dir: &Path) {
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn the_workflows_exist() {
>>>>>>> replace
<<<<<<< find
#[test]
fn every_commit_message_of_a_pull_request_is_checked() {
=======
#[test]
fn the_converter_is_compiled_once_in_a_checked_checkout_before_any_download() {
    let commands = build_commands();
    let compiles: Vec<usize> = (0..commands.len())
        .filter(|&step| commands[step].contains("cargo"))
        .collect();
    assert_eq!(compiles.len(), 1, "one step alone may run cargo: {commands:?}");
    let compile = compiles[0];
    assert!(
        compile > 0 && checks_the_checkout(&commands[compile - 1]),
        "the step right before the compile must check that the checkout is clean"
    );
    let download = commands
        .iter()
        .position(|commands| commands.contains("gh release download"))
        .expect("a step downloads a release");
    assert!(compile < download, "a release is downloaded before the compile");
}

#[test]
fn the_clean_check_passes_in_a_clean_checkout() {
    let dir = tempfile::tempdir().unwrap();
    make_a_repository(dir.path());
    let output = run_the_clean_check(dir.path());
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn the_clean_check_stops_and_names_a_stray_file() {
    let dir = tempfile::tempdir().unwrap();
    make_a_repository(dir.path());
    fs::write(dir.path().join("stray.txt"), "").unwrap();
    let output = run_the_clean_check(dir.path());
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("?? stray.txt"), "{stdout}");
    assert!(stdout.contains("running it again will not help"), "{stdout}");
}

#[test]
fn the_clean_check_stops_when_git_fails() {
    let dir = tempfile::tempdir().unwrap();
    let output = run_the_clean_check(dir.path());
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn every_commit_message_of_a_pull_request_is_checked() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```sh
cargo test --locked --test workflows
```

Expected: the four new tests fail: today's compile comes after the downloads, and no step checks the checkout.

- [ ] **Step 3: Move the compile, behind the check**

```yaml edit path=.github/workflows/build.yml
<<<<<<< find
      - name: Build the converter
        run: cargo build --release --locked

      - name: Build the release
=======
      - name: Build the release
>>>>>>> replace
<<<<<<< find
      - name: Fetch the sources
=======
      # The index says whether the converter was compiled with uncommitted changes, new files included
      # (OUT-1a), so nothing may be written into the checkout before the compile (CLN-2).
      - name: Check that the checkout is clean
        run: |
          changes="$(git status --porcelain)"
          [[ -z "$changes" ]] || { echo "with these files in the checkout, the release would be recorded as built from uncommitted changes; change the workflow so that nothing writes them before the converter is compiled, as running it again will not help:"; echo "$changes"; exit 1; }

      - name: Build the converter
        run: cargo build --release --locked

      - name: Fetch the sources
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```sh
cargo test --locked --test workflows
```

Expected: every test passes.

- [ ] **Step 5: Commit**

```sh
git add tests/workflows.rs .github/workflows/build.yml
git commit -m "fix(release): compile the converter in a clean checkout"
```

Expected: one commit with the two files.

### Task 2: Say in the published notes that the flag is a false alarm

**Implements:** CLN-6

**Check:** Read the paragraph and the commands below and say yes or no to running them, as they change public pages. Afterwards, open the releases `v1.0.0`, `v1.0.1`, `v2.0.0` and `v2.0.1` on GitHub: each has its old notes in full, then the paragraph saying that `dirty: true` is a false alarm, and the newest data release is still marked Latest.

No file in the repository changes. These commands change public pages: show them to the owner, and run them only after their yes.

**Interfaces:**
- Consumes: the notes of `v1.0.0`, `v1.0.1`, `v2.0.0` and `v2.0.1` as they are.
- Produces: the same notes, each with CLN-6's paragraph at the end; and whether GitHub allows the edit, which Task 3 needs.

- [ ] **Step 1: Save the notes and write the new ones**

```sh
export GH_REPO=dabay6/brick-part-data
notes="${TMPDIR:-/tmp}/release-notes-dirty"
mkdir "$notes"
for tag in v1.0.0 v1.0.1 v2.0.0 v2.0.1; do
  gh release view "$tag" --json body --jq .body > "$notes/$tag.old.md"
  cp "$notes/$tag.old.md" "$notes/$tag.new.md"
  cat >> "$notes/$tag.new.md" <<'NOTE'

`index.json` in this release says `dirty: true`. That is a false alarm: the release workflow had downloaded files into its checkout before it compiled the converter. The converter was built from the commit `index.json` names, with no changes.
NOTE
done
cat "$notes/v1.0.0.new.md"
```

Expected: the notes of 1.0.0 as they are today, an empty line, then the paragraph.

- [ ] **Step 2: Edit the first release, once the owner has said yes**

```sh
export GH_REPO=dabay6/brick-part-data
notes="${TMPDIR:-/tmp}/release-notes-dirty"
gh release edit v1.0.0 --notes-file "$notes/v1.0.0.new.md"
```

Expected: the release's address. If GitHub refuses, stop: leave the other three, leave the sentence about notes out of Task 3, and ask the owner what to do instead.

- [ ] **Step 3: Edit the other three**

```sh
export GH_REPO=dabay6/brick-part-data
notes="${TMPDIR:-/tmp}/release-notes-dirty"
for tag in v1.0.1 v2.0.0 v2.0.1; do
  gh release edit "$tag" --notes-file "$notes/$tag.new.md"
done
```

Expected: three addresses.

- [ ] **Step 4: Read them back**

```sh
export GH_REPO=dabay6/brick-part-data
notes="${TMPDIR:-/tmp}/release-notes-dirty"
for tag in v1.0.0 v1.0.1 v2.0.0 v2.0.1; do
  gh release view "$tag" --json body --jq .body | diff --strip-trailing-cr "$notes/$tag.new.md" - && echo "$tag as written"
done
gh release list --json tagName,isLatest --jq '.[] | select(.isLatest) | .tagName'
```

Expected: `as written` for each of the four, then `v2.0.1`, or a newer data release if one was published meanwhile.

### Task 3: Say it in the contributor guide

**Implements:** CLN-7

**Test:** `grep -q 'stops first if its checkout holds' CONTRIBUTING.md && grep -q 'Only its notes may be corrected' CONTRIBUTING.md`

**Files:**
- Modify: `CONTRIBUTING.md`

**Interfaces:**
- Consumes: Task 1's behavior, and from Task 2 that GitHub allows the edit.
- Produces: nothing another task needs.

- [ ] **Step 1: Change the Releasing section**

```md edit path=CONTRIBUTING.md
<<<<<<< find
The build only reads the repository. When it passes,
=======
The workflow compiles the converter before it downloads anything, and stops first if its checkout holds
anything that is not committed. The release's index would otherwise say that it was built from uncommitted
changes (`dirty: true`), and a published index can't be put right. The run lists the files; the fix is a change
to the workflow, so that nothing writes them before the compile.

The build only reads the repository. When it passes,
>>>>>>> replace
<<<<<<< find
3. Publish the draft, or delete it. A published release is never edited: no file is replaced and no tag moved.
=======
3. Publish the draft, or delete it. A published release is never edited: no file is replaced and no tag moved.
   Only its notes may be corrected, when they or its files say something wrong.
>>>>>>> replace
```

- [ ] **Step 2: Check the spelling**

```sh
npm ci --no-audit --no-fund
npm run spell
```

Expected: no unknown word.

- [ ] **Step 3: Commit**

```sh
git add CONTRIBUTING.md
git commit -m "docs(release): say when an unclean checkout stops a release"
```

Expected: one commit with the one file.

### Task 4: Live check

**Implements:** CLN-1, CLN-2, CLN-3

**Check:** In a fresh clone of the branch, in a scratch folder, run the commands of `build.yml`'s clean check and then of its compile: the check prints nothing and passes, and the converter compiles. There, `cargo test --release --locked --test index records_whether_the_working_tree_has_uncommitted_changes` passes, which in a clean clone means that the flag is `false`. Then add a stray file and run the clean check again: it stops, names the file and says to change the workflow. The workflow itself can run only once it is on `main`, so the pull request's description says what is left: before publishing the next release's draft, `unzip -p part-data-<version>.zip '*/index.json' | jq .build.dirty` must print `false`.
