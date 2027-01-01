# Contributing

## What you need

- Rust, at the one exact version `rust-toolchain.toml` names. With `rustup` installed, `cargo` fetches that
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check, the review page's viewer, and the checks of each commit, so every
  commit needs it. Run `npm ci` in every clone and every worktree before the first commit there: it installs the
  tools and turns on the commit hooks.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. The Node tools are pinned the same way in `package.json`, with `package-lock.json` committed.

## The gates

Six commands. All six pass before a change is reviewable, and CI runs them on every pull request.

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
npx --no-install dabay6-commit-config check
npm run viewer:types
npm run viewer:test
```

CI runs them in two jobs, "Format, lint, test and check the viewer" and "Spelling and commit messages". A ruleset
on GitHub requires both, by name, before a merge to `main`, so a job renamed in `ci.yml` has to be renamed in the
ruleset too.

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

`npx --no-install dabay6-commit-config check` checks every file Git tracks, its name included, in American
English; a new file is checked once it is staged. The rules come from
[`@dabay6/commit-config`](https://github.com/dabay6/commit-config), the package every dabay6 repository shares,
with a list of British spellings to refuse and the American one to use for each. `commit-config.jsonc` adds only
what belongs to this repository, and holds no comments, since a test reads it as JSON.

- A word the check does not know is corrected, or, when it is a real name or term, added to `words`, in
  alphabetical order.
- A word on the British list is respelled; `words` cannot allow it. A real name that cannot change goes in
  `britishWords`, its plural and possessive as entries of their own.
- A word that only some files need goes in `exceptions`, with those files, or in a `cspell:ignore` comment in the
  file itself.
- An update of the package can refuse text that passed before. Fix the text in the update's own pull request.
- After a major update of the package, such as one Dependabot proposes, run
  `npx --no-install dabay6-commit-config setup` on the update's branch and commit what it changes. The check
  fails until then.
- When the check comes to refuse a word in an approved spec whose work is merged, correct the spelling alone, in
  an ordinary commit, and change nothing else in it. A spec whose work is still open needs the owner's
  correction instead.

### The review page's viewer

The review page each build makes (CHK-9 in the design spec) draws its parts with three.js, through the
TypeScript in `review/`. `npm run viewer` bundles it, with three.js, into the one script
`target/review/viewer.js`, which the `build` command reads and puts in the page; a build refuses to start
without it. `npm run viewer:types` checks its types with TypeScript, and `npm run viewer:test` runs its tests
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.

In this TypeScript, a variable or parameter has a one-letter name only when it is `_` for a value not used, `i`,
`j` or `k` for a loop's index, or `x`, `y` or `z` for a coordinate along that axis.

## Commit messages

A commit message is `type(scope): subject`, such as `fix(package): keep an empty folder out of the archive`. The
rules come from `@dabay6/commit-config`, and its
[README](https://github.com/dabay6/commit-config#what-it-checks) lists them. They include the spelling: a refused
word is handled as in a file, in `words` or `britishWords`, but what only some files allow does not count here.

Two git hooks run at each commit: one checks its message, the other the spelling of the staged files. CI checks
every commit of a pull request. Run `npm ci` to turn the hooks on, in every clone and every worktree, and again
whenever `package-lock.json` changes. Until then:

- In a fresh clone, git checks nothing and says nothing, and a mistake shows only in CI.
- In a new worktree of a clone that has the hooks on, every commit is refused, and the refusal says to run
  `npm ci`.

The check reads messages by hand only when it is told which commits. For those of a branch:

```bash
npx --no-install dabay6-commit-config check --from origin/main --to HEAD
```

A refusal names each rule the message broke. The package's README says
[how to fix a refused message](https://github.com/dabay6/commit-config#fixing-a-refused-message).

## Releasing

A data release is built by the **Build a release** workflow, started by hand from the Actions tab on the
default branch with the release's version, `MAJOR.MINOR.PATCH`, as its only input. MAJOR is the index's format
version; MINOR goes up when the pins change, and PATCH when only the converter does; the first release of a
format version is `<format>.0.0`, and this format's is `2.0.0`. The workflow refuses a version that already has a release or does not follow the latest published
release, and makes nothing while a draft data release is waiting. One build runs at a time; one more may
wait, and starting a third replaces the one waiting.

The workflow compiles the converter before it downloads anything, and stops first if its checkout holds
anything that is not committed. The release's index would otherwise say that it was built from uncommitted
changes (`dirty: true`), and a published index can't be put right. The run lists the files; the fix is a change
to the workflow, so that nothing writes them before the compile.

The build only reads the repository. When it passes, its second job, the only one that can write, makes a
draft release `v<version>` holding four files: `part-data-<version>.zip`, `SHA256SUMS`, `run-report.json` and
`review.html`. A build that fails makes no release; its files are kept with the run for seven days.

To publish a draft:

1. Download `review.html` from the draft and open it. Check that the draft holds exactly the files the page
   lists, the archive with the SHA-256 the page gives, then look over the parts, and the joints at their
   stops: the two halves touch at each, and do not go into each other. A ball can show slightly inside its
   socket where its tilt is that of the ball turned a quarter about its stem. Look too at each tire on its
   wheel and each glass in its frame, listed with the joints, the tire or glass see-through: it sits where a
   real one does. The text beside it says whether an LDraw assembly has the two together, and agrees. The
   list's groups, one for each category and one for the joints, start closed, all but the first: "Open every
   group", above the first heading, opens them all. Press it before searching the page for a part by its
   number, since a browser's search may not look inside a closed group. Read what the page says above those
   buttons of what the build found that its rules for tubes do not cover, when it says anything there.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, the
   joints whose stops moved, the ball joints under `uneven` and `small`, and the run's peak memory. Under
   `tubes`, read `finds`, what the build found that its rules for tubes do not cover, which the review page
   shows too; `dropped`, the tubes a part draws out of shape; and `other_points`, the parts whose points
   other than tube points are not those of the release before, in content or in order. In a release built
   from the same sources as the one before, `other_points.parts` is 0, and `changes.json` counts no joint
   added, removed or changed. Under `fits`, read `out_of_place`, the LDraw assemblies that have a tire or glass
   elsewhere than its points put it; `alone`, the points placed by hand that no part joins; `other_groups`, the
   assemblies whose two halves are of different groups; and `unlisted`, the parts whose own Shadow Library point
   is now used but is of a group not listed in `by-hand/points.json`. Under `prints`, read `turns`, the
   prints whose listed turn from their plain part is in doubt, and `unused_turns`, the listed prints whose
   turn was not used, with why: either may need its entry in `src/tables/names.rs` changed. A listed print
   can also be under `unresolved`, when its file could not be read. Read `renames_unused_corrections`, the old
   names whose placement is no longer corrected, with why: each says what to do with its entry in
   `src/tables/renames.rs`. `counts` gives the number of files in
   the archive and of names in `lookup.json`, for anyone who checks a release by them. It also gives what
   `search.json` holds: `search_parts`, the parts to pick; `search_numbers`, the numbers that lead to them; and
   `search_without_print`, the numbers of prints that lead to a plain part. A fall in one after a sources update
   means that a search finds less than before. `growth.search` gives the file's size, which stands for the time a
   program takes to read it.
3. Publish the draft, or delete it. A published release is never edited: no file is replaced and no tag moved.
   Only its notes may be corrected, when they or its files say something wrong.

The repository has release immutability turned on in its settings (General, Releases), so GitHub refuses any
change to a published release's files or tag. A release can still be deleted, as the sources workflow does to
the sources release of a pins pull request closed without merging, and its tag is never used again.

## The pins App

The "Update sources" workflow (`.github/workflows/sources.yml`) pushes its pins branch and opens its pull
request as a GitHub App made only for this repository, so GitHub runs CI on the pull request without anyone
clicking "Approve and run". A pull request opened with the workflow's own token would wait for that approval.

The App's client ID and private key are kept in the repository's `pins` environment, which only `main` may
use. Only the workflow's `release` and `pull-request` jobs name it: `release` makes a token first, so a missing
or wrong App stops the run before anything is released, and `pull-request` uses its token to push and open the
pull request. Each run therefore shows two deployments to `pins`.

### Setting it up

Do steps 1 to 5 before the change that brings in the App is merged, so the first run after the merge finds it
ready. Do step 6 only after that merge: until then, the workflow on `main` opens its pull request with its own
token, and would fail after making its release.

1. **Create the App.** In the `dabay6` organization's Settings, under Developer settings, GitHub Apps, choose
   New GitHub App.
   - GitHub App name: `dabay6-brick-part-data-pins`. App names are unique across GitHub; if that one is
     taken, any free name works.
   - Homepage URL: `https://github.com/dabay6/brick-part-data`.
   - Leave Callback URL and Setup URL empty.
   - Webhook: clear the Active box. GitHub asks for a webhook URL while it is checked.
   - Repository permissions: Contents, Read and write; Pull requests, Read and write. Leave every other
     permission at No access. Metadata, Read-only, is added by GitHub and stays.
   - Where can this GitHub App be installed: Only on this account.
2. **Install it.** On the App's page, choose Install App, install it on `dabay6`, and pick Only select
   repositories with `brick-part-data` alone.
3. **Make its private key.** On the App's General settings page, under Private keys, choose Generate a private
   key. GitHub downloads a `.pem` file. On the same page, note the **Client ID**, not the App ID.
4. **Create the environment and limit it to `main`.** In this repository's Settings, Environments, create
   `pins`, or open it if a run has already made it, since GitHub creates an environment a job names, with no
   rules. Under Deployment branches and tags, choose Selected branches and tags and add the one rule `main`.
   Add no required reviewers and no wait timer: either would bring back a hand approval. Set the rule before
   the next step, so the key is never readable from another branch.
5. **Store the two values in `pins`.** Add an environment variable `PINS_APP_CLIENT_ID` holding the Client ID,
   and an environment secret `PINS_APP_PRIVATE_KEY` holding the whole `.pem` file, its first and last lines
   included. Then delete the downloaded file. Store neither as a repository variable or secret, which any
   workflow on any branch could read.
6. **After the merge, turn off the old setting.** In this repository's Settings, Actions, General, clear
   "Allow GitHub Actions to create and approve pull requests". Nothing opens a pull request with the
   workflow's own token any more. If the organization's own Actions settings already turn it off and lock it,
   there is nothing to do.

To replace a leaked key, delete it on the App's General settings page, generate a new one, and store it as in
step 5.

### When a run fails

- **The "Check the pins App" step fails.** The App, its installation, its permissions, the `pins` environment or
  one of its two values is missing or wrong, or the run was started from a branch other than `main`. Nothing
  was released. Fix what the step's log names, using the steps above, and start the workflow again from `main`.
- **The "Open the pins pull request" job fails after the release was made.** If the branch
  `sources/<release>` was not pushed, choose Re-run failed jobs on the run. Otherwise delete that branch and
  that release by hand, then start "Update sources" again: the tag stays, so the next run takes the next
  number.
