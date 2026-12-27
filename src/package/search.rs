//! The search file: the parts a person can pick, each with its description, and the numbers that lead to
//! them, so a program that searches the parts reads one small file and not the index and the catalog
//! table (FND-1 to FND-6).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::Value;

use crate::package::index::Index;
use crate::package::lookup::Lookup;
use crate::tables::catalog::CatalogPart;

/// The search file, inside the output folder and at the top of the archive.
pub const SEARCH_FILE: &str = "search.json";
/// The statement the file carries, as Rebrickable's terms ask (LIC-2).
const SOURCE: &str = "The numbers are sourced in part from Rebrickable, https://rebrickable.com/.";

/// The search file of a build (FND-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Search {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// Where the numbers come from.
    pub source: &'static str,
    /// The name of every part to pick, with its description (FND-2, FND-5).
    pub parts: BTreeMap<String, String>,
    /// Each number that leads to parts of other names, with those parts, Rebrickable's first (FND-3).
    pub numbers: BTreeMap<String, Vec<String>>,
    /// The name of each plain part that is drawn in place of its prints, with the prints' numbers (FND-4).
    pub without_print: BTreeMap<String, BTreeSet<String>>,
}

impl Search {
    /// How many numbers lead to a part shown without its print (FND-8).
    #[must_use]
    pub fn numbers_without_print(&self) -> usize {
        self.without_print.values().map(BTreeSet::len).sum()
    }
}

/// How a name leads to the part it draws.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    /// It is the part's own name.
    Itself,
    /// It is a name the part replaced.
    Renamed,
    /// It is a print, drawn as its plain part.
    StandIn,
}

/// The search file of a build, from its `index`, its `lookup` and the part numbers of its catalog table,
/// `catalog`. A part to pick is one a parts picker offers and that has a shape. Every number is in lower
/// case, and one that leads to no part to pick is left out (FND-1 to FND-6).
#[must_use]
pub fn build(index: &Index, lookup: &Lookup, catalog: &[CatalogPart]) -> Search {
    let parts: BTreeMap<String, String> = index
        .parts
        .iter()
        .filter(|part| part.pick && part.shape.is_some())
        .map(|part| (part.name.clone(), single_spaced(&part.description)))
        .collect();
    let mut numbers = BTreeMap::new();
    let mut without_print: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for listed in catalog {
        let end = listed.file.as_deref().and_then(|file| end(&lookup.names, file));
        let Some((route, part)) = end.filter(|(_, part)| parts.contains_key(*part)) else {
            continue;
        };
        let number = listed.number.to_lowercase();
        if listed.shown_plain || route == Route::StandIn {
            without_print.entry(part.to_owned()).or_default().insert(number);
        } else if number != part {
            lead(&mut numbers, number, part);
        }
    }
    for name in lookup.names.keys() {
        if let Some((Route::Renamed, part)) = end(&lookup.names, name)
            && parts.contains_key(part)
        {
            lead(&mut numbers, name.clone(), part);
        }
    }
    Search {
        format_version: lookup.format_version,
        version: lookup.version.clone(),
        source: SOURCE,
        parts,
        numbers,
        without_print,
    }
}

/// `text` with each run of spaces written as one: LDraw pads its numbers with a second (FND-2).
fn single_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The part `name` draws by its entry in the lookup's `names`, and how it leads there; none when it has
/// no shape or the lookup does not hold it (LKP-2).
fn end<'a>(names: &'a BTreeMap<String, Value>, name: &'a str) -> Option<(Route, &'a str)> {
    let entry = names.get(name)?;
    if entry.is_string() {
        return Some((Route::Itself, name));
    }
    let route = match entry[0].as_str()? {
        "r" => Route::Renamed,
        "p" => Route::StandIn,
        _ => return None,
    };
    Some((route, entry[1].as_str()?))
}

/// Adds `part` to those `number` leads to, once (FND-3).
fn lead(numbers: &mut BTreeMap<String, Vec<String>>, number: String, part: &str) {
    let parts = numbers.entry(number).or_default();
    if !parts.iter().any(|given| given == part) {
        parts.push(part.to_owned());
    }
}

/// Writes the search file as JSON on one line, as small as it can be.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(search: &Search, out: &Path) -> Result<()> {
    let path = out.join(SEARCH_FILE);
    let mut text = serde_json::to_string(search)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
