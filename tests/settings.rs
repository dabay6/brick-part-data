//! The formatting and lint settings CONTRIBUTING.md describes: rustfmt's width, clippy's pedantic group, the
//! compiler's `missing_docs`, the panic and unsafe lints, every dependency pinned to one exact version, the spell
//! checker's word list, and Dependabot moving each pin.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn rustfmt_reads_the_edition_and_a_120_column_width() {
    assert_eq!(read("rustfmt.toml"), "edition = \"2024\"\nmax_width = 120\n");
}

#[test]
fn cargo_toml_turns_on_pedantic_missing_docs_and_the_panic_and_unsafe_lints() {
    assert!(read("Cargo.toml").contains(concat!(
        "\n[lints.rust]\nmissing_docs = \"warn\"\nunsafe_code = \"deny\"\n\n",
        "[lints.clippy]\npedantic = { level = \"warn\", priority = -1 }\n",
        "undocumented_unsafe_blocks = \"warn\"\nunwrap_used = \"warn\"\n",
    )));
}

#[test]
fn every_dependency_is_pinned_to_one_exact_version() {
    let manifest = read("Cargo.toml");
    let mut table = "";
    for line in manifest.lines() {
        if line.starts_with('[') {
            table = line;
            continue;
        }
        if !matches!(table, "[dependencies]" | "[dev-dependencies]") || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let version = line
            .split_once("version = \"")
            .or_else(|| line.split_once("= \""))
            .map(|(_, rest)| rest);
        assert!(
            version.is_some_and(|v| v.starts_with('=')),
            "not pinned with `=`: {line}"
        );
    }
}

#[test]
fn dependabot_moves_the_crates_the_spell_checker_the_actions_and_the_toolchain() {
    let config = read(".github/dependabot.yml");
    for ecosystem in ["cargo", "npm", "github-actions", "rust-toolchain"] {
        assert!(
            config.contains(&format!("- package-ecosystem: {ecosystem}\n")),
            "dependabot does not move {ecosystem}"
        );
    }
}

#[test]
fn cspell_reads_the_project_word_list_and_pins_its_own_version() {
    let config = read("cspell.json");
    assert!(config.contains("\"path\": \"./.cspell/brick-part-data.txt\""));
    let manifest = read("package.json");
    let version = manifest
        .split_once("\"cspell\": \"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(version, _)| version);
    assert!(
        version.is_some_and(|v| {
            let parts: Vec<&str> = v.split('.').collect();
            parts.len() == 3
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        }),
        "cspell is not pinned to one exact version: {version:?}"
    );
}
