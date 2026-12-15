//! TBL-1, TBL-2 and TBL-3: each catalog part number reaches the published LDraw part its mapping
//! names, through the renames table, or its plain part's when it is a print; with no mapping, the
//! published part of its own name; else it is listed with no file. Each color number gets its LDraw
//! color, if it has one.

use std::collections::BTreeSet;
use std::path::Path;

use brick_part_data::tables::catalog::{self, CatalogColor, CatalogFiles, CatalogPart, Matched};
use brick_part_data::tables::renames::{Rename, RenameKind};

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
         3009,LD,n/a,True,True\n",
    );
    write_gz(
        &dir.join("part_relationships.csv.gz"),
        "rel_type,child_part_num,parent_part_num\n\
         P,3001pr0001,3001\n\
         P,3001pr0001,3002\n\
         M,3007,3001\n\
         P,3006pr0001,3006\n",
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

fn published() -> BTreeSet<String> {
    ["3001", "3002", "3003", "3004", "3005", "3006", "3007"]
        .map(str::to_owned)
        .into()
}

fn renames() -> Vec<Rename> {
    vec![Rename {
        name: "3005old".to_owned(),
        kind: RenameKind::Redirect,
        to: "3005".to_owned(),
        position: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        color: None,
    }]
}

fn part(
    number: &str,
    file: Option<&str>,
    matched: Option<Matched>,
    renamed: Option<&str>,
    print_of: Option<&str>,
) -> CatalogPart {
    CatalogPart {
        number: number.to_owned(),
        file: file.map(str::to_owned),
        matched,
        renamed: renamed.map(str::to_owned),
        print_of: print_of.map(str::to_owned),
    }
}

#[test]
fn each_part_number_reaches_its_published_part_or_none() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
    let mapping = Some(Matched::Mapping);
    assert_eq!(
        table.parts,
        [
            part("003383", None, None, None, None),
            part("3001", Some("3001"), mapping, None, None),
            part("3001pr0001", Some("3001"), mapping, None, Some("3001")),
            part("3002", Some("3002"), mapping, None, None),
            part("3003", Some("3003"), mapping, None, None),
            part("3004", Some("3004"), Some(Matched::Number), None, None),
            part("3005", Some("3005"), mapping, Some("3005old"), None),
            part("3006", Some("3006"), mapping, None, None),
            part("3006pr0001", Some("3006"), mapping, None, Some("3006")),
            part("3007", None, None, None, None),
            part("3009", None, None, None, None),
        ]
    );
}

#[test]
fn each_color_number_gets_its_ldraw_color_if_it_has_one() {
    let dir = tempfile::tempdir().unwrap();
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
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
    files(dir.path());
    let table = catalog::build(&CatalogFiles::read(dir.path()).unwrap(), &renames(), &published());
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
        serde_json::json!({ "number": "3001pr0001", "file": "3001", "matched": "mapping", "print_of": "3001" })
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
