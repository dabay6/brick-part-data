//! TUB-1, GTH-5 to GTH-9, TRL-4 and TCK-3 from the command line: the connections command writes a part's
//! tube points after its other points, also where a socket stands at a tube's mouth, each tube once, in the
//! same order on any number of threads; gives a part with only tube points a file; and lists for each part
//! what became of its tubes.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::{
    CONNECTIONS, PLATE, command, cuboid, joints, json, ldraw_file, list, part, points, succeeds, write_files,
};

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// A plate's reference to a tube file: turned over, so mirrored, with the tube's foot 4 LDU down.
const TURNED_OVER: &str = "1 0 0 0 -1 0 0 0 1";

/// The lines of a file's body, one after another.
fn lines(lines: &[&str]) -> String {
    lines.concat()
}

/// A reference to the tube file, turned over under a plate, with its mouth at `x`, 8, 0.
fn tube(x: f64) -> String {
    format!("1 16 {x} 4 0 {TURNED_OVER} stud4.dat\n")
}

/// An LDraw library and a Shadow Library in `dir`, the points placed by hand, and a pins file whose Shadow
/// Library covers LDraw's update 2026-08. Each part is a 2 x 2 plate, drawn by `plate.dat`.
fn sources(dir: &Path) {
    let plate = format!("1 16 0 0 0 {IDENTITY} plate.dat\n");
    let stud = format!("1 16 0 0 0 {IDENTITY} stud.dat\n");
    // Turned a quarter about the tube's own line, and turned over.
    let about_its_line = "1 16 0 4 0 0 0 1 0 -1 0 -1 0 0 stud4.dat\n";
    // Tilted 10 degrees about z, and turned over, with its mouth still at 0, 8, 0.
    let tilted = "1 16 0.694593 4.060769 0 0.984808 0.173648 0 0.173648 -0.984808 0 0 0 1 stud4.dat\n";
    let repeated = [
        &tube(0.0),
        &tube(0.0),
        about_its_line,
        &tube(0.4),
        &tube(0.6),
        tilted,
        &plate,
    ]
    .concat();
    let wide = format!("1 16 0 4 0 2 0 0 0 -1 0 0 0 1 stud4.dat\n{plate}");
    let pair = format!("1 16 0 0 0 {IDENTITY} wide.dat\n1 16 0 0 0 {IDENTITY} wide.dat\n{stud}");
    let finger = json!({
        "type": "fgr", "position": [20.0, 4.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        "values": { "genderofs": "M", "mirror": "cor", "seq": "8" },
    });
    let by_hand = json!({ "parts": [ { "part": "mixed", "note": "Measured.", "points": [finger] } ], "without": [] });
    write_files(
        dir,
        &[
            ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
            ("ldraw/p/stud.dat", &ldraw_file("Stud", "2026-08", "")),
            ("ldraw/p/plate.dat", &ldraw_file("Plate", "2026-08", PLATE)),
            (
                "ldraw/parts/3022.dat",
                &ldraw_file("Plate  2 x  2", "2026-08", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/far.dat",
                &ldraw_file("Far", "2026-08", &lines(&[&tube(100.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/later.dat",
                &ldraw_file("Later", "2026-10", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            (
                "ldraw/parts/mixed.dat",
                &ldraw_file("Mixed", "2026-08", &lines(&[&tube(0.0), &plate, &stud])),
            ),
            ("ldraw/parts/none.dat", &ldraw_file("None", "2026-08", &plate)),
            ("ldraw/parts/pair.dat", &ldraw_file("Pair", "2026-08", &pair)),
            (
                "ldraw/parts/repeated.dat",
                &ldraw_file("Repeated", "2026-08", &repeated),
            ),
            (
                "ldraw/parts/tubes.dat",
                &ldraw_file("Tubes", "2026-10", &lines(&[&tube(-10.0), &tube(10.0), &plate])),
            ),
            ("ldraw/parts/wide.dat", &ldraw_file("Wide", "2026-08", &wide)),
            ("shadow/p/stud.dat", "0 !LDCAD SNAP_CYL [gender=M] [secs=R 6 4]\n"),
            (
                "shadow/parts/3022.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [caps=one] [secs=R 6 4] [pos=0 8 0]\n",
            ),
            ("shadow/parts/mixed.dat", "0 !LDCAD SNAP_CYL [gender=F] [pos=10 8 10]\n"),
            ("by-hand/points.json", &by_hand.to_string()),
            ("by-hand/sources.json", r#"{ "mixed": { "mixed.dat": "0" } }"#),
            ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
        ],
    );
    let mut pins = json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json"));
    pins["shadow"]["covers"] = "2026-08".into();
    fs::write(dir.join("pins.json"), pins.to_string()).unwrap();
}

fn kinds(points: &[Value]) -> Vec<&str> {
    points.iter().map(|point| point["type"].as_str().unwrap()).collect()
}

#[test]
fn writes_a_tube_point_as_the_spec_gives_it_also_where_a_socket_stands_at_its_mouth() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = command(dir.path(), "4", &CONNECTIONS);
    succeeds(&output);
    let plate = points(dir.path(), "3022");
    assert_eq!(kinds(&plate), ["cyl", "cyl", "tube"]);
    // The socket the Shadow Library gives at the tube's mouth, facing the same way, and the tube point.
    assert_eq!(plate[1]["position"], json!([0.0, 8.0, 0.0]));
    assert_eq!(plate[1]["values"]["gender"], "F");
    assert_eq!(
        plate[2],
        json!({ "type": "tube", "position": [0.0, 8.0, 0.0],
                "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {} })
    );
    let text = fs::read_to_string(dir.path().join("out/connections/3022.json")).unwrap();
    assert!(text.contains("\"values\": {}"), "the empty values are written: {text}");
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(part(&parts, "3022")["connections"]["points"], 3);
    assert_eq!(
        part(&parts, "3022")["tubes"],
        json!({ "points": 1, "repeats": 0, "dropped": 0 })
    );
    assert!(String::from_utf8_lossy(&output.stdout).ends_with(
        "7 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow \
         Library\n9 tube points on 6 parts\n"
    ));
}

#[test]
fn keeps_every_other_point_in_its_place_and_puts_the_tube_points_after_them() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    // Gathered: the tube, the stud, the Shadow Library's own socket, the finger placed by hand.
    let mixed = points(dir.path(), "mixed");
    assert_eq!(kinds(&mixed), ["cyl", "cyl", "fgr", "tube"]);
    assert_eq!(mixed[0]["values"]["gender"], "M");
    assert_eq!(mixed[1]["values"]["gender"], "F");
    assert_eq!(mixed[2]["added"], true);
    assert!(mixed[3].get("added").is_none(), "{}", mixed[3]);
    // The same library with no part drawing a tube gives the same points in the same places.
    let without = tempfile::tempdir().unwrap();
    sources(without.path());
    for name in ["3022", "far", "later", "mixed"] {
        let path = without.path().join(format!("ldraw/parts/{name}.dat"));
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|line| !line.contains("stud4.dat")).collect();
        fs::write(path, lines.join("\n") + "\n").unwrap();
    }
    succeeds(&command(without.path(), "4", &CONNECTIONS));
    for name in ["3022", "far", "later", "mixed"] {
        let with = points(dir.path(), name);
        let others: Vec<&Value> = with.iter().filter(|point| point["type"] != "tube").collect();
        let plain = points(without.path(), name);
        assert_eq!(others, plain.iter().collect::<Vec<_>>(), "{name}");
        assert_eq!(others.len() + 1, with.len(), "{name}: its tube point follows them");
        assert_eq!(with.last().unwrap()["type"], "tube", "{name}");
        let checksum = |dir: &Path| {
            let parts = list(&dir.join("out"), "connections.json");
            part(&parts, name)["connections"]["content_sha256"].clone()
        };
        assert_ne!(
            checksum(dir.path()),
            checksum(without.path()),
            "{name}: its points changed (TRL-4)"
        );
    }
}

#[test]
fn keeps_only_the_first_of_the_tube_points_that_repeat_one_another() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    // Drawn twice alike, once turned about its own line and once 0.4 LDU off: one point. The one 0.6 LDU
    // off and the one tilted 10 degrees are tubes of their own.
    let repeated = points(dir.path(), "repeated");
    assert_eq!(kinds(&repeated), ["tube", "tube", "tube"]);
    assert_eq!(repeated[0]["position"], json!([0.0, 8.0, 0.0]));
    assert_eq!(
        repeated[0]["orientation"],
        json!([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        "the first gathered is the one kept"
    );
    assert_eq!(repeated[1]["position"], json!([0.59375, 8.0, 0.0]));
    assert_eq!(repeated[2]["orientation"][4], 0.984_808);
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(
        part(&parts, "repeated")["tubes"],
        json!({ "points": 3, "repeats": 3, "dropped": 0 })
    );
}

#[test]
fn gives_a_part_with_only_tube_points_a_file_and_leaves_it_out_of_those_updated_after_the_shadow_library() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    let tubes = part(&parts, "tubes");
    assert_eq!(tubes["connections"]["file"], "connections/tubes.json");
    assert_eq!(tubes["connections"]["points"], 2);
    assert_eq!(tubes["tubes"]["points"], 2);
    assert!(tubes.get("missing").is_none(), "{tubes}");
    // LDraw changed both after the Shadow Library was made. Only the one with a point that is no tube
    // point can be out of step with it.
    assert!(tubes["connections"].get("updated_after_shadow").is_none(), "{tubes}");
    assert_eq!(part(&parts, "later")["connections"]["updated_after_shadow"], "2026-10");
    assert_eq!(kinds(&points(dir.path(), "tubes")), ["tube", "tube"]);
    let none = part(&parts, "none");
    assert_eq!(none["missing"], "the Shadow Library gives it no connection points");
    assert!(none.get("tubes").is_none(), "{none}");
}

#[test]
fn checks_a_tube_point_against_the_parts_shape_by_its_place_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    assert_eq!(kinds(&points(dir.path(), "far")), ["cyl", "tube"]);
    assert_eq!(
        part(&parts, "far")["connections"]["off_part"],
        json!([{ "point": 1, "reason": "outside the part's bounding box grown by 1 LDU" }])
    );
    // A mouth is on its part: 3022's is listed nowhere.
    assert!(part(&parts, "3022")["connections"].get("off_part").is_none());
}

#[test]
fn lists_the_tubes_dropped_on_the_way_to_each_part_with_a_file_or_without() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    succeeds(&command(dir.path(), "4", &CONNECTIONS));
    let parts = list(&dir.path().join("out"), "connections.json");
    let wide = part(&parts, "wide");
    assert_eq!(wide["missing"], "the Shadow Library gives it no connection points");
    assert_eq!(wide["tubes"], json!({ "points": 0, "repeats": 0, "dropped": 1 }));
    let pair = part(&parts, "pair");
    assert_eq!(pair["connections"]["points"], 1);
    assert_eq!(pair["tubes"], json!({ "points": 0, "repeats": 0, "dropped": 2 }));
}

#[test]
fn writes_the_same_points_in_the_same_order_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        let mut args = CONNECTIONS;
        args[8] = out;
        succeeds(&command(dir.path(), threads, &args));
    }
    let read = |out: &str, file: &str| fs::read_to_string(dir.path().join(out).join(file)).unwrap();
    assert_eq!(read("first", "connections.json"), read("second", "connections.json"));
    for name in ["3022", "far", "later", "mixed", "pair", "repeated", "tubes"] {
        let file = format!("connections/{name}.json");
        assert_eq!(read("first", &file), read("second", &file), "{name}");
    }
}

#[test]
fn leaves_the_joints_of_a_part_as_they_are_without_its_tube_points() {
    // A finger and a fork that make a hinge, as the joints tests have them; with a tube under each, or not.
    let finger = cuboid([-2, -2, -2], [12, 2, 2]);
    let fork = [
        cuboid([-14, 2, -2], [2, 4, 2]),
        cuboid([-14, -4, -2], [2, -2, 2]),
        cuboid([-14, -4, -2], [-6, 4, 2]),
    ]
    .concat();
    let build = |with_tubes: bool| {
        let dir = tempfile::tempdir().unwrap();
        let under = if with_tubes { tube(0.0) } else { String::new() };
        write_files(
            dir.path(),
            &[
                ("ldraw/p/stud4.dat", &ldraw_file("Stud Tube Open", "2026-08", "")),
                (
                    "ldraw/parts/finger.dat",
                    &ldraw_file("Finger", "2026-08", &lines(&[&under, &finger])),
                ),
                (
                    "ldraw/parts/fork.dat",
                    &ldraw_file("Fork", "2026-08", &lines(&[&under, &fork])),
                ),
                ("shadow/parts/finger.dat", "0 !LDCAD SNAP_FGR [genderOfs=M] [seq=4]\n"),
                ("shadow/parts/fork.dat", "0 !LDCAD SNAP_FGR [genderOfs=M] [seq=2 4 2]\n"),
                ("by-hand/points.json", r#"{ "parts": [], "without": [] }"#),
                ("by-hand/sources.json", "{}"),
                ("by-hand/stops.json", r#"{ "checks": [], "corrections": [] }"#),
            ],
        );
        let pins = concat!(env!("CARGO_MANIFEST_DIR"), "/sources/pins.json");
        for args in [
            &["shapes", "--ldraw", "ldraw", "--out", "out"][..],
            &[
                "connections",
                "--ldraw",
                "ldraw",
                "--shadow",
                "shadow",
                "--pins",
                pins,
                "--out",
                "out",
            ],
            &["grids", "--ldraw", "ldraw", "--out", "out"],
        ] {
            succeeds(&command(dir.path(), "4", args));
        }
        succeeds(&joints(dir.path(), "4"));
        let finger = points(dir.path(), "finger");
        let kinds: Vec<String> = kinds(&finger).into_iter().map(str::to_owned).collect();
        let mut list = json(&dir.path().join("out/joints.json"));
        (list["hinges"].take(), kinds)
    };
    let (with, kinds) = build(true);
    assert_eq!(kinds, ["fgr", "tube"]);
    let (without, kinds) = build(false);
    assert_eq!(kinds, ["fgr"]);
    assert_eq!(with[0]["points"], json!([0, 0]));
    assert_eq!(with, without);
}
