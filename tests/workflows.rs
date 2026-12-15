//! RUN-6 and SRC-7: every workflow grants nothing by default, each job names its permissions, only
//! the jobs that make a release or open the pins pull request may write, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.

use std::fs;
use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader};

/// The jobs allowed to write, as (workflow file, job).
const WRITERS: [(&str, &str); 3] = [
    ("sources.yml", "release"),
    ("sources.yml", "pull-request"),
    ("sources-closed.yml", "remove"),
];

fn workflows() -> Vec<(String, Yaml)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut found: Vec<(String, Yaml)> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&path).unwrap();
            let mut docs = YamlLoader::load_from_str(&text).unwrap();
            (name, docs.remove(0))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
    workflow["jobs"]
        .as_hash()
        .unwrap()
        .iter()
        .map(|(name, job)| (name.as_str().unwrap().to_owned(), job))
        .collect()
}

#[test]
fn the_workflows_exist() {
    let names: Vec<String> = workflows().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["ci.yml", "sources-closed.yml", "sources.yml"]);
}

#[test]
fn every_workflow_grants_nothing_by_default() {
    for (name, workflow) in workflows() {
        let permissions = workflow["permissions"].as_hash();
        assert!(
            permissions.is_some_and(yaml_rust2::yaml::Hash::is_empty),
            "{name}: top-level permissions must be {{}}"
        );
    }
}

#[test]
fn only_the_named_jobs_may_write() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            let permissions = job["permissions"]
                .as_hash()
                .unwrap_or_else(|| panic!("{name}: job {job_name} names no permissions"));
            let writes = permissions.values().any(|level| level.as_str() == Some("write"));
            let allowed = WRITERS.contains(&(name.as_str(), job_name.as_str()));
            assert!(!writes || allowed, "{name}: job {job_name} may not write");
        }
    }
}

#[test]
fn no_command_has_a_workflow_value_pasted_into_it() {
    for (name, workflow) in workflows() {
        for (job_name, job) in jobs(&workflow) {
            for step in job["steps"].as_vec().unwrap() {
                if let Some(run) = step["run"].as_str() {
                    assert!(
                        !run.contains("${{"),
                        "{name}: job {job_name} pastes a workflow value into a command"
                    );
                }
            }
        }
    }
}

#[test]
fn every_action_is_pinned_to_a_full_commit() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for (name, _) in workflows() {
        let text = fs::read_to_string(dir.join(&name)).unwrap();
        for line in text.lines().filter(|line| line.trim_start().starts_with("- uses: ")) {
            let (_, reference) = line
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: no version: {line}"));
            let (commit, version) = reference.split_once(" # v").unwrap_or((reference, ""));
            assert!(
                commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()) && !version.is_empty(),
                "{name}: not pinned to a full commit with its version beside it: {line}"
            );
        }
    }
}
