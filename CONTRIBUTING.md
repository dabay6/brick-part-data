# Contributing

## What you need

- Rust, at the one exact version `rust-toolchain.toml` names. With `rustup` installed, `cargo` fetches that
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check only. Run `npm ci` once to install it.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. cspell is pinned the same way in `package.json`, with `package-lock.json` committed.

## The gates

Four commands. All four pass before a change is reviewable, and CI runs them on every pull request.

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
npm run spell
```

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

cspell checks every file Git does not ignore, in American English. `cspell.json` flags British spellings and
gives the American one. A word cspell does not know is corrected, or, when it is a real name or term, added to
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
