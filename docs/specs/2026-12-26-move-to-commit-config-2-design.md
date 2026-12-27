# Move to commit-config 2.0.0

<!-- cspell:ignore tyres -->

**Status:** draft.

**Work item:** 2026-12-27-move-to-commit-config-2. No issue.

**Amends:** `docs/specs/2026-12-20-shared-commit-config-design.md` ("the earlier spec"), which put this
repository on version 1.2.0 of the same package:

- Its requirements MSG-1 to MSG-5, SPELL-1, SPELL-2, SPELL-7, DOC-1 to DOC-3 and CHK-1 to CHK-3 describe the
  old setup, and the requirements here take their place. MSG-2a still holds, and so do SPELL-3 to SPELL-6 for
  the text of the documents they changed; the word list of SPELL-6 moves (SET-1). Its live check, CHK-4, was for
  that work and is done. Of the tests its CHK-3 asks for, the one that every Node tool is pinned to one exact
  version stays as it is.
- Three of its non-goals are reversed: requiring a check before a merge to `main` (GATE-1), checking spelling
  when a commit is made, and checking the spelling of file names. The first is the owner's decision. The other
  two come with 2.0.0, which offers no way to turn them off; the owner was shown both.

Terms used below:

- *The owner* is the repository's maintainer. *Session's call* marks a choice made by the assistant session
  that wrote this spec; the owner can change it while reviewing.
- *The package* is `@dabay6/commit-config`, a public npm package (<https://github.com/dabay6/commit-config>)
  with the commit message and spelling rules every dabay6 repository shares. Version 2.0.0 brings its own copies
  of commitlint, which checks the form of a commit message, and cspell, a spell checker. *The README* is the
  package's.
- *The check* is its command `npx --no-install dabay6-commit-config check`. It checks that the package is set up
  as the README says, the spelling of every file git tracks and of each file's path, and, on a pull request, the
  message of each commit.
- *The trial* is a throwaway clone of `main` at `b816c2f`, in which the package was installed, set up and given
  the settings below on 2026-12-26. The check passed there with 0 problems, on 223 files.

## Intent

The package exists so that every dabay6 repository checks commit messages and spelling by the same rules. On
1.2.0 the rules are shared, but each repository still wires them up itself. Here that is a hook installed by husky, a
tool that turns on git hooks kept in a repository; `commitlint.config.mjs`; `cspell.json`; a word list; a `spell`
script; three development dependencies; two CI steps; two Dependabot exceptions; and five tests that hold it all in
place.

Version 2.0.0 does that work itself. A repository installs it, runs one command, adds one CI step and edits one
file. The owner asked for the move because "the latest version handles more of the work than it did before".
`biome-config` and `eslint-config`, two other dabay6 repositories, have already moved. The owner's rule for every
repository on the package is that it is used the one way its README gives, with nothing of the repository's own
outside `commit-config.jsonc`.

## Goals, non-goals and anti-goals

**Goals:**

- This repository uses 2.0.0 as the README sets out, and its settings are all in `commit-config.jsonc`.
- What is checked today stays checked: every file, every message, and nothing under `docs/` skipped.
- A pull request that fails CI cannot be merged by accident.

**Non-goals:**

- Changing the text of any existing spec or plan. None needs it.
- Removing the cspell comments already in specs, plans, `tests/ldraw.rs` and `tests/names.rs`, which allow a word or
  a pattern, or turn the check off for a quoted passage. The README names only some of the forms used here; the
  trial showed that all of them still work. The owner's rule is about how the package is set up, not about these.
  (Session's call, shown to the owner.)
- Changing the converter, the part data or how a release is built.

**Anti-goals,** failures even if it technically works:

- A wrapper script, an extra config file or a copy of one of the package's rules: a way of using the package that
  is this repository's own.
- A file skipped, or a word allowed, only because the check refused it.

## Requirements

### The package

- **PKG-1** `@dabay6/commit-config` is a development dependency pinned to exactly `2.0.0`, with
  `package-lock.json` updated. The files its `setup` command writes are committed unchanged: `cspell.config.mjs`,
  `.githooks/commit-msg`, `.githooks/pre-commit` and `.githooks/.gitattributes`. `setup` also changes the
  `prepare` script in `package.json` to `dabay6-commit-config hooks`.
- **PKG-2** The old setup is deleted: `.husky/`, `.cspell/`, `cspell.json`, `commitlint.config.mjs`, the `spell`
  script, and the development dependencies `husky`, `@commitlint/cli` and `cspell`. Two traces of it stay on each
  machine, neither tracked by git nor part of the pull request: `.husky/_/`, a folder husky generated, and the
  line naming it in `yak.json`, the settings file of the owner's work tracker. Both do no harm once `npm ci` has
  run (see Risks), and the owner can delete them.
- **PKG-3** In `.github/dependabot.yml`, the exceptions for `@commitlint/cli` and `cspell` go, with the part of the
  comment that explains them. The exception for `@types/node` and the `three` group stay.

### Settings

`setup` creates `commit-config.jsonc` with only a `$schema` line. The settings below are added to it by hand, in the
form the README's "Settings" section shows, each a list at the top level of the file.

- **SET-1** `words` in `commit-config.jsonc` holds the 57 words of `.cspell/brick-part-data.txt` except `dabay`,
  which nothing needs any more: the package allows it. That leaves 56, in alphabetical order. A word this
  work's own text needs and the check does not know is added only when it is a real name or term.
- **SET-2** `britishWords` holds `!COLOUR` and `Physical_Colour`, names in LDraw's file format that cannot change.
  LDraw is the open library of brick shapes the part data is made from. These two replace the two patterns in
  `cspell.json`, for which 2.0.0 has no setting.
- **SET-3** `skip` holds `by-hand/sources.json`, `references/points/**` and `references/shapes/**`. They hold
  data and not prose, `cspell.json` skips them today, and without this the trial found over 2,400 problems in
  them. No other `skip` entry is needed: the other ten paths `cspell.json` skips are ones git does not track,
  ones the package always skips (such as lock files), or files PKG-2 deletes.
- **SET-4** `exceptions` holds one entry, which allows the British word `tyres` in
  `docs/specs/2026-12-22-tyres-on-wheels-and-glass-in-frames-design.md`. The word is in that file's name, which
  the check now reads. (Session's call, shown to the owner.) The entry is
  `{ "files": ["<that path>"], "britishWords": ["tyres"] }`.
- **SET-5** `commit-config.jsonc` holds no comments, so that the tests can read it as they read any JSON file. The
  reasons for its entries are in this spec. (Session's call.)

### CI

- **CI-1** In `.github/workflows/ci.yml`, the `commits` job runs the check in place of `dabay6-commit-check`. It
  is named "Spelling and commit messages", and it runs on every event `ci.yml` does, not only on pull requests:
  on a push to `main` it checks the setup and the files, and there are no messages to check. Its other steps stay
  as they are, with the full history (`fetch-depth: 0`), `npm ci --ignore-scripts`, and this repository's pinned
  actions and Node version, which `tests/workflows.rs` partly enforces. (A job of its own is the session's call,
  so that a misspelling and a failing test show as separate results.)
- **CI-2** The `gates` job loses its spelling step and is named "Format, lint, test and check the viewer". Its
  other steps do not change.
- **CI-3** The comments in `ci.yml` that describe the old steps are brought up to date. One beside the
  jobs says that a ruleset on GitHub names both, so renaming either means changing it there too.

### Tests

The owner approved the three deletions, since the project's rules let no code be removed without that.

- **TEST-1** Three tests in `tests/settings.rs` are deleted:
  - `dependabot_leaves_new_majors_of_commitlint_and_cspell_to_the_shared_package`, which has nothing left to
    check after PKG-3;
  - `commit_messages_follow_the_shared_rules_in_a_hook_that_npm_ci_installs` and
    `cspell_takes_its_rules_from_the_shared_package_and_adds_the_project_word_list`, whose subject the check
    covers: it refuses changed hooks, a missing `prepare` script, and any other cspell or commitlint config.
- **TEST-2** `cspell_skips_no_file_under_docs` in `tests/settings.rs` is rewritten, and renamed to fit: `skip` in
  `commit-config.jsonc` is exactly the three entries of SET-3. The package cannot know that this repository skips
  no document, and looking for `docs/` alone would miss an entry such as `**/*.md`.
- **TEST-3** `every_commit_message_of_a_pull_request_is_checked` in `tests/workflows.rs` is rewritten: the
  `commits` job has no condition, checks out the full history, and runs the check. The package cannot check that
  CI runs it.
- **TEST-4** The module comments of both files say what their tests now cover.

### What CONTRIBUTING.md and package.json say

- **DOC-1** In `CONTRIBUTING.md`, "The gates" lists `npx --no-install dabay6-commit-config check` in place of
  `npm run spell`. There are still six commands.
- **DOC-2** "Spelling" says:
  - the check reads the files git tracks, so a new file is read once it is staged;
  - where a refused word goes: corrected or respelled first; a real name or term in `words`; a British spelling that
    cannot change in `britishWords`, its plural and possessive as entries of their own; and a word only some files
    need in `exceptions` or in a `cspell:ignore` comment;
  - what it says today about updates of the package and about approved specs, with its meaning unchanged;
  - after a major update of the package, such as one Dependabot proposes, run
    `npx --no-install dabay6-commit-config setup` on the update's branch and commit what it changes. The check fails
    until then.
- **DOC-3** "What you need" and "Commit messages" say:
  - two hooks run at each commit: one checks the message, the other the spelling of the staged files;
  - a contributor runs `npm ci` to turn them on, in every clone and every worktree, and runs it again whenever
    `package-lock.json` changes;
  - what happens to a commit before that: in a fresh clone nothing is checked, and git says nothing; in a new
    worktree of a clone that has the hooks on, every commit is refused, and the refusal says to run `npm ci`;
  - a word refused in a message is handled as in a file, in `words` or `britishWords`. `exceptions` and
    `cspell:ignore` comments do not count for messages. This replaces the sentence that sends such a word to
    `.cspell/brick-part-data.txt`;
  - how to check a branch's messages by hand, which the check does only when told the commits:
    `npx --no-install dabay6-commit-config check --from origin/main --to HEAD`.
- **DOC-4** "The gates" says that GitHub requires both CI jobs before a merge to `main`, through a ruleset that names
  them (GATE-1), so a renamed job has to be renamed there too. The sentence becomes true when the owner does GATE-1,
  right after the merge.
- **DOC-5** The `description` in `package.json` stays as it is: it names the spelling and commit message checks, not
  the tools behind them.

### The pull request

- **PR-1** Its description, written when it is opened, tells whoever has a clone to run `npm ci` once after pulling
  the merge, in each clone and each worktree still in use. It also gives the owner the steps of GATE-1, to do right
  after the merge.

### After the merge

The work is done when its pull request is merged. GATE-1 is for the owner to do then, and no part of building or
validating the work.

- **GATE-1** Both CI jobs, "Spelling and commit messages" and "Format, lint, test and check the viewer", are
  required to pass before a pull request can be merged to `main`. (Owner's decision.) A ruleset is GitHub's set of
  rules for a branch. `main` has one now, "protect default branch", which belongs to the `dabay6` organization and
  covers its other repositories too, so it can't name this repository's jobs. The owner adds a second, for this
  repository alone, as `eslint-config` has:
  - in the repository's Settings, Rules, Rulesets, a new branch ruleset for the default branch;
  - with "Require status checks to pass" and both job names, from GitHub Actions;
  - with "Require branches to be up to date before merging" off, since it would make every open pull request wait for
    a fresh CI run after each merge (session's call);
  - with organization administrators allowed to bypass it on pull requests, as they are in the organization's
    ruleset. Each ruleset has its own list of who may, so it has to be added (session's call).

### Checks

- **CHK-1** On the branch's last commit, the six commands of DOC-1 pass, and so does the check when it is given
  the branch's commits, with `--from origin/main --to HEAD`.
- **CHK-2** The live check, what a person does to see the change working. In a checkout where `npm ci` has run:
  - a commit with the message `Bad Message` is refused, and the refusal names the rules it broke;
  - a commit whose subject holds a British spelling is refused, and the refusal names the American one;
  - a commit that stages a file with a misspelled word is refused, and the refusal names the file and the word;
  - a good commit is made.

  On this work's pull request, both CI jobs run and pass. (Once the owner has done GATE-1, the page of the next pull
  request marks both as required.)

## Alternatives considered

- **Stay on 1.2.0.** Nothing is broken today. Rejected: the owner wants every repository on the package set up
  the same way, and the wiring kept here is what 2.0.0 takes over.
- **Run the check as a step of `gates`,** as spelling is today. It would save one job and one name to require.
  Rejected: one red result would then stand for a misspelling, a bad message or a failing test alike.
- **Add a third job that passes only when the other two do,** and require that one, as `biome-config` does. Jobs could
  then be renamed or added without a change on GitHub. Rejected for now: it is one more job to stand for two
  names, and this repository has rarely changed its jobs. (Session's call.)
- **Require only the spelling and message job,** which is all the README asks for. Rejected by the owner: a
  misspelling would block a merge and a failing test would not.
- **Rewrite all five tests.** They run in `cargo test`, without the check. Rejected: two would repeat what the
  package checks about itself, and one would have nothing to check.
- **Rename the file of SET-4** to the American spelling. Rejected: two plans and a spec name it by its path, and
  they are finished documents.
- **Remove the cspell comments and list their words in `commit-config.jsonc`,** as `biome-config` did. Rejected:
  it would edit about twenty files, most of them finished specs and plans, and allow everywhere what one file
  needs.

## Risks

- **Clones and worktrees that have not run `npm ci` since the merge check nothing, silently.** Git finds the hooks
  through one setting, `core.hooksPath`, that all worktrees of a clone share. Until `npm ci` runs, it points at
  husky's leftover folder, whose script accepts every commit once `.husky/commit-msg` is gone. PR-1 and DOC-3
  say to run it, and CI checks every pull request.
- **`npm ci` on a branch from before the move turns the new hooks off** for the whole clone, for the same reason.
  Running `npm ci` in a moved checkout puts it right.
- **While this work is built, other checkouts of the same clone go unchecked.** `setup` in the work's worktree
  points the shared setting at `.githooks`, which `main` lacks until the merge. CI still checks their pull
  requests.
- **A new worktree refuses every commit until `npm ci` has run there.** This is the reverse of today, when it
  accepts any message. The refusal says what to run, and so does DOC-3.
- **Every commit takes longer,** about 3.4 seconds by the README's figure, against 1.8 with the old hook, and can
  be refused for a misspelling in a staged file. The owner was shown this cost.
- **A CI failure that is not the change's fault holds up every pull request,** Dependabot's included, and those of the
  "Update sources" workflow, which proposes newer versions of the part libraries. The bypass in GATE-1 is the way out.
  That workflow's commit message was tried against the rules and passes, and its pull requests do start CI.
- **Two pull requests that each pass can fail together on `main`,** since neither has to be up to date with the other.
  CI runs on `main` after each merge and shows it. This is so today.
- **A CI run started by hand checks no messages,** since it belongs to no pull request, yet reports under the same job
  name. Started on a pull request's branch, it might stand in for that pull request's own result; how GitHub weighs
  the two was not tried. Only someone who can write to the repository can start one, so this is accepted.
- **GATE-1 is forgotten.** Then a failing pull request can still be merged, as today, and the sentence of DOC-4 is
  untrue. PR-1 puts the steps where the owner merges.
- **Renaming a job later would leave a required check that never reports,** and block every merge until the
  ruleset names the new one. DOC-4 says so, and so do the comments of CI-3.
- **Pull requests open at the merge** still run the old commands until their branches are updated, and lack the
  new job name that GATE-1 requires. Dependabot rebases its own; any other is updated from `main`.
- **The edited workflow has not run on GitHub.** The trial ran the check, the hooks and the message check, but not
  `ci.yml`. This work's own pull request is its first run, before anything is required.

## Left to the builder

- How the work is split into commits, in one pull request. The README gives the order: install, `setup`, move the
  settings, delete the old setup, then the check. Every commit in the branch has to follow the package's message
  rules, since CI reads them all; the six commands have to pass on the last one only.
- The wording of the comments and of the `CONTRIBUTING.md` text. A sentence that gives cspell's comment for turning
  the check off by name has the same effect as the comment, and the check then refuses the file.
