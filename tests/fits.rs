//! CHE-1, CHE-2, CHE-4 and PAG-1 to PAG-3: every assembly that holds both halves of a pair is compared with
//! where the points put them, a print in it taken for its plain part; a point nothing joins and an assembly
//! whose halves are of two groups are listed; and the review page is given the pairs to draw, put together.

use std::path::Path;

use brick_part_data::checks::fits::{self, Alone, OtherGroups, Report};
use brick_part_data::connections::by_hand::JointKind;
use brick_part_data::ldraw::library::Library;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
/// An orientation whose y direction, the axle, is z.
const ALONG_Z: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];

/// A fit point of a part, by hand when `added`.
fn point(gender: &str, shape: &str, group: &str, z: f64, added: bool) -> Value {
    let mut point = json!({ "type": "gen", "position": [0.0, 0.0, z], "orientation": ALONG_Z,
        "values": { "bounding": format!("{shape} 9 9 9"), "gender": gender, "group": group } });
    if added {
        point["added"] = true.into();
    }
    point
}

fn tire(group: &str) -> Value {
    json!([point("F", "cyl", group, 0.0, true)])
}

fn wheel(group: &str) -> Value {
    json!([point("M", "cyl", group, 0.0, true)])
}

/// Writes, in `dir`, a build whose parts have the fit points `points` and an LDraw library of those parts
/// and `assemblies`, each a name and the lines of its file, and checks the one against the other.
fn check(dir: &Path, points: &Value, assemblies: &[(&str, String)]) -> Report {
    let parts: Vec<&String> = points.as_object().unwrap().keys().collect();
    let list = json!({ "parts": [ { "connections": { "filled": 2 } }, { "connections": {} }, {} ],
        "by_hand": { "given": parts, "stale": {}, "lost": {}, "unneeded": {}, "unlisted": { "9": ["rim9_9", null] } },
        "fits": { "library_groups": ["rim8_6"], "points": points,
                  "without": [ { "part": "7", "kind": "glass", "why": "No frame fits it." } ] } });
    let mut ends: serde_json::Map<String, Value> = parts
        .iter()
        .map(|part| ((*part).clone(), json!({ "end": "exact" })))
        .collect();
    ends.insert(
        "tire-print".to_owned(),
        json!({ "end": "stand_in", "part": "tire", "position": [0, 0, 0], "rotation": [1, 0, 0, 0, 1, 0, 0, 0, 1] }),
    );
    let mut files: Vec<(String, String)> = parts
        .iter()
        .map(|part| (format!("ldraw/parts/{part}.dat"), "0 A part\n".to_owned()))
        .collect();
    files.push(("ldraw/parts/tire-print.dat".to_owned(), "0 A print\n".to_owned()));
    files.push(("connections.json".to_owned(), list.to_string()));
    files.push(("names.json".to_owned(), json!({ "names": ends }).to_string()));
    files.extend(
        assemblies
            .iter()
            .map(|(name, lines)| (format!("ldraw/parts/{name}.dat"), format!("0 An assembly\n{lines}"))),
    );
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &files);
    let report = fits::check(dir, &Library::open(&dir.join("ldraw")).unwrap()).unwrap();
    fits::write(&report, dir).unwrap();
    report
}

/// A reference to `name` at `x`, 0, `z`.
fn at(name: &str, x: f64, z: f64) -> String {
    format!("1 16 {x} 0 {z} {IDENTITY} {name}.dat\n")
}

/// Each assembly found out of place, with its two parts.
fn out_of_place(report: &Report) -> Vec<(&str, [&str; 2])> {
    report
        .out_of_place
        .iter()
        .map(|found| (found.assembly.as_str(), found.parts.each_ref().map(String::as_str)))
        .collect()
}

#[test]
fn compares_every_assembly_with_where_the_points_put_its_tire() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "tire": tire("a"), "wheel": wheel("a") });
    let report = check(
        dir.path(),
        &points,
        &[
            ("a-right", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 0.0)),
            ("b-near", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 1.0)),
            ("c-far", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 1.5)),
            ("d-beside", at("wheel", 0.0, 0.0) + &at("tire", 5.0, 0.0)),
            (
                "e-round",
                at("wheel", 0.0, 0.0) + "1 16 0 0 0 0 1 0 1 0 0 0 0 -1 tire.dat\n",
            ),
            (
                "f-tilted",
                at("wheel", 0.0, 0.0)
                    + "1 16 0 0 0 1 0 0 0 0.999390827 0.034899497 0 -0.034899497 0.999390827 tire.dat\n",
            ),
            ("g-print", at("wheel", 0.0, 0.0) + &at("tire-print", 0.0, 7.0)),
            ("h-inside", at("a-right", 100.0, 0.0) + &at("wheel", 0.0, 0.0)),
            ("i-alone", at("tire", 0.0, 0.0)),
        ],
    );
    assert_eq!(report.checked, 8);
    assert_eq!(
        out_of_place(&report),
        [
            ("c-far", ["wheel", "tire"]),
            ("d-beside", ["wheel", "tire"]),
            ("f-tilted", ["wheel", "tire"]),
            ("g-print", ["wheel", "tire"]),
        ]
    );
    let far = &report.out_of_place[0];
    assert_eq!((far.is_at, far.put_at), ([0.0, 0.0, 1.5], [0.0, 0.0, 0.0]));
    assert!((report.out_of_place[2].turned - 2.0).abs() < 0.01);
}

#[test]
fn holds_each_tire_against_the_nearest_wheel_on_its_axle_and_the_point_of_its_own_group() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "big-tire": tire("b"), "tire": tire("a"), "wheel": wheel("a"),
        // Two points of one seat, as wheel 6014a has: the nearer is of another group.
        "both": [point("M", "cyl", "rim8_6", 1.0, false), point("M", "cyl", "b", -0.5, true)],
    });
    let report = check(
        dir.path(),
        &points,
        &[
            (
                "axle",
                at("wheel", 0.0, 0.0) + &at("both", 0.0, 40.0) + &at("tire", 0.0, 0.5) + &at("big-tire", 0.0, 40.4),
            ),
            ("wrong", at("wheel", 0.0, 0.0) + &at("big-tire", 0.0, 0.0)),
        ],
    );
    assert_eq!(out_of_place(&report), []);
    assert_eq!(report.checked, 1);
    assert_eq!(
        report.other_groups,
        [OtherGroups {
            assembly: "wrong".to_owned(),
            parts: ["wheel".to_owned(), "big-tire".to_owned()],
            groups: ["a".to_owned(), "b".to_owned()],
        }]
    );
}

#[test]
fn holds_glass_to_every_direction_of_its_frame() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({ "frame": [point("F", "box", "g", 0.0, true)], "glass": [point("M", "box", "g", 0.0, true)] });
    let report = check(
        dir.path(),
        &points,
        &[
            ("right", at("frame", 0.0, 0.0) + &at("glass", 0.0, 0.0)),
            (
                "turned",
                at("frame", 0.0, 0.0) + "1 16 0 0 0 -1 0 0 0 1 0 0 0 -1 glass.dat\n",
            ),
        ],
    );
    assert_eq!(out_of_place(&report), [("turned", ["frame", "glass"])]);
}

#[test]
fn does_not_check_a_pair_with_no_point_placed_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    let own = |gender: &str| json!([point(gender, "cyl", "rim8_6", 0.0, false)]);
    let points = json!({ "tire": own("F"), "wheel": own("M") });
    let report = check(
        dir.path(),
        &points,
        &[("apart", at("wheel", 0.0, 0.0) + &at("tire", 0.0, 2.0))],
    );
    assert_eq!((report.checked, report.pairs), (0, 1));
    assert!(report.out_of_place.is_empty() && report.alone.is_empty() && report.placed.is_empty());
    // The page still says what the assembly shows, and draws the pair no more than any other.
    let drawn = sample(dir.path(), None);
    let about = "wheel tire: Group rim8_6. LDraw's apart has the two together, but elsewhere.";
    assert_eq!(
        drawn,
        [(about.to_owned(), "one tire for each group of wheels".to_owned())]
    );
    assert_eq!(sample(dir.path(), Some(&[])), []);
}

#[test]
fn counts_the_points_and_lists_one_that_nothing_joins() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "tire": tire("a"), "wheel": wheel("a"), "wheel-2": wheel("a"), "lone": tire("b"),
        "frame": [point("F", "box", "b", 0.0, true)],
    });
    let report = check(dir.path(), &points, &[]);
    assert_eq!(
        report.placed,
        [(JointKind::Tire, 2), (JointKind::Wheel, 2), (JointKind::Frame, 1)].into()
    );
    assert_eq!(report.without, [(JointKind::Glass, 1)].into());
    assert_eq!((report.pairs, report.filled), (2, 2));
    assert_eq!(report.unlisted["9"], [None, Some("rim9_9".to_owned())].into());
    let alone = |part: &str, kind| Alone {
        part: part.to_owned(),
        kind,
        group: "b".to_owned(),
    };
    assert_eq!(
        report.alone,
        [alone("frame", JointKind::Frame), alone("lone", JointKind::Tire)],
        "the same group does not join a tire to a frame"
    );
}

/// What the page draws of the build in `dir`, whose parts in `changed` have changed points since the release
/// before, or which has none before it: each pair and why.
fn sample(dir: &Path, changed: Option<&[&str]>) -> Vec<(String, String)> {
    let list = json!({ "previous": changed.map(|_| "2.0.3"), "added": [], "changed": changed.unwrap_or(&[]).iter()
        .map(|name| json!({ "name": name, "outputs": ["connections"] })).collect::<Vec<_>>() });
    write_files(dir, &[("changes.json", &list.to_string())]);
    fits::sample(dir)
        .unwrap()
        .into_iter()
        .map(|drawn| (drawn.parts.join(" ") + ": " + &drawn.about, drawn.why))
        .collect()
}

#[test]
fn draws_a_tire_for_each_group_all_glass_and_what_no_assembly_has() {
    let dir = tempfile::tempdir().unwrap();
    let points = json!({
        "tire-1": tire("a"), "tire-2": tire("a"), "tire-3": tire("a"), "wheel-1": wheel("a"), "wheel-2": wheel("a"),
        "frame": [point("F", "box", "g", 0.0, true)], "glass": [point("M", "box", "g", 0.0, true)],
    });
    check(
        dir.path(),
        &points,
        &[
            ("one", at("wheel-2", 0.0, 0.0) + &at("tire-2", 0.0, 0.0)),
            ("two", at("wheel-2", 0.0, 0.0) + &at("tire-3", 0.0, 9.0)),
        ],
    );
    let pair = |about: &str, why: &str| (about.to_owned(), why.to_owned());
    let none = "no assembly has it with a partner";
    let all = [
        pair("frame glass: Group g. No LDraw assembly has the two together.", none),
        pair("wheel-1 tire-1: Group a. No LDraw assembly has the two together.", none),
        pair(
            "wheel-2 tire-2: Group a. LDraw's one has the two together, and agrees.",
            "one tire for each group of wheels",
        ),
        pair(
            "wheel-2 tire-3: Group a. LDraw's two has the two together, but elsewhere.",
            "an assembly has it elsewhere",
        ),
    ];
    assert_eq!(sample(dir.path(), None), all, "the first release draws every one");
    // Later, only what changed, and what an assembly has elsewhere.
    assert_eq!(sample(dir.path(), Some(&["glass"])), [all[0].clone(), all[3].clone()]);
    assert_eq!(sample(dir.path(), Some(&["wheel-2"])), [all[2].clone(), all[3].clone()]);
    assert_eq!(sample(dir.path(), Some(&[])), [all[3].clone()]);
}

#[test]
fn draws_one_pair_across_groups_made_one() {
    let dir = tempfile::tempdir().unwrap();
    // No assembly joins the first two tires' wheels to the other's: the group was made of two by hand.
    let points = json!({
        "tire-1": tire("a"), "tire-2": tire("a"), "tire-3": tire("a"), "tire-4": tire("b"),
        "wheel-1": wheel("a"), "wheel-2": wheel("a"), "wheel-3": wheel("a"), "wheel-4": wheel("b"),
    });
    let on = |wheel: &str, tire: &str| at(wheel, 0.0, 0.0) + &at(tire, 0.0, 0.0);
    check(
        dir.path(),
        &points,
        &[
            ("one", on("wheel-3", "tire-1")),
            ("other", on("wheel-1", "tire-3")),
            // Found last, it joins the wheels of the first two tires.
            (
                "shared",
                on("wheel-2", "tire-1") + &at("wheel-3", 0.0, 90.0) + &at("tire-2", 0.0, 90.0),
            ),
            ("whole", on("wheel-4", "tire-4")),
        ],
    );
    let across: Vec<String> = sample(dir.path(), None)
        .into_iter()
        .filter(|(_, why)| why == "one tire across groups made one")
        .map(|(about, _)| about)
        .collect();
    assert_eq!(
        across,
        ["wheel-2 tire-3: Group a. No LDraw assembly has the two together."]
    );
    assert_eq!(
        sample(dir.path(), Some(&[])),
        [],
        "a later release draws only what changed"
    );
}

#[test]
fn draws_a_pair_put_together_by_its_points() {
    let dir = tempfile::tempdir().unwrap();
    let mut points = json!({ "tire": tire("a"), "wheel": wheel("a") });
    points["tire"][0]["position"] = json!([0.0, 5.0, 0.0]);
    points["tire"][0]["orientation"] = json!([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    points["wheel"][0]["position"] = json!([1.0, 2.0, 3.0]);
    check(dir.path(), &points, &[]);
    sample(dir.path(), None);
    let drawn = fits::sample(dir.path()).unwrap();
    assert_eq!(drawn.len(), 1);
    assert!(drawn[0].see_through);
    // The tire's point, 5 along its own y, lands on the wheel's once y is turned to z.
    assert_eq!(drawn[0].poses[0].position, [1.0, 2.0, -2.0]);
    assert_eq!(drawn[0].poses[0].rotation, ALONG_Z);
}

#[test]
fn draws_a_pair_by_the_points_placed_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    // Each part has the Shadow Library's point first, 2 or 5 along the axle from the one placed by hand.
    let points = json!({
        "tire": [point("F", "cyl", "rim8_6", 5.0, false), point("F", "cyl", "rim8_6", 0.0, true)],
        "wheel": [point("M", "cyl", "rim8_6", 2.0, false), point("M", "cyl", "rim8_6", 0.0, true)],
    });
    check(dir.path(), &points, &[]);
    sample(dir.path(), None);
    let drawn = fits::sample(dir.path()).unwrap();
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn[0].poses[0].position, [0.0, 0.0, 0.0]);
}
