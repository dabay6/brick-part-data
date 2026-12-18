//! TBL-1, TBL-3 and PTP-3: each catalog part number gets the LDraw name its mapping gives, whatever it
//! draws through a rename or a print; only when that draws nothing, or there is none, the name equal to
//! its number or its plain part's, when a parts picker offers what it draws; else the mapped name with
//! the reason it draws nothing, or no name. Each color number gets its LDraw color, if it has one.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use brick_part_data::tables::catalog::{self, CatalogColor, CatalogFiles, CatalogPart, Matched};
use brick_part_data::tables::names::{End, Placed, Reason};

#[expect(
    dead_code,
    reason = "these tests write gzip files, never a zip archive or a folder of files"
)]
mod common;
use common::write_gz;

/// Rebrickable's five files in `dir`, with names that hold commas and quotes as the real files do.
fn files(dir: &Path) {
    write_gz(
        &dir.join("parts.csv.gz"),
        "part_num,name,part_cat_id,part_material\n\
         3001,Brick 2 x 4,11,Plastic\n\
         3001pr0001,\"Brick 2 x 4 with \"\"Police\"\" Print\",11,Plastic\n\
         3002,Brick 2 x 3,11,Plastic\n\
         3003,Brick 2 x 2,11,Plastic\n\
         3004,Brick 1 x 2,11,Plastic\n\
         3005,Brick 1 x 1,11,Plastic\n\
         3006pr0001,\"Brick 1 x 10, Printed\",11,Plastic\n\
         3006,Brick 1 x 10,11,Plastic\n\
         3007,Brick 2 x 8,11,Plastic\n\
         3009,Brick 1 x 6,11,Plastic\n\
         3010,\"Brick 1 x 4, Old Mold\",11,Plastic\n\
         3010pr0001,\"Brick 1 x 4, Old Mold, Printed\",11,Plastic\n\
         3011,\"Brick 2 x 4, Obsolete\",11,Plastic\n\
         3012pr0001,Sticker on a Brick 2 x 4,11,Plastic\n\
         003383,\"Sticker Sheet for Sets 618-1, 628-2\",58,Plastic\n",
    );
    write_gz(
        &dir.join("part_mappings.csv.gz"),
        "part_num,ext_system,ext_id,is_export_id,is_import_id\n\
         3001,BL,3001,True,True\n\
         3001,LD,3001,True,True\n\
         3002,LD,3002a,False,True\n\
         3002,LD,3002,True,True\n\
         3003,LD,3003,False,True\n\
         3003,LD,3003x,False,True\n\
         3004,BL,3004,True,True\n\
         3005,LD,3005OLD,True,True\n\
         3006pr0001,LD,3006p01,True,True\n\
         3006,LD,3006,True,True\n\
         3007,LD,3008,True,True\n\
         3009,LD,n/a,True,True\n\
         3010,LD,3010old,True,True\n\
         3012pr0001,LD,3012d01,True,True\n",
    );
    write_gz(
        &dir.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n\
         P,3001pr0001,3001\n\
         P,3001pr0001,3002\n\
         M,3007,3001\n\
         P,3006pr0001,3006\n\
         P,3010pr0001,3010\n\
         P,3012pr0001,3001\n",
    );
    write_gz(
        &dir.join("colors.csv.gz"),
        "id,name,rgb,is_trans,num_parts,num_sets,y1,y2\n\
         4,Red,C91A09,False,1,1,1949,2027\n\
         -1,[Unknown],0033B2,False,1,1,2000,2000\n\
         0,Black,05131D,False,1,1,1957,2027\n\
         1001,\"Medium Violet, Old\",9391E4,False,1,1,2000,2000\n",
    );
    write_gz(
        &dir.join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,ext_descr,is_export_id,is_import_id\n\
         0,BL,11,\"[\"\"Black\"\"]\",True,True\n\
         0,LD,256,\"[\"\"Rubber_Black\"\"]\",False,True\n\
         0,LD,0,\"[\"\"Black\"\"]\",True,True\n\
         4,LD,4,\"[\"\"Red\"\"]\",True,True\n\
         1001,LD,112,\"[\"\"Medium_Violet\"\"]\",False,True\n\
         1001,LD,219,\"[\"\"Old_Violet\"\"]\",False,True\n",
    );
}

/// Where each name ends: 3001 to 3007 and 3011 drawn as themselves, old names and a print drawn as
/// others, and names that draw nothing.
fn ends() -> BTreeMap<String, End> {
    let placed = |part: &str| Placed {
        part: part.to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    };
    let exact = ["3001", "3002", "3003", "3004", "3005", "3006", "3007", "3010a", "3011"];
    exact
        .map(|name| (name, End::Exact))
        .into_iter()
        .chain([
            ("3005old", End::Renamed(placed("3005"))),
            ("3006p01", End::StandIn(placed("3006"))),
            ("3010old", End::Renamed(placed("3010a"))),
            ("3008", End::NoShape { reason: Reason::Failed }),
            (
                "3012d01",
                End::NoShape {
                    reason: Reason::Sticker,
                },
            ),
        ])
        .map(|(name, end)| (name.to_owned(), end))
        .collect()
}

/// The converted parts a parts picker offers: not 3010a nor 3011, which are obsolete.
fn offered() -> BTreeSet<String> {
    ["3001", "3002", "3003", "3004", "3005", "3006", "3007"]
        .map(str::to_owned)
        .into()
}

fn table(dir: &Path) -> catalog::Catalog {
    files(dir);
    catalog::build(&CatalogFiles::read(dir).unwrap(), &ends(), &offered())
}

fn part(number: &str, file: Option<&str>, matched: Option<Matched>, shown_plain: bool) -> CatalogPart {
    CatalogPart {
        number: number.to_owned(),
        file: file.map(str::to_owned),
        matched,
        shown_plain,
    }
}

#[test]
fn each_part_number_gets_its_mapped_name_or_one_found_another_way() {
    let dir = tempfile::tempdir().unwrap();
    let mapping = Some(Matched::Mapping);
    assert_eq!(
        table(dir.path()).parts,
        [
            part("003383", None, None, false),
            part("3001", Some("3001"), mapping, false),
            part("3001pr0001", Some("3001"), mapping, true),
            part("3002", Some("3002"), mapping, false),
            part("3003", Some("3003"), mapping, false),
            part("3004", Some("3004"), Some(Matched::Number), false),
            part("3005", Some("3005old"), mapping, false),
            part("3006", Some("3006"), mapping, false),
            part("3006pr0001", Some("3006p01"), mapping, false),
            part("3007", Some("3008"), mapping, false),
            part("3009", None, None, false),
            part("3010", Some("3010old"), mapping, false),
            part("3010pr0001", None, None, false),
            part("3011", None, None, false),
            part("3012pr0001", Some("3001"), mapping, true),
        ]
    );
}

#[test]
fn each_color_number_gets_its_ldraw_color_if_it_has_one() {
    let dir = tempfile::tempdir().unwrap();
    let table = table(dir.path());
    let color = |number, ldraw| CatalogColor { number, ldraw };
    assert_eq!(
        table.colors,
        [
            color(-1, None),
            color(0, Some(0)),
            color(4, Some(4)),
            color(1001, Some(112))
        ]
    );
}

#[test]
fn writes_the_table_with_its_source_statement() {
    let dir = tempfile::tempdir().unwrap();
    let table = table(dir.path());
    catalog::write(&table, dir.path()).unwrap();
    let text = std::fs::read_to_string(dir.path().join("catalog.json")).unwrap();
    let written: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        written["source"],
        "The part and color numbers and their mappings are sourced from Rebrickable, https://rebrickable.com/."
    );
    assert_eq!(written["parts"][0], serde_json::json!({ "number": "003383" }));
    assert_eq!(
        written["parts"][2],
        serde_json::json!({ "number": "3001pr0001", "file": "3001", "matched": "mapping", "shown_plain": true })
    );
    assert_eq!(
        written["parts"][1],
        serde_json::json!({ "number": "3001", "file": "3001", "matched": "mapping" })
    );
    assert_eq!(written["colors"][0], serde_json::json!({ "number": -1 }));
}

#[test]
fn refuses_a_file_without_a_column_it_reads() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    write_gz(&dir.path().join("colors.csv.gz"), "number,name\n4,Red\n");
    let error = CatalogFiles::read(dir.path()).unwrap_err();
    assert_eq!(format!("{error:#}"), "colors.csv.gz has no `id` column");
}

#[test]
fn refuses_a_color_that_is_not_a_whole_number() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    write_gz(
        &dir.path().join("color_mappings.csv.gz"),
        "id,ext_system,ext_id,ext_descr,is_export_id,is_import_id\n4,LD,red,x,True,True\n",
    );
    let error = CatalogFiles::read(dir.path()).unwrap_err();
    assert_eq!(format!("{error:#}"), "`red` is not a whole number");
}
