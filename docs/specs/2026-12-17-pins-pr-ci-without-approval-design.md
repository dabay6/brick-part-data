# Run CI on the pins pull request without approving it by hand

**Status:** draft.

**Work item:** 2026-12-15-pins-pr-ci-without-approval. No issue.

**Amends:** nothing. It works within RUN-6 and SRC-4 of
`docs/specs/2026-12-14-part-data-converter-design.md` and changes neither.

"Owner's decision" and "the session's call" mark who made each choice in the design conversation,
whose record is kept on the work item above; "reviewers found" names a point raised by the fresh
readers who reviewed the idea and this spec.

## Intent

The "Update sources" workflow (`.github/workflows/sources.yml`) is started by hand. It fetches and
checks the sources, makes a `sources-YYYY-MM-DD-N` prerelease, and its last job, "Open the pins pull
request" (`pull-request`), commits the new `sources/pins.json` on a branch `sources/<release>`,
pushes it and opens a pull request. That job does all of this with `GITHUB_TOKEN`, the token GitHub
gives every job.

GitHub runs CI (`.github/workflows/ci.yml`, triggered by `pull_request`) for a pull request opened
with `GITHUB_TOKEN`, but holds the run as "action required" until someone with write access clicks
"Approve and run". GitHub's documentation says so: a pull request created or updated with
`GITHUB_TOKEN` "creates workflow runs in an approval-required state"
(<https://docs.github.com/en/actions/writing-workflows/choosing-when-your-workflow-runs/triggering-a-workflow>,
"Triggering a workflow from a workflow"). To work around this, the job also runs
`gh workflow run ci.yml --ref sources/<release>`. That run passes, but its result does not show
among the pull request's checks. The held run and the missing checks were first seen on pull
request #6 (`sources-2026-12-15-1`).
The comments in `sources.yml` (above `gh workflow run`) and `ci.yml` (on `workflow_dispatch`) still
say GitHub starts no run for such a pull request; that was GitHub's earlier behavior, and this work
removes or rewords both comments (PR-3, CI-1).

The owner wants each pins pull request to get its CI checks with no one approving anything, because
approving every pin by hand is a chore that adds nothing. The same documentation page says that a
token from a GitHub App installation, used instead of `GITHUB_TOKEN`, "lets `pull_request`
workflows run automatically (without the approval prompt)". This work makes the pull-request job
push and open the pull request with such a token. It also writes down how the owner creates the App,
since the App is set up outside the repository.

A **GitHub App** is an identity that GitHub lets you create, with its own permissions, and install on
chosen repositories. A workflow can exchange the App's private key for a short-lived **installation
token** that acts as the App. A GitHub **environment** is a named set of secrets and variables,
configured under the repository's Settings, that only jobs which name it can read. It can be limited
to certain branches.

## Goals, non-goals and anti-goals

**Goals:**

- A pins pull request opened by the "Update sources" workflow gets its CI run at once, with no
  "Approve and run", and the run's checks show on the pull request.
- The App's private key can be read only by the jobs that need it, and only when the workflow runs
  from `main`.
- The owner can create and connect the App by following written steps, with every name to type
  given exactly.

**Non-goals:**

- Changing how the sources are fetched, checked, pinned or released (SRC-1 to SRC-7).
- Changing `sources-closed.yml`, which deletes an unmerged sources release with `GITHUB_TOKEN`.
- Merging the pins pull request automatically.
- Reusing an existing GitHub App. The owner keeps one App per use.

**Anti-goals,** failures even if it technically works:

- The App's key is readable by CI or by any workflow run from a branch other than `main`.
- The App can reach any repository other than brick-part-data, or has more than Contents and Pull
  requests write access.
- A missing or broken App leaves behind a sources release with no pull request.
- CI can no longer be started by hand.

## Requirements

### The App and its setup

- **APP-1** A GitHub App made only for brick-part-data is installed on this repository alone. It is
  owned by the `dabay6` organization, which owns the repository, and is created there (the
  organization's Settings, Developer settings, GitHub Apps) with "Where can this GitHub App be
  installed?" set to "Only on this account". It is named `dabay6-brick-part-data-pins` (App names
  are unique across GitHub; any free name works if that one is taken), its Homepage URL is
  `https://github.com/dabay6/brick-part-data`, and it has no callback URL and no setup URL. Its repository permissions are Contents: read and write, and Pull requests: read and write. Metadata:
  read, which GitHub always grants, is the only other permission. It has no webhook. (Owner's
  decision: its own App, not a shared one. The owning account, name and URLs are the session's
  call.)
- **APP-2** The App's client ID and private key are kept in a GitHub environment whose deployment
  branches are limited to `main` ("Deployment branches and tags" set to "Selected branches and tags",
  with the one rule `main`), and with no other protection rule: no required reviewers and no wait
  timer, either of which would bring back a hand approval. The client ID is stored as an environment
  variable and the private key as an environment secret. When a job names an environment that does
  not exist yet, GitHub creates it with no branch rule and no secrets, so the `main` rule is set
  before the key is stored. They are not repository-level secrets or variables. (Owner's decision.) The
  names are the session's call: the environment `pins`, the variable `PINS_APP_CLIENT_ID`, and the
  secret `PINS_APP_PRIVATE_KEY`.
- **APP-3** `CONTRIBUTING.md` gains a section on the "Update sources" workflow's App. It lists, in
  order, every step the owner takes in GitHub's settings: create the App with the APP-1 permissions
  and no webhook (clearing the webhook's "Active" box, since GitHub's form requires a webhook URL
  while it is checked), install it on this repository only, generate a private key, create the APP-2
  `pins` environment (or open it, if a run has already created it) and set its `main` rule, and
  only then store the **Client ID** (not the App ID) and the private key
  file's whole contents under the APP-2 names. Its last step turns off the repository setting "Allow
  GitHub Actions to create and approve pull requests" (Settings, Actions, General), since nothing
  opens a pull request with `GITHUB_TOKEN` any more; CHK-2 is run with it off. If the organization's
  own Actions settings already turn it off and lock it, the step has nothing to do. The section says when
  each step happens: every step but the last is done before this work is merged, so the first run
  after the merge finds the App ready; the setting is turned off only after the merge, since the
  workflow on `main` before the merge still opens its pull request with `GITHUB_TOKEN` and would
  fail at `gh pr create` after making its release. It names the environment, variable and secret exactly as the workflow
  uses them, and says that each run of the workflow shows two deployments to that environment, one
  for each job that names it. (The steps are the owner's request; the exact contents are the session's call.)

### The pins pull request

- **PR-1** The `pull-request` job in `sources.yml` names the APP-2 environment and gets an
  installation token from the App with `actions/create-github-app-token`, using its `client-id` and
  `private-key` inputs, and asks for only `permission-contents: write` and
  `permission-pull-requests: write`, so the token holds those two permissions and nothing else, and
  minting fails when the App was installed without them. These inputs and that behavior are from the
  action's README (<https://github.com/actions/create-github-app-token>), which the builder checks
  against the pinned release. The action is pinned to a full commit with its version in a comment
  beside it, as `tests/workflows.rs` requires. It sets neither `owner` nor `repositories`, so the token
  reaches only this repository.
- **PR-2** The token is obtained before `actions/checkout` runs and is given to checkout as its
  `token`, so the `git push` of `sources/<release>` uses the App's token, not `GITHUB_TOKEN`. `gh pr
  create` uses the same token. The session's call: reviewers found that checkout otherwise saves
  `GITHUB_TOKEN` in the git config, and the push would ignore a token given only to `gh`.
- **PR-3** The `gh workflow run ci.yml` line, the comment above it, and the job's `actions: write`
  permission are removed. The job's own `GITHUB_TOKEN` keeps only `contents: read`, since checkout,
  the push and `gh pr create` all use the App's token. (`contents: read` may be more than the
  artifact download needs, but it costs nothing and rules out a first live run failing after the
  release exists.) Because that token no longer writes, the job is taken out of the list of jobs
  allowed to write in `tests/workflows.rs` (`WRITERS`). The comment on that list and the file's
  opening comment are reworded to say the job writes through the App, which the CHK-1a tests
  guard.
- **PR-4** If the App's token cannot be obtained (the environment, variable or secret is missing,
  the key is wrong, or the App is not installed), the workflow fails before the sources release and
  its tag are made. The `release` job, already one of the jobs RUN-6 lets write, also names the
  APP-2 environment, and its first step obtains a token from the App with the same two permissions
  as PR-1, so a missing App or one installed without those permissions fails there; the job then
  stops before `gh release create`. The token is not used for anything else. No new job is added,
  so the jobs that can write stay those RUN-6 names. The session's call: reviewers found that a late failure leaves a release with no
  pull request, which `sources-closed.yml` never deletes, and that a separate check job holding the
  App's token would be one more job able to write.
- **PR-5** The pins commit's author stays `github-actions[bot]`. The author does not affect which
  workflow runs start. (The session's call.)

### CI

- **CI-1** `ci.yml` keeps its `workflow_dispatch` trigger. Its comment is reworded to say the trigger
  lets CI be started by hand on any branch, not that the sources workflow uses it. (Owner's
  decision.)

### Checks

- **CHK-1** `cargo test` passes, including every test in `tests/workflows.rs`: each job names its
  permissions, only the jobs in `WRITERS` write, no `${{ }}` is pasted into a `run:` command, and
  every action is pinned to a full commit.
- **CHK-1a** `tests/workflows.rs` gains tests that: the only jobs naming the `pins` environment are
  `release` and `pull-request` in `sources.yml`; a step uses `actions/create-github-app-token` only
  in a job that names that environment; and the `pull-request` job runs no `gh workflow run`. The
  pinning test is widened to check every `uses:` line, not only those written `- uses:`, so a step
  written with `name:` first is checked too, as the new token steps may well be. So a later edit
  that hands the App's token to another job, or brings back the hand-started CI run, fails `cargo
  test`. (The session's call.)
- **CHK-2** The owner's live check: after the App is set up (APP-3), a run of "Update sources" opens
  a pins pull request whose CI check appears and runs without anyone approving it.

## Alternatives considered

- **Keep `GITHUB_TOKEN` and approve each run by hand.** This is what happens today. Rejected because
  it is the chore this work removes.
- **Keep `gh workflow run ci.yml`.** That run passes but does not show among the pull request's
  checks, so the reviewer can't see the result from the pull request. Rejected.
- **A personal access token instead of an App.** It acts as the owner, usually reaches every
  repository the owner can, and expires on a schedule a person must track. An App's token is scoped
  to one installation and lasts an hour. Rejected.
- **Reuse an existing GitHub App.** Rejected by the owner, who keeps one App per use so that a
  leaked key reaches only one repository.
- **Store the key as a repository secret.** Any workflow on any branch, CI on a pull request
  included, can read a repository secret, so anyone who can push a branch could act as the App.
  That would get around the per-job write limits of RUN-6. Rejected by the owner in favor of an
  environment limited to `main`.
- **Remove `ci.yml`'s `workflow_dispatch` trigger.** Only the sources workflow used it. Rejected by
  the owner, who keeps it so CI can be started by hand on any branch.
- **Check the App in the `fetch` job.** That job handles downloaded files and must not be able to
  write (SRC-7). Giving it a token that can write would break that. Rejected in favor of the
  `release` job's first step (PR-4).
- **A separate job that checks the App before `release`.** It would hold a token that can write, so
  it would be one more writing job beyond those RUN-6 names. Rejected in favor of the `release`
  job's first step (PR-4).

## Risks

- **The App's key leaks.** It reaches only this repository, with Contents and Pull requests write
  (APP-1). It is readable only by jobs that name the `main`-only environment (APP-2). The owner
  revokes it by deleting the key in the App's settings and generating a new one.
- **Someone edits `sources.yml` on `main` to misuse the token.** Anyone who can change `main` can
  already change the workflows that use `GITHUB_TOKEN`. The App adds no new access beyond that.
- **GitHub changes how App-opened pull requests are treated.** The behavior is documented (Intent).
  If it changes, CI can still be started by hand through `workflow_dispatch` (CI-1), and CHK-2 would
  show the problem on the next pins pull request.
- **The App is missing or misconfigured.** The run fails before anything is released (PR-4). A
  missing environment is created empty by GitHub, so the token step finds no key and fails the
  same way. The failing step's log names the token action, and `CONTRIBUTING.md` (APP-3) says what
  to set.
- **The workflow is started from a branch other than `main`.** The environment's `main` rule
  (APP-2) refuses the job, and
  PR-4 stops the run before a release is made. The workflow is meant to run from `main`.
- **The `pull-request` job fails for another reason after the release exists** (a network error, a
  branch of that name already there). This is as today: the release is left with no pull request.
  The `CONTRIBUTING.md` section says how to recover. If the branch `sources/<release>` was not
  pushed, re-run the failed job ("Re-run failed jobs"). Otherwise delete that branch and that
  release by hand, as SRC-4 allows, and start "Update sources" again; the tag stays, and the next
  run takes the next number.
- **The App needs to push a change to a workflow file.** It doesn't: the job changes only
  `sources/pins.json`. A push that changed `.github/workflows/` would need the Workflows permission,
  which the App does not have.

## Left to the builder

- The name of the PR-4 token step in `release`.
- The version of `actions/create-github-app-token`: its latest release at the time of the plan,
  pinned to that release's commit.
- The wording of the `CONTRIBUTING.md` section and of the reworded `ci.yml` comment. Any new words go
  in cspell's word list, `.cspell/brick-part-data.txt` (the spelling gate in `CONTRIBUTING.md`), if
  cspell does not know them.
- How the CHK-1a tests find an action's name and a job's environment in the parsed workflow.
