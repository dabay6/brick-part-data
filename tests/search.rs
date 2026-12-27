//! FND-1 to FND-6: the search file gives each part to pick its description, each number that leads to
//! such a part under another name its parts, and each plain part the numbers of the prints drawn as it,
//! on one line of JSON; and a number that leads to no part to pick is nowhere in it.

use std::collections::BTreeMap;
use std::fs;

use brick_part_data::checks::results::Checks;
use brick_part_data::package::index::{Build, FORMAT_VERSION, Index, IndexPart, OutputFile};
use brick_part_data::package::lookup::Lookup;
use brick_part_data::package::search::{self, SEARCH_FILE, Search};
use brick_part_data::tables::catalog::{self, CATALOG_FILE, CatalogPart, Matched};
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{json, names, pins, write_files};

/// A part with a shape, or without one, that a parts picker offers when `pick`.
fn part(name: &str, description: &str, pick: bool, shape: bool) -> IndexPart {
    IndexPart {
        name: name.to_owned(),
        kind: "plain".to_owned(),
        pick,
        description: description.to_owned(),
        category: String::new(),
        credits: None,
        shape: shape.then(|| OutputFile {
            file: format!("shapes/{name}.glb"),
            sha256: "a".to_owned(),
            content_sha256: "b".to_owned(),
        }),
        connections: None,
        grid: None,
        missing: BTreeMap::new(),
    }
}

fn index(parts: Vec<IndexPart>) -> Index {
    Index {
        format_version: FORMAT_VERSION,
        version: "2.0.7".to_owned(),
        build: Build::of_this_program(),
        sources: pins(),
        checks: Checks::default(),
        parts,
    }
}

/// The lookup whose `names` are a JSON object.
fn lookup(names: Value) -> Lookup {
    Lookup {
        format_version: FORMAT_VERSION,
        version: "2.0.7".to_owned(),
        names: serde_json::from_value(names).unwrap(),
    }
}

/// A part number of the catalog table that Rebrickable maps to `file`.
fn mapped(number: &str, file: &str) -> CatalogPart {
    CatalogPart {
        number: number.to_owned(),
        file: Some(file.to_owned()),
        matched: Some(Matched::Mapping),
        shown_plain: false,
    }
}

/// A print's part number that the catalog table gives the name of its plain part, `file`.
fn shown_plain(number: &str, file: &str) -> CatalogPart {
    CatalogPart {
        shown_plain: true,
        ..mapped(number, file)
    }
}

/// The search file of parts to pick called `picks`, each with a shape, the lookup's `names` and `catalog`.
fn search(picks: &[&str], names: Value, catalog: &[CatalogPart]) -> Search {
    let parts = picks.iter().map(|name| part(name, "", true, true)).collect();
    search::build(&index(parts), &lookup(names), catalog)
}

/// The map from each number to its parts, as the search file holds it.
fn leads(leads: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    leads
        .iter()
        .map(|(number, parts)| {
            (
                (*number).to_owned(),
                parts.iter().map(|&part| part.to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn describes_each_part_to_pick_with_single_spaces() {
    let index = index(vec![
        part("2412b", "Tile  1 x  2 Grille with Groove", true, true),
        part("3660a", "Slope Brick 45  2 x  2 Inverted", false, true),
        part("9999", "Brick  9 x  9", true, false),
    ]);
    let names = json!({ "2412b": "s", "3660a": "s-", "9999": ["n", "failed"] });
    let search = search::build(&index, &lookup(names), &[]);
    assert_eq!(
        search.parts,
        BTreeMap::from([("2412b".to_owned(), "Tile 1 x 2 Grille with Groove".to_owned())]),
        "neither the part not to pick nor the one with no shape"
    );
}

#[test]
fn leads_rebrickable_numbers_and_replaced_names_to_their_parts() {
    let search = search(
        &["96910", "10128p02", "3002"],
        json!({ "96910": "scg", "10128p02": "s", "3002": "scg", "3002old": ["r", "3002"],
                "3002red": ["r", "3002", [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], 4] }),
        &[
            mapped("10128pr0001", "10128p02"),
            mapped("3002", "3002old"),
            mapped("3002x", "3002old"),
            mapped("99563", "96910"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[
            ("10128pr0001", &["10128p02"]),
            ("3002old", &["3002"]),
            ("3002red", &["3002"]),
            ("3002x", &["3002"]),
            ("99563", &["96910"]),
        ]),
        "a print that is drawn is a number like another, and 3002 is the name of its own part"
    );
    assert_eq!(search.without_print, BTreeMap::new());
}

#[test]
fn lists_both_parts_of_a_number_the_two_sources_lead_apart_rebrickable_first() {
    let search = search(
        &["3665a", "3665b", "4738a", "4738b", "3002"],
        json!({ "3665": ["r", "3665a"], "3665a": "s", "3665b": "s", "4738a": "s", "4738b": "s",
                "3002": "s", "3002old": ["r", "3002"] }),
        &[
            mapped("3002old", "3002"),
            mapped("3665", "3665b"),
            mapped("4738a", "4738b"),
            mapped("4738b", "4738a"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[
            ("3002old", &["3002"]),
            ("3665", &["3665b", "3665a"]),
            ("4738a", &["4738b"]),
            ("4738b", &["4738a"]),
        ]),
        "3002old, which both lead to one part, lists it once"
    );
}

#[test]
fn groups_the_numbers_of_prints_drawn_plain_under_their_part() {
    let search = search(
        &["3626c", "36069a"],
        json!({ "3626c": "s", "3626cp01": ["p", "3626c"], "3626cold": ["r", "3626c"], "36069a": "s" }),
        &[
            mapped("3626cpr0002", "3626cp01"),
            shown_plain("3626cpr0001", "3626c"),
            shown_plain("3626cpr0003", "3626cold"),
            shown_plain("36069a", "36069a"),
        ],
    );
    assert_eq!(
        search.without_print,
        BTreeMap::from([
            ("36069a".to_owned(), names(&["36069a"])),
            (
                "3626c".to_owned(),
                names(&["3626cpr0001", "3626cpr0002", "3626cpr0003"])
            ),
        ]),
        "a number equal to its part's name is still that of a print"
    );
    assert_eq!(search.numbers, leads(&[("3626cold", &["3626c"])]));
    assert_eq!(search.numbers_without_print(), 4);
}

#[test]
fn leaves_out_a_number_that_leads_to_no_part_to_pick() {
    let index = index(vec![
        part("3660a", "", false, true),
        part("3660b", "", true, true),
        part("4522", "", false, true),
        part("9999", "", true, false),
    ]);
    let names = json!({ "3660": ["r", "3660a"], "3660a": "s-", "3660b": "s", "4522": "s-", "4522p01": ["p", "4522"],
                        "9999": ["n", "failed"], "4150c07": ["n", "sticker"] });
    let none = CatalogPart {
        number: "none".to_owned(),
        file: None,
        matched: None,
        shown_plain: false,
    };
    let catalog = [
        mapped("3660", "3660b"),
        mapped("4522", "4522"),
        mapped("4522pr0001", "4522p01"),
        mapped("9999x", "9999"),
        shown_plain("9999pr0001", "9999"),
        mapped("4150", "4150c07"),
        mapped("gone", "not-in-the-lookup"),
        none,
    ];
    let search = search::build(&index, &lookup(names), &catalog);
    assert_eq!(
        search.numbers,
        leads(&[("3660", &["3660b"])]),
        "3660 leads to 3660a too, which is not to pick"
    );
    assert_eq!(search.without_print, BTreeMap::new());
}

#[test]
fn writes_every_number_in_lower_case() {
    let search = search(
        &["1021b", "3001", "3002"],
        json!({ "1021b": "s", "3001": "s", "3002": "s" }),
        &[
            mapped("1021B", "1021b"),
            mapped("77X", "3002"),
            mapped("77x", "3001"),
            shown_plain("3001PR0001", "3001"),
        ],
    );
    assert_eq!(
        search.numbers,
        leads(&[("77x", &["3002", "3001"])]),
        "1021B is its part's own name, and the two that become 77x are one number"
    );
    assert_eq!(
        search.without_print,
        BTreeMap::from([("3001".to_owned(), names(&["3001pr0001"]))])
    );
}

#[test]
fn writes_the_file_on_one_line_from_the_catalog_table_a_build_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let table = json!({ "source": "", "colors": [], "parts": [
        { "number": "3001pr0001", "file": "3001", "matched": "mapping", "shown_plain": true },
        { "number": "3001x", "file": "3001", "matched": "number" },
        { "number": "none" },
    ] });
    write_files(dir.path(), &[(CATALOG_FILE, &table.to_string())]);
    let catalog = catalog::read(&dir.path().join(CATALOG_FILE)).unwrap();
    let index = index(vec![part("3001", "Brick  2 x  4", true, true)]);
    let search = search::build(&index, &lookup(json!({ "3001": "s" })), &catalog);
    search::write(&search, dir.path()).unwrap();
    let path = dir.path().join(SEARCH_FILE);
    assert_eq!(
        json(&path),
        json!({ "format_version": 2, "version": "2.0.7",
                "source": "The numbers are sourced in part from Rebrickable, https://rebrickable.com/.",
                "parts": { "3001": "Brick 2 x 4" }, "numbers": { "3001x": ["3001"] },
                "without_print": { "3001": ["3001pr0001"] } })
    );
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.ends_with("}\n"), "{text}");
}

#[test]
fn refuses_a_catalog_table_that_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[(CATALOG_FILE, "[]")]);
    let error = format!("{:#}", catalog::read(&dir.path().join(CATALOG_FILE)).unwrap_err());
    assert!(error.contains("catalog.json is not a catalog table"), "{error}");
}
