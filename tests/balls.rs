//! JNT-3 from the command line: the connections command gives each ball point the way it points out of its part.

use std::f64::consts::PI;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A box: its lowest and its highest corner.
type Cuboid = [[f64; 3]; 2];

/// A part: its name, what is drawn after its header, and its ball point's values.
type Part<'a> = (&'a str, String, &'a str);

const BALL: &str = "[gender=M] [bounding=sph 8] [placement=free]";
const SOCKET: &str = "[gender=F] [bounding=sph 8] [placement=free]";
/// A stem along z, 4 LDU thick, from inside the ball.
const STEM: Cuboid = [[-2.0, -2.0, 6.0], [2.0, 2.0, 20.0]];

/// One LDraw quad.
fn quad(text: &mut String, corners: [[f64; 3]; 4]) {
    write!(text, "4 16").unwrap();
    for corner in corners {
        write!(text, " {} {} {}", corner[0], corner[1], corner[2]).unwrap();
    }
    text.push('\n');
}

/// The faces of `cuboids` as LDraw quads.
fn boxes(cuboids: &[Cuboid]) -> String {
    let mut text = String::new();
    for [[x0, y0, z0], [x1, y1, z1]] in cuboids.iter().copied() {
        quad(&mut text, [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]);
        quad(&mut text, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]);
        quad(&mut text, [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]]);
        quad(&mut text, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]);
        quad(&mut text, [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]]);
        quad(&mut text, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]);
    }
    text
}

/// A ball of radius 8 at the origin, as LDraw quads, and `stems`.
fn ball(stems: &[Cuboid]) -> String {
    let at = |ring: u32, side: u32| {
        let (around, down) = (f64::from(side) * PI / 12.0, f64::from(ring) * PI / 12.0);
        [
            8.0 * down.sin() * around.cos(),
            8.0 * down.cos(),
            8.0 * down.sin() * around.sin(),
        ]
    };
    let mut text = boxes(stems);
    for ring in 0..12 {
        for side in 0..24 {
            let corners = [(ring, side), (ring, side + 1), (ring + 1, side + 1), (ring + 1, side)];
            quad(&mut text, corners.map(|(ring, side)| at(ring, side)));
        }
    }
    text
}

/// A socket that opens along x: a back and four walls, `inner` LDU from its middle, with `more` beside them.
/// The wall at the highest y reaches out to x 14, that at the highest z to 9, and the other two to 4.
fn socket(inner: f64, more: &[Cuboid]) -> String {
    let outer = inner + 3.0;
    let walls = [
        [[-outer, -outer, -outer], [-inner, outer, outer]],
        [[-outer, -outer, -outer], [4.0, -inner, outer]],
        [[-outer, inner, -outer], [14.0, outer, outer]],
        [[-outer, -outer, -outer], [4.0, outer, -inner]],
        [[-outer, -outer, inner], [9.0, outer, outer]],
    ];
    boxes(&walls) + &boxes(more)
}

/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then gathers their connection
/// points.
fn build(dir: &Path, parts: &[Part]) {
    for (name, drawn, point) in parts {
        let text = format!(
            "0 {name}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE 2026-08\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n{drawn}"
        );
        let shadow = if point.is_empty() {
            String::new()
        } else {
            format!("0 !LDCAD SNAP_GEN {point}\n")
        };
        write_files(
            dir,
            &[
                (&format!("ldraw/parts/{name}.dat"), &text),
                (&format!("shadow/parts/{name}.dat"), &shadow),
            ],
        );
    }
    fs::create_dir_all(dir.join("ldraw/p")).unwrap();
    write_files(
        dir,
        &[
            ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
            ("by-hand/sources.json", "{}"),
        ],
    );
    succeeds(&command(dir, "4", &["shapes", "--ldraw", "ldraw", "--out", "out"]));
    succeeds(&connections(dir));
}

fn connections(dir: &Path) -> Output {
    let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
    let sources = ["--ldraw", "ldraw", "--shadow", "shadow", "--pins", pins];
    command(dir, "4", &[&["connections"], &sources[..], &["--out", "out"]].concat())
}

fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The one point of `part`.
fn point(dir: &Path, part: &str) -> Value {
    read(&dir.join(format!("out/connections/{part}.json")))["points"][0].clone()
}

#[test]
fn says_which_way_each_ball_point_points_out_of_its_part() {
    let dir = tempfile::tempdir().unwrap();
    let down: Cuboid = [[-2.0, 6.0, -2.0], [2.0, 20.0, 2.0]];
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    // `ball`, its stem turned 30 degrees from z toward y.
    let slanted = "1 16 0 0 0 1 0 0 0 0.866025 0.5 0 -0.5 0.866025 ball.dat\n";
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("down", ball(&[down]), BALL),
            ("slanted", slanted.to_owned(), ""),
            ("axle", ball(&[STEM, back]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
            ("fixed", ball(&[STEM]), "[gender=M] [bounding=sph 8]"),
        ],
    );
    let ways = |part: &str| {
        let point = point(dir.path(), part);
        (point["out"].clone(), point["up"].clone())
    };
    assert_eq!(ways("ball"), (json!([0.0, 0.0, 1.0]), json!([0.0, -1.0, 0.0])));
    assert_eq!(ways("socket"), (json!([1.0, 0.0, 0.0]), json!([0.0, -1.0, 0.0])));
    assert_eq!(
        ways("down"),
        (json!([0.0, 1.0, 0.0]), json!([0.0, 0.0, 1.0])),
        "up is the part's z"
    );
    assert_eq!(ways("axle"), (Value::Null, Value::Null), "two stems");
    assert_eq!(ways("fixed"), (Value::Null, Value::Null), "not marked free");
    let (out, up) = ways("slanted");
    for (is, expected) in [(&out, [0.0, 0.5, 0.866]), (&up, [0.0, -0.866, 0.5])] {
        for (axis, expected) in expected.into_iter().enumerate() {
            let is = is[axis].as_f64().unwrap();
            assert!((is - expected).abs() < 0.02, "{is}, not {expected}: {out} {up}");
        }
    }
}
