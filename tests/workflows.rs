//! RUN-4 to RUN-7 and SRC-7: every workflow grants nothing by default, each job names its permissions,
//! only the jobs that make or delete a release may write with the job's own token, and no command has a
//! workflow value pasted into it. Every action is pinned to a full commit, its version in a comment beside it.
//! A build is started by hand with the version alone, one at a time, on a standard hosted runner, is
//! given the release before's archive and run report (CHK-14), and its draft release is made only
//! after it, with every asset. The pins pull request is pushed and opened with the pins App's token,
//! which only the two jobs that name the `pins` environment make, and it starts no workflow by hand.
//! Every CI run checks the spelling, and a pull request's commit messages with it, and CI's two jobs keep the
//! names a ruleset on GitHub requires. CLN-1 to CLN-5: the converter is compiled before anything is
//! downloaded into the checkout, right after a check that stops when the checkout is not clean.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use yaml_rust2::{Yaml, YamlLoader};

/// The jobs allowed to write with the job's own token, as (workflow file, job). The `pull-request`
/// job writes through the pins App instead, which [`APP_JOBS`] and its tests guard.
const WRITERS: [(&str, &str); 3] = [
    ("build.yml", "release"),
    ("sources.yml", "release"),
    ("sources-closed.yml", "remove"),
];

/// The environment holding the pins App's client ID and private key.
const APP_ENVIRONMENT: &str = "pins";

/// The jobs that name [`APP_ENVIRONMENT`] and make the App's token, as (workflow file, job).
const APP_JOBS: [(&str, &str); 2] = [("sources.yml", "release"), ("sources.yml", "pull-request")];

/// The action that makes the App's token, as a step's `uses:` begins.
const APP_TOKEN_ACTION: &str = "actions/create-github-app-token@";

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

fn workflow(name: &str) -> Yaml {
    workflows()
        .into_iter()
        .find(|(found, _)| found == name)
        .map_or_else(|| panic!("no workflow {name}"), |(_, workflow)| workflow)
}

fn jobs(workflow: &Yaml) -> Vec<(String, &Yaml)> {
    workflow["jobs"]
        .as_hash()
        .unwrap()
        .iter()
        .map(|(name, job)| (name.as_str().unwrap().to_owned(), job))
        .collect()
}

/// The commands of each step of the job that builds a release; empty for a step that runs an action.
fn build_commands() -> Vec<String> {
    workflow("build.yml")["jobs"]["build"]["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .map(|step| step["run"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn checks_the_checkout(commands: &str) -> bool {
    commands.contains("git status --porcelain")
}

/// Runs the clean check's own commands in `dir`, as GitHub runs a step.
fn run_the_clean_check(dir: &Path) -> Output {
    let check = build_commands()
        .into_iter()
        .find(|commands| checks_the_checkout(commands))
        .expect("a step checks that the checkout is clean");
    Command::new("bash")
        .args(["-e", "-c", &check])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn make_a_repository(dir: &Path) {
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn the_workflows_exist() {
    let names: Vec<String> = workflows().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["build.yml", "ci.yml", "sources-closed.yml", "sources.yml"]);
}

#[test]
fn a_build_is_started_by_hand_with_the_version_alone() {
    let build = workflow("build.yml");
    let triggers: Vec<&str> = build["on"]
        .as_hash()
        .unwrap()
        .keys()
        .map(|key| key.as_str().unwrap())
        .collect();
    assert_eq!(triggers, ["workflow_dispatch"]);
    let inputs: Vec<&str> = build["on"]["workflow_dispatch"]["inputs"]
        .as_hash()
        .unwrap()
        .keys()
        .map(|key| key.as_str().unwrap())
        .collect();
    assert_eq!(inputs, ["version"]);
}

#[test]
fn one_build_runs_at_a_time_and_one_more_waits() {
    let build = workflow("build.yml");
    assert_eq!(build["concurrency"]["group"].as_str(), Some("build"));
    assert_eq!(build["concurrency"]["cancel-in-progress"].as_bool(), Some(false));
}

#[test]
fn every_build_job_runs_on_a_standard_hosted_linux_runner() {
    let build = workflow("build.yml");
    for (job_name, job) in jobs(&build) {
        assert_eq!(job["runs-on"].as_str(), Some("ubuntu-24.04"), "job {job_name}");
    }
}

#[test]
fn the_draft_release_is_made_after_the_build_with_every_asset() {
    let build = workflow("build.yml");
    let release = &build["jobs"]["release"];
    assert_eq!(release["needs"].as_str(), Some("build"));
    let commands: String = release["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect();
    assert!(commands.contains("gh release create \"v$VERSION\" --draft"));
    for asset in [
        "\"part-data-$VERSION.zip\"",
        "SHA256SUMS",
        "run-report.json",
        "review.html",
    ] {
        assert!(commands.contains(asset), "the draft does not hold {asset}");
    }
}

#[test]
fn the_build_is_given_the_release_before_with_its_run_report() {
    let build = workflow("build.yml");
    let commands: String = build["jobs"]["build"]["steps"]
        .as_vec()
        .unwrap()
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect();
    assert!(
        commands.contains("--pattern run-report.json --dir previous"),
        "{commands}"
    );
    assert!(commands.contains("--previous-assets previous"), "{commands}");
}

#[test]
fn the_converter_is_compiled_once_in_a_checked_checkout_before_any_download() {
    let commands = build_commands();
    let compiles: Vec<usize> = (0..commands.len())
        .filter(|&step| commands[step].contains("cargo"))
        .collect();
    assert_eq!(compiles.len(), 1, "one step alone may run cargo: {commands:?}");
    let compile = compiles[0];
    assert!(
        compile > 0 && checks_the_checkout(&commands[compile - 1]),
        "the step right before the compile must check that the checkout is clean"
    );
    let download = commands
        .iter()
        .position(|commands| commands.contains("gh release download"))
        .expect("a step downloads a release");
    assert!(compile < download, "a release is downloaded before the compile");
}

#[test]
fn the_clean_check_passes_in_a_clean_checkout() {
    let dir = tempfile::tempdir().unwrap();
    make_a_repository(dir.path());
    let output = run_the_clean_check(dir.path());
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn the_clean_check_stops_and_names_a_stray_file() {
    let dir = tempfile::tempdir().unwrap();
    make_a_repository(dir.path());
    fs::write(dir.path().join("stray.txt"), "").unwrap();
    let output = run_the_clean_check(dir.path());
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("?? stray.txt"), "{stdout}");
    assert!(stdout.contains("running it again will not help"), "{stdout}");
}

#[test]
fn the_clean_check_stops_when_git_fails() {
    let dir = tempfile::tempdir().unwrap();
    let output = run_the_clean_check(dir.path());
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn every_ci_run_checks_the_spelling_and_a_pull_requests_commit_messages() {
    let ci = workflow("ci.yml");
    let job = &ci["jobs"]["commits"];
    assert_eq!(job["if"], Yaml::BadValue, "some runs skip the check");
    let steps = job["steps"].as_vec().unwrap();
    assert_eq!(
        steps[0]["with"]["fetch-depth"].as_i64(),
        Some(0),
        "the check needs the whole history"
    );
    assert!(
        steps
            .iter()
            .any(|step| step["run"].as_str() == Some("npx --no-install dabay6-commit-config check"))
    );
}

#[test]
fn the_ci_jobs_keep_the_names_the_ruleset_on_github_requires() {
    let ci = workflow("ci.yml");
    let names: Vec<&str> = ci["jobs"]
        .as_hash()
        .unwrap()
        .values()
        .map(|job| job["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "Format, lint, test and check the viewer",
            "Spelling and commit messages"
        ]
    );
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
        for line in text.lines().filter(|line| {
            let line = line.trim_start();
            line.starts_with("- uses: ") || line.starts_with("uses: ")
        }) {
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
    let workflow = workflow("sources.yml");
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
