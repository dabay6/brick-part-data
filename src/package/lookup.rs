//! The lookup: every name a design can use, each with where it ends in a few characters, so a reader
//! opening a design fetches one small file and then only the part files it needs; and the check that
//! it holds every such name and agrees with the index (LKP-1 to LKP-3, CHK-10, CHK-11).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::connections::convert::CONNECTIONS_FOLDER;
use crate::connections::meta::IDENTITY;
use crate::grids::convert::GRIDS_FOLDER;
use crate::ldraw::library::{Library, part_name};
use crate::package::index::{FORMAT_VERSION, Index, IndexPart};
use crate::package::version::Version;
use crate::shapes::convert::SHAPES_FOLDER;
use crate::tables::names::{End, Placed, Reason};
use crate::tables::renames::Rename;

/// The lookup, inside the output folder and at the top of the archive.
pub const LOOKUP_FILE: &str = "lookup.json";
/// How many numbers a placement holds: the position's three, then the rotation's nine.
const PLACEMENT: usize = 12;

/// The lookup of a build (LKP-1).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lookup {
    /// The format version (OUT-1).
    pub format_version: u32,
    /// The release version.
    pub version: String,
    /// Every name a design can use, with its entry (LKP-2).
    pub names: BTreeMap<String, Value>,
}

/// Every name a design can use: each file directly in `library`'s `parts/` folder and each old name
/// in the renames table `renames`, without `.dat`, in lower case (NAM-1).
#[must_use]
pub fn names(library: &Library, renames: &[Rename]) -> BTreeSet<String> {
    library
        .parts()
        .iter()
        .map(|key| part_name(key).to_owned())
        .chain(renames.iter().map(|rename| rename.name.clone()))
        .collect()
}

/// The lookup of release `version`, from where every name ends, `ends`, as the `tables` command wrote
/// it, and the build's `index`. A name is drawn only through a part the index lists with a shape, so a
/// name whose part the index gives no shape ends at `failed` (NAM-2, LKP-2, CHK-11).
#[must_use]
pub fn build(ends: &BTreeMap<String, End>, index: &Index, version: Version) -> Lookup {
    let drawn: HashMap<&str, &IndexPart> = index
        .parts
        .iter()
        .filter(|part| part.shape.is_some())
        .map(|part| (part.name.as_str(), part))
        .collect();
    let names = ends
        .iter()
        .map(|(name, end)| {
            let entry = match end {
                End::Exact => drawn.get(name.as_str()).map(|part| Value::String(letters(part))),
                End::Renamed(placed) => drawn.contains_key(placed.part.as_str()).then(|| drawn_as("r", placed)),
                End::StandIn(placed) => drawn.contains_key(placed.part.as_str()).then(|| drawn_as("p", placed)),
                End::NoShape { reason } => Some(no_shape(*reason)),
            };
            (name.clone(), entry.unwrap_or_else(|| no_shape(Reason::Failed)))
        })
        .collect();
    Lookup {
        format_version: FORMAT_VERSION,
        version: version.to_string(),
        names,
    }
}

/// An exact part's entry: `s`, as it has a shape, then `c` when it has connection points, `g` when it
/// has a solid grid, and `-` when a parts picker does not offer it (LKP-2, KND-4).
fn letters(part: &IndexPart) -> String {
    let mut letters = String::from("s");
    for (letter, has) in [
        ('c', part.connections.is_some()),
        ('g', part.grid.is_some()),
        ('-', !part.pick),
    ] {
        if has {
            letters.push(letter);
        }
    }
    letters
}

/// The entry of a name drawn as `placed`'s part, as a rename (`r`) or a stand-in (`p`): the letter,
/// the part, then the placement when the part is moved or turned or there is a color, then the color
/// when there is one (LKP-2).
#[expect(
    clippy::float_cmp,
    reason = "a chain that neither moves nor turns its part carries the identity exactly, as the renames \
              table writes it"
)]
fn drawn_as(letter: &str, placed: &Placed) -> Value {
    let mut entry = vec![json!(letter), json!(placed.part)];
    let moved = placed.position != [0.0; 3] || placed.rotation != IDENTITY;
    if moved || placed.color.is_some() {
        entry.push(placed.position.iter().chain(&placed.rotation).copied().collect());
    }
    entry.extend(placed.color.map(Value::from));
    Value::Array(entry)
}

/// The entry of a name with no shape, for `reason`.
fn no_shape(reason: Reason) -> Value {
    json!(["n", reason])
}

/// Checks `lookup` against `names`, every name a design can use, and the build's `index`: every name
/// is in the lookup and nothing else is, every entry is one LKP-2 gives, every rename and stand-in
/// leads to an exact entry, every exact entry lists the outputs the index gives its part, and every
/// file the index names is at the path the lookup derives from its part's name (CHK-10, CHK-11).
/// Returns each problem found, as `name: what is wrong`; none when the lookup holds.
#[must_use]
pub fn check(lookup: &Lookup, names: &BTreeSet<String>, index: &Index) -> Vec<String> {
    let mut problems: Vec<String> = names
        .iter()
        .filter(|name| !lookup.names.contains_key(*name))
        .map(|name| format!("{name}: not in the lookup"))
        .collect();
    let parts: HashMap<&str, &IndexPart> = index.parts.iter().map(|part| (part.name.as_str(), part)).collect();
    for (name, entry) in &lookup.names {
        if !names.contains(name) {
            problems.push(format!("{name}: in the lookup, but not a name a design can use"));
        }
        let problem = match entry {
            Value::String(given) => exact(given, parts.get(name.as_str()).copied()),
            Value::Array(items) => other(items, &lookup.names),
            _ => Some("its entry is neither a string nor a list".to_owned()),
        };
        problems.extend(problem.map(|problem| format!("{name}: {problem}")));
    }
    for part in &index.parts {
        let name = &part.name;
        for (file, derived) in [
            (part.shape.as_ref(), format!("{SHAPES_FOLDER}/{name}.glb")),
            (part.connections.as_ref(), format!("{CONNECTIONS_FOLDER}/{name}.json")),
            (
                part.grid.as_ref().map(|grid| &grid.file),
                format!("{GRIDS_FOLDER}/{name}.grid"),
            ),
        ] {
            if let Some(file) = file.filter(|file| file.file != derived) {
                problems.push(format!("{name}: the index names {}, not {derived}", file.file));
            }
        }
    }
    problems
}

/// What is wrong with an exact entry, `given`, for the index's part of its name, `part`, if anything.
fn exact(given: &str, part: Option<&IndexPart>) -> Option<String> {
    let Some(part) = part.filter(|part| part.shape.is_some()) else {
        return Some(format!("its entry is `{given}`, but the index lists no shape for it"));
    };
    let expected = letters(part);
    (given != expected).then(|| format!("its entry is `{given}`, but the index gives `{expected}`"))
}

/// What is wrong with a list entry, `items`, among the lookup's `names`, if anything.
fn other(items: &[Value], names: &BTreeMap<String, Value>) -> Option<String> {
    match items {
        [letter, reason] if letter == "n" => serde_json::from_value::<Reason>(reason.clone())
            .is_err()
            .then(|| format!("it has no shape, for {reason}, which is not a reason NAM-2 gives")),
        [letter, part, rest @ ..] if letter == "r" || letter == "p" => {
            let Some(part) = part.as_str() else {
                return Some(format!("it leads to {part}, which is not a name"));
            };
            if !names.get(part).is_some_and(Value::is_string) {
                return Some(format!("it leads to {part}, which is not drawn as itself"));
            }
            match rest {
                [placement, ..] if !placement.as_array().is_some_and(|numbers| is_placement(numbers)) => {
                    Some(format!("its placement {placement} is not {PLACEMENT} numbers"))
                }
                [_, color] if !color.is_u64() => Some(format!("its color {color} is not a color number")),
                [_, _, _, ..] => Some("it has more than four elements".to_owned()),
                _ => None,
            }
        }
        _ => Some(format!("{} is not an entry LKP-2 gives", Value::from(items))),
    }
}

/// Whether `numbers` are a placement: twelve numbers.
fn is_placement(numbers: &[Value]) -> bool {
    numbers.len() == PLACEMENT && numbers.iter().all(Value::is_number)
}

/// Writes the lookup as JSON on one line, as small as it can be.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(lookup: &Lookup, out: &Path) -> Result<()> {
    let path = out.join(LOOKUP_FILE);
    let mut text = serde_json::to_string(lookup)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}
