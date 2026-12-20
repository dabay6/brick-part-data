//! SRC-6: unpacking refuses unsafe entries and oversized archives, and writes nothing when it does;
//! and the one folder an unpacked archive holds is found, or refused when there is not exactly one.

use std::fs;
use std::path::{Path, PathBuf};

use brick_part_data::sources::archive::{self, Limits};

#[expect(dead_code, reason = "these tests write zip archives, never a folder of files")]
mod common;
use common::{Entry, write_zip};

const ROOMY: Limits = Limits {
    max_entries: 100,
    max_bytes: 1024,
};

fn make_zip(dir: &Path, entries: &[Entry]) -> PathBuf {
    let path = dir.join("test.zip");
    write_zip(&path, entries);
    path
}

#[test]
fn unpacks_files_and_folders_into_an_empty_folder() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[
            Entry::Folder("ldraw/"),
            Entry::File("ldraw/parts/3001.dat", b"0 Brick  2 x  4\n"),
            Entry::File("ldraw/LDConfig.ldr", b"0 colors\n"),
        ],
    );
    let dest = dir.path().join("out");
    let files = archive::unpack_zip(&zip, &dest, ROOMY).unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(
        fs::read_to_string(dest.join("ldraw/parts/3001.dat")).unwrap(),
        "0 Brick  2 x  4\n"
    );
}

#[test]
fn refuses_a_parent_folder_part_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[Entry::File("ok.dat", b"1"), Entry::File("parts/../../evil.dat", b"2")],
    );
    let dest = dir.path().join("out");
    let error = archive::unpack_zip(&zip, &dest, ROOMY).unwrap_err();
    assert!(error.to_string().contains("`..`"), "{error}");
    assert!(!dest.exists());
}

#[test]
fn refuses_a_link_entry() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::Link("parts/link.dat", "/etc/passwd")]);
    let error = archive::check_zip(&zip, ROOMY).unwrap_err();
    assert!(error.to_string().contains("link"), "{error}");
}

#[test]
fn refuses_an_archive_over_the_entry_limit() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::File("a.dat", b"1"), Entry::File("b.dat", b"2")]);
    let limits = Limits {
        max_entries: 1,
        max_bytes: 1024,
    };
    assert!(archive::check_zip(&zip, limits).is_err());
}

#[test]
fn refuses_an_archive_over_the_size_limit() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(
        dir.path(),
        &[Entry::File("a.dat", &[b'x'; 6]), Entry::File("b.dat", &[b'y'; 6])],
    );
    let limits = Limits {
        max_entries: 10,
        max_bytes: 10,
    };
    let error = archive::check_zip(&zip, limits).unwrap_err();
    assert!(error.to_string().contains("more than 10 bytes"), "{error}");
}

#[test]
fn refuses_a_folder_that_is_not_empty() {
    let dir = tempfile::tempdir().unwrap();
    let zip = make_zip(dir.path(), &[Entry::File("a.dat", b"1")]);
    let dest = dir.path().join("out");
    fs::create_dir(&dest).unwrap();
    fs::write(dest.join("already.txt"), "here").unwrap();
    assert!(archive::unpack_zip(&zip, &dest, ROOMY).is_err());
}

#[test]
fn finds_the_only_folder_and_refuses_anything_else() {
    let dir = tempfile::tempdir().unwrap();
    let refused = format!("{} does not hold exactly one folder", dir.path().display());
    let refusal = || archive::only_folder(dir.path()).unwrap_err().to_string();
    assert_eq!(refusal(), refused, "an empty folder");

    let (first, second) = (dir.path().join("first"), dir.path().join("second"));
    fs::create_dir(&first).unwrap();
    assert_eq!(archive::only_folder(dir.path()).unwrap(), first);

    fs::create_dir(&second).unwrap();
    assert_eq!(refusal(), refused, "two folders");

    fs::remove_dir(&first).unwrap();
    fs::remove_dir(&second).unwrap();
    fs::write(&first, "a file").unwrap();
    assert_eq!(refusal(), refused, "a single file");
}
