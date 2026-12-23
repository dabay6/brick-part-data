# Place the rest of the tires, wheels, glass and frames: implementation plan

<!-- The spec's file name has the word in LDraw's spelling. -->
<!-- cspell:ignore tyres -->

**Goal:** Every tire and window glass that had no connection file in release 2.0.3 joins its wheel or frame by a fit point, but for one tire, `46335`, which is listed with why it has none.

**Architecture:** The plan is data: 212 more entries in `by-hand/points.json`, which the build takes, checks against LDraw's assemblies, draws and names in the readme as the first plan made it do. The one change to the program is in `src/checks/fits.rs`: where a group was made of two by hand, the review page draws a pair across them.

**Spec:** docs/specs/2026-12-22-tyres-on-wheels-and-glass-in-frames-design.md

**Implements:** TIR-1 to TIR-6, GLS-1 to GLS-3, HAN-2 to HAN-6, CHE-2, PAG-1, REL-3

This is the second and last of the spec's two plans. The first is `docs/plans/2026-12-22-fit-points-groundwork.md`.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- No point that is in the data today changes or moves. A part gains fit points, and a point gains `filled`, and nothing else (FUL-1).
- In a build from the pinned sources, the run report's `out_of_place`, `alone`, `other_groups` and `unlisted` are empty (CHE-1, CHE-2).
- Each assembly's tire is within 1 LDU of where its wheel's point puts it (TIR-4).
- A tire joins a group by its inside when its smallest radius is within 0.5 LDU of a member's, and the width there within 2 LDU (TIR-2 item 2). Anything else that no assembly shows is said in its note.
- Each entry's note says where its place came from (HAN-2).
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **What was tried before this plan was written.** The code and the 212 entries below ran in a scratch copy, on the pinned sources: the connections step, the check against LDraw's assemblies, the choice of the page's pairs, and the comparison with the references. 158 assemblies were compared, and the four lists were empty. Against a build of the branch as it stands, 122 parts gained a connection file, 611 fit points were added, counting those that assemblies inherit, and no other point differed. A full build and the page itself are left to Task 4.
- **How the places were found.** By script from LDraw's assemblies where one has the pair; else from the two parts' outlines. The outline of each tire's inside was held against the outside of each wheel in its group, at the place the points put it: 315 pairs. The pairs that overlap by more than 1.4 LDU are ones an LDraw assembly has too, others on wheels of the same rim, the tire `32078`, whose edge is 1.9 LDU into a ridge of its wheel, and two that interlock: the blocks of `574` between the teeth of the gear `569`, and `6578c01` round the rim of `4489a`. Cross-sections of the frames and of the tires in no assembly were looked at by eye.
- **Three pairs of groups are made one,** since their wheels have the same rim: the tire `30028b` and its wheels join `rim8_6`, the tire `56907` and its wheel `49294` join `rim65_76`, and the tire `15413` and its wheel `42716` join the tire `44309` and its wheels in `rim34_42`. The page draws a pair across each.
- **Two sets in one group count as made one by hand when no assembly links them,** directly or through others. The check already lists which pairs assemblies have, so no new field says it. The set whose first tire comes first by name gives the wheel, and each other set gives its first tire.
- **`46335` is the one tire with no point.** No one wheel fits: it is as wide as two wheels `46334` side by side, with one bead on each. A fit point says that one part joins one, so it cannot say this.
- **The ten other tires that the recon could not place have wheels:** `2997` on `2998`, `32078` on `32077`, `32196` on `32197`, `6578` on `2994`, `70490` on `56904`, `7860` on `7877`, `80279` on `5428`, `73389` and `73398`, `574` on the gear `569`, `6292` on `6527`, and `6578c01` on `4489a` and `4489b`, which its LDraw file names. The page draws each.
- **Wheels in no assembly that have a rim like one that is (TIR-6):** `30027c`, `30027d`, `34337`, `30285`, `55982`, `30838`, `93593`, `93594`, `242c01`, `497c01`, `4259`, `6248`, `44292`, `54087`, `5650`, `32004a`, the bush `32123b`, and the train wheels `243c01` and `996`. `60208`, the "Front" halves of the 11 x 18 and 11 x 24 rims, `49098` and `51378` have no rim that a tire of the release fits, and are left as they are.
- **Wheel `20` has its point at z 1.** LDraw has one tire on it at 0 and another at 2, so both come within the 1 LDU of TIR-4.
- **`30027a` has a point beside the Shadow Library's own of the same group.** That one is 2 LDU from where LDraw has the tire. The two are one seat, so a reader puts one tire there.
- **A tire whose two beads are of different sizes** (`32180`, `6594`, `6579`, `2995`) has its point halfway between them, so that turning it round, which a reader may do, moves it least.
- **Glass that bends round several faces** (`11297`, `15537`, `2918`, `30186`, `46103`, `89649`) has no one pane, so its point is at the middle of the box around it, with the directions as drawn. `4448` is one sloping pane, and its z is tilted to be square to it.
- **Train doors take the Shadow Library's group `winTrain`,** which that library gives the doors `4181` and `4182`, and the directions it uses there, with x square to the pane. So `winTrain` joins the library groups, and the glass `4183` and the doors' own points count as fit points from now on (GLS-3).
- **Glass and frames that share an opening by shape alone:** `6556` takes `4034`, `3233` takes `4036`, `4863` takes `4862` in each of its two openings, and `2377` takes `4862`. `7757` is placed in `6798` as its LDraw file says.
- **`2815`, the tire of the belt wheels `4185a` and `4185b`, is left.** LDraw calls it a Technic part, not a tire, and Technic parts are no goal of the spec.
- **Three assemblies keep a free tire point,** `3137c04`, `51719c01` and `84772p01c01`. Their wheels are not parts of the release: helper files in the first, prints in the others, and a point placed by hand does not reach a print. A reader could offer a second wheel for those tires. It is the case FUL-2 describes, one half only, and mending it is a change to how prints inherit, for every kind of point.
- **The sizes in `bounding`** are the group's for a tire, the rim's own for a wheel, and half the glass's box for glass and its frames. Nothing compares them.
- **The checksums in `by-hand/sources.json` are written by `by-hand record`,** in Tasks 2 and 3, and not printed here. Each task records them as an amendment, "written by the command this task names".
- **No reference is added.** CHE-5 names the four parts to hold, and the first plan holds them.

## Review focus

- **A pair that no assembly has, put together wrong.** Tests hold the numbers, not whether they are right. The page draws each such pair, and the owner looks at them in Task 4.
- **A group whose sets are joined only by a third assembly, found last.** `draws_one_pair_across_groups_made_one` pins it, in Task 1.
- **A group left with one half, or a name that does not follow its form.** `every_tire_has_a_wheel_of_its_group` and `every_glass_has_a_frame_of_its_group` pin it, in Tasks 2 and 3.
- **A frame's point turned another way than its glass's.** `a_frame_has_its_points_where_its_glass_goes` pins it, in Task 3.
- **An assembly turned with rounded numbers,** which the first plan left to this one. The trial compared every assembly with a part of this plan, and lost none; pull request 40 keeps such points.
- **Other points moved, on the real library.** Task 4 compares every connection file with release 2.0.3's.

### Task 1: Draw a pair across groups made one

**Implements:** PAG-1

**Test:** `cargo test --locked --test fits`

**Files:**
- Modify: `src/checks/fits.rs`
- Test: `tests/fits.rs`

**Interfaces:**
- Consumes: `pairs`, `group` and the pairs an assembly has together, as `sample` gathers them.
- Produces: `across`, private to the module; `checks::fits::sample` also returns those pairs, with the reason "one tire across groups made one".

- [ ] **Step 1: Write the failing test: a group of two sets, one of them held together by an assembly found last, gives one pair across, and a group of one set gives none**

```rust edit path=tests/fits.rs
<<<<<<< find
#[test]
fn draws_a_pair_put_together_by_its_points() {
=======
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
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

Run: `cargo test --locked --test fits`
Expected: FAIL: `draws_one_pair_across_groups_made_one` finds no pair where it expects `wheel-2 tire-3`.

- [ ] **Step 3: Find the sets that assemblies join, and draw a pair across them**

```rust edit path=src/checks/fits.rs
<<<<<<< find
/// The pairs the review page draws of the build in `build`: every glass in its frame, one tire for each
/// group of wheels, and every tire, wheel and frame that no assembly has with a partner, each when a point of
/// either part is new, changed or stale; and every pair that an assembly has elsewhere (PAG-1, PAG-3). A
/// part with several partners is drawn with the first by name that an assembly has it with, or else the
/// first by name (PAG-2).
=======
/// A pair across each two sets of tires and wheels that one group holds though no assembly joins them, since
/// they were made one by hand: the first tire by name of each later set on the first wheel by name of the first
/// (PAG-1). `seen` is the pairs an assembly has together.
fn across<'a>(pairs: &BTreeMap<[&'a str; 2], Pair>, seen: &BTreeMap<[&str; 2], (&str, bool)>) -> Vec<[&'a str; 2]> {
    // The wheels, then the tires, of each set of each group.
    let mut groups: BTreeMap<&str, Vec<[BTreeSet<&'a str>; 2]>> = BTreeMap::new();
    for (parts, pair) in pairs {
        if pair.kind != JointKind::Wheel || !seen.contains_key(parts) {
            continue;
        }
        let sets = groups.entry(group(pair.points[0])).or_default();
        let mut joined = parts.map(|part| BTreeSet::from([part]));
        sets.retain(|set| {
            let apart = !(0..2).any(|half| set[half].contains(parts[half]));
            if !apart {
                for half in 0..2 {
                    joined[half].extend(&set[half]);
                }
            }
            apart
        });
        sets.push(joined);
    }
    let mut across = Vec::new();
    for mut sets in groups.into_values() {
        sets.sort_by(|a, b| a[1].cmp(&b[1]));
        let wheel = sets[0][0].first();
        let tires = sets[1..].iter().map(|set| set[1].first());
        across.extend(tires.filter_map(|tire| Some([*wheel?, *tire?])));
    }
    across
}

/// The pairs the review page draws of the build in `build`: every glass in its frame, one tire for each
/// group of wheels, one across groups made one, and every tire, wheel and frame that no assembly has with a
/// partner, each when a point of either part is new, changed or stale; and every pair that an assembly has
/// elsewhere (PAG-1, PAG-3). A part with several partners is drawn with the first by name that an assembly has
/// it with, or else the first by name (PAG-2).
>>>>>>> replace
<<<<<<< find
    for (part, _, kind) in each(&list.fits) {
=======
    for parts in across(&pairs, &seen) {
        want(Some(parts), "one tire across groups made one");
    }
    for (part, _, kind) in each(&list.fits) {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test fits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/checks/fits.rs tests/fits.rs
git commit -m "feat(review): draw a pair across groups made one"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Place the tires and wheels

**Implements:** TIR-1 to TIR-6, HAN-2, HAN-3, HAN-4, HAN-5, CHE-2, REL-3

**Test:** `cargo test --locked --test by_hand_points`

**Files:**
- Modify: `by-hand/points.json`, `by-hand/README.md`
- Modify, by command: `by-hand/sources.json`
- Test: `tests/by_hand_points.rs`

**Interfaces:**
- Consumes: the entries `read_points` takes, `beside`, `without` and the library groups (the first plan).
- Produces: 178 entries of tires and wheels, with their files' checksums as `by-hand record` wrote them; `46335` under `without`, which the readme names; the test helper `groups`, which Task 3 uses.

- [ ] **Step 1: Write the failing tests: every tire is placed, in a group with a wheel; a wheel whose rim is off its origin has its point there; and `46335` is left out by name**

```rust edit path=tests/by_hand_points.rs
<<<<<<< find
//! it was made from. TIR-1, GLS-1, HAN-2 and CHE-5: so do the first tires, wheels, glass and frames, each
//! with the points of its partner.
=======
//! it was made from. TIR-1, GLS-1, HAN-2 and CHE-5: so do the first tires, wheels, glass and frames, each
//! with the points of its partner. TIR-2 to TIR-6: every tire the spec counts is placed or left out by name, in
//! a group that has a wheel.
>>>>>>> replace
<<<<<<< find
use std::collections::BTreeSet;
=======
use std::collections::{BTreeMap, BTreeSet};
>>>>>>> replace
<<<<<<< find
by_hand::{Entry, JointKind
=======
by_hand::{Beside, Entry, JointKind
>>>>>>> replace
<<<<<<< find
    assert_eq!(points.without.len(), 1);
    assert_eq!(points.without[0].part, "19086");
=======
    let without: Vec<(&str, JointKind)> = points
        .without
        .iter()
        .map(|entry| (entry.part.as_str(), entry.kind))
        .collect();
    assert_eq!(without, [("19086", JointKind::Finger), ("46335", JointKind::Tire)]);
>>>>>>> replace
<<<<<<< find
#[test]
fn every_part_has_the_files_it_was_made_from() {
=======
/// The parts with a point of each of the two kinds `kinds`, by the group of the point.
fn groups(parts: &[Entry], kinds: [JointKind; 2]) -> BTreeMap<&str, [BTreeSet<&str>; 2]> {
    let mut groups: BTreeMap<&str, [BTreeSet<&str>; 2]> = BTreeMap::new();
    for entry in parts {
        for point in &entry.points {
            let kind = JointKind::of(&point.kind, &point.values);
            if let Some(half) = kinds.iter().position(|of| Some(*of) == kind) {
                groups.entry(&point.values["group"]).or_default()[half].insert(&entry.part);
            }
        }
    }
    groups
}

#[test]
fn every_tire_has_a_wheel_of_its_group() {
    let points = read_points(&folder()).unwrap();
    // The 89 with no connection file in release 2.0.3, without 46335, and 4267, which had one but no fit point.
    assert_eq!(with(&points.parts, JointKind::Tire).len(), 89);
    for (group, [tires, wheels]) in groups(&points.parts, [JointKind::Tire, JointKind::Wheel]) {
        let sizes = group.strip_prefix("rim").and_then(|sizes| sizes.split_once('_'));
        let whole = sizes.is_some_and(|(radius, width)| radius.parse::<u32>().is_ok() && width.parse::<u32>().is_ok());
        assert!(whole, "{group}");
        // The Shadow Library gives the partners in its own groups.
        let library = points.library_groups.contains(group);
        assert!(library || !(tires.is_empty() || wheels.is_empty()), "{group}");
    }
}

#[test]
fn a_wheel_has_its_point_where_its_tire_goes() {
    let parts = read_points(&folder()).unwrap().parts;
    for (part, z, group) in [
        // Between the places two assemblies have its tires in, 2 LDU apart.
        ("20", 1.0, "rim8_6"),
        ("30027a", 0.0, "rim8_6"),
        ("32004a", -1.5, "rim47_31"),
        ("4489a", -6.5, "rim42_7"),
        ("49294", 0.0, "rim65_76"),
        ("5428", 30.0, "rim89_92"),
        ("6014a", -6.0, "rim12_6"),
        ("6527", 3.0, "rim24_18"),
        ("7039", -2.0, "rim19_13"),
        ("867", -16.0, "rim20_12"),
    ] {
        let point = fit(&parts, part);
        assert_eq!(
            JointKind::of(&point.kind, &point.values),
            Some(JointKind::Wheel),
            "{part}"
        );
        assert_eq!(point.position, [0.0, 0.0, z], "{part}");
        assert_eq!(point.values["group"], group, "{part}");
    }
    // An axle along x, and a brick with two wheels on one.
    let along_x = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let wheel = fit(&parts, "3739");
    assert_eq!((wheel.position, wheel.orientation), ([-30.0, 0.0, 0.0], along_x));
    let brick = parts.iter().find(|entry| entry.part == "3137c02").unwrap();
    let places: Vec<_> = brick
        .points
        .iter()
        .map(|point| (point.position, point.orientation))
        .collect();
    assert_eq!(places, [([-31.0, 22.0, 0.0], along_x), ([31.0, 22.0, 0.0], along_x)]);
    // The Shadow Library's own points of these two are elsewhere, and theirs stand beside them on purpose.
    for part in ["30027a", "6014a"] {
        let entry = parts.iter().find(|entry| entry.part == part).unwrap();
        assert_eq!(entry.beside, Some(Beside(Some("rim8_6".to_owned()))), "{part}");
    }
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test by_hand_points`
Expected: FAIL: `every_tire_has_a_wheel_of_its_group` counts 2 tires, not 89; `a_wheel_has_its_point_where_its_tire_goes` finds no points for `20`; `every_part_the_spec_lists_has_its_points` finds no `46335`.

- [ ] **Step 3: Place the points, and say how a tire of two sizes is placed**

```json edit path=by-hand/points.json
<<<<<<< find
    {
      "part": "15038",
      "note"
=======
    {
      "part": "11208",
      "note": "A wheel, with the middle of its rim where LDraw's 11208c01 has the middle of its tire 11209. The group is named for the rim: 18 LDU in radius where the tire touches it lowest, in a groove 5 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 5", "gender": "M", "group": "rim18_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "11209",
      "note": "A tire, at the middle of its inside. LDraw's 11208c01 has it on the wheel 11208.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 2.5", "gender": "F", "group": "rim18_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "11957",
      "note": "A tire, at the middle of its inside. LDraw's 88517c01 has it on the wheel 88517.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 86 17.5", "gender": "F", "group": "rim86_35", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "13971",
      "note": "A wheel, with the middle of its rim where LDraw's 13971c01 has the middle of its tire 61254. The group is named for the rim: 19 LDU in radius where the tire touches it lowest, in a groove 8 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 3", "gender": "M", "group": "rim19_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "15038",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "23799",
      "note"
=======
    {
      "part": "15413",
      "note": "A tire, at the middle of its inside. LDraw's 42716c01 has it on the wheel 42716. The rim of that wheel is that of 56145, so its group and that of the tire 44309 are one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "18450",
      "note": "A tire, at the middle of its inside. LDraw's 56908c02 has it on the wheel 56908.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "18976",
      "note": "A wheel, with the middle of its rim where LDraw's 18976c01 has the middle of its tire 18977. The group is named for the rim: 19 LDU in radius where the tire touches it lowest, in a groove 7 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 6", "gender": "M", "group": "rim19_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "18977",
      "note": "A tire, at the middle of its inside. LDraw's 18976c01 has it on the wheel 18976.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 3.5", "gender": "F", "group": "rim19_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "20",
      "note": "A wheel center. LDraw's 122c05 has its tire 4084 2 LDU along the axle, and its 3137c03 the tire 3139b at the origin, so the point is halfway, within 1 LDU of both.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 1.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 2", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "22253",
      "note": "A wheel, with the middle of its rim where LDraw's 22253c01 has the middle of its tire 32180. The group is named for the rim: 32 LDU in radius under the tire, with 56 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 45 31", "gender": "M", "group": "rim32_56", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "22969",
      "note": "A wheel, with the middle of its rim where LDraw's 22969c01 has the middle of its tire 32298. The group is named for the rim: 64 LDU in radius under the tire, with 106 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 76 32", "gender": "M", "group": "rim64_106", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "22969a",
      "note": "A wheel, with the middle of its rim where LDraw's 22969ac01 has the middle of its tire 32298.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 76 31.5", "gender": "M", "group": "rim64_106", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2346",
      "note": "A tire, at the middle of its inside. LDraw's 30155c01 has it on the wheel 30155.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "23798",
      "note": "A tire, at the middle of its inside. LDraw's 44772c02 has it on the wheel 44772.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "23799",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "2578a",
      "note"
=======
    {
      "part": "242c01",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 7039, and has the tires of that one. The group is named for the rim: 19 LDU in radius where the tire touches it lowest, in a groove 13 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -2.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 10", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "243c01",
      "note": "A train wheel. No LDraw assembly has it with a tire. Drawn with the tire 458, the tire fills its rim from the end to the flange, as it does on the wheel 867. The group is named for the rim: 20 LDU in radius under the tire and 12 wide up to its flange.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -3.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 28 10", "gender": "M", "group": "rim20_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "244",
      "note": "A wheel, with the middle of its rim where LDraw's 244c02 has the middle of its tire 458c01. The group is named for the rim: a cone, 18 LDU in radius at its thin end under the tire and 16 long up to its flange.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -1.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 28 10", "gender": "M", "group": "rim18_16", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "245c01",
      "note": "A wheel, with the middle of its rim where LDraw's 245c02 has the middle of its tire 458c01.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -2.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 28 12", "gender": "M", "group": "rim18_16", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2578a",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "30395",
      "note"
=======
    {
      "part": "2695",
      "note": "A wheel, with the middle of its rim where LDraw's 2695c01 has the middle of its tire 2696. The group is named for the rim: 30 LDU in radius where the tire touches it lowest, in a groove 10 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 16", "gender": "M", "group": "rim30_10", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2696",
      "note": "A tire, at the middle of its inside. LDraw's 2695c01 has it on the wheel 2695.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 30 5", "gender": "F", "group": "rim30_10", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2807",
      "note": "A tire, at the middle of its inside. LDraw's 4719c01 has it on the wheel 4720.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 17 1.5", "gender": "F", "group": "rim17_3", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2857",
      "note": "A tire, at the middle of its inside. LDraw's 4266c02 has it on the wheel 4266.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "F", "group": "rim38_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2902",
      "note": "A tire, at the middle of its inside. LDraw's 2903c01 has it on the wheel 2903.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 73 14", "gender": "F", "group": "rim73_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2903",
      "note": "A wheel, with the middle of its rim where LDraw's 2903c01 has the middle of its tire 2902. The group is named for the rim: 73 LDU in radius under the tire, with 28 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 79.5 17", "gender": "M", "group": "rim73_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2994",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 6578 comes when the two are drawn together. The group is named for the rim: 23 LDU in radius under the tire, with 25 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 30 15", "gender": "M", "group": "rim23_25", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2995",
      "note": "A tire, halfway between its two beads, which are of two sizes and sit on ridges of two sizes. LDraw's 2996c01 has it on the wheel 2996.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 33", "gender": "F", "group": "rim34_66", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2996",
      "note": "A wheel, with the middle of its rim where LDraw's 2996c01 has the middle of its tire 2995. The group is named for the rim: 34 LDU in radius under the tire, with 66 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 37", "gender": "M", "group": "rim34_66", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2997",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 2998 at the same origin, its two beads sit on that rim, between its ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 66 36", "gender": "F", "group": "rim66_72", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2998",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 2997 comes when the two are drawn together. The group is named for the rim: 66 LDU in radius under the tire, with 72 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 80 14.5", "gender": "M", "group": "rim66_72", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30027a",
      "note": "A wheel, with the middle of its rim where LDraw's 30027ac01 has the middle of its tire 30028b. The Shadow Library's own point is 2 LDU along the axle from there, so this one stands beside it.",
      "beside": "rim8_6",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 10", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30027b",
      "note": "A wheel, with the middle of its rim where LDraw's 30027bc01 has the middle of its tire 30028b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 10", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30027c",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 30027b, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 10", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30027d",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 30027b, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 10", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30028b",
      "note": "A tire, at the middle of its inside. LDraw's 30027ac01 has it on the wheel 30027a. The rims of its wheels are that of 4624, so its group and rim8_6 are one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 8 3", "gender": "F", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30155",
      "note": "A wheel, with the middle of its rim where LDraw's 30155c01 has the middle of its tire 2346.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 8", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30190",
      "note": "A wheel, with the middle of its rim where LDraw's 30187c01 has the middle of its tire 6015. The group is named for the rim: 12 LDU in radius where the tire touches it lowest, in a groove 6 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 13 6", "gender": "M", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30285",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 51377, and has the tires of that one. The group is named for the rim: 18 LDU in radius where the tire touches it lowest, in a groove 8 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 7", "gender": "M", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30391",
      "note": "A tire, at the middle of its inside. LDraw's 51377c02 has it on the wheel 51377.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30395",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "32476",
      "note"
=======
    {
      "part": "30648",
      "note": "A tire, at the middle of its inside. LDraw's 51377c01 has it on the wheel 51377.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30699",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 56898, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 14", "gender": "F", "group": "rim34_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30838",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 50944, and has the tires of that one. The group is named for the rim: 12 LDU in radius where the tire touches it lowest, in a groove 5 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 8", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3137c02",
      "note": "A brick with two wheels, with the middle of each rim where LDraw's 3137c04 has the middle of its tire 451b. The group is named for the rim: 6 LDU in radius where the tire touches it lowest, in a groove 6 wide.",
      "points": [
        {"type": "gen", "position": [-31.0, 22.0, 0.0], "orientation": [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "cyl 10 8", "gender": "M", "group": "rim6_6", "match": "group", "mirror": "cor"}},
        {"type": "gen", "position": [31.0, 22.0, 0.0], "orientation": [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "cyl 10 8", "gender": "M", "group": "rim6_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3139b",
      "note": "A tire, at the middle of its inside. LDraw's 2415c01 has it on the wheel 3464b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 8 3", "gender": "F", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32004a",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 32004b, so the point is where LDraw's 32004bc01 has the tire 32003 on that wheel.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -1.5], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 8", "gender": "M", "group": "rim47_31", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32057",
      "note": "A wheel, with the middle of its rim where LDraw's 32057c01 has the middle of its tire 32076. The group is named for the rim: 71 LDU in radius under the tire, with 28 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 74 17.5", "gender": "M", "group": "rim71_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32076",
      "note": "A tire, at the middle of its inside. LDraw's 32057c01 has it on the wheel 32057.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 71 14", "gender": "F", "group": "rim71_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32077",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 32078 comes when the two are drawn together. The group is named for the rim: 71 LDU in radius under the tire, with 64 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 75 35.5", "gender": "M", "group": "rim71_64", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32078",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 32077 at the same origin, its inside sits on that rim, between its ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 71 32", "gender": "F", "group": "rim71_64", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32123a",
      "note": "A bush, with the middle of its rim where LDraw's 32123ac01 has the middle of its tire 59895.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 9 2", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32123b",
      "note": "A bush. No LDraw assembly has it with a tire. Its rim is that of 32123a, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 9 2", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32180",
      "note": "A tire, halfway between its two beads, which are of two sizes and sit on ridges of two sizes. LDraw's 22253c01 has it on the wheel 22253.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 32 28", "gender": "F", "group": "rim32_56", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32196",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 32197 at the same origin, its beads sit inside the ridges of that rim.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 76 37", "gender": "F", "group": "rim76_74", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32197",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 32196 comes when the two are drawn together. The group is named for the rim: 76 LDU in radius under the tire, with 74 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 86 37", "gender": "M", "group": "rim76_74", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32247",
      "note": "A wheel, with the middle of its rim where LDraw's 32248 has the middle of its tire 539. The group is named for the rim: 53 LDU in radius under the tire and 42 wide, with no ridge.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 21", "gender": "M", "group": "rim53_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32296",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 32298, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 64 53", "gender": "F", "group": "rim64_106", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32298",
      "note": "A tire, at the middle of its inside. LDraw's 22969ac01 has it on the wheel 22969a.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 64 53", "gender": "F", "group": "rim64_106", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32476",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "37383",
      "note"
=======
    {
      "part": "34337",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 4624, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 8", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3464b",
      "note": "A wheel, with the middle of its rim where LDraw's 15396c01 has the middle of its tire 59895.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 1", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3482",
      "note": "A wheel, with the middle of its rim where LDraw's 3482c01 has the middle of its tire 3483.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 9", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3483",
      "note": "A tire, at the middle of its inside. LDraw's 3482c01 has it on the wheel 3482.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "35578",
      "note": "A tire, at the middle of its inside. LDraw's 55981c02 has it on the wheel 55981.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "36",
      "note": "A tire, at the middle of its inside. LDraw's 35c01 has it on the wheel u9049.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 42 6.5", "gender": "F", "group": "rim42_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3634",
      "note": "A tire, at the middle of its inside. LDraw's 3482c02 has it on the wheel 3482.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "37383",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "3779",
      "note"
=======
    {
      "part": "3739",
      "note": "A wheel, with the middle of its rim where LDraw's 3739c01 has the middle of its tire 3740. The group is named for the rim: 54 LDU in radius under the tire and 60 wide, with no ridge.",
      "points": [
        {"type": "gen", "position": [-30.0, 0.0, 0.0], "orientation": [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "cyl 54 30", "gender": "M", "group": "rim54_60", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3740",
      "note": "A tire, at the middle of its inside. LDraw's 3739c01 has it on the wheel 3739.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 30", "gender": "F", "group": "rim54_60", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3779",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "41668",
      "note"
=======
    {
      "part": "4084",
      "note": "A tire, at the middle of its inside. LDraw's 122c05 has it on the wheel 20.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 8 3", "gender": "F", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "41668",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "44568",
      "note"
=======
    {
      "part": "41893",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 41897, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "41896",
      "note": "A wheel, with the middle of its rim where LDraw's 41896c01 has the middle of its tire 41897. The group is named for the rim: 50 LDU in radius under the tire, with 58 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 16", "gender": "M", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "41897",
      "note": "A tire, at the middle of its inside. LDraw's 41896c01 has it on the wheel 41896.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4259",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 3482, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 11.5", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "42610",
      "note": "A wheel, with the middle of its rim where LDraw's 42610c01 has the middle of its tire 51011.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 3", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4265a",
      "note": "A bush, with the middle of its rim where LDraw's 4265ac01 has the middle of its tire 4084.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 9 2", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4266",
      "note": "A wheel, with the middle of its rim where LDraw's 4266c01 has the middle of its tire 4267. The group is named for the rim: 38 LDU in radius under the tire and 50 wide, with no ridge.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim38_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4267",
      "note": "A tire, at the middle of its inside. LDraw's 4266c01 has it on the wheel 4266.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "F", "group": "rim38_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "42716",
      "note": "A wheel, with the middle of its rim where LDraw's 42716c01 has the middle of its tire 15413. The group is named for the rim: 34 LDU in radius under the tire, with 42 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4410",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 23798, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "44292",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 42716, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "44308",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 44309, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "44309",
      "note": "A tire, at the middle of its inside. LDraw's 56145c02 has it on the wheel 56145.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4455",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 23798, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "44568",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "47297",
      "note"
=======
    {
      "part": "44772",
      "note": "A wheel, with the middle of its rim where LDraw's 44772c01 has the middle of its tire 54120.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -3.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 70 16", "gender": "M", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "44799",
      "note": "A tire, at the middle of its inside. LDraw's 3482c03 has it on the wheel 3482.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4489a",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 6578c01 comes when the two are drawn together. The group is named for the rim: its rim is 42 LDU in radius and 7 wide, and the tire closes round it.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.5], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 42 4.5", "gender": "M", "group": "rim42_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4489b",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 6578c01 comes when the two are drawn together.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.5], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 42 4.5", "gender": "M", "group": "rim42_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "451b",
      "note": "A tire, at the middle of its inside. LDraw's 3137c04 has one on each of its two wheels.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 6 3", "gender": "F", "group": "rim6_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "458",
      "note": "A tire, at the middle of its inside. LDraw's 501ac01 has it on the wheel 867.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 20 6", "gender": "F", "group": "rim20_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "458c01",
      "note": "A tire, at the middle of its inside. LDraw's 245c02 has it on the wheel 245c01.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 8", "gender": "F", "group": "rim18_16", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "45982",
      "note": "A tire, at the middle of its inside. LDraw's 56908c01 has it on the wheel 56908.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "46334",
      "note": "A wheel, with the middle of its rim where LDraw's 46334c01 has the middle of its tire 88516. The group is named for the rim: 86 LDU in radius under the tire, with 35 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 94 20", "gender": "M", "group": "rim86_35", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4720",
      "note": "A wheel, with the middle of its rim where LDraw's 4719c01 has the middle of its tire 2807. The group is named for the rim: 17 LDU in radius where the tire touches it lowest, in a groove 3 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 2", "gender": "M", "group": "rim17_3", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "47297",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "50337",
      "note"
=======
    {
      "part": "49294",
      "note": "A wheel, with the middle of its rim where LDraw's 49294c01 has the middle of its tire 56907.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 70 43", "gender": "M", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "497c01",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 7039, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -2.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 12", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "50337",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "50922",
      "note"
=======
    {
      "part": "50861",
      "note": "A tire, at the middle of its inside. LDraw's 18895c01 has it on the wheel 50862.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 17 2.5", "gender": "F", "group": "rim17_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "50862",
      "note": "A wheel, with the middle of its rim where LDraw's 18895c01 has the middle of its tire 50861. The group is named for the rim: 17 LDU in radius where the tire touches it lowest, in a groove 5 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 7.5", "gender": "M", "group": "rim17_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "50922",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "51482",
      "note"
=======
    {
      "part": "50944",
      "note": "A wheel, with the middle of its rim where LDraw's 50944c01 has the middle of its tire 51011.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 8", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "50951",
      "note": "A tire, at the middle of its inside. LDraw's 116980 has it on the wheel 6683.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 2.5", "gender": "F", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "51011",
      "note": "A tire, at the middle of its inside. LDraw's 42610c01 has it on the wheel 42610.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 2.5", "gender": "F", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "51377",
      "note": "A wheel, with the middle of its rim where LDraw's 51377c01 has the middle of its tire 30648.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 7", "gender": "M", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "51482",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "53923",
      "note"
=======
    {
      "part": "52985",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 41897, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "539",
      "note": "A tire, at the middle of its inside. LDraw's 32248 has it on the wheel 32247.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 53 21", "gender": "F", "group": "rim53_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "53923",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "60176",
      "note"
=======
    {
      "part": "54087",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 42716, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "54120",
      "note": "A tire, at the middle of its inside. LDraw's 44772c01 has it on the wheel 44772.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "5428",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 80279 comes when the two are drawn together. The group is named for the rim: 89 LDU in radius under the tire, with 92 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 94 50.5", "gender": "M", "group": "rim89_92", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "55976",
      "note": "A tire, at the middle of its inside. LDraw's 56145c03 has it on the wheel 56145.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "55978",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 44309, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "55981",
      "note": "A wheel, with the middle of its rim where LDraw's 55981c01 has the middle of its tire 92402.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 7", "gender": "M", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "55982",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 55981, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 7", "gender": "M", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56145",
      "note": "A wheel, with the middle of its rim where LDraw's 56145c01 has the middle of its tire 61481.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "5650",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 56145, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 25", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56890",
      "note": "A tire, at the middle of its inside. LDraw's 6014bc03 has it on the wheel 6014b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 3", "gender": "F", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56891",
      "note": "A tire, at the middle of its inside. LDraw's 55981c04 has it on the wheel 55981.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56897",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 30391, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56898",
      "note": "A tire, at the middle of its inside. LDraw's 56904c01 has it on the wheel 56904.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 14", "gender": "F", "group": "rim34_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "569",
      "note": "A gear. No LDraw assembly has it with a tire. Its point is where the middle of the tire 574 comes when the two are drawn together. The group is named for the rim: its teeth reach 38 LDU, and are 12 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 6", "gender": "M", "group": "rim38_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56902",
      "note": "A wheel, with the middle of its rim where LDraw's 56902c01 has the middle of its tire 61254.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 3", "gender": "M", "group": "rim19_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56903",
      "note": "A wheel, with the middle of its rim where LDraw's 56903c01 has the middle of its tire 61254.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 21 3", "gender": "M", "group": "rim19_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56904",
      "note": "A wheel, with the middle of its rim where LDraw's 56904c01 has the middle of its tire 56898. The group is named for the rim: 34 LDU in radius under the tire, with 28 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 18", "gender": "M", "group": "rim34_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56907",
      "note": "A tire, at the middle of its inside. LDraw's 49294c01 has it on the wheel 49294. The rim of that wheel is that of 15038, so its group and that of the tire 23798 are one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "56908",
      "note": "A wheel, with the middle of its rim where LDraw's 56908c01 has the middle of its tire 45982.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 54 33", "gender": "M", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "574",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the gear 569 at the same origin, its nine inner blocks sit between the nine teeth of that gear.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 6", "gender": "F", "group": "rim38_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "58090",
      "note": "A tire, at the middle of its inside. LDraw's 55981c03 has it on the wheel 55981.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "59895",
      "note": "A tire, at the middle of its inside. LDraw's 15396c01 has it on the wheel 3464b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 8 3", "gender": "F", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6014a",
      "note": "A wheel, with the middle of its rim where LDraw's 6014ac01 has the middle of its tire 6015. The Shadow Library's own point is copied from a smaller wheel, and no tire of this one fits it, so this one stands beside it.",
      "beside": "rim8_6",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 13 6", "gender": "M", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6014b",
      "note": "A wheel, with the middle of its rim where LDraw's 30187c01 has the middle of its tire 6015.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 13 6", "gender": "M", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6015",
      "note": "A tire, at the middle of its inside. LDraw's 30187c01 has it on the wheel 30190.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 3", "gender": "F", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "60176",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "62386",
      "note"
=======
    {
      "part": "61254",
      "note": "A tire, at the middle of its inside. LDraw's 13971c01 has it on the wheel 13971.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 4", "gender": "F", "group": "rim19_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "61480",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 41897, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "61481",
      "note": "A tire, at the middle of its inside. LDraw's 56145c01 has it on the wheel 56145.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "62386",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "65132",
      "note"
=======
    {
      "part": "6248",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 3482, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 11", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6292",
      "note": "A tire, at the middle of the part of its inside that is on the wheel. No LDraw assembly has it on a wheel. Drawn 12 LDU along the axle of the wheel 6527, its lip sits on the hub against the wheel's flange, and the flange fills the rest of its inside.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -9.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 24 9", "gender": "F", "group": "rim24_18", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "65132",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "67695",
      "note"
=======
    {
      "part": "6527",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 6292 comes when the two are drawn together. The group is named for the rim: 24 LDU in radius under the tire's lip, beside a flange 18 wide that fills the tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 3.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 41 13", "gender": "M", "group": "rim24_18", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6577",
      "note": "A bush, with the middle of its rim where LDraw's 6577c01 has the middle of its tire 3641.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 9 2", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6578",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 2994 at the same origin, its two beads sit in the two grooves of that rim.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 23 12.5", "gender": "F", "group": "rim23_25", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6578c01",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. It is the tire 6578, drawn as it stretches over the wheel 4489, as its LDraw file says, and the rim of that wheel fills its inside.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 42 3.5", "gender": "F", "group": "rim42_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6579",
      "note": "A tire, halfway between its two beads, which are of two sizes and sit on ridges of two sizes. LDraw's 6580ac01 has it on the wheel 6580a.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 23 26", "gender": "F", "group": "rim23_52", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6580a",
      "note": "A wheel, with the middle of its rim where LDraw's 6580ac01 has the middle of its tire 6579. The group is named for the rim: 23 LDU in radius under the tire, with 52 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 29", "gender": "M", "group": "rim23_52", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6580b",
      "note": "A wheel, with the middle of its rim where LDraw's 6580bc01 has the middle of its tire 6579.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 38 29", "gender": "M", "group": "rim23_52", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6581",
      "note": "A tire, at the middle of its inside. LDraw's 6582c01 has it on the wheel 6582.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 37 22", "gender": "F", "group": "rim37_44", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6582",
      "note": "A wheel, with the middle of its rim where LDraw's 6582c01 has the middle of its tire 6581. The group is named for the rim: 37 LDU in radius under the tire, with 44 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 46 25", "gender": "M", "group": "rim37_44", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6594",
      "note": "A tire, halfway between its two beads, which are of two sizes and sit on ridges of two sizes. LDraw's 22253c02 has it on the wheel 22253.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 32 28", "gender": "F", "group": "rim32_56", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6595",
      "note": "A wheel, with the middle of its rim where LDraw's 6595c01 has the middle of its tire 32180.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 45 31", "gender": "M", "group": "rim32_56", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6596",
      "note": "A tire, at the middle of its inside. LDraw's 2903c02 has it on the wheel 2903.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 73 14", "gender": "F", "group": "rim73_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "66155",
      "note": "A wheel, with the middle of its rim where LDraw's 66155c01 has the middle of its tire 61481.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 36 15", "gender": "M", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "66727",
      "note": "A wheel, with the middle of its rim where LDraw's 66727c01 has the middle of its tire 18977.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 6", "gender": "M", "group": "rim19_7", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6683",
      "note": "A wheel, with the middle of its rim where LDraw's 116980 has the middle of its tire 50951.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 4", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "67140",
      "note": "A tire, at the middle of its inside. LDraw's 88517c02 has it on the wheel 88517.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 86 17.5", "gender": "F", "group": "rim86_35", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "67695",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "90605",
      "note"
=======
    {
      "part": "69909",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 41897, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "69912",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 41897, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 50 29", "gender": "F", "group": "rim50_58", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "7039",
      "note": "A wheel, with the middle of its rim where LDraw's 7039c01 has the middle of its tire u9131.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -2.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 22 12", "gender": "M", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "70490",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 56904 at the same origin, its two beads sit in the outer grooves of that rim, beside those the tire 56898 uses.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 14", "gender": "F", "group": "rim34_28", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "70695",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 44309, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 34 21", "gender": "F", "group": "rim34_42", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "715",
      "note": "A wheel, with the middle of its rim where LDraw's 715c01 has the middle of its tire 36. The group is named for the rim: 42 LDU in radius where the tire touches it lowest, in a groove 13 wide.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -2.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 44 10", "gender": "M", "group": "rim42_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "71720",
      "note": "A wheel, with the middle of its rim where LDraw's 71720c01 has the middle of its tire 71721. The group is named for the rim: 129 LDU in radius under the tire, with 50 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 134 29", "gender": "M", "group": "rim129_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "71721",
      "note": "A tire, at the middle of its inside. LDraw's 71720c01 has it on the wheel 71720.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 129 25", "gender": "F", "group": "rim129_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "71722",
      "note": "A tire, at the middle of its inside. LDraw's 71720c02 has it on the wheel 71720.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 129 25", "gender": "F", "group": "rim129_50", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "73389",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 80279 comes when the two are drawn together.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 94 50.5", "gender": "M", "group": "rim89_92", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "73398",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 80279 comes when the two are drawn together.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 94 50.5", "gender": "M", "group": "rim89_92", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "74967",
      "note": "A wheel, with the middle of its rim where LDraw's 74967c01 has the middle of its tire 30028b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 10 10", "gender": "M", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "7860",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn with the wheel 7877 at the same origin, its inside sits on that rim, between its ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 12.5", "gender": "F", "group": "rim65_25", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "7877",
      "note": "A wheel. No LDraw assembly has it with a tire. Its point is where the middle of the tire 7860 comes when the two are drawn together. The group is named for the rim: 65 LDU in radius under the tire, with 25 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 70 16", "gender": "M", "group": "rim65_25", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "80279",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Drawn 30 LDU along the axle of the wheel 5428, its two beads sit in the two grooves of that rim.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 89 46", "gender": "F", "group": "rim89_92", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "80542",
      "note": "A tire, at the middle of its inside. LDraw's 84772p01c01 has it on the wheel 84772.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 72 22", "gender": "F", "group": "rim72_44", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "84772",
      "note": "A wheel, with the middle of its rim where LDraw's 84772p01c01 has the middle of its tire 80542. The group is named for the rim: 72 LDU in radius under the tire, with 44 between its outer ridges.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 78 25", "gender": "M", "group": "rim72_44", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "867",
      "note": "A wheel, with the middle of its rim where LDraw's 501ac01 has the middle of its tire 458.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -16.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 28 9", "gender": "M", "group": "rim20_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "87414",
      "note": "A tire, at the middle of its inside. LDraw's 4624c02 has it on the wheel 4624.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 8 3", "gender": "F", "group": "rim8_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "87697",
      "note": "A tire, at the middle of its inside. LDraw's 6014bc02 has it on the wheel 6014b.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 3", "gender": "F", "group": "rim12_6", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "88516",
      "note": "A tire, at the middle of its inside. LDraw's 46334c01 has it on the wheel 46334.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 86 17.5", "gender": "F", "group": "rim86_35", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "88517",
      "note": "A wheel, with the middle of its rim where LDraw's 88517c01 has the middle of its tire 11957.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 94.5 21", "gender": "M", "group": "rim86_35", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "89201",
      "note": "A tire, at the middle of its inside. LDraw's 55981c05 has it on the wheel 55981.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "90605",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "93571",
      "note"
=======
    {
      "part": "92402",
      "note": "A tire, at the middle of its inside. LDraw's 55981c01 has it on the wheel 55981.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 18 4", "gender": "F", "group": "rim18_8", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "92409",
      "note": "A tire, at the middle of its inside. LDraw's 42610c03 has it on the wheel 42610.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 12 2.5", "gender": "F", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "92912",
      "note": "A tire, at the middle of its inside. No LDraw assembly has it on a wheel. Its inside is that of the tire 23798, so it goes on the wheels of that tire.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "93571",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "95120",
      "note"
=======
    {
      "part": "93593",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 93595, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 8", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "93594",
      "note": "A wheel. No LDraw assembly has it with a tire. Its rim is that of 93595, and has the tires of that one.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 8", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "93595",
      "note": "A wheel, with the middle of its rim where LDraw's 93595c01 has the middle of its tire 92409.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 14 8", "gender": "M", "group": "rim12_5", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "95120",
      "note"
>>>>>>> replace
<<<<<<< find
    }
  ],
  "without": [
=======
    },
    {
      "part": "996",
      "note": "A train wheel. No LDraw assembly has it with a tire. Drawn with the tire 458, the tire fills its rim from the end to the flange, as it does on the wheel 867.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, -4.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 28 9", "gender": "M", "group": "rim20_12", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "u9049",
      "note": "A wheel, with the middle of its rim where LDraw's 35c01 has the middle of its tire 36.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 44 10", "gender": "M", "group": "rim42_13", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "u9131",
      "note": "A tire, at the middle of its inside. LDraw's 7039c01 has it on the wheel 7039.",
      "points": [
        {"type": "gen", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "values": {"bounding": "cyl 19 6.5", "gender": "F", "group": "rim19_13", "match": "group", "mirror": "cor"}}
      ]
    }
  ],
  "without": [
>>>>>>> replace
<<<<<<< find
none turns on another part's fingers."
    }
=======
none turns on another part's fingers."
    },
    {
      "part": "46335",
      "kind": "tire",
      "why": "No one wheel fits it. It is 74 LDU wide inside, and each of its two beads would need a wheel 46334 of its own, side by side."
    }
>>>>>>> replace
```

````markdown edit path=by-hand/README.md
<<<<<<< find
that middle comes when the tire is on. The y direction, the second column of the `orientation`, lies along the
axle. This is a tire whose axle is z:
=======
that middle comes when the tire is on. A tire with two beads of different sizes has its point halfway between
them. The y direction, the second column of the `orientation`, lies along the axle. This is a tire whose axle
is z:
>>>>>>> replace
````

- [ ] **Step 4: Keep the checksums of the files the 178 parts were made from**

With the LDraw library that `sources/pins.json` names, unpacked in an empty scratch folder, `<scratch>`, outside the repository:

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --dir <scratch>
sha256sum <scratch>/complete.zip
cargo run --release --locked -- sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw \
  --part 11208 --part 11209 --part 11957 --part 13971 --part 15413 --part 18450 --part 18976 --part 18977 \
  --part 20 --part 22253 --part 22969 --part 22969a --part 2346 --part 23798 --part 242c01 --part 243c01 \
  --part 244 --part 245c01 --part 2695 --part 2696 --part 2807 --part 2857 --part 2902 --part 2903 \
  --part 2994 --part 2995 --part 2996 --part 2997 --part 2998 --part 30027a --part 30027b --part 30027c \
  --part 30027d --part 30028b --part 30155 --part 30190 --part 30285 --part 30391 --part 30648 --part 30699 \
  --part 30838 --part 3137c02 --part 3139b --part 32004a --part 32057 --part 32076 --part 32077 --part 32078 \
  --part 32123a --part 32123b --part 32180 --part 32196 --part 32197 --part 32247 --part 32296 --part 32298 \
  --part 34337 --part 3464b --part 3482 --part 3483 --part 35578 --part 36 --part 3634 --part 3739 \
  --part 3740 --part 4084 --part 41893 --part 41896 --part 41897 --part 4259 --part 42610 --part 4265a \
  --part 4266 --part 4267 --part 42716 --part 4410 --part 44292 --part 44308 --part 44309 --part 4455 \
  --part 44772 --part 44799 --part 4489a --part 4489b --part 451b --part 458 --part 458c01 --part 45982 \
  --part 46334 --part 4720 --part 49294 --part 497c01 --part 50861 --part 50862 --part 50944 --part 50951 \
  --part 51011 --part 51377 --part 52985 --part 539 --part 54087 --part 54120 --part 5428 --part 55976 \
  --part 55978 --part 55981 --part 55982 --part 56145 --part 5650 --part 56890 --part 56891 --part 56897 \
  --part 56898 --part 569 --part 56902 --part 56903 --part 56904 --part 56907 --part 56908 --part 574 \
  --part 58090 --part 59895 --part 6014a --part 6014b --part 6015 --part 61254 --part 61480 --part 61481 \
  --part 6248 --part 6292 --part 6527 --part 6577 --part 6578 --part 6578c01 --part 6579 --part 6580a \
  --part 6580b --part 6581 --part 6582 --part 6594 --part 6595 --part 6596 --part 66155 --part 66727 \
  --part 6683 --part 67140 --part 69909 --part 69912 --part 7039 --part 70490 --part 70695 --part 715 \
  --part 71720 --part 71721 --part 71722 --part 73389 --part 73398 --part 74967 --part 7860 --part 7877 \
  --part 80279 --part 80542 --part 84772 --part 867 --part 87414 --part 87697 --part 88516 --part 88517 \
  --part 89201 --part 92402 --part 92409 --part 92912 --part 93593 --part 93594 --part 93595 --part 996 \
  --part u9049 --part u9131
git diff --stat by-hand/sources.json
```
Expected: the checksum is the one `sources/pins.json` gives; the command prints `kept the files of 178 parts`; the diff is 178 lines added and none removed. The file is not printed here, being checksums alone. It is recorded as an amendment, "written by the command this task names".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test by_hand_points`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add by-hand/points.json by-hand/sources.json by-hand/README.md tests/by_hand_points.rs
git commit -m "feat(by-hand): place the rest of the tires and wheels"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Place the glass and frames

**Implements:** GLS-1 to GLS-3, HAN-2, HAN-5, HAN-6, CHE-2

**Test:** `cargo test --locked --test by_hand_points`

**Files:**
- Modify: `by-hand/points.json`, `by-hand/README.md`
- Modify, by command: `by-hand/sources.json`
- Test: `tests/by_hand_points.rs`

**Interfaces:**
- Consumes: `groups`, `fit` and `with` in the test file (Task 2 and before).
- Produces: 34 entries of glass and frames, with their files' checksums as `by-hand record` wrote them; the library group `winTrain`.

- [ ] **Step 1: Write the failing tests: every glass is placed, in a group named for its first glass that has a frame; and a frame has a point where each glass goes, turned as the glass is**

```rust edit path=tests/by_hand_points.rs
<<<<<<< find
//! a group that has a wheel.
=======
//! a group that has a wheel. GLS-2 and GLS-3: every glass is placed, in a group that has a frame.
>>>>>>> replace
<<<<<<< find
fn folder() -> PathBuf {
=======
/// The glass with no connection file in release 2.0.3 (GLS-2).
const GLASS: [&str; 16] = [
    "11297", "15537", "2918", "30186", "30321", "35157", "3762", "4034", "4036", "4448", "46103", "4862", "60602",
    "65066", "7757", "89649",
];

fn folder() -> PathBuf {
>>>>>>> replace
<<<<<<< find
#[test]
fn every_part_has_the_files_it_was_made_from() {
=======
#[test]
fn every_glass_has_a_frame_of_its_group() {
    let points = read_points(&folder()).unwrap();
    assert_eq!(with(&points.parts, JointKind::Glass), GLASS.into());
    for (group, [glass, frames]) in groups(&points.parts, [JointKind::Glass, JointKind::Frame]) {
        assert!(!glass.is_empty() && !frames.is_empty(), "{group}");
        let named = glass.first().map(|first| format!("glass{first}"));
        assert!(
            points.library_groups.contains(group) || named.as_deref() == Some(group),
            "{group}"
        );
    }
}

#[test]
fn a_frame_has_its_points_where_its_glass_goes() {
    let parts = read_points(&folder()).unwrap().parts;
    // Each frame, its glass, and where the glass goes in the frame.
    for (frame, glass, places) in [
        ("11293", "11297", &[[0.0, 0.0, 0.0]][..]),
        ("6556", "4034", &[[0.0, 0.0, 0.0]]),
        ("3233", "4036", &[[0.0, 0.0, 0.0]]),
        ("4447", "4448", &[[0.0, 0.0, 0.0]]),
        ("4863", "4862", &[[-20.0, 0.0, 0.0], [20.0, 0.0, 0.0]]),
        ("6798", "7757", &[[0.0, 4.5, 5.0]]),
        ("30288", "30321", &[[0.0, 40.0, -52.0]]),
        ("43967", "35157", &[[0.0, 0.0, 0.0]]),
    ] {
        let pane = fit(&parts, glass);
        let openings = &parts.iter().find(|entry| entry.part == frame).unwrap().points;
        assert_eq!(openings.len(), places.len(), "{frame}");
        for (opening, place) in openings.iter().zip(places) {
            assert_eq!(opening.values["group"], pane.values["group"], "{frame}");
            assert_eq!(opening.orientation, pane.orientation, "{frame}");
            for axis in 0..3 {
                let off = opening.position[axis] - pane.position[axis] - place[axis];
                assert!(off.abs() < 0.001, "{frame}: {off}");
            }
        }
    }
    // The pane of 4448 slopes, and z is square to it: it rises 60 LDU over 52 of depth.
    let slope = fit(&parts, "4448").orientation;
    assert!((slope[5] * 60.0 - slope[8] * 52.0).abs() < 0.1, "{slope:?}");
    // The door 42819 is the other hand of 43967, so its glass goes in turned round.
    let door = fit(&parts, "42819");
    assert_eq!(door.position, [-4.0, 36.0, 30.0]);
    assert_eq!(door.orientation, [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]);
}

#[test]
fn every_part_has_the_files_it_was_made_from() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test by_hand_points`
Expected: FAIL: `every_glass_has_a_frame_of_its_group` finds `60602` alone; `a_frame_has_its_points_where_its_glass_goes` finds no points for `11297`.

- [ ] **Step 3: Place the points, take the library's group, and say how bent glass is placed**

```json edit path=by-hand/points.json
<<<<<<< find
    {
      "part": "11957",
      "note"
=======
    {
      "part": "11293",
      "note": "A frame, at the middle of its glass 11297, which LDraw's 11293c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 43.99, -61.7], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 41 36.5", "gender": "F", "group": "glass11297", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "11297",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. LDraw's 11293c01 has it in the frame 11293, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 43.99, -61.7], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 41 36.5", "gender": "M", "group": "glass11297", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "11957",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "18450",
      "note"
=======
    {
      "part": "15536",
      "note": "A frame, at the middle of its glass 15537, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 79.01, -135.24], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 57 71.5 110.5", "gender": "F", "group": "glass15537", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "15537",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. No LDraw assembly has it in a frame. Drawn at the same origin as 15536, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, 79.01, -135.24], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 57 71.5 110.5", "gender": "M", "group": "glass15537", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "18450",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "23798",
      "note"
=======
    {
      "part": "2377",
      "note": "A frame, at the middle of its glass 4862, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 22.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 18 4", "gender": "F", "group": "glass4862", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "23798",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "2994",
      "note"
=======
    {
      "part": "2917",
      "note": "A frame, at the middle of its glass 2918, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 42.0, -14.5], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 30 50.5", "gender": "F", "group": "glass2918", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2918",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. No LDraw assembly has it in a frame. Drawn at the same origin as 2917, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, 42.0, -14.5], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 30 50.5", "gender": "M", "group": "glass2918", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "2994",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "30190",
      "note"
=======
    {
      "part": "30185",
      "note": "A frame, at the middle of its glass 30186, which LDraw's 30185c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 70.0, 14.1], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 76 66 20", "gender": "F", "group": "glass30186", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30186",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. LDraw's 30185c01 has it in the frame 30185, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 70.0, 14.1], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 76 66 20", "gender": "M", "group": "glass30186", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30190",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "30391",
      "note"
=======
    {
      "part": "30288",
      "note": "A frame, at the middle of the pane of the glass 30321, which fills its raised frame when drawn at 0 40 -52. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 58.0, -52.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 44 18 2", "gender": "F", "group": "glass30321", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30321",
      "note": "Window glass, at the middle of its pane. No LDraw assembly has it in a frame. Drawn at 0 40 -52 in 30288, it fills the raised frame of that part.",
      "points": [
        {"type": "gen", "position": [0.0, 18.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 44 18 2", "gender": "M", "group": "glass30321", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "30391",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "32476",
      "note"
=======
    {
      "part": "3233",
      "note": "A frame, at the middle of its glass 4036, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 31 4", "gender": "F", "group": "glass4036", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "32476",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "35578",
      "note"
=======
    {
      "part": "35157",
      "note": "Window glass of a train door, where the Shadow Library has the point of the glass 4183, whose place it takes. Drawn at the same origin as the door 4181, it fills the opening. The directions are that library's, with x square to the pane.",
      "points": [
        {"type": "gen", "position": [4.0, 36.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 4 33 24", "gender": "M", "group": "winTrain", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "35578",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "3779",
      "note"
=======
    {
      "part": "3761",
      "note": "A frame, at the middle of its glass 3762, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, -52.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 51 49 2.5", "gender": "F", "group": "glass3762", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3762",
      "note": "Window glass, at the middle of its pane. No LDraw assembly has it in a frame. Drawn at the same origin as 3761, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, -52.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 51 49 2.5", "gender": "M", "group": "glass3762", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "3779",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "4084",
      "note"
=======
    {
      "part": "40066",
      "note": "A frame, at the middle of its glass 65066, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 84.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 39.5 76.5 2", "gender": "F", "group": "glass65066", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4033",
      "note": "A frame, at the middle of its glass 4034, which LDraw's 4033c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 37 30 4", "gender": "F", "group": "glass4034", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4034",
      "note": "Window glass, at the middle of its pane. LDraw's 4033c01 has it in the frame 4033, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 37 30 4", "gender": "M", "group": "glass4034", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4035",
      "note": "A frame, at the middle of its glass 4036, which LDraw's 4035c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 31 4", "gender": "F", "group": "glass4036", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4036",
      "note": "Window glass, at the middle of its pane. LDraw's 4035c01 has it in the frame 4035, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 31 4", "gender": "M", "group": "glass4036", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4084",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "4410",
      "note"
=======
    {
      "part": "42819",
      "note": "A train door, where the Shadow Library has the point of the door 4182. The glass 35157, turned round, fills its opening. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [-4.0, 36.0, 30.0], "orientation": [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0], "values": {"bounding": "box 4 33 24", "gender": "F", "group": "winTrain", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "43967",
      "note": "A train door, where the Shadow Library has the point of the door 4181. Drawn at the same origin, the glass 35157 fills its opening. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [4.0, 36.0, 30.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 4 33 24", "gender": "F", "group": "winTrain", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4410",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "4455",
      "note"
=======
    {
      "part": "4447",
      "note": "A frame, at the middle of its glass 4448, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -33.73], "orientation": [1.0, 0.0, 0.0, 0.0, 0.755711, 0.654905, 0.0, -0.654905, 0.755711], "values": {"bounding": "box 37 39.5 3", "gender": "F", "group": "glass4448", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4448",
      "note": "Window glass, at the middle of its sloping pane, with z tilted to be square to it. No LDraw assembly has it in a frame. Drawn at the same origin as 4447, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -33.73], "orientation": [1.0, 0.0, 0.0, 0.0, 0.755711, 0.654905, 0.0, -0.654905, 0.755711], "values": {"bounding": "box 37 39.5 3", "gender": "M", "group": "glass4448", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4455",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "458",
      "note"
=======
    {
      "part": "45406",
      "note": "A frame, at the middle of its glass 46103, which LDraw's 45406c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 47.0, -28.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 25 38", "gender": "F", "group": "glass46103", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "458",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "46334",
      "note"
=======
    {
      "part": "46103",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. LDraw's 45406c01 has it in the frame 45406, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 47.0, -28.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 59 25 38", "gender": "M", "group": "glass46103", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "46334",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "49294",
      "note"
=======
    {
      "part": "4862",
      "note": "Window glass, at the middle of its pane. No LDraw assembly has it in a frame. Drawn at the same origin as 2377, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, 22.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 18 4", "gender": "M", "group": "glass4862", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "4863",
      "note": "A frame with two openings, each with a point at the middle of the pane of the glass 4862 drawn in it, 20 LDU to either side. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [-20.0, 22.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 18 4", "gender": "F", "group": "glass4862", "match": "group", "mirror": "cor"}},
        {"type": "gen", "position": [20.0, 22.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 16 18 4", "gender": "F", "group": "glass4862", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "49294",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "65132",
      "note"
=======
    {
      "part": "65066",
      "note": "Window glass, at the middle of its pane. No LDraw assembly has it in a frame. Drawn at the same origin as 40066, it fills the opening of that frame.",
      "points": [
        {"type": "gen", "position": [0.0, 84.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 39.5 76.5 2", "gender": "M", "group": "glass65066", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "65132",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "6577",
      "note"
=======
    {
      "part": "6556",
      "note": "A frame, at the middle of its glass 4034, which fills its opening when drawn at the same origin. No LDraw assembly has the two together.",
      "points": [
        {"type": "gen", "position": [0.0, 34.0, -6.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 37 30 4", "gender": "F", "group": "glass4034", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "6577",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "68577",
      "note"
=======
    {
      "part": "6798",
      "note": "A frame, at the middle of the pane of its glass 7757, which goes in at 0 4.5 5, as the LDraw file of the glass says.",
      "points": [
        {"type": "gen", "position": [0.0, 22.25, 5.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 26 19 2", "gender": "F", "group": "glass7757", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "68577",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "7860",
      "note"
=======
    {
      "part": "7757",
      "note": "Window glass, at the middle of its pane. Its LDraw file says it goes in 6798 at 0 4.5 5, and the drawing agrees.",
      "points": [
        {"type": "gen", "position": [0.0, 17.75, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 26 19 2", "gender": "M", "group": "glass7757", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "7860",
      "note"
>>>>>>> replace
<<<<<<< find
    {
      "part": "90605",
      "note"
=======
    {
      "part": "89648",
      "note": "A frame, at the middle of its glass 89649, which LDraw's 89648c01 has at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 22.0, -8.87], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 78 18 19", "gender": "F", "group": "glass89649", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "89649",
      "note": "Window glass, at the middle of the box around it, since it bends round several faces, with the directions as drawn. LDraw's 89648c01 has it in the frame 89648, at the same origin.",
      "points": [
        {"type": "gen", "position": [0.0, 22.0, -8.87], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "values": {"bounding": "box 78 18 19", "gender": "M", "group": "glass89649", "match": "group", "mirror": "cor"}}
      ]
    },
    {
      "part": "90605",
      "note"
>>>>>>> replace
<<<<<<< find
"library_groups": ["rim42_31", "rim47_31", "rim8_6"]
=======
"library_groups": ["rim42_31", "rim47_31", "rim8_6", "winTrain"]
>>>>>>> replace
```

````markdown edit path=by-hand/README.md
<<<<<<< find
once the glass is in, with z square to the pane. This is glass in the x and y directions:
=======
once the glass is in, with z square to the pane. Glass that bends round several faces has its point at the middle
of the box around it, with the directions as drawn. A frame with several openings has a point for each. This is
glass in the x and y directions:
>>>>>>> replace
````

- [ ] **Step 4: Keep the checksums of the files the 34 parts were made from**

With the LDraw library that Task 2 unpacked in `<scratch>`:

```sh
cargo run --release --locked -- by-hand record --ldraw <scratch>/library/ldraw \
  --part 11293 --part 11297 --part 15536 --part 15537 --part 2377 --part 2917 --part 2918 --part 30185 \
  --part 30186 --part 30288 --part 30321 --part 3233 --part 35157 --part 3761 --part 3762 --part 40066 \
  --part 4033 --part 4034 --part 4035 --part 4036 --part 42819 --part 43967 --part 4447 --part 4448 \
  --part 45406 --part 46103 --part 4862 --part 4863 --part 65066 --part 6556 --part 6798 --part 7757 \
  --part 89648 --part 89649
git diff --stat by-hand/sources.json
```
Expected: the command prints `kept the files of 34 parts`; the diff is 34 lines added and none removed. It is recorded as an amendment, "written by the command this task names".

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test by_hand_points`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add by-hand/points.json by-hand/sources.json by-hand/README.md tests/by_hand_points.rs
git commit -m "feat(by-hand): place the rest of the glass and frames"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 4: A full build joins every tire and glass, and moves nothing else

**Implements:** TIR-4, CHE-2, PAG-1, REL-3

**Check:** Build release 2.0.4 from the kept sources that `sources/pins.json` names, with release 2.0.3 as the one before, into a scratch folder. It is a scratch build, and nothing is published from it. The build passes, its comparison with the references among its checks. The run report's `fits` has `placed` with 89 tires, 96 wheels, 16 glasses and 21 frames, `without` with 1 tire, 158 assemblies checked, and `out_of_place`, `alone`, `other_groups` and `unlisted` empty. No entry placed by hand is stale, lost or no longer needed. A throwaway script compares every connection file with release 2.0.3's: apart from the points pull request 40 restored, a part differs only by new fit points and by `filled`. The readme in the archive lists `winTrain` among the library groups, and names `46335` as the one tire with no fit point, and no glass. Then the owner opens the build's `review.html`. Its group of joints has 106 pairs of a tire with its wheel or a glass with its frame. The ones to look at closest are the 62 marked "no assembly has it with a partner" and the 3 marked "one tire across groups made one": `15038 with 56907`, `30027a with 3139b` and `42716 with 44309`. In each, the see-through tire or glass sits where a real one does, and does not cut through its wheel or frame. A tire's ridge may press a little into its wheel's groove, the blocks of `574` stand between the teeth of `569`, and `6578c01` closes round the rim of its wheel. The eight marked "every glass in its frame" are looked at too. A tire or glass that sits wrong is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command and `npm run viewer` on the pinned sources, and release 2.0.3's files.
- Produces: nothing; the owner's check.
