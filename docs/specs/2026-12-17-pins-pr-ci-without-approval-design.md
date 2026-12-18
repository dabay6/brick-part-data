# Run CI on the pins pull request without approving it by hand

**Status:** draft.

**Work item:** 2026-12-15-pins-pr-ci-without-approval. No issue.

**Amends:** nothing. It works within RUN-6 and SRC-4 of
`docs/specs/2026-12-14-part-data-converter-design.md` and changes neither.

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
among the pull request's checks. This was first seen on pull request #6 (`sources-2026-12-15-1`).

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

- **APP-1** A GitHub App made only for brick-part-data is installed on this repository alone. Its
  repository permissions are Contents: read and write, and Pull requests: read and write. Metadata:
  read, which GitHub always grants, is the only other permission. It has no webhook. (Owner's
  decision: its own App, not a shared one.)
- **APP-2** The App's client ID and private key are kept in a GitHub environment whose deployment
  branches are limited to `main`: the client ID as an environment variable, the private key as an
  environment secret. They are not repository-level secrets or variables. (Owner's decision.) The
  names are the session's call: the environment `pins`, the variable `PINS_APP_CLIENT_ID`, and the
  secret `PINS_APP_PRIVATE_KEY`.
- **APP-3** `CONTRIBUTING.md` gains a section on the "Update sources" workflow's App. It lists, in
  order, every step the owner takes in GitHub's settings: create the App with the APP-1 permissions
  and no webhook, install it on this repository only, generate a private key, create the APP-2
  environment limited to `main`, and store the **Client ID** (not the App ID) and the private key
  file's whole contents under the APP-2 names. It also says the repository setting "Allow GitHub
  Actions to create and approve pull requests" can now be turned off, since nothing opens a pull
  request with `GITHUB_TOKEN`. It names the environment, variable and secret exactly as the workflow
  uses them. (The steps are the owner's request; the exact contents are the session's call.)

### The pins pull request

- **PR-1** The `pull-request` job in `sources.yml` names the APP-2 environment and gets an
  installation token from the App with `actions/create-github-app-token`, using its `client-id` and
  `private-key` inputs. The action is pinned to a full commit with its version in a comment beside
  it, as `tests/workflows.rs` requires. It sets neither `owner` nor `repositories`, so the token
  reaches only this repository.
- **PR-2** The token is obtained before `actions/checkout` runs and is given to checkout as its
  `token`, so the `git push` of `sources/<release>` uses the App's token, not `GITHUB_TOKEN`. `gh pr
  create` uses the same token. The session's call: reviewers found that checkout otherwise saves
  `GITHUB_TOKEN` in the git config, and the push would ignore a token given only to `gh`.
- **PR-3** The `gh workflow run ci.yml` line, the comment above it, and the job's `actions: write`
  permission are removed. The job's own `GITHUB_TOKEN` keeps only `contents: read`, since every
  write is done with the App's token. The job stays in `tests/workflows.rs`'s list of jobs allowed
  to write (`WRITERS`) only if it still grants a write permission. Otherwise it is taken off that
  list.
- **PR-4** If the App's token cannot be obtained (the environment, variable or secret is missing,
  the key is wrong, or the App is not installed), the workflow fails before the `release` job makes
  the sources release and its tag. A job that also names the APP-2 environment and obtains a token
  must succeed before `release` starts. Its failure ends the run with nothing released. The
  session's call: reviewers found that a late failure leaves a release with no pull request, which
  `sources-closed.yml` never deletes.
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
  write (SRC-7). Giving it a token that can write would break that. Rejected in favor of a job of
  its own (PR-4).

## Risks

- **The App's key leaks.** It reaches only this repository, with Contents and Pull requests write
  (APP-1). It is readable only by jobs that name the `main`-only environment (APP-2). The owner
  revokes it by deleting the key in the App's settings and generating a new one.
- **Someone edits `sources.yml` on `main` to misuse the token.** Anyone who can change `main` can
  already change the workflows that use `GITHUB_TOKEN`. The App adds no new access beyond that.
- **GitHub changes how App-opened pull requests are treated.** The behavior is documented (Intent).
  If it changes, CI can still be started by hand through `workflow_dispatch` (CI-1), and CHK-2 would
  show the problem on the next pins pull request.
- **The App is missing or misconfigured.** The run fails before anything is released (PR-4). The
  failing step's log names the token action, and `CONTRIBUTING.md` (APP-3) says what to set.
- **The workflow is started from a branch other than `main`.** The environment refuses the job, and
  PR-4 stops the run before a release is made. The workflow is meant to run from `main`.
- **The App needs to push a change to a workflow file.** It doesn't: the job changes only
  `sources/pins.json`. A push that changed `.github/workflows/` would need the Workflows permission,
  which the App does not have.

## Left to the builder

- The name and display name of the PR-4 check job, and whether `release` waits on it alone or on
  both it and `fetch`.
- The version of `actions/create-github-app-token`: its latest release at the time of the plan,
  pinned to that release's commit.
- The wording of the `CONTRIBUTING.md` section and of the reworded `ci.yml` comment. Any new words go
  in the spelling list if the spelling gate needs them.
- Whether `tests/workflows.rs` gets a test of its own for PR-1 to PR-4 (for example, that no job runs
  `gh workflow run`, or that the `pull-request` job names the environment). It is not required.
