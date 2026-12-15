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
