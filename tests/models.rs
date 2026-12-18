//! CHK-7: a set model gives every part it places, through its submodels, each placed in the model's
//! own coordinates.

use std::fmt::Write;

use brick_part_data::checks::models::{PLACED_LIMIT, Placed, read};
use brick_part_data::grids::overlap::Placement;

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y: x goes to z.
const QUARTER: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];

fn placed(name: &str, position: [f64; 3], rotation: [f64; 9]) -> Placed {
    Placed {
        name: name.to_owned(),
        placement: Placement { position, rotation },
        carried: false,
    }
}

/// A part the model carries itself.
fn carried(name: &str, position: [f64; 3], rotation: [f64; 9]) -> Placed {
    Placed {
        carried: true,
        ..placed(name, position, rotation)
    }
}

#[test]
fn a_single_file_places_each_part_it_names() {
    let model = "0 Little model\n0 Name: little.ldr\n\
                 1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n\
                 1 1 20 -24 10 0 0 -1 0 1 0 1 0 0 Parts\\3062B.DAT\n\
                 2 24 0 0 0 1 1 1\n";
    assert_eq!(
        read(model).unwrap(),
        [
            placed("3001", [0.0, 0.0, 0.0], IDENTITY),
            placed("parts/3062b", [20.0, -24.0, 10.0], QUARTER),
        ]
    );
}

#[test]
fn a_submodel_places_its_parts_where_the_model_places_it_and_a_carried_part_is_a_part() {
    let model = "0 A comment before the first file\n\
                 0 FILE main.ldr\n0 Main\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 Wing.ldr\n\
                 1 16 100 0 0 0 0 -1 0 1 0 1 0 0 wing.ldr\n\
                 1 4 0 -24 0 1 0 0 0 1 0 0 0 1 3003.dat\n\
                 0 NOFILE\n\
                 1 4 0 0 0 1 0 0 0 1 0 0 0 1 left-out.dat\n\
                 0 FILE wing.ldr\n0 Wing\n\
                 1 1 20 0 0 1 0 0 0 1 0 0 0 1 3020.dat\n\
                 1 1 0 8 0 1 0 0 0 1 0 0 0 1 u1234.dat\n\
                 0 FILE u1234.dat\n0 An unofficial part the model carries\n\
                 0 !LDRAW_ORG Unofficial_Part\n\
                 1 16 0 0 0 1 0 0 0 1 0 0 0 1 4-4cyli.dat\n";
    assert_eq!(
        read(model).unwrap(),
        [
            placed("3020", [20.0, 0.0, 0.0], IDENTITY),
            carried("u1234", [0.0, 8.0, 0.0], IDENTITY),
            placed("3020", [100.0, 0.0, 20.0], QUARTER),
            carried("u1234", [100.0, 8.0, 0.0], QUARTER),
            placed("3003", [0.0, -24.0, 0.0], IDENTITY),
        ]
    );
}

#[test]
fn refuses_a_submodel_that_places_itself() {
    let model = "0 FILE main.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n\
                 0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 b.ldr\n\
                 0 FILE b.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n";
    assert_eq!(
        read(model).unwrap_err().to_string(),
        "a.ldr places itself, through main.ldr, a.ldr, b.ldr"
    );
}

#[test]
fn refuses_a_model_that_places_more_parts_than_allowed() {
    // Twenty submodels, each placing the next twice: 2^20 parts, more than the limit.
    let mut model = String::new();
    for level in 0..20 {
        let next = level + 1;
        write!(
            model,
            "0 FILE m{level}.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 m{next}.ldr\n\
             1 16 0 0 0 1 0 0 0 1 0 0 0 1 m{next}.ldr\n"
        )
        .unwrap();
    }
    model.push_str("0 FILE m20.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n");
    const { assert!(1 << 20 > PLACED_LIMIT) };
    assert_eq!(
        read(&model).unwrap_err().to_string(),
        format!("the model places more than the {PLACED_LIMIT} parts and submodels allowed")
    );
}

#[test]
fn refuses_a_model_whose_submodels_place_no_parts_but_pass_the_limit() {
    // Twenty-one submodels, each placing the next twice, and the last placing nothing: no part is
    // placed, but over 2^20 submodels are, more than the limit.
    let mut model = String::new();
    for level in 0..20 {
        let next = level + 1;
        write!(
            model,
            "0 FILE m{level}.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 m{next}.ldr\n\
             1 16 0 0 0 1 0 0 0 1 0 0 0 1 m{next}.ldr\n"
        )
        .unwrap();
    }
    model.push_str("0 FILE m20.ldr\n0 nothing placed here\n");
    const { assert!(1 << 20 > PLACED_LIMIT) };
    assert_eq!(
        read(&model).unwrap_err().to_string(),
        format!("the model places more than the {PLACED_LIMIT} parts and submodels allowed")
    );
}

#[test]
fn refuses_a_line_that_does_not_read_naming_its_file() {
    let model = "0 FILE main.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1\n";
    let error = format!("{:#}", read(model).unwrap_err());
    assert!(
        error.starts_with("reading a.ldr: line 1: a type 1 line needs 15 fields"),
        "{error}"
    );
}

#[test]
fn an_empty_model_places_nothing() {
    assert_eq!(read("").unwrap(), []);
}
