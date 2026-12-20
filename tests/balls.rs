//! JNT-3, STP-1, STP-2, STP-5 to STP-6, VER-1, VER-5 and FIX-1 from the command line: the connections
//! command gives each ball point the way it points out of its part, and the joints command works out how far
//! small balls tilt in small sockets, says why when it cannot, and puts corrections in.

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

/// Writes an LDraw library and a Shadow Library of `parts` into `dir`, then builds them with every command
/// the joints command needs.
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
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    succeeds(&command(dir, "4", &["shapes", "--ldraw", "ldraw", "--out", "out"]));
    succeeds(&connections(dir));
    succeeds(&command(dir, "4", &["grids", "--ldraw", "ldraw", "--out", "out"]));
}

fn connections(dir: &Path) -> Output {
    let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
    let sources = ["--ldraw", "ldraw", "--shadow", "shadow", "--pins", pins];
    command(dir, "4", &[&["connections"], &sources[..], &["--out", "out"]].concat())
}

fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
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

/// The joint of the ball of `ball` in the socket of `socket`.
fn joint(dir: &Path, ball: &str, socket: &str) -> Value {
    let list = read(&dir.join("out/joints.json"));
    let mut joints = list["balls"].as_array().unwrap().iter();
    joints
        .find(|joint| joint["parts"] == json!([ball, socket]))
        .unwrap()
        .clone()
}

/// Asserts that the tilts of `joint` in directions 0, 4, 8 and 12 are `expected`, give or take 2.
fn assert_tilts(joint: &Value, expected: [i64; 4]) {
    for (direction, tilt) in [0, 4, 8, 12].into_iter().zip(expected) {
        let is = joint["tilts"][direction].as_i64().unwrap();
        assert!(
            (is - tilt).abs() <= 2,
            "{is}, not {tilt}, in direction {direction}: {joint}"
        );
    }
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

#[test]
fn works_out_how_far_a_ball_tilts_in_each_direction() {
    let dir = tempfile::tempdir().unwrap();
    // Wide along one side of the ball and thin along the other.
    let flat: Cuboid = [[-6.0, -1.0, 6.0], [6.0, 1.0, 20.0]];
    // Too thin to go into anything by more than the allowance.
    let wire: Cuboid = [[-0.25, -0.25, 6.0], [0.25, 0.25, 20.0]];
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("flat", ball(&[flat]), BALL),
            ("wire", ball(&[wire]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let of = |ball: &str, socket: &str| joint(dir.path(), ball, socket);
    // Up and the part's -z, where the walls are short, then down and z, where they are long.
    assert_tilts(&of("ball", "socket"), [56, 57, 26, 38]);
    assert_eq!(of("ball", "socket")["points"], json!([0, 0]));
    // The flat stem's thin side goes further, whichever way the ball was turned to find it.
    assert_tilts(&of("flat", "socket"), [62, 62, 29, 41]);
    assert!(of("flat", "socket")["uneven"].as_i64().unwrap() > 10);
    assert_eq!(
        of("wire", "socket")["tilts"],
        json!(vec![180; 16]),
        "it never meets the socket"
    );
}

#[test]
fn gives_the_same_list_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
            ("post", socket(8.2, &[[[15.0, 5.0, 0.0], [17.0, 7.0, 6.0]]]), SOCKET),
        ],
    );
    let lists = ["1", "4"].map(|threads| {
        succeeds(&joints(dir.path(), threads));
        read(&dir.path().join("out/joints.json"))["balls"].clone()
    });
    assert_eq!(lists[0].as_array().unwrap().len(), 2);
    assert_eq!(lists[0], lists[1]);
}

#[test]
fn says_why_a_balls_tilts_are_not_known() {
    let dir = tempfile::tempdir().unwrap();
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    // In the way of the stem's side as it goes down, by more than 0.3 LDU of each, but not by 0.4.
    let bump: Cuboid = [[15.0, 5.0, 1.15], [17.0, 7.0, 6.0]];
    build(
        dir.path(),
        &[
            ("ball", ball(&[STEM]), BALL),
            ("axle", ball(&[STEM, back]), BALL),
            ("tight", socket(7.0, &[]), SOCKET),
            ("catching", socket(8.2, &[bump]), SOCKET),
        ],
    );
    succeeds(&joints(dir.path(), "4"));
    let of = |ball: &str, socket: &str| joint(dir.path(), ball, socket)["tilts"].clone();
    assert_eq!(of("axle", "catching"), "no-direction");
    assert_eq!(of("ball", "tight"), "blocked");
    assert_eq!(of("ball", "catching"), "catches");
}

#[test]
fn corrects_an_out_and_tilts_by_hand_and_fails_when_a_known_ball_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let back: Cuboid = [[-2.0, -2.0, -20.0], [2.0, 2.0, -6.0]];
    build(
        dir.path(),
        &[
            ("axle", ball(&[STEM, back]), BALL),
            ("ball", ball(&[STEM]), BALL),
            ("socket", socket(8.2, &[]), SOCKET),
        ],
    );
    let place = |part: &str, height: f64| json!({ "part": part, "type": "gen", "position": [0.0, height, 0.0] });
    let by_hand = |most: i32, height: f64| {
        json!({
            "checks": [],
            "corrections": [],
            "ball_checks": [ { "parts": ["ball", "socket"], "tilts": { "8": [20, most] } } ],
            "ball_corrections": [ { "halves": [place("ball", 0.0), place("socket", 0.0)], "tilts": vec![10; 16],
                                    "why": "A test." } ],
            "outs": [ { "point": place("axle", height), "out": [0, 0, -2], "why": "A test." } ],
        })
        .to_string()
    };
    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(30, 0.0))]);
    succeeds(&command(dir.path(), "4", &["by-hand", "record", "--ldraw", "ldraw"]));
    succeeds(&connections(dir.path()));
    let corrected = point(dir.path(), "axle");
    assert_eq!(
        (&corrected["out"], &corrected["up"], &corrected["out_by_hand"]),
        (&json!([0.0, 0.0, -1.0]), &json!([0.0, -1.0, 0.0]), &json!(true))
    );
    // The check looks at what was worked out, before the correction.
    succeeds(&joints(dir.path(), "4"));
    let set = joint(dir.path(), "ball", "socket");
    assert_eq!((&set["tilts"], &set["by_hand"]), (&json!(vec![10; 16]), &json!(true)));
    assert_ne!(joint(dir.path(), "axle", "socket")["tilts"], "no-direction");
    let report = read(&dir.path().join("out/joints.json"))["by_hand"].clone();
    assert_eq!(report["corrected"].as_array().unwrap().len(), 2);

    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(21, 0.0))]);
    let wrong = joints(dir.path(), "4");
    assert!(!wrong.status.success());
    let stderr = String::from_utf8_lossy(&wrong.stderr);
    assert!(stderr.contains("ball with socket: tilts "), "{stderr}");
    assert!(
        stderr.contains("a pair whose stops are known does not stop there"),
        "{stderr}"
    );

    write_files(dir.path(), &[("by-hand/stops.json", &by_hand(30, 5.0))]);
    let mistaken = joints(dir.path(), "4");
    let stderr = String::from_utf8_lossy(&mistaken.stderr);
    assert!(!mistaken.status.success());
    assert!(
        stderr.contains("the `out` of axle at [0.0, 5.0, 0.0] is corrected by hand, but is no joint or ball point"),
        "{stderr}"
    );
}
