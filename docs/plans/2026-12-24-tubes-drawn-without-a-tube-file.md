# Place a tube point at tubes a part draws without a tube file: implementation plan

**Goal:** Each tube the spec's count found that a stud can go into has a tube point in the next release, the four wing plates' among them, and the release's readme says how to read a tube point and a socket at one mouth.

**Architecture:** The work is data and words. `by-hand/points.json` gets 102 entries, which a build already takes, checks and passes on to assemblies. `TUBES` in `src/package/credits.rs` changes. The converter's code does not.

**Spec:** docs/specs/2026-12-24-tubes-drawn-without-a-tube-file-design.md

**Implements:** DRW-1 to DRW-5, TXT-1, TXT-2, CHD-1 to CHD-3

## Global constraints

- A tube point has the mouth as `position`, minus Y of its `orientation` pointing into the tube, a second column as long as the tube is high over 4 LDU, and empty `values`.
- No other point of any part changes, no point the parts have moves, and no joint changes.
- The converter does not change, nor do the ordinary sockets the wing plates have.
- This repository's `README.md` stays as it is (TXT-2): it says already that such a tube has a point only when one is placed by hand.
- Nothing is released from this work. The points ship with the next release, which the owner starts.

## Decisions

All of these are the session's calls.

- **The parts were looked at before this plan was written,** so that it carries entries that stand. A scratch build was made with all 344 drafted points. Each of the 106 parts was then drawn from that build's own shapes and points, by a throwaway script with the review page's library, from straight in front of its tubes and from the side. Task 3 looks at them again, on the review page.
- **28 of the 344 points are taken out, and four parts get no entry:** `11213` (8), `35443` (4), `35446` (8) and `89523` (8). Each of their tubes is half a tube, closed by a straight wall whose face runs through the tube's middle from side to side. A stud plainly cannot go in. The count's test for something solid near the middle missed a wall whose face lies on the middle itself. By DRW-4, `by-hand/README.md` names them. No assembly loses a point by it. That leaves 102 entries with 316 points.
- **34 lengths on 10 parts are corrected** to the tube's low side. The readme says a tube under a sloped ceiling is longer than its length on its high side, so the length is the low side's, and the count had another for these. `43720` and `43721` had 20 for tubes of 4.3 and 10.1. The tubes of `47846`, `49949` and `52040` are 4 on one side of a hole through the brick and 20 on the other, and get 4, which the count gave the other bricks of that kind. Four tubes of `6222` get 6 for 20. `42862` and `48165` get 7.02 for 4, `24599` 5.48 for 4, and `22391` 5.08 for 3.6. Every other length was compared with the drawn wall of its bore, and stands.
- **The six tubes of `6061b` keep 10,** the length to where the axle hole in them begins. Their wall is drawn through the whole brick, from one mouth to the other.
- **Doubtful points that stay,** by the owner's bar: the tube at `[0, 56, 0]` of `u9327c01`, only 2 LDU deep, so a third of a stud would go into the part; the half tubes of `11833`, open to the hole in its middle; and the notches at the edges of `30246` and `6259`.
- **Inheritance:** 31 assemblies get 40 more points from these entries, the 18 and the 13 the spec names. So the next release has 356 more tube points than release 2.0.5, on 133 parts.
- **The checksums in `by-hand/sources.json` are written by `by-hand record`,** in Task 1, and not printed here. The task records them as an amendment, "written by the command this task names".
- **`by-hand/README.md` also says to measure a tube on its low side,** which is what went wrong in the count.

## Review focus

- **A point that points the wrong way.** A build refuses a left-handed or empty turn, and not one turned round. Only `6061b` has tubes that open to a side. Task 3 looks at the lines, which must stand out of the mouths, and Task 1's test holds the wings' points in full.
- **A point lost, or added, by a later edit.** `every_tube_drawn_without_a_tube_file_has_its_points` holds the names and the total, in Task 1.
- **A reader that takes the wings' sockets as before.** The readme is all this repository can do about it. `the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one` holds the rule and the turned-round socket, in Task 2.
- **A part whose LDraw file changed since the points were drafted.** `every_part_has_the_files_it_was_made_from`, a test there is, fails without the checksums, and a build calls an entry stale when one differs.

### Task 1: Place the points

**Implements:** DRW-1, DRW-2, DRW-3, DRW-4, DRW-5, CHD-1

**Test:** `cargo test --locked --test by_hand_points`

**Files:**
- Modify: `by-hand/points.json`, `by-hand/README.md`
- Modify, by command: `by-hand/sources.json`
- Test: `tests/by_hand_points.rs`

**Interfaces:**
- Consumes: `read_points`, which takes tube points (HND-1), and the `by-hand record` command.
- Produces: 102 entries with 316 tube points, and their files' checksums; the test's `TUBES`.

- [ ] **Step 1: Write the failing test: the parts with tube points placed by hand, how many points they have, and the wings' eight in full**

```rust edit path=tests/by_hand_points.rs
<<<<<<< find
//! a group that has a wheel. GLS-2 and GLS-3: every glass is placed, in a group that has a frame.
=======
//! a group that has a wheel. GLS-2 and GLS-3: every glass is placed, in a group that has a frame. CHD-1: the
//! tubes drawn without a tube file have their points, the wing plates' in full.
>>>>>>> replace
<<<<<<< find
fn folder() -> PathBuf {
=======
/// The parts with tubes they draw without a tube file (DRW-1, DRW-3).
const TUBES: [&str; 102] = [
    "11290", "11833", "12622", "12622p01", "12622p02", "14181", "17485", "22391", "22888", "2350a", "2350b", "2350c",
    "24599", "2680a", "2680b", "2681", "27191c01", "2856", "28738", "2904", "29115", "2928", "30183", "30246", "3049a",
    "3137", "3396", "3544", "3545", "41767", "41768", "41769a", "41769b", "41770a", "41770b", "41948", "42021", "422",
    "42862", "4320", "43720", "43721", "44665", "46524", "47122", "47397", "47398", "47405", "47407", "47432", "47452",
    "47454", "47846", "47855", "48165", "48169", "48170", "48171", "48172", "48205", "48208", "49612", "49743",
    "49949", "50304", "50305", "52040", "54383", "54384", "54929c01", "5518", "5651", "57792", "58124c02", "60474",
    "6051c01", "6051c02", "6051c03", "6051c04", "6061b", "6065", "6222", "62501c01", "6259", "65426", "65429", "67361",
    "74569", "74569p01", "76795", "78443", "78444", "80015", "87081", "87559", "91405", "92340", "95188", "98286",
    "t1001c01", "u9251", "u9327c01",
];

fn folder() -> PathBuf {
>>>>>>> replace
<<<<<<< find
            let value = |name: &str| point.values.get(name).map(String::as_str);
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
=======
            let value = |name: &str| point.values.get(name).map(String::as_str);
            assert!(!point.added, "{}: a build marks it, not the file", entry.part);
            if point.kind == "tube" {
                // It has no values, and reading the file refuses one that does.
                continue;
            }
            assert_eq!(value("mirror"), Some("cor"), "{}", entry.part);
>>>>>>> replace
<<<<<<< find
/// The one fit point of the part `name`.
=======
#[test]
fn every_tube_drawn_without_a_tube_file_has_its_points() {
    let parts = read_points(&folder()).unwrap().parts;
    let tubes: BTreeMap<&str, Vec<&Written>> = parts
        .iter()
        .map(|entry| {
            let points = entry.points.iter().filter(|point| point.kind == "tube");
            (entry.part.as_str(), points.collect::<Vec<_>>())
        })
        .filter(|(_, points)| !points.is_empty())
        .collect();
    assert_eq!(tubes.keys().copied().collect::<Vec<_>>(), TUBES);
    assert_eq!(tubes.values().map(Vec::len).sum::<usize>(), 316);
    // The wing plates, whose two tubes are listed as ordinary sockets too.
    let as_drawn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (part, mouths) in [
        ("54383", [[-10.0, 8.0, 40.0], [10.0, 8.0, -20.0]]),
        ("54384", [[-10.0, 8.0, -20.0], [10.0, 8.0, 40.0]]),
        ("50304", [[-10.0, 8.0, 20.0], [10.0, 8.0, -40.0]]),
        ("50305", [[-10.0, 8.0, -40.0], [10.0, 8.0, 20.0]]),
    ] {
        let points: Vec<_> = tubes[part]
            .iter()
            .map(|point| (point.position, point.orientation))
            .collect();
        assert_eq!(points, mouths.map(|mouth| (mouth, as_drawn)), "{part}");
    }
}

/// The one fit point of the part `name`.
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --locked --test by_hand_points`

Expected: `every_tube_drawn_without_a_tube_file_has_its_points` fails, with no part on the left and the 102 on the right. The other tests pass.

- [ ] **Step 3: Write the entries, and what the by-hand folder's readme says**

```json edit path=by-hand/points.json
<<<<<<< find
      "part": "11293",
=======
      "part": "11290",
      "note": "At 3 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "11293",
>>>>>>> replace
<<<<<<< find
      "part": "11957",
=======
      "part": "11833",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "11957",
>>>>>>> replace
<<<<<<< find
      "part": "13971",
=======
      "part": "12622",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "12622p01",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "12622p02",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "13971",
>>>>>>> replace
<<<<<<< find
      "part": "15038",
=======
      "part": "14181",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, -70.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 8.0, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, -70.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "15038",
>>>>>>> replace
<<<<<<< find
      "part": "18450",
=======
      "part": "17485",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "18450",
>>>>>>> replace
<<<<<<< find
      "part": "22969",
=======
      "part": "22391",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 23.5, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.27, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "22888",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-60.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "22969",
>>>>>>> replace
<<<<<<< find
      "part": "2377",
=======
      "part": "2350a",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 140.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2350b",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 140.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2350c",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 140.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2377",
>>>>>>> replace
<<<<<<< find
      "part": "245c01",
=======
      "part": "24599",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [40.0, 24.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.37, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 24.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.37, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "245c01",
>>>>>>> replace
<<<<<<< find
      "part": "2695",
=======
      "part": "2680a",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 120.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 120.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 120.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 120.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2680b",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 120.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 120.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 120.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 120.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2681",
      "note": "At 4 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-20.0, 240.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 240.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 240.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 240.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2695",
>>>>>>> replace
<<<<<<< find
      "part": "2807",
=======
      "part": "27191c01",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 96.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2807",
>>>>>>> replace
<<<<<<< find
      "part": "2857",
=======
      "part": "2856",
      "note": "At 6 tubes the part draws without a tube file, 4 whole and 2 cut.",
      "points": [
        {"type": "tube", "position": [-60.0, 23.5, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 23.5, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 23.5, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 23.5, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 23.5, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 23.5, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2857",
>>>>>>> replace
<<<<<<< find
      "part": "2902",
=======
      "part": "28738",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [0.0, 96.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 96.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2902",
>>>>>>> replace
<<<<<<< find
      "part": "2917",
=======
      "part": "2904",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "29115",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.3125, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2917",
>>>>>>> replace
<<<<<<< find
      "part": "2994",
=======
      "part": "2928",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "2994",
>>>>>>> replace
<<<<<<< find
      "part": "30185",
=======
      "part": "30183",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "30185",
>>>>>>> replace
<<<<<<< find
      "part": "30285",
=======
      "part": "30246",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 144.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "30285",
>>>>>>> replace
<<<<<<< find
      "part": "30648",
=======
      "part": "3049a",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 3.5, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "30648",
>>>>>>> replace
<<<<<<< find
      "part": "3137c02",
=======
      "part": "3137",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "3137c02",
>>>>>>> replace
<<<<<<< find
      "part": "34337",
=======
      "part": "3396",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "34337",
>>>>>>> replace
<<<<<<< find
      "part": "35578",
=======
      "part": "3544",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "3545",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "35578",
>>>>>>> replace
<<<<<<< find
      "part": "41893",
=======
      "part": "41767",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41768",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41769a",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41769b",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41770a",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41770b",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "41893",
>>>>>>> replace
<<<<<<< find
      "part": "4259",
=======
      "part": "41948",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-60.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "42021",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [0.0, 48.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 48.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "422",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "4259",
>>>>>>> replace
<<<<<<< find
      "part": "43967",
=======
      "part": "42862",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [10.0, 24.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.755, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "4320",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 0.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 3.4, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "43720",
      "note": "At 2 tubes the part draws without a tube file, 1 whole and 1 cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.075, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.525, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "43721",
      "note": "At 2 tubes the part draws without a tube file, 1 whole and 1 cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.075, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.525, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "43967",
>>>>>>> replace
<<<<<<< find
      "part": "44771",
=======
      "part": "44665",
      "note": "At 3 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-20.0, 104.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 104.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 104.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "44771",
>>>>>>> replace
<<<<<<< find
      "part": "4720",
=======
      "part": "46524",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47122",
      "note": "At 21 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-200.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-180.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-160.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-140.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-100.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-60.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [100.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [140.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [160.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [180.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [200.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "4720",
>>>>>>> replace
<<<<<<< find
      "part": "47972",
=======
      "part": "47397",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47398",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47405",
      "note": "At 4 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-100.0, 8.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-60.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [100.0, 8.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47407",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-40.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47432",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-10.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47452",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47454",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-10.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47846",
      "note": "At 3 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 48.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 48.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 48.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47855",
      "note": "At 9 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-80.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-60.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "47972",
>>>>>>> replace
<<<<<<< find
      "part": "4862",
=======
      "part": "48165",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 24.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.755, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48169",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48170",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48171",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48172",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48205",
      "note": "At 3 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "48208",
      "note": "At 3 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "4862",
>>>>>>> replace
<<<<<<< find
      "part": "497c01",
=======
      "part": "49612",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [30.0, 64.0, -50.0], "orientation": [1.0, 0.0, 0.0, 0.0, 6.75, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [50.0, 64.0, -30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 6.75, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "49743",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 32.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "497c01",
>>>>>>> replace
<<<<<<< find
      "part": "50337",
=======
      "part": "49949",
      "note": "At 6 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 104.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 104.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 104.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 104.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 104.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 104.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "50304",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "50305",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "50337",
>>>>>>> replace
<<<<<<< find
      "part": "52985",
=======
      "part": "52040",
      "note": "At 12 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-100.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-100.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-100.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, -100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, -100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, -100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [100.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [100.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [100.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "52985",
>>>>>>> replace
<<<<<<< find
      "part": "55976",
=======
      "part": "54383",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "54384",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-10.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [10.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "54929c01",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [-10.0, 32.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "5518",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "55976",
>>>>>>> replace
<<<<<<< find
      "part": "56890",
=======
      "part": "5651",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [40.0, 24.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 24.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "56890",
>>>>>>> replace
<<<<<<< find
      "part": "58090",
=======
      "part": "57792",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "58090",
>>>>>>> replace
<<<<<<< find
      "part": "59895",
=======
      "part": "58124c02",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 16.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "59895",
>>>>>>> replace
<<<<<<< find
      "part": "60593",
=======
      "part": "60474",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6051c01",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6051c02",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6051c03",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6051c04",
      "note": "At 2 tubes the part draws without a tube file, both whole.",
      "points": [
        {"type": "tube", "position": [-40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 104.0, 100.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "60593",
>>>>>>> replace
<<<<<<< find
      "part": "61053",
=======
      "part": "6061b",
      "note": "At 6 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-20.0, 20.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -2.5, 0.0], "values": {}},
        {"type": "tube", "position": [-20.0, 20.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2.5, 0.0], "values": {}},
        {"type": "tube", "position": [0.0, 20.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -2.5, 0.0], "values": {}},
        {"type": "tube", "position": [0.0, 20.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2.5, 0.0], "values": {}},
        {"type": "tube", "position": [20.0, 20.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -2.5, 0.0], "values": {}},
        {"type": "tube", "position": [20.0, 20.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2.5, 0.0], "values": {}}
      ]
    },
    {
      "part": "6065",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "61053",
>>>>>>> replace
<<<<<<< find
      "part": "62386",
=======
      "part": "6222",
      "note": "At 8 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "62386",
>>>>>>> replace
<<<<<<< find
      "part": "6292",
=======
      "part": "62501c01",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 24.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6259",
      "note": "At 3 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 96.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 96.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 96.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6292",
>>>>>>> replace
<<<<<<< find
      "part": "6556",
=======
      "part": "65426",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "65429",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "6556",
>>>>>>> replace
<<<<<<< find
      "part": "67695",
=======
      "part": "67361",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 15.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "67695",
>>>>>>> replace
<<<<<<< find
      "part": "74967",
=======
      "part": "74569",
      "note": "At 4 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [0.0, 56.0, -30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, -10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "74569p01",
      "note": "At 4 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [0.0, 56.0, -30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, -10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, 10.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 56.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "74967",
>>>>>>> replace
<<<<<<< find
      "part": "7757",
=======
      "part": "76795",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [40.0, 24.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.15, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 24.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.15, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "7757",
>>>>>>> replace
<<<<<<< find
      "part": "7860",
=======
      "part": "78443",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "78444",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "7860",
>>>>>>> replace
<<<<<<< find
      "part": "80279",
=======
      "part": "80015",
      "note": "At 2 tubes the part draws without a tube file, both cut.",
      "points": [
        {"type": "tube", "position": [40.0, 8.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [60.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "80279",
>>>>>>> replace
<<<<<<< find
      "part": "87414",
=======
      "part": "87081",
      "note": "At 4 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 24.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "87414",
>>>>>>> replace
<<<<<<< find
      "part": "87697",
=======
      "part": "87559",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [80.0, 48.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "87697",
>>>>>>> replace
<<<<<<< find
      "part": "92402",
=======
      "part": "91405",
      "note": "At 49 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-120.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-120.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-40.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [40.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, -120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, 80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [120.0, 8.0, 120.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "92340",
      "note": "At 8 tubes the part draws without a tube file, all cut.",
      "points": [
        {"type": "tube", "position": [-80.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-80.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [80.0, 8.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "92402",
>>>>>>> replace
<<<<<<< find
      "part": "996",
=======
      "part": "95188",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [80.0, 24.0, -80.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "98286",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "996",
>>>>>>> replace
<<<<<<< find
      "part": "u9049",
=======
      "part": "t1001c01",
      "note": "At 21 tubes the part draws without a tube file, all whole.",
      "points": [
        {"type": "tube", "position": [-20.0, 72.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [-20.0, 72.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [0.0, 72.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, -60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, -40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, -20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, 20.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, 40.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}},
        {"type": "tube", "position": [20.0, 72.0, 60.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "u9049",
>>>>>>> replace
<<<<<<< find
      "note": "A tire, at the middle of its inside. LDraw's 7039c01 has it on the wheel 7039.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    }
=======
      "note": "A tire, at the middle of its inside. LDraw's 7039c01 has it on the wheel 7039.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "u9251",
      "note": "At a tube the part draws without a tube file. It is cut.",
      "points": [
        {"type": "tube", "position": [0.0, 8.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    },
    {
      "part": "u9327c01",
      "note": "At a tube the part draws without a tube file. It is whole.",
      "points": [
        {"type": "tube", "position": [0.0, 56.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 1.0], "values": {}}
      ]
    }
>>>>>>> replace
```

````markdown edit path=by-hand/README.md
<<<<<<< find
over 4 LDU: 1 for a plate's tube, 5 for a brick's. The first and third columns are one unit long and
square to it, and the three are right-handed. This is a tube under a plate, with its mouth at the
plate's underside:
=======
over 4 LDU: 1 for a plate's tube, 5 for a brick's. A tube that is not as high all the way round, as
under a sloped ceiling, is measured where it is lowest. The first and third columns are one unit long and
square to it, and the three are right-handed. This is a tube under a plate, with its mouth at the
plate's underside:
>>>>>>> replace
<<<<<<< find
The run report counts those too. Remove the point then. Nothing is printed when it is left out only in
another part that holds this one: the entry is still needed.
=======
The run report counts those too. Remove the point then. Nothing is printed when it is left out only in
another part that holds this one: the entry is still needed.

Four parts were looked at and given none, `11213`, `35443`, `35446` and `89523`. Each draws half tubes
without a tube file, and closes them with a straight wall through the tube's middle, so no stud goes in.
>>>>>>> replace
````

- [ ] **Step 4: Keep the files the parts are made from**

`<scratch>` is a scratch folder, and `<scratch>/complete.zip` the file of that name in the sources release `sources/pins.json` names.

```sh
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw \
  --part 11290 --part 11833 --part 12622 --part 12622p01 --part 12622p02 --part 14181 --part 17485 --part 22391 \
  --part 22888 --part 2350a --part 2350b --part 2350c --part 24599 --part 2680a --part 2680b --part 2681 \
  --part 27191c01 --part 2856 --part 28738 --part 2904 --part 29115 --part 2928 --part 30183 --part 30246 \
  --part 3049a --part 3137 --part 3396 --part 3544 --part 3545 --part 41767 --part 41768 --part 41769a \
  --part 41769b --part 41770a --part 41770b --part 41948 --part 42021 --part 422 --part 42862 --part 4320 \
  --part 43720 --part 43721 --part 44665 --part 46524 --part 47122 --part 47397 --part 47398 --part 47405 \
  --part 47407 --part 47432 --part 47452 --part 47454 --part 47846 --part 47855 --part 48165 --part 48169 \
  --part 48170 --part 48171 --part 48172 --part 48205 --part 48208 --part 49612 --part 49743 --part 49949 \
  --part 50304 --part 50305 --part 52040 --part 54383 --part 54384 --part 54929c01 --part 5518 --part 5651 \
  --part 57792 --part 58124c02 --part 60474 --part 6051c01 --part 6051c02 --part 6051c03 --part 6051c04 --part 6061b \
  --part 6065 --part 6222 --part 62501c01 --part 6259 --part 65426 --part 65429 --part 67361 --part 74569 \
  --part 74569p01 --part 76795 --part 78443 --part 78444 --part 80015 --part 87081 --part 87559 --part 91405 \
  --part 92340 --part 95188 --part 98286 --part t1001c01 --part u9251 --part u9327c01
git diff --stat by-hand/sources.json
```

Expected: the checksum is the one `sources/pins.json` gives; the command prints `kept the files of 102 parts`; the diff adds a line for each of the 102 parts and changes no other part's files. It is recorded as an amendment, "written by the command this task names".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test by_hand_points`

Expected: every test passes.

Run: `cargo test --locked`

Expected: every test passes.

- [ ] **Step 6: Commit**

```sh
yak stack format && yak stack check
command npm run spell
git add by-hand/points.json by-hand/sources.json by-hand/README.md tests/by_hand_points.rs
git commit -m "feat(by-hand): place the tubes drawn without a tube file"
```

Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Say in the release's readme how to read them

**Implements:** TXT-1, TXT-2

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: nothing of Task 1.
- Produces: the text of `TUBES`, which `credits::readme` puts in as before.

- [ ] **Step 1: Write the failing test: the rule for a tube point and a socket at one mouth, a socket closed where it starts, and tubes placed by hand**

```rust edit path=tests/credits.rs
<<<<<<< find
        "The tubes of a part are its tube points. Some 650 of them stand where the part also has an ordinary socket\nat the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes\nwithout being asked. A reader should take such a pair as one place, the socket's.",
        // A tube drawn another way.
        "A tube a part draws without one of those files may be missing.",
=======
        "The tubes of a part are its tube points. Some of them stand where the part also has an ordinary socket at the\nsame mouth, facing the same way: a point of type `cyl` whose `gender` is `F` and whose first section is round\nand 6 LDU in radius. A reader should take such a pair as one place:",
        "- When the part has another ordinary socket beside it, the place is a tube's, and a reader takes it only when\n  the person asks for tubes.",
        "A socket is beside it when its mouth is less than 20 LDU away, it faces the\n  same way, and it has no tube point at its own mouth.",
        "- With none beside it, the place is the socket's, and a reader takes it without being asked.",
        // A socket closed where its line starts, as the wing plates have them.
        "But when its `caps` is `A`, both are turned round: its mouth is the far end of its line, and a\nstud enters along plus Y.",
        "on part `54383` the socket that starts at `[10, 4, -20]` and the tube point at\n`[10, 8, -20]` have one mouth and face the same way.",
        // A tube drawn another way.
        "A tube a part draws without one of those files has a point\nwhen it was placed by hand, marked `added`, and may be missing otherwise.",
>>>>>>> replace
<<<<<<< find
    let (tubes, grids) = (
        readme.find("## Tubes").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
=======
    assert!(!readme.contains("650"), "a number each release would change");
    let (tubes, grids) = (
        readme.find("## Tubes").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --locked --test credits`

Expected: `the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one` fails on the first new sentence. The other tests pass.

- [ ] **Step 3: Write the text**

```rust edit path=src/package/credits.rs
<<<<<<< find
The tubes of a part are its tube points. Some 650 of them stand where the part also has an ordinary socket
at the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes
without being asked. A reader should take such a pair as one place, the socket's.

brick-part-data works the tube points out from the LDraw files: a part has one at each tube it draws with one
of LDraw's tube files, `stud4.dat` and the like. A tube a part draws without one of those files may be missing.
=======
The tubes of a part are its tube points. Some of them stand where the part also has an ordinary socket at the
same mouth, facing the same way: a point of type `cyl` whose `gender` is `F` and whose first section is round
and 6 LDU in radius. A reader should take such a pair as one place:

- When the part has another ordinary socket beside it, the place is a tube's, and a reader takes it only when
  the person asks for tubes. A socket is beside it when its mouth is less than 20 LDU away, it faces the
  same way, and it has no tube point at its own mouth. Those round a tube are 10 LDU off in both level
  directions, so about 14 LDU away.
- With none beside it, the place is the socket's, and a reader takes it without being asked.

An ordinary socket's mouth is its `position`, and a stud enters it along minus Y of its `orientation`, as with
a tube. But when its `caps` is `A`, both are turned round: its mouth is the far end of its line, and a
stud enters along plus Y. So on part `54383` the socket that starts at `[10, 4, -20]` and the tube point at
`[10, 8, -20]` have one mouth and face the same way.

brick-part-data works the tube points out from the LDraw files: a part has one at each tube it draws with one
of LDraw's tube files, `stud4.dat` and the like. A tube a part draws without one of those files has a point
when it was placed by hand, marked `added`, and may be missing otherwise.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test credits`

Expected: every test passes.

Run: `cargo test --locked`

Expected: every test passes.

- [ ] **Step 5: Commit**

```sh
yak stack format && yak stack check
command npm run spell
git add src/package/credits.rs tests/credits.rs
git commit -m "docs(package): say how a tube point and a socket at one mouth are read"
```

Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: A full build has the points, and moves nothing else

**Implements:** DRW-3, CHD-2, CHD-3

**Check:** Build a release from the kept sources that `sources/pins.json` names, with release 2.0.5, or a later one if there is one, as the one before, into a scratch folder. It is a scratch build, and nothing is published from it. The build passes. Its run report gives 102 more parts points by hand than the release before (352 against 250), with none of the new ones stale or lost and no tube point placed by hand left out as a repeat. It has `other_points.parts` 0 and none of the new points under `points_off_part`. `changes.json` has no joint added, removed or changed. There are 356 more tube points than in release 2.0.5, on the 102 parts and the 31 assemblies that inherit them. Open the build's `review.html` in a browser and look at each of the 102 parts from the side its tubes open to: every purple ball stands at the open end of a round bore, and its line stands out of the mouth. The wing plates `54383`, `54384`, `50304` and `50305` have theirs at the two whole tubes joined to the slanted edge. The release's `README.md`, in the archive, has the new text under "Tubes". The evidence file lists the 28 candidates taken out and the 34 lengths corrected, with why.

**Interfaces:**
- Consumes: the `build` command and `npm run viewer` on the pinned sources, and the files of the release before.
- Produces: nothing in the repository; the evidence file and the owner's check.
