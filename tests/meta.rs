//! OUT-4: reading the Shadow Library's connection lines, with each grid expanded to one placement per
//! position.

use std::collections::BTreeMap;

use brick_part_data::connections::meta::{IDENTITY, Meta, Placement, parse};

fn positions(meta: &Meta) -> Vec<[f64; 3]> {
    let (Meta::Snap { placements, .. } | Meta::Include { placements, .. }) = meta else {
        panic!("{meta:?} has no placements");
    };
    placements.iter().map(|placement| placement.position).collect()
}

#[test]
fn reads_a_snap_with_its_values_and_no_grid() {
    let lines = parse(
        "0 LDCad shadow info for \"Stud\"\n\
         0 !LICENSE CC BY-SA 4.0, see LICENSE.md\n\
         0 !LDCAD SNAP_CYL [ID=studC] [gender=M] [caps=one] [secs=R 6 4] [pos=0 -4 0] [ori=1 0 0 0 -1 0 0 0 -1]\r\n",
    )
    .unwrap();
    let values: BTreeMap<String, String> = [("caps", "one"), ("gender", "M"), ("id", "studC"), ("secs", "R 6 4")]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .into();
    assert_eq!(
        lines,
        [Meta::Snap {
            kind: "cyl".to_owned(),
            values,
            placements: vec![Placement {
                orientation: [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0],
                position: [0.0, -4.0, 0.0],
            }],
        }]
    );
}

#[test]
fn expands_a_grid_centered_or_from_its_position() {
    let lines = parse(
        "0 !LDCAD SNAP_CYL [gender=F] [pos=0 24 0] [grid=C 2 C 2 20 20]\n\
         0 !LDCAD SNAP_CYL [gender=F] [pos=5 0 0] [grid=3 1 20 0]\n",
    )
    .unwrap();
    assert_eq!(
        positions(&lines[0]),
        [
            [-10.0, 24.0, -10.0],
            [-10.0, 24.0, 10.0],
            [10.0, 24.0, -10.0],
            [10.0, 24.0, 10.0]
        ]
    );
    assert_eq!(
        positions(&lines[1]),
        [[5.0, 0.0, 0.0], [25.0, 0.0, 0.0], [45.0, 0.0, 0.0]]
    );
}

#[test]
fn expands_a_grid_with_a_y_axis() {
    let lines = parse("0 !LDCAD SNAP_CYL [grid=1 3 1 0 62 0]\n").unwrap();
    assert_eq!(
        positions(&lines[0]),
        [[0.0, 0.0, 0.0], [0.0, 62.0, 0.0], [0.0, 124.0, 0.0]]
    );
}

#[test]
fn steps_a_grid_along_the_orientation() {
    // The orientation turns x onto -z.
    let lines = parse("0 !LDCAD SNAP_CYL [ori=0 0 1 0 1 0 -1 0 0] [grid=2 1 20 0]\n").unwrap();
    assert_eq!(positions(&lines[0]), [[0.0, 0.0, 0.0], [0.0, 0.0, -20.0]]);
}

#[test]
fn reads_includes_and_clears() {
    let lines = parse(
        "0 !LDCAD SNAP_INCL [ref=S\\3003s01.dat] [pos=0 10 0] [scale=1 2 1] [grid=C 3 1 20 0]\n\
         0 !LDCAD SNAP_CLEAR [ID=axleHole]\n\
         0 !LDCAD SNAP_CLEAR\n",
    )
    .unwrap();
    let Meta::Include { key, scale, .. } = &lines[0] else {
        panic!("{:?} is not an include", lines[0]);
    };
    assert_eq!((key.as_str(), *scale), ("s/3003s01.dat", [1.0, 2.0, 1.0]));
    assert_eq!(
        positions(&lines[0]),
        [[-20.0, 10.0, 0.0], [0.0, 10.0, 0.0], [20.0, 10.0, 0.0]]
    );
    assert_eq!(
        lines[1..],
        [
            Meta::Clear {
                id: Some("axleHole".to_owned())
            },
            Meta::Clear { id: None }
        ]
    );
}

#[test]
fn reads_every_snap_kind_and_leaves_out_other_lines() {
    let lines = parse(
        "0 !LDCAD MIRROR_INFO [baseFlip=Z] [counterPart=self]\n\
         0 //!LDCAD SNAP_CYL [gender=F]\n\
         0 !LDCAD SNAP_CLP [radius=4] [length=8]\n\
         0 !LDCAD SNAP_FGR [group=lckHng] [seq=4.5 8 4.5]\n\
         0 !LDCAD SNAP_GEN [group=plug] [bounding=box 12.5 16.5 8]\n\
         1 16 0 0 0 1 0 0 0 1 0 0 0 1 stud.dat\n",
    )
    .unwrap();
    let kinds: Vec<&str> = lines
        .iter()
        .map(|meta| match meta {
            Meta::Snap { kind, placements, .. } => {
                assert_eq!(
                    placements,
                    &[Placement {
                        orientation: IDENTITY,
                        position: [0.0; 3]
                    }]
                );
                kind.as_str()
            }
            _ => panic!("{meta:?} is not a snap"),
        })
        .collect();
    assert_eq!(kinds, ["clp", "fgr", "gen"]);
}

#[test]
fn refuses_values_that_do_not_read_naming_the_line() {
    for (line, words) in [
        ("0 !LDCAD SNAP_CYL [pos=0 0]", "`pos` needs 3 numbers"),
        (
            "0 !LDCAD SNAP_CYL [ori=1 0 0 0 1 0 0 0 x]",
            "`x` in `ori` is not a number",
        ),
        ("0 !LDCAD SNAP_CYL [pos=0 inf 0]", "is not a finite number"),
        ("0 !LDCAD SNAP_CYL [gender=M", "a [ is not closed"),
        ("0 !LDCAD SNAP_CYL gender=M", "is not a [name=value] pair"),
        (
            "0 !LDCAD SNAP_CYL [grid=C 2 0 20 20]",
            "needs whole counts of at least 1",
        ),
        ("0 !LDCAD SNAP_CYL [grid=2 2 20]", "needs two counts and two steps"),
        ("0 !LDCAD SNAP_CYL [grid=101 100 20 20]", "at most 10000 positions"),
        ("0 !LDCAD SNAP_INCL [pos=0 0 0]", "a SNAP_INCL line needs a ref"),
    ] {
        let error = format!("{:#}", parse(&format!("0 Test\n{line}\n")).unwrap_err());
        assert!(error.starts_with("line 2: "), "{line}: {error}");
        assert!(error.contains(words), "{line}: {error}");
    }
}
