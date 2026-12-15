//! RUN-1: the sources commands, run as the workflows run them.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

use zip::write::SimpleFileOptions;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn write_zip(path: &Path, name: &str, contents: &str) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    writer.start_file(name, SimpleFileOptions::default()).unwrap();
    writer.write_all(contents.as_bytes()).unwrap();
    writer.finish().unwrap();
}

#[test]
fn next_tag_reads_existing_tags_from_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let tags = dir.path().join("tags.txt");
    fs::write(&tags, "sources-2026-12-15-1\nsources-2026-12-15-2\n").unwrap();
    let output = run(&[
        "sources",
        "next-tag",
        "--date",
        "2026-12-15",
        "--tags",
        tags.to_str().unwrap(),
    ]);
    assert!(output.status.success());
    assert_eq!(text(&output), "sources-2026-12-15-3\n");
}

#[test]
fn pin_then_verify_a_download() {
    let dir = tempfile::tempdir().unwrap();
    let dl = dir.path().join("dl");
    fs::create_dir(&dl).unwrap();
    write_zip(
        &dl.join("complete.zip"),
        "ldraw/parts/3001.dat",
        "0 Brick  2 x  4\n0 !LDRAW_ORG Part UPDATE 2026-03\n",
    );
    write_zip(&dl.join("shadow-library.zip"), "lib/3001.dat", "0 shadow\n");
    for name in [
        "parts.csv.gz",
        "colors.csv.gz",
        "part_mappings.csv.gz",
        "color_mappings.csv.gz",
        "part_relationships.csv.gz",
    ] {
        fs::write(dl.join(name), name).unwrap();
    }
    fs::write(
        dl.join("10030-1.mpd"),
        "0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n",
    )
    .unwrap();
    let models = dir.path().join("models.txt");
    fs::write(&models, "# set models\n10030-1.mpd\n\n").unwrap();
    let pins = dir.path().join("pins.json");

    let output = run(&[
        "sources",
        "pin",
        "--dir",
        dl.to_str().unwrap(),
        "--release",
        "sources-2026-12-15-1",
        "--date",
        "2026-12-15",
        "--shadow-commit",
        "0123456789abcdef0123456789abcdef01234567",
        "--shadow-date",
        "2026-09-10",
        "--shadow-covers",
        "2026-03",
        "--models",
        models.to_str().unwrap(),
        "--out-pins",
        pins.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(dl.join("README.md").is_file());
    assert_eq!(fs::read_to_string(dl.join("SHA256SUMS")).unwrap().lines().count(), 8);

    let verify = |dir: &Path| {
        run(&[
            "sources",
            "verify",
            "--pins",
            pins.to_str().unwrap(),
            "--dir",
            dir.to_str().unwrap(),
        ])
    };
    assert!(verify(&dl).status.success());
    fs::write(dl.join("parts.csv.gz"), "changed").unwrap();
    let failed = verify(&dl);
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("parts.csv.gz: checksum"));
}

#[test]
fn unpack_refuses_an_unsafe_archive() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("bad.zip");
    write_zip(&archive, "../evil.dat", "x");
    let dest = dir.path().join("out");
    let output = run(&[
        "sources",
        "unpack",
        "--archive",
        archive.to_str().unwrap(),
        "--dest",
        dest.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(!dir.path().join("evil.dat").exists());
}
