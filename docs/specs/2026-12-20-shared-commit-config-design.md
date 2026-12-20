# Commit message and spelling rules from the shared package

<!-- cspell:words octree unreviewed yakshaver -->

**Status:** draft.

**Work item:** 2026-12-18-commit-checks-like-yak-analyzer. No issue. It also covers
2026-12-18-move-to-shared-commit-config, abandoned as its duplicate.

**Amends:** no requirement of an earlier spec. It corrects the spelling of three earlier specs and
nothing else in them (SPELL-4).

"Owner's decision" and "the session's call" mark who made each choice in the design conversation,
whose record is kept on the work item above. A work item is how yakshaver, the tool that tracks this
project's specs and plans, keeps a piece of work; its record is outside the repository, and everything
needed from it is in this spec. "The work-items rule" is `.claude/rules/yak/work-items.md`.

## Intent

`@dabay6/commit-config` is a public npm package
(<https://github.com/dabay6/commit-config>) that holds one set of rules for every dabay6 repository:

- a configuration for **commitlint**, the tool that checks commit messages;
- settings for **cspell**, the spell checker, with a list of British spellings and the American
  spelling to use for each. They apply to commit messages as well as to files;
- `dabay6-commit-check`, a command that checks every commit of a pull request in CI.

This repository does not use it. Its commit messages are checked by nothing, and `cspell.json` carries
its own list of 50 British spellings, which lacks common ones such as the British forms of "color" and
"license". Copies like this one drift apart from repository to repository.

The owner: "nothing is wrong with the setup of brick-part-data, switching to using commit-config just
ensures that all projects using it conform to the same rules in regards to commitlint and cspell
rules." So this work replaces where the rules come from, and leaves the rest of the setup alone.

## Goals, non-goals and anti-goals

**Goals:**

- Commit messages follow the package's rules, checked when a commit is made and again on every pull
  request.
- The British spellings refused here are the package's list, with no copy in this repository.
- No file under `docs/` is skipped by the spelling check. Five plans turn it off for part of their
  text, with cspell's comment for that, to quote word lists and the descriptions of LDraw, the open
  library of brick shapes the part data is made from. In two of them the part is longer than meant,
  because a sentence naming the comment has the same effect as the comment. All five stay as they are:
  outside the quotes, the text of those two holds no British spelling, only some of LDraw's names.

**Non-goals** (the session's call, shown to the owner, except where marked):

- Requiring any check to pass before a merge to `main`. A pull request with a refused message shows a
  failed check, and GitHub still lets it merge.
- Checking spelling when a commit is made, beyond the commit message itself.
- Checking the spelling of file names.
- release-please, a tool that makes releases from commit messages. Data releases have their own
  workflow.
- Reworking the existing checks. (Owner's decision.)
- Rewriting history. 2 of the 217 commits on `main` break the rules, and they stay.

**Anti-goals,** failures even if it technically works:

- A rule of the package is copied into this repository or changed here.
- The text of an approved spec changes in anything but spelling.
- A message or word is let through by turning a rule off, where fixing the text would do.

## Requirements

### Commit messages

- **MSG-1** `package.json` gains `@dabay6/commit-config`, `@commitlint/cli` and `husky` as development
  dependencies, each pinned to one exact version, with `package-lock.json` updated. husky is the tool
  that installs git hooks from files in the repository. The package is at 1.2.0 or later. The file's
  `description`, which lists what its tools are for, gains the commit message check.
- **MSG-2** `commitlint.config.mjs` at the root extends `@dabay6/commit-config` and sets no rule of its
  own. The package also checks the spelling of each message, with its British list and with this
  repository's `cspell.json` on top. So a word allowed there, in `.cspell/brick-part-data.txt` or in
  `ignoreWords`, is allowed in messages too.
- **MSG-2a** The package leaves some commits unchecked, and this work changes none of that: merge
  commits, those git names `fixup!`, `squash!`, `amend!` or `Revert "…"`, and Dependabot's. A commit
  made with `--no-verify`, or on GitHub's website, gets past the hook and is checked by CI.
- **MSG-3** A git `commit-msg` hook, `.husky/commit-msg`, checks each message as it is written and
  refuses the commit when a rule is broken. It is the hook the package's README gives under "The hook".
  `package.json` gains the script `"prepare": "husky"`, which `npm ci` runs, and which makes git use the
  hook. What happens to a commit depends on the checkout:

  | The clone or worktree | What happens |
  |---|---|
  | `npm ci` has run since this change reached it | the message is checked |
  | it has, but Node or commitlint has since gone missing | the hook refuses the commit and says what to install; it never runs `npx`, which could fetch a package |
  | it has not | git finds no hook, and accepts any message without a word |

  The README says that in a fresh clone the hook refuses every commit. Tried in a new worktree, it does
  not: husky writes the folder git looks in, `.husky/_`, only when `npm ci` runs, and git ignores that
  folder, so a new checkout lacks it.
- **MSG-4** `.github/workflows/ci.yml` gains a second job, named "Commit messages", that runs
  `dabay6-commit-check` on pull requests only. It takes the steps of the job the package's README gives
  under "The CI check": the full history (`fetch-depth: 0`), `npm ci --ignore-scripts`, and
  `npx --no-install dabay6-commit-check`, where `--no-install` keeps `npx` from fetching anything. It
  follows this repository's own conventions, which `tests/workflows.rs` partly enforces: each action
  pinned to the full commit `ci.yml` already uses, Node 22.18.0, `permissions` of `contents: read` on the job, and the same
  runner as the `gates` job. It is a job in `ci.yml` and not a new workflow file, since those tests
  list the workflow files by name. (The session's call, after reviewers found that the README's job
  copied as it is would fail those tests.)
- **MSG-5** `.github/dependabot.yml` ignores major updates of `@commitlint/cli` and `cspell`, beside the
  entry that already does so for `@types/node`, with a comment saying why: the package supports
  commitlint 21, and checks messages with cspell 10. Either moves to a new major by hand, in the pull
  request where Dependabot brings a major version of the package that supports it.
  (The session's call.)

### Spelling

- **SPELL-1** `cspell.json` imports `@dabay6/commit-config/cspell-base.json`, and its own `flagWords`
  list is removed. The package's list holds every spelling the old one did.
- **SPELL-2** These stay as they are: the `npm run spell` command, its step in CI, the word list
  `.cspell/brick-part-data.txt`, the two exceptions for LDraw's own keywords (`ignoreRegExpList`), and
  every skipped path but the one in SPELL-3.
- **SPELL-3** `docs/specs/2026-12-14-part-data-converter-design.md` (the converter spec), the only
  document skipped today, is taken off `ignorePaths`. (Owner's decision.)
- **SPELL-4** The British spellings in three approved specs are changed to the American ones the
  package names, and nothing else in those files changes except the line in SPELL-5. The owner decided
  this for the first two; the third gained its one word on `main` after that, and following the same
  decision is the session's call. The counts are with package 1.2.0 and cspell 10.7.0, with the
  limit on repeats lifted (CHK-2):

  | Spec in `docs/specs/` | Spellings to change |
  |---|---|
  | `2026-12-14-part-data-converter-design.md` | 57 |
  | `2026-12-17-names-that-reach-a-shape-design.md` | 11 |
  | `2026-12-18-joint-stops-design.md` | 1 |

- **SPELL-5** Line 3 of `2026-12-17-names-that-reach-a-shape-design.md`, a `cspell:words` comment
  allowing two British spellings, is removed. It has no effect on words the package's list refuses.
- **SPELL-6** `octree` and `unreviewed`, two words in the converter spec that cspell does not know, are
  added to `.cspell/brick-part-data.txt`. (The session's call.)
- **SPELL-7** A real name with a British spelling that cannot change is allowed by adding it to
  `ignoreWords` in `cspell.json`, since the word list cannot allow a word on the
  British list. An entry allows the word in upper or lower case, but not its plural or possessive, which
  need entries of their own. Nothing needs this today.

### What CONTRIBUTING.md says

- **DOC-1** A new section on commit messages says:
  - the form `type(scope): subject`, with a link to the package's README for the full rules, not a
    copy of them;
  - that the hook checks each message as it is written, and CI checks every commit of a pull request,
    its spelling included; a real name cspell does not know goes in the word list, as for files;
  - that the hook exists only where `npm ci` has run since this change, so it is run in every clone
    and every worktree before the first commit, and again whenever `package-lock.json` changes.
    Without it git finds no hook and accepts any message, and the mistake shows only in CI;
  - where to read how to fix a refused message: the README's section on it, linked, which each refusal
    also links to.
- **DOC-2** "What you need" says Node is needed to commit as well, and that `npm ci` installs the
  hook.
- **DOC-3** The "Spelling" section says the British list comes from the package, says when a word goes
  in the word list and when in `ignoreWords` (SPELL-7), says an update of the package can refuse text
  that passed before, and no longer says that one file is skipped. It gives the rule for approved
  specs in its place: when the check comes to refuse a word in one whose work is merged, as that of
  the three in SPELL-4 is, the spelling alone is corrected, in an ordinary commit, and no other text
  changes. A spec whose work is still open gets the owner's correction instead, which yakshaver asks
  for. (The session's call, following the owner's decision in SPELL-4. The work-items rule that an
  approved spec is never rewritten still holds for what it says.)

### Checks

- **CHK-1** The six commands under "The gates" in `CONTRIBUTING.md` pass.
- **CHK-2** `npm run spell` finds nothing when cspell's limit on repeats is lifted. By default cspell
  reports a word at most five times per file, so a plain run can understate what is left;
  `maxDuplicateProblems` raises the limit. For this check, a second settings file that is not committed
  imports `./cspell.json` and sets it to 10000, and is passed as `npm run spell -- --config <file>`. It
  sits at the root, where the import and the skipped paths resolve as they do for `cspell.json`.
- **CHK-3** `cargo test` checks that `cspell.json` imports the package's settings and has no
  `flagWords`, that every development dependency in `package.json` is pinned to one exact version
  (today only cspell's pin is checked), that `commitlint.config.mjs` extends the package, that
  `package.json` has the `prepare` script and `.husky/commit-msg` runs commitlint, and that `ci.yml`
  has a job running `dabay6-commit-check`. These go beside the like tests in `tests/settings.rs` and
  `tests/workflows.rs`. (The session's call.)
- **CHK-4** The live check, what a person does to see the change working. In a checkout where `npm ci`
  has run, a commit with the message `Bad Message` is refused, naming the rules it broke; one whose
  subject holds a British spelling is refused, naming the American one; and one with a good message is
  made. On this work's own pull request, the "Commit messages" job runs and passes, so every commit on
  its branch follows the rules, the ones made before the hook existed included.

## Alternatives considered

- **Keep this repository's own rules, and add the missing spellings to its list.** Smaller, but the
  list would drift again, which is what the package exists to stop. Rejected.
- **Copy all the checks of the other dabay6 repositories,** with required checks on `main`, a spelling
  hook and file-name checks. This was the session's first proposal. Rejected because the owner's
  purpose is shared rules, and nothing is wrong with the setup here.
- **Check messages in CI only, with no hook.** This would spare the Rust work a need for Node at each
  commit, but a bad message would show only after a push, when fixing it means rewriting pushed
  commits. Rejected.
- **Leave the approved specs as written, and skip all three.** This keeps to the rule that an approved
  spec is not rewritten, which `CONTRIBUTING.md` gives as the reason for today's one skip. But each
  skipped file is one where no misspelling is found, and the list would grow. Rejected by the owner,
  for spelling only: the specs' meaning does not change.

## Risks

- **The hook is absent and nobody notices.** A new worktree has no hook until `npm ci` runs there, and
  git says nothing. The CI job checks the same rules on every pull request (MSG-4), and
  `CONTRIBUTING.md` says to run `npm ci` first (DOC-1).
- **Respelling changes something that is not prose,** such as a file name, a link or an identifier. The
  words found are all in running text or headings, and no link in the repository points at a respelled
  heading. The builder reads the change word by word before committing it.
- **An update of the package refuses text that passed before.** Its README says a minor version can.
  The version is pinned, and Dependabot proposes each update in a pull request, where the spelling
  check shows any new findings before it merges. New refusals in commit messages show only on the next
  commit.
- **commitlint or cspell moves to a major version the package does not support.** With commitlint 22
  `npm ci` fails, and with cspell 11 a word could pass in files and fail in messages while CI stays
  green. Dependabot does not propose either (MSG-5). A smaller cspell update can cause the same
  disagreement over a word or two, since the package pins its own cspell. That is accepted: the word is
  respelled or added to the word list.
- **The rules differ between repositories for a while,** since each pins its own version. They match
  again once each merges its Dependabot update.
- **An automated commit is refused.** The package does not check Dependabot's commits. The "Update
  sources" workflow commits with the message `build(sources): pin <release>`, which was tried against
  the rules and passes, and its job does not run `npm ci`, so it has no hook.
- **Every commit takes longer,** by about 1.8 seconds according to the package's README. Accepted.
- **Pull requests already open** when this merges have their commits checked the next time CI runs on
  them, and may need messages reworded.

## Left to the builder

- The exact versions in MSG-1: the latest releases that work together at the time of the plan. The
  package accepts commitlint 21 only.
- The wording and place of the `CONTRIBUTING.md` text, and of the comments in `ci.yml`.
- How the CHK-3 tests are written and named.
- The order of the commits, as long as the gates pass on each.
