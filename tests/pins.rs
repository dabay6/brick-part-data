//! SRC-2, SRC-3 and SRC-5: pinning a download, checking it later, and naming its release.

use std::fs;
use std::path::Path;

use brick_part_data::sources::pins::{self, PinInputs, Pins};

#[expect(dead_code, reason = "these tests write zip archives, never a folder of files")]
mod common;
use common::{Entry, write_zip};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// A download as the sources workflow leaves it, with two set models, one of them not CC BY.
fn download(dir: &Path) -> PinInputs {
    write_zip(
        &dir.join(pins::LDRAW_FILE),
        &[
            Entry::Folder("ldraw/"),
            Entry::File(
                "ldraw/parts/3001.dat",
                b"0 Brick  2 x  4\n0 !LDRAW_ORG Part UPDATE 2004-02\n",
            ),
            Entry::File(
                "ldraw/parts/3003.dat",
                b"0 Brick  2 x  2\n0 !LDRAW_ORG Part UPDATE 2026-03\n",
            ),
            Entry::File("ldraw/p/stud.dat", b"0 Stud\n0 !LDRAW_ORG Primitive UPDATE 2025-11\n"),
            Entry::File("ldraw/CAreadme.txt", b"license\n"),
        ],
    );
    write_zip(
        &dir.join(pins::SHADOW_FILE),
        &[Entry::File("LDCadShadowLibrary-main/parts/3001.dat", b"0 shadow\n")],
    );
    for name in pins::REBRICKABLE_FILES {
        fs::write(dir.join(name), format!("data of {name}")).unwrap();
    }
    fs::write(
        dir.join("10030-1.mpd"),
        "0 Name: 10030 - main.ldr\n0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n",
    )
    .unwrap();
    fs::write(
        dir.join("99999-1.mpd"),
        "0 Name: 99999 - main.ldr\n0 !LICENSE All rights reserved\n",
    )
    .unwrap();
    PinInputs {
        release: "sources-2026-12-15-1".into(),
        date: "2026-12-15".into(),
        shadow_commit: COMMIT.into(),
        shadow_date: "2026-09-10".into(),
        shadow_covers: "2026-03".into(),
        models: vec!["10030-1.mpd".into(), "99999-1.mpd".into()],
    }
}

#[test]
fn pins_a_download_with_versions_and_checksums() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pinned = pins::pin(dir.path(), &inputs).unwrap();
    let pins = &pinned.pins;

    assert_eq!(pins.release, "sources-2026-12-15-1");
    assert_eq!(pins.ldraw.version, "2026-03");
    assert_eq!(pins.shadow.commit, COMMIT);
    assert_eq!(pins.shadow.covers, "2026-03");
    assert_eq!(pins.rebrickable.version, "2026-12-15");
    assert_eq!(pins.rebrickable.files.len(), 5);
    assert_eq!(pins.models.files.len(), 1);
    assert_eq!(pins.models.files[0].name, "10030-1.mpd");
    assert_eq!(pinned.dropped_models, vec!["99999-1.mpd".to_owned()]);

    let expected = pins::sha256_file(&dir.path().join("parts.csv.gz")).unwrap();
    let parts = pins
        .rebrickable
        .files
        .iter()
        .find(|f| f.name == "parts.csv.gz")
        .unwrap();
    assert_eq!(parts.sha256, expected);
    assert_eq!(parts.sha256.len(), 64);
}

#[test]
fn the_pins_file_round_trips_and_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    let json = serde_json::to_string_pretty(&pins).unwrap();
    let read: Pins = serde_json::from_str(&json).unwrap();
    assert_eq!(read, pins);
    read.verify(dir.path()).unwrap();
}

#[test]
fn verify_names_every_changed_or_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    fs::write(dir.path().join("colors.csv.gz"), "changed").unwrap();
    fs::remove_file(dir.path().join("10030-1.mpd")).unwrap();
    let error = pins.verify(dir.path()).unwrap_err().to_string();
    assert!(error.contains("colors.csv.gz: checksum"), "{error}");
    assert!(error.contains("10030-1.mpd: missing"), "{error}");
}

#[test]
fn pinning_refuses_bad_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let bad = [
        PinInputs {
            shadow_commit: "main; rm -rf /".into(),
            ..inputs.clone()
        },
        PinInputs {
            shadow_covers: "2026-3".into(),
            ..inputs.clone()
        },
        PinInputs {
            date: "15/12/2026".into(),
            ..inputs.clone()
        },
        PinInputs {
            release: "v1.0.0".into(),
            ..inputs.clone()
        },
    ];
    for inputs in bad {
        assert!(pins::pin(dir.path(), &inputs).is_err());
    }
}

#[test]
fn pinning_refuses_an_unsafe_archive() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    write_zip(
        &dir.path().join(pins::SHADOW_FILE),
        &[Entry::Link("parts/link.dat", "/etc/passwd")],
    );
    assert!(pins::pin(dir.path(), &inputs).is_err());
}

#[test]
fn the_sha256sums_file_lists_every_kept_file() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let pins = pins::pin(dir.path(), &inputs).unwrap().pins;
    let sums = pins::sha256sums(&pins);
    assert_eq!(sums.lines().count(), 8);
    assert!(sums.contains("  complete.zip\n"));
    assert!(!sums.contains("99999-1.mpd"));
}

#[test]
fn the_release_readme_names_each_source_and_the_rebrickable_statement() {
    let dir = tempfile::tempdir().unwrap();
    let inputs = download(dir.path());
    let readme = pins::pin(dir.path(), &inputs).unwrap().pins.release_readme();
    assert!(readme.contains("https://library.ldraw.org"));
    assert!(readme.contains("CC BY-SA 4.0"));
    assert!(readme.contains(COMMIT));
    assert!(readme.contains("Data sourced from Rebrickable."));
    assert!(readme.contains("10030-1.mpd"));
}

#[test]
fn numbers_sources_tags_past_every_existing_one() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        pins::next_sources_tag("2026-12-15", &none).unwrap(),
        "sources-2026-12-15-1"
    );
    let existing = vec![
        "sources-2026-12-15-1".to_owned(),
        "sources-2026-12-15-3".to_owned(),
        "sources-2026-12-14-7".to_owned(),
        "v1.0.0".to_owned(),
    ];
    assert_eq!(
        pins::next_sources_tag("2026-12-15", &existing).unwrap(),
        "sources-2026-12-15-4"
    );
    assert!(pins::next_sources_tag("tomorrow", &none).is_err());
}

#[test]
fn refuses_a_tag_number_past_the_highest_there_is() {
    let existing = vec![format!("sources-2026-12-15-{}", u32::MAX)];
    assert!(pins::next_sources_tag("2026-12-15", &existing).is_err());
}

#[test]
fn reads_the_model_list_skipping_comments_and_blank_lines() {
    let text = "# Official set models\n10030-1.mpd\n\n  42100-1.mpd  \n";
    assert_eq!(pins::read_models(text), ["10030-1.mpd", "42100-1.mpd"]);
}
