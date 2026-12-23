//! Finding files in an unpacked LDraw library. Names are matched without regard to case, and `\` and
//! `/` are the same, as LDraw requires, on every operating system (CNV-3).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::ldraw::file::LdrawFile;

/// The files of an unpacked LDraw library, by key: a file's path under `parts/` or `p/`, in lower
/// case, with `/` between folders, such as `3001.dat`, `s/3001s01.dat` or `48/4-4cyli.dat`.
#[derive(Clone, Debug)]
pub struct Library {
    files: HashMap<String, Found>,
    parts: Vec<String>,
}

#[derive(Clone, Debug)]
struct Found {
    path: PathBuf,
    primitive: bool,
}

impl Library {
    /// Indexes the library whose `parts/` and `p/` folders are in `root`, the archive's `ldraw`
    /// folder. A key found in both folders is the one in `parts/`, as LDraw's search order says.
    ///
    /// # Errors
    ///
    /// Fails when `root` has no `parts` folder, or a folder cannot be read.
    pub fn open(root: &Path) -> Result<Self> {
        let mut library = Self {
            files: HashMap::new(),
            parts: Vec::new(),
        };
        let mut found_parts = false;
        let mut folders: Vec<(String, PathBuf)> = Vec::new();
        for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push((entry.file_name().to_string_lossy().to_lowercase(), entry.path()));
            }
        }
        folders.sort();
        for (name, path) in &folders {
            if name == "parts" {
                found_parts = true;
                library.walk(path, "", false)?;
            }
        }
        for (name, path) in &folders {
            if name == "p" {
                library.walk(path, "", true)?;
            }
        }
        if !found_parts {
            bail!("{} has no parts folder", root.display());
        }
        library.parts.sort();
        Ok(library)
    }

    fn walk(&mut self, dir: &Path, prefix: &str, primitive: bool) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .with_context(|| format!("reading {}", dir.display()))?
            .collect::<std::io::Result<_>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                self.walk(&path, &format!("{prefix}{name}/"), primitive)?;
            } else if Path::new(&name).extension().is_some_and(|extension| extension == "dat") {
                let key = format!("{prefix}{name}");
                if self.files.contains_key(&key) {
                    continue;
                }
                if !primitive && prefix.is_empty() {
                    self.parts.push(key.clone());
                }
                self.files.insert(key, Found { path, primitive });
            }
        }
        Ok(())
    }

    /// The key a reference names: trimmed, lower case, `\` written as `/`.
    #[must_use]
    pub fn key(reference: &str) -> String {
        reference.trim().to_lowercase().replace('\\', "/")
    }

    /// The keys of the files directly in `parts/`, sorted: the files that may be parts.
    #[must_use]
    pub fn parts(&self) -> &[String] {
        &self.parts
    }

    /// The keys of the files directly in `p/`, sorted.
    #[must_use]
    pub fn primitives(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self
            .files
            .iter()
            .filter(|(key, found)| found.primitive && !key.contains('/'))
            .map(|(key, _)| key.as_str())
            .collect();
        keys.sort_unstable();
        keys
    }

    /// The keys of every file, sorted.
    #[must_use]
    pub fn keys(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.files.keys().map(String::as_str).collect();
        keys.sort_unstable();
        keys
    }

    /// Whether the library holds a file under this key.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.files.contains_key(key)
    }

    /// Whether the file is a primitive, from `p/`.
    #[must_use]
    pub fn is_primitive(&self, key: &str) -> bool {
        self.files.get(key).is_some_and(|found| found.primitive)
    }

    /// The bytes of the file under this key.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn bytes(&self, key: &str) -> Result<Vec<u8>> {
        let Some(found) = self.files.get(key) else {
            bail!("{key} is not in the library");
        };
        fs::read(&found.path).with_context(|| format!("reading {}", found.path.display()))
    }

    /// The text of the file under this key. Bytes that are not UTF-8 are replaced.
    ///
    /// # Errors
    ///
    /// Fails when the library has no file under the key, or it cannot be read.
    pub fn text(&self, key: &str) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(key)?).into_owned())
    }

    /// The parsed file under this key.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or parsed.
    pub fn read(&self, key: &str) -> Result<LdrawFile> {
        LdrawFile::parse(&self.text(key)?).with_context(|| format!("reading {key}"))
    }
}

/// A part's name: its key without `.dat`, such as `3001` or `3062b` (OUT-2).
#[must_use]
pub fn part_name(key: &str) -> &str {
    key.strip_suffix(".dat").unwrap_or(key)
}
