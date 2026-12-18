# Run CI on the pins pull request without approving it by hand: implementation plan

**Goal:** The "Update sources" workflow pushes its pins branch and opens its pull request with a token from a GitHub App made for this repository, so CI runs on the pull request with no hand approval, and `CONTRIBUTING.md` says how the owner sets the App up.

**Architecture:** `sources.yml`'s `release` and `pull-request` jobs name a new `pins` environment, limited to `main`, which holds the App's client ID and private key. Each job's first step gets a token from the App with `actions/create-github-app-token`: in `release` only to fail before anything is released when the App is missing, in `pull-request` to check out, push and open the pull request. `tests/workflows.rs` gains tests that keep the App's token in those two jobs and keep the hand-started CI run out. `ci.yml` keeps `workflow_dispatch` with a reworded comment.

**Spec:** docs/specs/2026-12-17-pins-pr-ci-without-approval-design.md

**Implements:** APP-1 to APP-3, PR-1 to PR-5, CI-1, CHK-1, CHK-1a, CHK-2

One plan, one pull request. The App itself (APP-1, APP-2) is made by the owner by hand, outside the repository; this plan writes the steps for it (APP-3) and the workflow that uses it.

## Global constraints

- Every workflow grants nothing by default; each job names its permissions; only the jobs RUN-6 names have a write permission on `GITHUB_TOKEN`; no `${{ }}` in a `run:` command; every action pinned to a full commit with its version in a comment beside it (RUN-6, SRC-7, `tests/workflows.rs`).
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell` (American spelling).
- The environment is `pins`, the variable `PINS_APP_CLIENT_ID`, the secret `PINS_APP_PRIVATE_KEY` (APP-2).
- The token asks for only `permission-contents: write` and `permission-pull-requests: write`, and sets neither `owner` nor `repositories` (PR-1).
- No product name in any name, path or file name; no machine or person's computer named in anything committed.

## Decisions

- `actions/create-github-app-token` is pinned to v3.4.0, its latest release when this plan was written, at commit `f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc`. That release's `action.yml` has the `client-id`, `private-key` and `permission-contents` / `permission-pull-requests` inputs the spec names, marks `app-id` deprecated, and its `repositories` input defaults to the current repository when `owner` is unset. Session's call.
- The token step in `release` is named "Check the pins App" and has no `id`, since nothing reads its token; the one in `pull-request` is "Get the pins App's token", `id: app`. Each is the job's first step. Session's call.
- The tests read a job's environment from `environment:` written as a name or as `{ name: ... }`, and find the token action by a step's `uses:` starting with `actions/create-github-app-token@`. They also check that both App jobs make the token and that `pull-request`'s checkout is given `steps.app.outputs.token`, so PR-1, PR-2 and PR-4 are held by `cargo test`, not only by CHK-2. Session's call.
- The pinning test reads every line whose trimmed text starts with `uses: ` or `- uses: `, so a step written with `name:` first, as both new token steps are, is checked. Session's call.
- The workflow file changes and their tests go in one task: the tests fail on today's workflows and pass on the changed ones. The `CONTRIBUTING.md` section is the second task; its check is that the section's names are there and cspell passes on the file. Session's call.

## Review focus

- **The environment's branch rule is not in the repository.** Nothing here can test that `pins` is limited to `main`, has no reviewers and no wait timer (APP-2); only the owner's setup and CHK-2 show it. Task 2's steps order it before the key is stored.
- **The first live run.** That an App-opened pull request runs CI with no approval is GitHub's documented behavior, not something a test can show; CHK-2 (Task 3) is where it is seen.
- **The checkout's saved credentials.** `actions/checkout` keeps the token it is given in git's config for the rest of the job, so `git push` uses the App's token. The test checks the `token:` input is the App's; it cannot check git's behavior.

### Task 1: Push and open the pins pull request with the App's token

**Implements:** PR-1, PR-2, PR-3, PR-4, PR-5, CI-1, CHK-1, CHK-1a

**Test:** `cargo test --locked --test workflows`

**Files:**
- Modify: `tests/workflows.rs`
- Modify: `.github/workflows/sources.yml`
- Modify: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: the `pins` environment's `PINS_APP_CLIENT_ID` variable and `PINS_APP_PRIVATE_KEY` secret (set by the owner, Task 2).
- Produces: `sources.yml` whose `release` and `pull-request` jobs name `pins` and make the App's token; `pull-request` pushes and opens the pull request with it; `tests/workflows.rs` tests that hold this.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/workflows.rs
<<<<<<< find
//! RUN-6 and SRC-7: every workflow grants nothing by default, each job names its permissions, only
//! the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
=======
//! RUN-6 and SRC-7: every workflow grants nothing by default, each job names its permissions, only
//! the jobs that make or delete a sources release may write with the job's own token, and no command
//! has a workflow value pasted into it. Every action is pinned to a full commit, its version in a
//! comment beside it. The pins pull request is pushed and opened with the pins App's token, which only
//! the two jobs that name the `pins` environment make, and it starts no workflow by hand.
>>>>>>> replace
<<<<<<< find
/// The jobs allowed to write, as (workflow file, job).
const WRITERS: [(&str, &str); 3] = [
    ("sources.yml", "release"),
    ("sources.yml", "pull-request"),
    ("sources-closed.yml", "remove"),
];
=======
/// The jobs allowed to write with the job's own token, as (workflow file, job). The `pull-request`
/// job writes through the pins App instead, which [`APP_JOBS`] and its tests guard.
const WRITERS: [(&str, &str); 3] = [
    ("sources.yml", "release"),
    ("sources.yml", "pull-request"),
    ("sources-closed.yml", "remove"),
];

/// The environment holding the pins App's client ID and private key.
const APP_ENVIRONMENT: &str = "pins";

/// The jobs that name [`APP_ENVIRONMENT`] and make the App's token, as (workflow file, job).
const APP_JOBS: [(&str, &str); 2] = [("sources.yml", "release"), ("sources.yml", "pull-request")];

/// The action that makes the App's token, as a step's `uses:` begins.
const APP_TOKEN_ACTION: &str = "actions/create-github-app-token@";
>>>>>>> replace
<<<<<<< find
fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
=======
fn environment(job: &Yaml) -> Option<&str> {
    job["environment"]
        .as_str()
        .or_else(|| job["environment"]["name"].as_str())
}

fn makes_the_app_token(step: &Yaml) -> bool {
    step["uses"]
        .as_str()
        .is_some_and(|uses| uses.starts_with(APP_TOKEN_ACTION))
}

fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
>>>>>>> replace
<<<<<<< find
        for line in text.lines().filter(|line| line.trim_start().starts_with("- uses: ")) {
=======
        for line in text.lines().filter(|line| {
            let line = line.trim_start();
            line.starts_with("- uses: ") || line.starts_with("uses: ")
        }) {
>>>>>>> replace
<<<<<<< find
                "{name}: not pinned to a full commit with its version beside it: {line}"
            );
        }
    }
}
=======
                "{name}: not pinned to a full commit with its version beside it: {line}"
            );
        }
    }
}

#[test]
fn only_the_app_jobs_name_the_app_environment() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            let named = environment(job) == Some(APP_ENVIRONMENT);
            let app_job = APP_JOBS.contains(&(name.as_str(), job_name.as_str()));
            assert_eq!(
                named, app_job,
                "{name}: job {job_name} names the {APP_ENVIRONMENT} environment: {named}"
            );
        }
    }
}

#[test]
fn only_the_app_jobs_make_the_app_token_and_each_makes_it_first() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            let steps = job["steps"].as_vec().unwrap();
            if APP_JOBS.contains(&(name.as_str(), job_name.as_str())) {
                assert!(
                    makes_the_app_token(&steps[0]),
                    "{name}: job {job_name} must make the App's token first"
                );
                assert_eq!(steps[0]["with"]["permission-contents"].as_str(), Some("write"));
                assert_eq!(steps[0]["with"]["permission-pull-requests"].as_str(), Some("write"));
                assert_eq!(steps[0]["with"]["owner"].as_str(), None);
                assert_eq!(steps[0]["with"]["repositories"].as_str(), None);
            } else {
                assert!(
                    !steps.iter().any(makes_the_app_token),
                    "{name}: job {job_name} may not make the App's token"
                );
            }
        }
    }
}

#[test]
fn the_pins_pull_request_is_pushed_with_the_app_token_and_starts_no_workflow() {
    let (_, workflow) = workflows().into_iter().find(|(name, _)| name == "sources.yml").unwrap();
    let steps = workflow["jobs"]["pull-request"]["steps"].as_vec().unwrap();
    let checkout = steps
        .iter()
        .find(|step| {
            step["uses"]
                .as_str()
                .is_some_and(|uses| uses.starts_with("actions/checkout@"))
        })
        .unwrap();
    assert_eq!(
        checkout["with"]["token"].as_str(),
        Some("${{ steps.app.outputs.token }}")
    );
    for step in steps {
        if let Some(run) = step["run"].as_str() {
            assert!(
                !run.contains("gh workflow run"),
                "the pins pull request job starts a workflow by hand"
            );
        }
    }
}
>>>>>>> replace
```

The `WRITERS` list still names `pull-request` at this step, so the tests that fail are only the three new ones and nothing else changes yet; Step 3 takes it off once its write permission is gone.

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --locked --test workflows
```

Expected: `only_the_app_jobs_name_the_app_environment`, `only_the_app_jobs_make_the_app_token_and_each_makes_it_first` and `the_pins_pull_request_is_pushed_with_the_app_token_and_starts_no_workflow` fail; the other tests pass.

- [ ] **Step 3: Change the workflows**

```rust edit path=tests/workflows.rs
<<<<<<< find
const WRITERS: [(&str, &str); 3] = [
    ("sources.yml", "release"),
    ("sources.yml", "pull-request"),
    ("sources-closed.yml", "remove"),
];
=======
const WRITERS: [(&str, &str); 2] = [("sources.yml", "release"), ("sources-closed.yml", "remove")];
>>>>>>> replace
```

```yaml edit path=.github/workflows/sources.yml
<<<<<<< find
  release:
    name: Make the sources release
    needs: fetch
    runs-on: ubuntu-24.04
    permissions:
      contents: write
    steps:
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
=======
  release:
    name: Make the sources release
    needs: fetch
    runs-on: ubuntu-24.04
    environment: pins
    permissions:
      contents: write
    steps:
      # Stops the run before anything is released when the pins App is missing or lacks the two
      # permissions the pull-request job needs (CONTRIBUTING.md says how to set it up).
      - name: Check the pins App
        uses: actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc # v3.4.0
        with:
          client-id: ${{ vars.PINS_APP_CLIENT_ID }}
          private-key: ${{ secrets.PINS_APP_PRIVATE_KEY }}
          permission-contents: write
          permission-pull-requests: write

      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
>>>>>>> replace
<<<<<<< find
    needs: [fetch, release]
    runs-on: ubuntu-24.04
    permissions:
      actions: write
      contents: write
      pull-requests: write
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
=======
    needs: [fetch, release]
    runs-on: ubuntu-24.04
    environment: pins
    permissions:
      contents: read
    steps:
      # The branch is pushed and the pull request opened as the pins App, not with this job's token, so
      # GitHub runs CI on the pull request without asking for approval.
      - name: Get the pins App's token
        id: app
        uses: actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc # v3.4.0
        with:
          client-id: ${{ vars.PINS_APP_CLIENT_ID }}
          private-key: ${{ secrets.PINS_APP_PRIVATE_KEY }}
          permission-contents: write
          permission-pull-requests: write

      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          token: ${{ steps.app.outputs.token }}
>>>>>>> replace
<<<<<<< find
      - name: Open the pull request
        env:
          GH_TOKEN: ${{ github.token }}
=======
      - name: Open the pull request
        env:
          GH_TOKEN: ${{ steps.app.outputs.token }}
>>>>>>> replace
<<<<<<< find
            --body "Pins the sources kept in the $RELEASE release. Closing this without merging deletes that release; its tag stays, so its number is never used again."
          # GitHub starts no pull_request run for a push or pull request made with this job's token, so
          # this starts the gates on the branch, and their checks show on the pull request.
          gh workflow run ci.yml --ref "sources/$RELEASE"
=======
            --body "Pins the sources kept in the $RELEASE release. Closing this without merging deletes that release; its tag stays, so its number is never used again."
>>>>>>> replace
```

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # Started by the sources workflow on its pins pull request's branch, which pull_request misses.
  workflow_dispatch:
=======
  # Lets CI be started by hand on any branch, from the Actions tab.
  workflow_dispatch:
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --locked --test workflows
```

Expected: every test passes.

- [ ] **Step 5: Run the gates and commit**

```bash
yak stack format && yak stack check
cargo clippy --all-targets --locked -- -D warnings
git add tests/workflows.rs .github/workflows/sources.yml .github/workflows/ci.yml
git commit -m "ci(sources): open the pins pull request as the pins app"
```

Expected: no problem reported; clippy prints no warning; one commit.

### Task 2: Write down how to set up the pins App

**Implements:** APP-1, APP-2, APP-3

**Test:** `grep -q PINS_APP_PRIVATE_KEY CONTRIBUTING.md && npx cspell --no-progress CONTRIBUTING.md`

**Files:**
- Modify: `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the names Task 1's workflow uses: the `pins` environment, `PINS_APP_CLIENT_ID`, `PINS_APP_PRIVATE_KEY`.
- Produces: the steps the owner follows to make the App and the environment.

- [ ] **Step 1: Run the check and see it fail**

```bash
grep -q PINS_APP_PRIVATE_KEY CONTRIBUTING.md && npx cspell --no-progress CONTRIBUTING.md
```

Expected: exits non-zero, since the section is not there yet.

- [ ] **Step 2: Write the section**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
`.cspell/brick-part-data.txt`, one word a line in alphabetical order. The converter's approved design spec,
which an approval keeps as it was written, is the one file skipped.
=======
`.cspell/brick-part-data.txt`, one word a line in alphabetical order. The converter's approved design spec,
which an approval keeps as it was written, is the one file skipped.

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
>>>>>>> replace
```

- [ ] **Step 3: Run the check and see it pass**

```bash
grep -q PINS_APP_PRIVATE_KEY CONTRIBUTING.md && npx cspell --no-progress CONTRIBUTING.md
```

Expected: exits zero, with no unknown word.

- [ ] **Step 4: Commit**

```bash
yak stack format && yak stack check
git add CONTRIBUTING.md
git commit -m "docs(contributing): explain how to set up the pins app"
```

Expected: no problem reported; one commit.

### Task 3: See a pins pull request run CI with no approval

**Implements:** CHK-2

**Check:** After the App and the `pins` environment are set up as Task 2's section says (steps 1 to 5) and this branch is merged, start "Update sources" from `main`. The run makes its release and opens a pins pull request whose CI check, "Format, lint, test and spell", starts at once and shows on the pull request, with no "Approve and run". Then do step 6.

- [ ] **Step 1: The owner runs the check above.**
