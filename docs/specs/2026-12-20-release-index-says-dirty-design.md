# Record a release built by the workflow as clean, not dirty

**Status:** draft.

**Work item:** 2026-12-18-release-index-says-dirty. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: RUN-2 and RUN-4 (the build workflow has one
more reason to stop, CLN-2) and RUN-5, with the risk "A release changing after publishing, or published half
made", which repeats it (a published release's notes may be corrected, CLN-6). OUT-1a is kept as it is; this
work makes releases follow it.

"Owner's decision" and "the session's call" mark who made each choice in the design conversation, whose record
is kept on the work item above.

## Intent

Each release is an archive, `part-data-<version>.zip`, whose `index.json` has a `build` entry saying what built
it: `commit`, the commit of this repository the converter was compiled from; `dirty`, whether the working tree
had uncommitted changes at that moment; and `toolchain`. It is there so that a reader with only the archive can
tell what built it (OUT-1a). `dirty: false` means that the code at `commit` is all the code there was.
`dirty: true` means that something else may have gone into the converter.

`build.rs` sets the flag while the converter compiles. It runs `git status --porcelain` and records `false` when
that prints nothing, `true` when it prints anything, and neither (`null` in the index) when git fails. Untracked
files count, since a new file can change what is built; files git ignores do not.

All four published releases, 1.0.0, 1.0.1, 2.0.0 and 2.0.1, say `dirty: true`, and it is a false alarm. The
"Build a release" workflow (`.github/workflows/build.yml`) downloads the sources into `sources-release/` and the
release before into `previous/`, both inside the checkout and neither ignored by git, and only then compiles the
converter. (For 1.0.0 there was no release before, so only `sources-release/` was there.) The part data is not
affected, and neither was the converter's code: `build.yml` at each release's commit starts from a fresh
checkout of it, and before compiling adds only those downloads and the Node tools' files, which git ignores. So
the flag says the opposite of the truth on every release, so it is of no use to anyone.

## Goals, non-goals and anti-goals

**Goals:**

- The next release the workflow builds says `dirty: false`.
- A later edit to the workflow cannot quietly bring the fault back.
- A reader of the four published releases can find out that their `dirty: true` is a false alarm.

**Non-goals:**

- Changing what `dirty` means, or `build.rs`, or the format of the index.
- Changing the files or tags of the published releases, or building them again. This repository has GitHub's
  release immutability turned on, which locks both once a release is published.
- Changing how a local build sets the flag.

**Anti-goals,** failures even if it technically works:

- The flag says `false` because it stopped looking, rather than because the checkout was clean.
- A release goes out saying `dirty: true` or `null` and nothing stops it.

## Requirements

### The workflow

- **CLN-1** In the `build` job of `build.yml`, the step that compiles the converter ("Build the converter") moves
  up to come right after "Check the version and find the release before", with only the check of CLN-2 between
  them. It then runs before both steps that download releases ("Fetch the sources" and "Fetch the release
  before") and before "Bundle the review page's viewer". That step makes the script that draws the parts in
  `review.html`, the page the owner looks over before publishing; the converter reads it only when it builds a
  release, not when it is compiled. A refused version still stops the run at once. The other steps keep their
  order, and what each step does is unchanged. (Compiling before the viewer too is the session's call.)
- **CLN-2** A step of its own, directly before the one that compiles the converter, checks that the checkout is
  clean. It lets the job go on only when `git status --porcelain`, the command `build.rs` runs, succeeds and
  prints nothing. When it prints anything, or when git itself fails, the job stops there, so no release is made.
  Stopping, rather than going on and recording `dirty: true`, is the owner's decision.
- **CLN-3** When the checkout is not clean, the step prints what `git status --porcelain` printed, and says that
  with these files there the release would be recorded as built from uncommitted changes, and that the workflow
  has to be changed, since running it again will not help. When git fails, its own error is enough. (The
  session's call.)

### Tests

- **CLN-4** A test in `tests/workflows.rs` fails when, in the `build` job, the clean check is not the step
  directly before the compile, when any step that runs `gh release download` comes before the compile, or when
  more than one step of the job runs `cargo`, since a second one could compile the converter again. A
  wrong order is then caught on the pull request, not when a release is started. (The session's call.)
- **CLN-5** A test in the same file takes the clean check's script out of `build.yml` and runs it with
  `bash -e`, as GitHub does, in a temporary folder: it passes in a clean git repository; it fails and names the
  file when there is an untracked one; and it fails in a folder that is not a git repository. (The session's
  call.)

### The published releases

- **CLN-6** The notes of releases `v1.0.0`, `v1.0.1`, `v2.0.0` and `v2.0.1` each get this paragraph added at the
  end, with the text already there kept as it is (that the line is added is the owner's decision; its wording is
  the session's call):

  > `index.json` in this release says `dirty: true`. That is a false alarm: the release workflow had downloaded
  > files into its checkout before it compiled the converter. The converter was built from the commit
  > `index.json` names, with no changes.

  This is done once, by hand with `gh release edit`, not by a workflow, and only once the owner has said yes to
  the exact commands, as it changes public pages. It depends on none of the code, so it is done while the branch
  is still open, and this work is validated only once it is done or GitHub has refused it (Risks). (When it is
  done is the session's call.)

### Documentation

- **CLN-7** `CONTRIBUTING.md`, under Releasing, says that the workflow also stops when its checkout is not clean
  before it compiles, and why. Its sentence that a published release is never edited, "no file is replaced and
  no tag moved", also says that the notes may be corrected. (The session's call.)

## How it is shown to work

The workflow runs only from the default branch, and a run that passes makes a real draft release, so the changed
workflow cannot be tried on GitHub before it is merged.

- **Before the merge:** the tests of CLN-4 and CLN-5 pass. In a fresh clone of the branch, in a scratch folder,
  the commands of the clean check and compile steps are run in the workflow's order, and the check passes. Then
  `cargo test --release --locked --test index records_whether_the_working_tree_has_uncommitted_changes` passes
  there too. That test compares the flag compiled into the library with `git status --porcelain`, so in a clean
  clone it can pass only if the flag is `false`. Last, with a stray file added, the check stops and names it.
- **The published notes:** each of the four releases, read back with `gh release view`, has its old notes in
  full, followed by the paragraph of CLN-6, and `gh release list` still marks `v2.0.1` (or a newer data release)
  as the latest, which is how `build.yml` finds the release before.
- **After the merge:** the next real release is the full proof. Before publishing its draft, the owner checks
  that `unzip -p part-data-<version>.zip '*/index.json' | jq .build.dirty` prints `false`. Validating this work
  does not wait for that release, which has no date; the pull request's description carries this step as a
  reminder. (The session's call.)

## Alternatives considered

- **Ignore untracked files in `build.rs`.** Rejected: a new source file that was never committed is a case the
  flag exists to show.
- **List `sources-release/` and `previous/` in `.gitignore`.** The smallest change, and it works today. Rejected:
  the next folder a workflow edit adds brings the fault back, and nothing would say so.
- **Download outside the checkout.** Rejected: it changes the paths in three steps where changing the order
  changes none, and it needs the same check to keep the fault from coming back.
- **Check `build.dirty` in the finished `index.json` instead.** It tests the goal directly, whatever the order of
  the steps. Rejected: it fails only after the whole build has run, and cannot name the files at fault.
- **Go on with an unclean checkout and record `dirty: true`.** Rejected by the owner: a published release can't
  be put right, and this fault went out four times because nothing stopped it.
- **Leave the published releases without a word.** Rejected by the owner: nothing else would tell their readers.

## Risks

- **A harmless stray file blocks a release.** Accepted: the message names the file and says what to change, and
  no release is half made, since the draft is made by a later job.
- **A missing or failed download is found later,** only after the converter has compiled. Accepted: it costs a
  few minutes of a run started by hand.
- **GitHub refuses the edit of a locked release's notes.** Its documentation says that the title and notes of an
  immutable release can still be edited
  (<https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases>); it has not been
  tried here. The first edit, on `v1.0.0`, shows it. If it is refused, the other three are not tried, the
  sentence about notes in CLN-7 is left out, RUN-5 stands unamended, and the owner decides, before validating,
  whether to do anything instead.
- **The existing notes are lost in an edit,** as `gh release edit` replaces them whole. Each release's notes are
  read and saved first, the paragraph is added to that text, and the result is compared with it afterwards.

## Left to the builder

- The names of the new step and the tests, and the exact words of the step's message and of `CONTRIBUTING.md`,
  within CLN-3 and CLN-7.
- Whether CLN-4 and CLN-5 are one test or several.
