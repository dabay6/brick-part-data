//! The catalog table: from each of the catalog's part numbers to an LDraw name, whose end in the lookup
//! says what it draws, and from each of its color numbers to an LDraw color, read from Rebrickable's
//! downloadable files (TBL-1, TBL-3, PTP-3).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::path::Path;

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};

use crate::ldraw::file::Color;
use crate::ldraw::library::{Library, part_name};
use crate::tables::names::End;

/// The catalog table, inside the output folder.
pub const CATALOG_FILE: &str = "catalog.json";
/// The statement the catalog table carries, as Rebrickable's terms ask (LIC-2).
pub const SOURCE: &str = "The part and color numbers and their mappings are sourced from Rebrickable, \
                          https://rebrickable.com/.";
/// The `ext_system` of the mapping rows that name LDraw files and colors.
const LDRAW: &str = "LD";
/// The `rel_type` of a `part_relationships` row that says a part is a print of another.
const PRINT_OF: &str = "P";

/// How a part number got its LDraw name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matched {
    /// Through its row in `part_mappings`.
    Mapping,
    /// It has no `LD` row in `part_mappings`, and the LDraw name equal to it draws a part a parts
    /// picker offers.
    Number,
}

/// One of the catalog's part numbers, and its LDraw name, if it has one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogPart {
    /// The catalog's part number.
    pub number: String,
    /// The LDraw name it is drawn as, which may be an old name or a print: the lookup says what it
    /// draws, or why it draws nothing. None when it has no name the lookup holds (TBL-3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// How `file` was found; of a name that is the plain part's, how the plain part's number got it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched: Option<Matched>,
    /// Whether `file` is the name of the plain part this part is a print of, another part number, so a
    /// reader can say it is shown plain.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shown_plain: bool,
}

/// One of the catalog's color numbers, and its LDraw color, if it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogColor {
    /// The catalog's color number.
    pub number: i32,
    /// The LDraw color number, when the catalog maps one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ldraw: Option<Color>,
}

/// The catalog table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    /// Every part number, sorted.
    pub parts: Vec<CatalogPart>,
    /// Every color number, sorted.
    pub colors: Vec<CatalogColor>,
}

/// What the table is built from, read from Rebrickable's five files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogFiles {
    /// Every part number in `parts.csv.gz`.
    pub parts: Vec<String>,
    /// Every color number in `colors.csv.gz`.
    pub colors: Vec<i32>,
    /// The LDraw file each part number maps to, from `part_mappings.csv.gz`.
    pub part_mappings: HashMap<String, String>,
    /// The LDraw color each color number maps to, from `color_mappings.csv.gz`.
    pub color_mappings: HashMap<i32, Color>,
    /// The part each printed part is a print of, from `part_relationships.csv.gz`.
    pub prints: HashMap<String, String>,
}

impl CatalogFiles {
    /// Reads the five files from `dir`. Where a number has several `LD` mapping rows, the one
    /// marked `is_export_id` is used, the first such row when several are marked, and the first row
    /// when none is (TBL-1). Where a part is a print of several, the first row is used.
    ///
    /// # Errors
    ///
    /// Fails when a file is missing, is not gzip-compressed CSV, lacks a column, or holds a row
    /// without one of its fields, or a color number or an LDraw color that is not a whole number.
    pub fn read(dir: &Path) -> Result<Self> {
        let mut files = Self {
            parts: rows(dir, "parts.csv.gz", &["part_num"])?
                .into_iter()
                .map(|mut row| row.remove(0))
                .collect(),
            ..Self::default()
        };
        for row in rows(dir, "colors.csv.gz", &["id"])? {
            files.colors.push(number(&row[0])?);
        }
        let mapping_columns = ["part_num", "ext_system", "ext_id", "is_export_id"];
        files.part_mappings = chosen(rows(dir, "part_mappings.csv.gz", &mapping_columns)?)
            .into_iter()
            .collect();
        let mapping_columns = ["id", "ext_system", "ext_id", "is_export_id"];
        for (id, ldraw) in chosen(rows(dir, "color_mappings.csv.gz", &mapping_columns)?) {
            files.color_mappings.insert(number(&id)?, number(&ldraw)?);
        }
        let relationship_columns = ["rel_type", "child_part_num", "parent_part_num"];
        for row in rows(dir, "part_relationships.csv.gz", &relationship_columns)? {
            if row[0] == PRINT_OF {
                files.prints.entry(row[1].clone()).or_insert_with(|| row[2].clone());
            }
        }
        Ok(files)
    }
}

/// The value of each number's chosen `LD` row, from rows of number, system, value and export mark.
fn chosen(rows: Vec<Vec<String>>) -> BTreeMap<String, String> {
    let mut first = BTreeMap::new();
    let mut marked = BTreeMap::new();
    for row in rows {
        let [number, system, value, export]: [String; 4] =
            row.try_into().expect("rows reads the four columns asked for");
        if system != LDRAW {
            continue;
        }
        if export == "True" {
            marked.entry(number.clone()).or_insert_with(|| value.clone());
        }
        first.entry(number).or_insert(value);
    }
    first.append(&mut marked);
    first
}

/// The named columns of every row of a gzip-compressed CSV file in `dir`, in the file's order.
fn rows(dir: &Path, name: &str, columns: &[&str]) -> Result<Vec<Vec<String>>> {
    let path = dir.join(name);
    let file = File::open(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut reader = csv::Reader::from_reader(GzDecoder::new(file));
    let headers = reader.headers().with_context(|| format!("reading {name}"))?.clone();
    let mut indexes = Vec::with_capacity(columns.len());
    for column in columns {
        let Some(index) = headers.iter().position(|header| header == *column) else {
            bail!("{name} has no `{column}` column");
        };
        indexes.push(index);
    }
    let mut out = Vec::new();
    for (row, record) in reader.records().enumerate() {
        let record = record.with_context(|| format!("reading row {} of {name}", row + 2))?;
        let mut fields = Vec::with_capacity(indexes.len());
        for (index, column) in indexes.iter().zip(columns) {
            let Some(field) = record.get(*index) else {
                bail!("row {} of {name} has no `{column}`", row + 2);
            };
            fields.push(field.to_owned());
        }
        out.push(fields);
    }
    Ok(out)
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T> {
    text.parse()
        .ok()
        .with_context(|| format!("`{text}` is not a whole number"))
}

/// Builds the table, from where every name ends, `ends`, and the converted parts a parts picker offers,
/// `offered`. Each part number gets the LDraw name its mapping gives, when that name draws a part. One
/// whose mapped name draws nothing, or that has no `LD` row, gets a name found another way, when that
/// name draws a part in `offered`: with no `LD` row, the name equal to its number; else the name of the
/// part it is a print of, shown plain. With none, it keeps a mapped name that ends at no shape, so the
/// lookup gives the reason, and any other part has no name (TBL-1, TBL-3, PTP-3).
#[must_use]
pub fn build(files: &CatalogFiles, ends: &BTreeMap<String, End>, offered: &BTreeSet<String>) -> Catalog {
    let named = |number: &str| -> (String, Matched) {
        let (name, matched) = match files.part_mappings.get(number) {
            Some(id) => (id.as_str(), Matched::Mapping),
            None => (number, Matched::Number),
        };
        (part_name(&Library::key(name)).to_owned(), matched)
    };
    let drawn = |name: &str| -> Option<String> { ends.get(name)?.drawn(name).map(str::to_owned) };
    let is_offered = |name: &str| drawn(name).is_some_and(|part| offered.contains(&part));
    let mut parts: Vec<CatalogPart> = files
        .parts
        .iter()
        .map(|number| {
            let (name, matched) = named(number);
            let reaches = match matched {
                Matched::Mapping => drawn(&name).is_some(),
                Matched::Number => is_offered(&name),
            };
            let plain = files.prints.get(number).map(|plain| named(plain));
            let plain = plain.filter(|(plain, _)| !reaches && is_offered(plain));
            let shown_plain = plain.is_some();
            let kept = reaches || matched == Matched::Mapping && ends.contains_key(&name);
            let found = plain.or_else(|| kept.then_some((name, matched)));
            let (file, matched) = found.unzip();
            CatalogPart {
                number: number.clone(),
                file,
                matched,
                shown_plain,
            }
        })
        .collect();
    parts.sort_by(|a, b| a.number.cmp(&b.number));
    let mut colors: Vec<CatalogColor> = files
        .colors
        .iter()
        .map(|&number| CatalogColor {
            number,
            ldraw: files.color_mappings.get(&number).copied(),
        })
        .collect();
    colors.sort_by_key(|color| color.number);
    Catalog { parts, colors }
}

/// The names of the parts with a shape, from the list the `shapes` command writes.
///
/// # Errors
///
/// Fails when the file cannot be read or is not that list.
pub fn published(shapes_list: &Path) -> Result<BTreeSet<String>> {
    let text = fs::read_to_string(shapes_list).with_context(|| format!("reading {}", shapes_list.display()))?;
    let list: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", shapes_list.display()))?;
    let Some(parts) = list["parts"].as_array() else {
        bail!("{} has no list of parts", shapes_list.display());
    };
    Ok(parts
        .iter()
        .filter(|part| part.get("shape").is_some())
        .filter_map(|part| part["name"].as_str().map(str::to_owned))
        .collect())
}

/// Writes the catalog table as JSON, with its source statement.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(catalog: &Catalog, out: &Path) -> Result<()> {
    let path = out.join(CATALOG_FILE);
    let table = serde_json::json!({ "source": SOURCE, "parts": catalog.parts, "colors": catalog.colors });
    let mut text = serde_json::to_string_pretty(&table)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads the part numbers of a catalog table, as a build wrote it.
///
/// # Errors
///
/// Fails when the file cannot be read, or is not a catalog table.
pub fn read(path: &Path) -> Result<Vec<CatalogPart>> {
    #[derive(Deserialize)]
    struct Table {
        parts: Vec<CatalogPart>,
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table =
        serde_json::from_str(&text).with_context(|| format!("{} is not a catalog table", path.display()))?;
    Ok(table.parts)
}
