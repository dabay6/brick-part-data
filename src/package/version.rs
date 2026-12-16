//! Release versions, `MAJOR.MINOR.PATCH`, and the rules a new one follows from the release before it
//! (PKG-3).

use std::fmt;

use anyhow::{Result, bail};

/// A release version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// The format version of the index (OUT-1).
    pub major: u32,
    /// Goes up when the sources change.
    pub minor: u32,
    /// Goes up when only the converter changes.
    pub patch: u32,
}

impl Version {
    /// Reads `MAJOR.MINOR.PATCH`: three whole numbers in digits, with no sign and no leading zero.
    ///
    /// # Errors
    ///
    /// Fails when the text is not in that form.
    pub fn parse(text: &str) -> Result<Self> {
        let number = |part: &str| -> Option<u32> {
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            (digits && (part == "0" || !part.starts_with('0')))
                .then(|| part.parse().ok())
                .flatten()
        };
        let numbers: Vec<Option<u32>> = text.split('.').map(number).collect();
        match numbers[..] {
            [Some(major), Some(minor), Some(patch)] => Ok(Self { major, minor, patch }),
            _ => bail!("`{text}` is not a version MAJOR.MINOR.PATCH in digits"),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The release before this one: its version, and whether the sources changed since it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Previous {
    /// Its version.
    pub version: Version,
    /// Whether this build's pins differ from the ones it was built from.
    pub sources_changed: bool,
}

/// Checks that `version` is the one PKG-3 gives after `previous`, for an index of format `format`.
/// MAJOR is the format version. With no release before it, the version is `<format>.0.0`. A new
/// MAJOR starts at `.0.0`; else MINOR goes up by one, and PATCH starts at 0, when the sources
/// changed, and only PATCH goes up by one when they did not.
///
/// # Errors
///
/// Fails when `version` is not that version, saying which it should be.
pub fn check(version: Version, format: u32, previous: Option<Previous>) -> Result<()> {
    if version.major != format {
        bail!("version {version}: MAJOR must be the format version, {format}");
    }
    let expected = match previous {
        None => Version {
            major: format,
            minor: 0,
            patch: 0,
        },
        Some(previous) if previous.version.major > format => {
            bail!(
                "version {version}: the release before it, {}, has a later format version",
                previous.version
            )
        }
        Some(previous) if previous.version.major < format => Version {
            major: format,
            minor: 0,
            patch: 0,
        },
        Some(Previous {
            version: before,
            sources_changed: true,
        }) => Version {
            minor: before.minor + 1,
            patch: 0,
            ..before
        },
        Some(Previous {
            version: before,
            sources_changed: false,
        }) => Version {
            patch: before.patch + 1,
            ..before
        },
    };
    if version != expected {
        let after = previous.map_or("as the first release".to_owned(), |previous| {
            format!(
                "after {}, whose sources {}",
                previous.version,
                if previous.sources_changed {
                    "this build changes"
                } else {
                    "this build keeps"
                }
            )
        });
        bail!("version {version}: {after}, the version must be {expected}");
    }
    Ok(())
}
