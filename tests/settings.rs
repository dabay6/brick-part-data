//! The formatting and lint settings CONTRIBUTING.md describes: rustfmt's width, clippy's pedantic group, the
//! compiler's `missing_docs`, the panic and unsafe lints, every dependency pinned to one exact version, the spell
//! checker's shared rules and word list, the commit message rules and their hook, and Dependabot moving each pin.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap()
        .replace("\r\n", "\n")
}

fn read_json(path: &str) -> Value {
    serde_json::from_str(&read(path)).unwrap()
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
fn dependabot_leaves_new_majors_of_commitlint_and_cspell_to_the_shared_package() {
    let config = read(".github/dependabot.yml");
    for tool in ["\"@commitlint/cli\"", "cspell"] {
        assert!(
            config.contains(&format!(
                "- dependency-name: {tool}\n        update-types: [\"version-update:semver-major\"]\n"
            )),
            "dependabot proposes new majors of {tool}"
        );
    }
}

#[test]
fn commit_messages_follow_the_shared_rules_in_a_hook_that_npm_ci_installs() {
    assert!(read("commitlint.config.mjs").contains("\nexport default { extends: ['@dabay6/commit-config'] };\n"));
    assert_eq!(read_json("package.json")["scripts"]["prepare"], "husky");
    assert!(read(".husky/commit-msg").contains("\nnode node_modules/@commitlint/cli/cli.js --edit \"$1\"\n"));
}

#[test]
fn cspell_takes_its_rules_from_the_shared_package_and_adds_the_project_word_list() {
    let config = read_json("cspell.json");
    assert_eq!(config["import"], json!(["@dabay6/commit-config/cspell-base.json"]));
    assert!(
        config.get("flagWords").is_none(),
        "the British list is the package's, not copied here"
    );
    assert_eq!(
        config["dictionaryDefinitions"][0]["path"],
        "./.cspell/brick-part-data.txt"
    );
}

#[test]
fn cspell_skips_no_file_under_docs() {
    let config = read_json("cspell.json");
    for path in config["ignorePaths"].as_array().unwrap() {
        assert!(!path.as_str().unwrap().contains("docs/"), "cspell skips {path}");
    }
}

#[test]
fn every_node_tool_is_pinned_to_one_exact_version() {
    let manifest = read_json("package.json");
    for (name, version) in manifest["devDependencies"].as_object().unwrap() {
        let parts: Vec<&str> = version.as_str().unwrap().split('.').collect();
        assert!(
            parts.len() == 3
                && parts
                    .iter()
                    .all(|part| !part.is_empty() && part.chars().all(|digit| digit.is_ascii_digit())),
            "{name} is not pinned to one exact version: {version}"
        );
    }
}
