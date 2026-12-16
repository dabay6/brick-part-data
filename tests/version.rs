//! PKG-3: release versions are `MAJOR.MINOR.PATCH` in digits; MAJOR is the format version, MINOR goes
//! up with the sources and PATCH with the converter alone, and a new MAJOR or MINOR starts the numbers
//! after it at 0.

use brick_part_data::package::version::{Previous, Version, check};

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn previous(text: &str, sources_changed: bool) -> Previous {
    Previous {
        version: version(text),
        sources_changed,
    }
}

#[test]
fn reads_only_three_whole_numbers_in_digits() {
    assert_eq!(
        version("1.20.3"),
        Version {
            major: 1,
            minor: 20,
            patch: 3
        }
    );
    assert_eq!(version("1.0.10").to_string(), "1.0.10");
    for text in [
        "", "1", "1.0", "1.0.0.0", "v1.0.0", "1.0.0-rc", "1.+2.0", "1. 0.0", "01.0.0", "1..0", "1.0.x",
    ] {
        assert!(Version::parse(text).is_err(), "{text}");
    }
}

#[test]
fn the_first_release_is_the_format_version_dot_zero_dot_zero() {
    assert!(check(version("1.0.0"), 1, None).is_ok());
    let error = check(version("1.1.0"), 1, None).unwrap_err().to_string();
    assert!(
        error.contains("as the first release, the version must be 1.0.0"),
        "{error}"
    );
    let error = check(version("2.0.0"), 1, None).unwrap_err().to_string();
    assert!(error.contains("MAJOR must be the format version, 1"), "{error}");
}

#[test]
fn minor_goes_up_with_the_sources_and_patch_with_the_converter_alone() {
    assert!(check(version("1.3.0"), 1, Some(previous("1.2.4", true))).is_ok());
    assert!(check(version("1.2.5"), 1, Some(previous("1.2.4", false))).is_ok());
    for (text, changed, expected) in [
        ("1.2.5", true, "1.3.0"),
        ("1.3.1", true, "1.3.0"),
        ("1.3.0", false, "1.2.5"),
        ("1.2.4", false, "1.2.5"),
        ("1.2.6", false, "1.2.5"),
    ] {
        let error = check(version(text), 1, Some(previous("1.2.4", changed)))
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("the version must be {expected}")), "{error}");
    }
}

#[test]
fn a_new_format_starts_at_zero_and_an_older_one_is_refused() {
    assert!(check(version("2.0.0"), 2, Some(previous("1.4.2", false))).is_ok());
    assert!(check(version("2.0.0"), 2, Some(previous("1.4.2", true))).is_ok());
    let error = check(version("2.1.0"), 2, Some(previous("1.4.2", true)))
        .unwrap_err()
        .to_string();
    assert!(error.contains("the version must be 2.0.0"), "{error}");
    let error = check(version("1.5.0"), 1, Some(previous("2.0.0", true)))
        .unwrap_err()
        .to_string();
    assert!(error.contains("has a later format version"), "{error}");
}
