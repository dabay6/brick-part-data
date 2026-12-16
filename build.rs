//! Records what the program is built from, for the index of every build it makes (OUT-1a): the
//! commit, whether the working tree had uncommitted changes, and the Rust toolchain. Each is empty
//! when git or the compiler cannot say.

use std::collections::BTreeSet;
use std::env;
use std::process::Command;

/// What a command printed, trimmed, when it ran and succeeded.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() {
    let git = |args: &[&str]| output("git", args);
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    let dirty = git(&["status", "--porcelain"]).map_or("", |status| if status.is_empty() { "false" } else { "true" });
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let toolchain = output(&rustc, &["--version"]).unwrap_or_default();
    println!("cargo:rustc-env=BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=BUILD_DIRTY={dirty}");
    println!("cargo:rustc-env=BUILD_TOOLCHAIN={toolchain}");
    let mut paths: BTreeSet<String> = ["build.rs", "Cargo.toml", "Cargo.lock", "src"]
        .map(str::to_owned)
        .into();
    // Each top-level file and folder holding a file git does not ignore, so that a change anywhere
    // `git status` looks, not only in src/, reaches BUILD_DIRTY. Cargo scans a folder whole.
    if let Some(files) = git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]) {
        paths.extend(
            files
                .split('\0')
                .filter_map(|file| file.split('/').next())
                .map(str::to_owned),
        );
    }
    for path in paths.iter().filter(|path| !path.is_empty()) {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut watched = vec!["HEAD".to_owned(), "index".to_owned(), "packed-refs".to_owned()];
    watched.extend(git(&["symbolic-ref", "-q", "HEAD"]));
    for name in watched {
        if let Some(path) = git(&["rev-parse", "--git-path", &name]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}
