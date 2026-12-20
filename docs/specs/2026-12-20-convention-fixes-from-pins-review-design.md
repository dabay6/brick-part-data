# Resolve the five convention findings in code merged from main

**Status:** draft.

**Work item:** 2026-12-18-convention-fixes-from-pins-review. No issue.

**Amends:** nothing in an earlier spec.

"Owner's decision" and "the session's call" mark who made each choice in the design conversation, whose record
is kept on the work item above. "Confirmed by the owner" marks what the session proposed and the owner agreed
to.

## Intent

The pins, `sources/pins.json`, record the exact source files a release is built from, and the "Update sources"
workflow opens a pull request when they change. The code review of the work that lets CI run on that pull
request without a click (`docs/specs/2026-12-17-pins-pr-ci-without-approval-design.md`) raised five findings
against code that was already on `main`, so they were set aside for this work. Each says the code breaks a
convention of the review's rule set, which is kept outside this repository; every rule this work needs is said
in words below. None is a bug. All five still apply:

1. `review/viewer.ts` imports three.js as a namespace, `import * as THREE from "three"`. The rule wants each
   name imported, with `type` before a name used only as a type.
2. `review/files.ts` names variables and parameters `x`, `y` and `z`. The rule allows one-letter names only for
   `_`, `i`, `j` and `k`, unless the project makes an exception.
3. `tests/build.rs` and `tests/package.rs` hold identical copies of the helpers `cuboid` and `json`. The rule
   wants a helper that several test files share to be written once, in `tests/common/mod.rs`.
4. `tests/results.rs` and `tests/run_report.rs` hold identical copies of the helper `overlap`. Same rule.
5. `src/main.rs` holds logic that a library module could own and test directly: `release_version` and
   `only_folder`, and the result printing in `overlap_check` and `references_check`. The rule wants `main.rs`
   thin.

The review of this spec found that other test helpers are copied in the same way, though the five findings do not
name them, and the owner asked for all that can be shared to be shared.

Left as they are, the next review of these files raises them again, and the copied helpers can drift apart.

## Goals, non-goals and anti-goals

**Goals:**

- Each finding is fixed, or has a written reason to stay.
- No test file holds its own copy of a helper function another test file has. (Owner's decision.)
- The converter, the published data and the review page behave exactly as they do now.

**Non-goals:**

- The result printing in `overlap_check` and `references_check`: printing is a command's job. (Confirmed by the
  owner.)
- The rest of `src/main.rs`, which stays over 1,000 lines. Slimming it would be its own work item. (Confirmed by
  the owner.)
- Test helpers that only look alike, whose arguments or results differ: the `cuboid` in `tests/fill.rs`, which
  gives triangles and not LDraw text, and the one in `tests/references.rs`, which lists the faces in another
  order (both confirmed by the owner); and pairs such as `part` in `tests/build.rs` and `tests/package.rs`,
  `file` in `tests/names.rs` and `tests/renames.rs`, and `hinge` and `ball` in `tests/joints_report.rs` and
  `tests/package_joints.rs`. Sharing one would give it options that only one caller needs. (The session's call.)
- Constants and type aliases that several test files repeat, such as `IDENTITY`. Each is one line, and the same
  name holds different values in different files: `IDENTITY` is text in some and numbers in others, and
  `QUARTER` turns one way in some and the other way in others. (The session's call.)

**Anti-goals,** failures even if it technically works:

- An error message, an output file or the drawn page changes.
- A test is weakened or lost while its helper moves.

## Requirements

### The review page's TypeScript

- **VIEW-1** `review/viewer.ts` imports from `"three"` each name it uses, and no longer imports the namespace. A
  name used only as a type has `type` before it. Nothing else in the file changes but the `THREE.` prefixes,
  which go, and no line is wrapped or joined for being shorter.
- **VIEW-2** `x`, `y` and `z` stay as names in `review/files.ts`. (Owner's decision: they are the axes the code
  and its comments speak of, and longer names make the arithmetic harder to read.)
- **VIEW-3** The section "The review page's viewer" in `CONTRIBUTING.md` gains the rule and its exception
  together: in the TypeScript in `review/`, a variable or parameter with a one-letter name is called `_`, `i`,
  `j` or `k`, or `x`, `y` or `z` for a coordinate along that axis. A one-line comment in `review/files.ts`,
  above the first function that uses them, says that `CONTRIBUTING.md` allows these names. (The session's call:
  the project has no eslint configuration to hold the exception, and someone reviewing only that file sees the
  comment.)

### The shared test helpers

- **HELP-1** Each helper in this table is written once, in `tests/common/mod.rs`, public, with a doc comment and
  with the body it has today. The files listed use it, and their own copies go. The module's own opening
  comment, which lists what the tests share, covers them too. (Owner's decision.)

  | Helper | Used by, in `tests/` |
  |---|---|
  | `cuboid` | `build.rs`, `package.rs` |
  | `json` | `build.rs`, `package.rs`, and `tables.rs` and `balls.rs`, where it is called `read` |
  | `overlap` | `results.rs`, `run_report.rs` |
  | `command` | `balls.rs`, `joints.rs`, `package.rs` |
  | `succeeds`, `joints` | `balls.rs`, `joints.rs` |
  | `run` | `cli.rs`, `shapes.rs` |
  | `pins` | `credits.rs`, `index.rs` |
  | `part` | `connections.rs`, `grids.rs` |
  | `placed` | `lookup.rs`, `names.rs` |
  | `names` | `credits.rs`, and `reference_files.rs`, where it is called `keys` |

- **HELP-2** `list`, in `tests/connections.rs`, `tests/grids.rs` and `tests/shapes.rs`, differs only in the name of
  the file it reads. It is shared too, and takes that name as an argument. (The session's call.)
- **HELP-3** `tests/grids.rs` uses the shared `cuboid` for its closed boxes. Its one open box, the 1 x 1 brick, is
  that text without its last line, the top face, so its own `cuboid` goes. The text each part is made of stays
  the same. (The session's call.)
- **HELP-3a** A test that reads a file only to parse it as a `serde_json::Value` calls the shared `json` in place
  of writing the reading out, as `tests/index.rs` and `tests/run_report.rs` do several times. Left as they are:
  tests that also use the text, that read into another type, as `tests/drawn.rs` does, or that go through a
  reader of their own, as `tests/settings.rs` does. (The session's call.)
- **HELP-4** Each test file that includes `tests/common` marks it `#[expect(dead_code, reason = "…")]`, since
  each uses only part of it, and the reason says what the file leaves unused. A reason is reworded only where
  this work makes it false. It does not have to name every unused helper. One to watch is `tests/archive.rs`,
  whose reason says that it never writes a folder of files, which the tests of MAIN-4 may change. (The
  session's call.)

### The functions in `main.rs`

- **MAIN-1** `release_version` moves to `src/package/index.rs`, public, with the body it has today but for the
  paths its new place changes, such as `index::Previous`. It does not go to `src/package/version.rs`, its home
  by name, because it needs `index::Previous`, the earlier index, and `index::FORMAT_VERSION`. `index.rs`
  already uses `version.rs`, so the two would then depend on each other. (The move was confirmed by the owner;
  the place is the session's call.)
- **MAIN-2** `only_folder` moves to `src/sources/archive.rs`, public, with the body it has today, beside
  `unpack_zip`, whose output it reads. (The same.)
- **MAIN-3** `src/main.rs` calls both from there and keeps no copy. Each gains the `# Errors` section the
  library's other public functions have.
- **MAIN-4** Each gets tests of its own, beside those of its module's other public functions: `only_folder` in
  `tests/archive.rs` and `release_version` in `tests/index.rs`. (Tests are confirmed by the owner, the place is
  the session's call: in these modules, a `tests.rs` inside `src/` tests only what is private.) They cover:
  - `only_folder`: gives the one folder; fails, with the message it gives today, for an empty folder, for two
    folders, and for a single file. Nothing tests these failures today.
  - `release_version`: accepts the first version, `<format version>.0.0`, with no release before; with one
    before, accepts the next PATCH when the pins are the same and the next MINOR when they differ; fails for a
    version that does not follow the one before, which shows that the rules are applied; and fails when the
    release before has a version that does not read. The version rules themselves ("Releasing" in
    `CONTRIBUTING.md`, and PKG-3 in `docs/specs/2026-12-14-part-data-converter-design.md`) are already tested in
    `tests/version.rs` and are not tested again here.

### Checks

- **GATE-1** The six gates in `CONTRIBUTING.md` pass, and no test that exists today is removed.
- **GATE-2** `review/viewer.ts` has no test of its own, so the page is also checked in a browser against one
  drawn by the viewer as it is now, by the builder before the work is handed over and by the owner before
  validating it. (The session's call.)
  - Before: `review.html` of the published release `v2.0.1`, fetched with `gh release download`. The viewer in
    it is, byte for byte, what `npm run viewer` makes today, and it holds 236 parts and 24 joints (both checked
    on 2026-12-20, at commit 7e8f5c2).
  - After: a copy of that file with its viewer, the text of the page's last `<script>` element, replaced by the
    new `target/review/viewer.js`. This is done once, by hand or with a throwaway script, and nothing of it is
    committed.
  - Opened side by side in a browser, the two pages look the same for a part with its connection points and its
    grid shown, and for a hinge and a ball joint at each of their stops, and the new one gives no error in the
    browser's console.
  - If the new `viewer.js` is byte for byte the old one, that alone shows the page is unchanged, and there is
    nothing to compare in a browser.

## Alternatives considered

- **Renaming `x`, `y` and `z`** to longer names. It follows the rule with no exception to write down, but the
  arithmetic in `solid` and `outerCubes` gets harder to read. Rejected by the owner.
- **Adding eslint** so that its `id-length` setting holds the exception. A new tool and a new gate for one
  exception in one file.
- **Moving all of `main.rs`'s logic into the library.** It is what the rule would want in full, but it is a far
  larger change than the finding asks for, with more to review and no change in behavior to show for it.
- **Rewording the `dead_code` reason in all 33 files** to one that never goes stale, such as "each test file
  uses only some of the shared helpers". It would touch files this work otherwise leaves alone, to
  replace reasons that are still true.
- **Building the whole release to check the page** (GATE-2). It converts every part, which takes 20 minutes and
  more, and the page's data does not depend on the viewer.
- **One shared `cuboid` for all five test files.** It would need options for the result's type and the order of the
  faces, so it would be harder to read than the copies it replaces.
- **Sharing only the helpers the review named,** or those and the ones in files already being edited. The smaller
  change, but the next review would raise the rest. The owner chose to share all that can be.

## Risks

- **The review page breaks without a gate noticing.** `npm run viewer:types` catches a name that is not imported
  or is imported only as a type but used as a value; GATE-2 covers the rest.
- **A moved function changes behavior.** Both move with nothing in their bodies changed but paths, and the
  command-line tests in `tests/build.rs` and `tests/package.rs` still run them through the program.
- **A shared helper changes what a test checks.** Each shared body is the one the copies have today, and GATE-1
  keeps every test.
- **A conflict with other work.** The open work item 2026-12-18-release-index-says-dirty changes the build
  workflow, `tests/workflows.rs` and the "Releasing" section of `CONTRIBUTING.md`. This work changes only
  another section of that last file, so the two can merge in either order.

## Left to the builder

- The wording of the comments, the `dead_code` reasons and the sentence in `CONTRIBUTING.md`.
- The names of the shared helpers, where a clearer one than today's helps, such as for `run` or `part`.
- The order of the changes and how they are split into commits.
