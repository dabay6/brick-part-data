# Keep the connection points of pieces LDraw turns with rounded numbers: implementation plan

**Goal:** A piece LDraw only turned, or stretched by no more than 1 in 100, keeps its connection points, so 257 parts get back 1,784 of them.

**Architecture:** One constant and two comparisons change in `through` (`src/connections/inherit.rs`), which every point passes on its way into a part. The release readme gains a part that tells readers how exact a point is. Two reference files then hold the result, `15038` remade and `12896` new, and a full build is compared with one made without the change.

**Spec:** docs/specs/2026-12-23-points-lost-to-rounded-turns-design.md

**Implements:** RND-1, RND-2, RND-3, RND-3a, RND-3b, RND-4, RND-5, RND-6

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md). One exception: between Tasks 1 and 3, a real build would fail its check of `15038`, whose reference Task 3 remakes. No test makes that comparison.
- An axis is scaled when its length changes by more than 1 in 100 of its length before; x and z are scaled alike within 1 in 100 of x's length (RND-1).
- No point a part has today is lost or changes its values, and today's points keep their order among themselves (RND-3).
- Tube points pass by their own rule, unchanged (GTH-3).
- No release is made: it comes with the second tire and glass plan of `2026-12-18-parts-with-no-connection-file`.
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **`SAME_LENGTH` keeps its name and stays in `inherit.rs`.** It is not shared with `OUT_OF_SHAPE` in `src/connections/tubes.rs`: that one also says how far out of square a tube may be, so the two could need to change apart.
- **The readme's new part, "Reading a connection point", comes before the hinges,** since the parts on hinges, balls, tubes and fit points all build on it.
- **The readme's part on fit points no longer says that its release moved no point.** That release is the one that carries this fix too, and this fix does move some. It now says that `filled` itself moved none.
- **The two reference files are made in Task 3 by a converter built from the committed work of Tasks 1 and 2,** as those before them were. They are not printed here: each names the commit that made it. Task 3 records them as an amendment, "written by the command this task names".
- **The build to compare with is made from `origin/main`** at the commit the branch starts from, on the same sources, with the same version and release before.

## Review focus

- **A point of today lost or changed on the real library.** The tests hold the rule on made-up files. Task 4 compares every connection file with one made without the change.
- **A short axis let through by a limit measured against 1.** `measures_a_change_against_the_length_of_the_axis_itself` pins it, in Task 1.
- **`ROnly` and `YandR` points on a piece whose x and z lengths are rounded apart.** `takes_x_and_z_as_scaled_alike_within_1_in_100` pins it, in Task 1.
- **A joint made wrong, or lost, by a restored finger or ball.** No test can judge it. Task 4 lists each for the owner.
- **A sentence of the readme that this change makes untrue.** The tests in Task 2 pin the two known ones, the count of tubes that share a mouth and what `filled` moved.

### Task 1: Keep the points of a piece that is only turned

**Implements:** RND-1, RND-2, RND-4

**Test:** `cargo test --locked --test inherit`

**Files:**
- Modify: `src/connections/inherit.rs`
- Test: `tests/inherit.rs`

**Interfaces:**
- Consumes: `Inheritance::points`, and `through`, which `src/checks/fits.rs` calls too.
- Produces: the same functions, with the wider limit. No signature changes.

- [ ] **Step 1: Write the failing tests: rounded turns, a short axis, and x and z nearly alike**

```rust edit path=tests/inherit.rs
<<<<<<< find

#[test]
fn fails_on_a_reference_loop_or_a_missing_include() {
=======

/// The positions along x of the points `part` gets from `parts/sub.dat`, whose Shadow Library file is `snap`.
fn kept(part: &str, snap: &str) -> Vec<f64> {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[("parts/sub.dat", snap)],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    points.iter().map(|point| point.position[0]).collect()
}

#[test]
fn keeps_points_through_a_turn_written_with_rounded_numbers() {
    // Turns by 10 and by 120 degrees, whose rounded numbers change a length by 0.04% and 0.34%; a squeeze of
    // 0.9% along z; and a stretch of 10% along y.
    let part = "0 Part\n\
        1 16 1 0 0 0.985 -0.17 0 0.17 0.985 0 0 0 1 sub.dat\n\
        1 16 2 0 0 -0.5 -0.87 0 0.87 -0.5 0 0 0 1 sub.dat\n\
        1 16 3 0 0 1 0 0 0 1 0 0 0 0.991 sub.dat\n\
        1 16 4 0 0 1 0 0 0 1.1 0 0 0 1 sub.dat\n";
    assert_eq!(kept(part, STUD), [1.0, 2.0, 3.0]);
}

#[test]
fn measures_a_change_against_the_length_of_the_axis_itself() {
    // The point's y axis is 0.1 long. Made 5% longer it changes by 0.005, little beside 1 but not beside 0.1.
    let snap = "0 !LDCAD SNAP_CYL [id=short] [ori=1 0 0 0 0.1 0 0 0 1]\n";
    let part = "0 Part\n\
        1 16 1 0 0 1 0 0 0 1.005 0 0 0 1 sub.dat\n\
        1 16 2 0 0 1 0 0 0 1.05 0 0 0 1 sub.dat\n";
    assert_eq!(kept(part, snap), [1.0]);
}

#[test]
fn takes_x_and_z_as_scaled_alike_within_1_in_100() {
    let snap = "0 !LDCAD SNAP_CYL [id=round] [scale=ROnly]\n";
    let part = "0 Part\n\
        1 16 1 0 0 2 0 0 0 1 0 0 0 2.01 sub.dat\n\
        1 16 2 0 0 2 0 0 0 1 0 0 0 2.1 sub.dat\n";
    assert_eq!(kept(part, snap), [1.0]);
}

#[test]
fn fails_on_a_reference_loop_or_a_missing_include() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test inherit`
Expected: FAIL: `keeps_points_through_a_turn_written_with_rounded_numbers`, `measures_a_change_against_the_length_of_the_axis_itself` and `takes_x_and_z_as_scaled_alike_within_1_in_100` each get no point. The others pass.

- [ ] **Step 3: Widen the limit, and measure it against the axis itself**

```rust edit path=src/connections/inherit.rs
<<<<<<< find
/// How far a length may be from another and still count as the same, relative to it.
const SAME_LENGTH: f64 = 1e-6;
=======
/// How far a length may be from another and still count as the same, relative to it. LDraw writes a turn with
/// rounded numbers, which change a length by up to 0.5%, and no piece of the library it stretches is stretched
/// by between 0.9% and 10% (RND-1).
const SAME_LENGTH: f64 = 0.01;
>>>>>>> replace
<<<<<<< find
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis].max(1.0));
=======
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis]);
>>>>>>> replace
<<<<<<< find
        let alike = (after[0] - after[2]).abs() <= SAME_LENGTH * after[0].max(1.0);
=======
        let alike = (after[0] - after[2]).abs() <= SAME_LENGTH * after[0];
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test inherit`
Expected: PASS, `keeps_points_through_a_scaled_reference_only_as_their_scale_allows` among them, unchanged.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
command npm run spell
git add src/connections/inherit.rs tests/inherit.rs
git commit -m "fix(connections): keep the points of pieces turned with rounded numbers"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Say in the release how exact a point is

**Implements:** RND-3a, RND-3b

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: `credits::readme(version, fits)`.
- Produces: the readme's part "Reading a connection point", between "What is where" and "Hinges and where they stop". No signature changes.

- [ ] **Step 1: Write the failing tests: the new part, and the two sentences that change**

```rust edit path=tests/credits.rs
<<<<<<< find
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
=======
fn the_readme_says_how_exact_a_point_is_and_that_its_place_is_good_for_one_release() {
    let readme = credits::readme(Version::parse("2.0.4").unwrap(), &Fits::default());
    for expected in [
        "## Reading a connection point\n",
        // How a reader makes the directions exact.
        "they can be slightly off one unit long or off square, since LDraw writes a turn\nwith rounded numbers, and a few are off square by several degrees.",
        "keep y, make x square to it, and take z square to both, on the side it already is.",
        // When a length means something.
        "The length of y then multiplies the lengths in `secs`, and the length x and z share multiplies the radii\nthere",
        "Take those lengths\nbefore making the directions one unit long.",
        // The place in the list.
        "A point's place in its part's list is good for one release: do not carry it over from another.",
        "The first\nrelease after 2.0.3 gave some parts points they had lacked, which moved others to later places",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(readme.find("## What is where").unwrap() < readme.find("## Reading a connection point").unwrap());
    assert!(readme.find("## Reading a connection point").unwrap() < readme.find("## Hinges").unwrap());
}

#[test]
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
>>>>>>> replace
<<<<<<< find
        "The tubes of a part are its tube points. Some 575 of them stand where the part also has an ordinary socket\nat the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes\nwithout being asked. A reader should take such a pair as one place, the socket's.",
=======
        "The tubes of a part are its tube points. Some 650 of them stand where the part also has an ordinary socket\nat the same mouth, facing the same way: a point of type `cyl` whose `gender` is `F`, which a reader takes\nwithout being asked. A reader should take such a pair as one place, the socket's.",
>>>>>>> replace
<<<<<<< find
        "no\npoint moved.",
=======
        "`filled` itself moved no point.",
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --locked --test credits`
Expected: FAIL: the three tests of the readme's points, tubes and fit points each name the text the readme lacks.

- [ ] **Step 3: Write the part, and correct the two sentences**

```rust edit path=src/package/credits.rs
<<<<<<< find
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2); and what a reader needs to know of tube points (TRL-2,
//! TRL-3) and of tires, wheels, glass and frames (REL-2, REL-3).
=======
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2); and what a reader needs to know of every point's
//! directions and place (RND-3a, RND-3b), of tube points (TRL-2, TRL-3) and of tires, wheels, glass and
//! frames (REL-2, REL-3).
>>>>>>> replace
<<<<<<< find
/// the format version and what it does not know, how a reader opening a design goes through the lookup, what
/// the entries of a hinge and a ball hold, what a tube point is, how tires, wheels, glass and frames join by the
/// points `fits` tells of, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8,
/// OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2).
=======
/// the format version and what it does not know, how a reader opening a design goes through the lookup, how
/// exact a point's directions are, what the entries of a hinge and a ball hold, what a tube point is, how tires,
/// wheels, glass and frames join by the points `fits` tells of, and what a suspect grid is, with the threshold
/// this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a).
>>>>>>> replace
<<<<<<< find
/// The readme's part on hinges: which finger points make one, what its entry holds and how a reader applies its
=======
/// The readme's part on every point's directions and place in its part's list: how a reader makes the directions
/// exact, when their length means something, and that a place is good for one release (RND-3a, RND-3b).
const POINTS: &str = "\
## Reading a connection point

The three columns of a point's `orientation` are its x, y and z directions. For every type but `tube`, whose
directions are described below, they can be slightly off one unit long or off square, since LDraw writes a turn
with rounded numbers, and a few are off square by several degrees. Make them exact before placing a part by
them: keep y, make x square to it, and take z square to both, on the side it already is.

A longer or shorter direction means something where the point's `scale` value allows it, as on an axle hole.
The length of y then multiplies the lengths in `secs`, and the length x and z share multiplies the radii
there; `secs` lists the sections of a `cyl` point, each a shape, a radius and a length. Take those lengths
before making the directions one unit long.

A point's place in its part's list is good for one release: do not carry it over from another. The first
release after 2.0.3 gave some parts points they had lacked, which moved others to later places in those parts'
lists.";

/// The readme's part on hinges: which finger points make one, what its entry holds and how a reader applies its
>>>>>>> replace
<<<<<<< find
The tubes of a part are its tube points. Some 575 of them stand where the part also has an ordinary socket
=======
The tubes of a part are its tube points. Some 650 of them stand where the part also has an ordinary socket
>>>>>>> replace
<<<<<<< find
points placed by hand, so that release lists every such assembly as having changed connection points, but no
point moved.
=======
points placed by hand, so that release lists every such assembly as having changed connection points.
`filled` itself moved no point.
>>>>>>> replace
<<<<<<< find
{HINGES}
=======
{POINTS}

{HINGES}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test credits`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
command npm run spell
git add src/package/credits.rs tests/credits.rs
git commit -m "docs(package): say how exact a connection point is"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: Hold two parts with rounded turns by reference

**Implements:** RND-5

**Test:** `cargo test --locked --test reference_facts`

**Files:**
- Create, by command: `references/points/12896.json`
- Modify, by command: `references/points/15038.json`
- Test: `tests/reference_facts.rs`

**Interfaces:**
- Consumes: `references remake`, built from the committed work of Tasks 1 and 2; the LDraw library and the Shadow Library that `sources/pins.json` names.
- Produces: two files in `references/points/`, each holding every point of its part, with no `types`, so a build fails when one is changed, lost or added (CHK-5), and the review page always shows both parts.

- [ ] **Step 1: Build the converter from the committed work, before anything of this task is written**

In an empty scratch folder, `<scratch>`, outside the repository:

```sh
git status --porcelain
cargo build --release --locked
cp target/release/brick-part-data <scratch>/converter
```
Expected: `git status` prints nothing, so the converter names its commit with no uncommitted changes; the build passes.

- [ ] **Step 2: Write the failing test: the two parts' points**

```rust edit path=tests/reference_facts.rs
<<<<<<< find
//! CHK-2, CHK-5, CHK-6, TCK-2 and CHE-5: the committed references hold what the checks need. At least 50
//! shape references, each with the checksums and credits of the files it was made from; the connection
//! points the two-scenario demo's placements depend on; the tube points of four parts; the fit points of
//! two pairs; and the demo's placements.
=======
//! CHK-2, CHK-5, CHK-6, TCK-2, CHE-5 and RND-5: the committed references hold what the checks need. At
//! least 50 shape references, each with the checksums and credits of the files it was made from; the
//! connection points the two-scenario demo's placements depend on; the tube points of four parts; the fit
//! points of two pairs; the points of two parts whose pieces are turned with rounded numbers; and the
//! demo's placements.
>>>>>>> replace
<<<<<<< find
#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
=======
#[test]
fn two_parts_have_the_points_of_their_pieces_turned_with_rounded_numbers() {
    // A torso with 5 points, two arms with 3 each, a hand with 3 and a baseball glove with 1.
    let torso = points("12896");
    assert_eq!(torso.types, None, "it covers every type of point");
    assert_eq!(torso.points.len(), 15);
    // The hand's grip is the only clip among them.
    assert_eq!(torso.points.iter().filter(|point| point.kind == "clp").count(), 1);

    // A wheel with six pin holes in a ring, four of them turned by 60 degrees, 20 LDU from its axle.
    let wheel = points("15038");
    assert_eq!(wheel.points.len(), 8);
    let holes: Vec<&Written> = wheel
        .points
        .iter()
        .filter(|point| value(point, "id") == "connhole")
        .collect();
    assert_eq!(holes.len(), 6);
    for hole in holes {
        let [x, y, z] = hole.position;
        let from_axle = (x * x + y * y).sqrt();
        assert!(
            (from_axle - 20.0).abs() < 0.05 && (z + 3.0).abs() < 1e-6,
            "{:?}",
            hole.position
        );
    }
}

#[test]
fn the_three_older_point_references_cover_cyl_points_alone() {
>>>>>>> replace
```

- [ ] **Step 3: Run the tests to see them fail**

Run: `cargo test --locked --test reference_facts`
Expected: FAIL: `two_parts_have_the_points_of_their_pieces_turned_with_rounded_numbers` finds no reference for `12896`.

- [ ] **Step 4: Make the two files with the converter of Step 1**

```sh
gh release download sources-2026-12-18-1 --pattern complete.zip --pattern shadow-library.zip --dir <scratch>
sha256sum <scratch>/complete.zip <scratch>/shadow-library.zip
<scratch>/converter sources unpack --archive <scratch>/complete.zip --dest <scratch>/library
<scratch>/converter sources unpack --archive <scratch>/shadow-library.zip --dest <scratch>/shadow
mkdir -p <scratch>/remade/points
for part in 12896 15038; do echo '{}' > <scratch>/remade/points/$part.json; done
<scratch>/converter references remake --ldraw <scratch>/library/ldraw \
  --shadow <scratch>/shadow/LDCadShadowLibrary-9b1131fb1991f8c0bfc072325e4e12f6271aba35 \
  --by-hand by-hand --references <scratch>/remade --part 12896 --part 15038
cp <scratch>/remade/points/12896.json <scratch>/remade/points/15038.json references/points/
git status --short references
```
Expected: the two checksums are those `sources/pins.json` gives; each part's line says `remade its connection points`; `git status` lists `12896.json` as new, `15038.json` as changed, and nothing else. The two archives may be copied from a folder that already has them, as long as their checksums match.

- [ ] **Step 5: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test reference_facts`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 6: Format, check and commit**

```sh
yak stack format && yak stack check
command npm run spell
git add tests/reference_facts.rs references/points/12896.json references/points/15038.json
git commit -m "test(references): hold two parts with pieces turned by rounded numbers"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.
The two files are recorded as an amendment, "written by the command this task names".

### Task 4: A full build gives the points back, and changes nothing else

**Implements:** RND-3, RND-6

**Check:** Build release 2.0.4 twice from the kept sources that `sources/pins.json` names, with release 2.0.3 as the one before, each into its own scratch folder: once from this branch, and once from the commit of `origin/main` it starts from. Both are scratch builds, and nothing is published from them. This branch's build passes, its comparison with the references among its checks, `12896` and `15038` included. A throwaway script compares every connection file of the two: 257 parts gain 1,784 points (1,677 `cyl`, 50 `clp`, 47 `gen` and 10 `fgr`), 15 of them parts that had none, and every point of the build without the change is still there with the same values, in the same order among themselves. `12896` has 15 points and `973` has 5. The run reports' `fits` are the same. A second script compares the two `joints.json` files, each point looked up in its own build's connection files and matched by type and position: every joint that differs has one of the 257 parts in it, and the script lists each new, changed or removed one with its two parts and its stops, and for a removed one the restored point that closed it. The owner reads that list. The readme in the archive has its part "Reading a connection point". Then the owner opens this branch's `review.html` and looks at `12896` and `15038`. On `12896` the new points sit at the shoulders, the wrists and the hand's grip, and none floats away from the figure. On `15038` all six pin holes round the axle have a point at their middle, where today only two have. A point that sits wrong, or a listed joint that is wrong, is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command on the pinned sources, from this branch and from `origin/main`; release 2.0.3's files.
- Produces: nothing; the owner's check.
