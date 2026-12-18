# Contributing

## What you need

- Rust, at the one exact version `rust-toolchain.toml` names. With `rustup` installed, `cargo` fetches that
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check and the review page's viewer. Run `npm ci` once to install them.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. The Node tools are pinned the same way in `package.json`, with `package-lock.json` committed.

## The gates

Six commands. All six pass before a change is reviewable, and CI runs them on every pull request.

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
npm run spell
npm run viewer:types
npm run viewer:test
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

### The review page's viewer

The review page each build makes (CHK-9 in the design spec) draws its parts with three.js, through the
TypeScript in `review/`. `npm run viewer` bundles it, with three.js, into the one script
`target/review/viewer.js`, which the `build` command reads and puts in the page; a build refuses to start
without it. `npm run viewer:types` checks its types with TypeScript, and `npm run viewer:test` runs its tests
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.

## Releasing

A data release is built by the **Build a release** workflow, started by hand from the Actions tab on the
default branch with the release's version, `MAJOR.MINOR.PATCH`, as its only input. MAJOR is the index's format
version; MINOR goes up when the pins change, and PATCH when only the converter does; the first release of a
format version is `<format>.0.0`, and this format's is `2.0.0`. The workflow refuses a version that already has a release or does not follow the latest published
release, and makes nothing while a draft data release is waiting. One build runs at a time; one more may
wait, and starting a third replaces the one waiting.

The build only reads the repository. When it passes, its second job, the only one that can write, makes a
draft release `v<version>` holding four files: `part-data-<version>.zip`, `SHA256SUMS`, `run-report.json` and
`review.html`. A build that fails makes no release; its files are kept with the run for seven days.

To publish a draft:

1. Download `review.html` from the draft and open it. Check that the draft holds exactly the files the page
   lists, the archive with the SHA-256 the page gives, then look over the parts.
2. Read `run-report.json`: the parts that failed an output, the checks set against the release before, and
   the run's peak memory.
3. Publish the draft, or delete it. A published release is never edited: no file is replaced and no tag moved.

The repository has release immutability turned on in its settings (General, Releases), so GitHub refuses any
change to a published release's files or tag. A release can still be deleted, as the sources workflow does to
the sources release of a pins pull request closed without merging, and its tag is never used again.
