# Say in the readme what a reader still guesses about connection points: implementation plan

**Goal:** The release readme says how a shaft, a hole and a clip are read, and how the made-to-fit points it does not cover yet join, so that nobody has to work it out again.

**Architecture:** Two constants of text join the others in `src/package/credits.rs`, and `readme` puts them in: one at the end of "Reading a connection point", and one as a part of its own after the tires and glass. No data, format or command changes.

**Spec:** docs/specs/2026-12-24-connection-points-a-reader-guesses-design.md

**Implements:** GSS-1, GSS-2, GSS-2a, GSS-3, GSS-3a, GSS-4, GSS-5, GSS-5a, GSS-6, GSS-7, GSS-8

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- No connection point is changed, added or removed, and there is no release of its own: the text ships with the next one.
- A rule of the designer's is never stated as LDCad's or as a fact about bricks, and advice of this project's own is marked so.
- No sentence elsewhere in the readme contradicts the new text.
- No dependency is added or moved.

## Decisions

Each is the session's call.

- **The text on shafts, holes and clips is a constant of its own, `LINES`,** put after `POINTS` under the same heading. `POINTS` is about every point, `LINES` about `cyl` and `clp` points.
- **The new part is called "Other made-to-fit points".**
- **The readme calls the program whose rules it gives "the designer",** and says once what that is, before the first of them. It names neither the program nor where its code is.
- **The counts of the spec stay out of the readme,** those of GSS-2a, GSS-3a and GSS-5 included, since they change with the Shadow Library.
- **`connhol3` puts `connhol` in the spelling dictionary.** The checker leaves the digit off, and the name is the library's.
- **The part on fit points loses its first sentence with nothing in its place** (GSS-5a), since the new part follows it directly.

## Review focus

- **A rule that says the opposite of the data,** such as which end `A` closes. No test can judge it. Task 3 reads each example out of a release's files (GSS-8).
- **A designer's rule that reads as LDCad's.** The tests of Tasks 1 and 2 pin the sentences that say whose rules these are.
- **The sentence this work makes untrue left in.** `the_readme_says_how_other_made_to_fit_points_join` pins that it is gone, in Task 2.
- **Data changed by accident.** Task 3 compares a whole build with the released 2.0.4.

### Task 1: Say how a shaft, a hole and a clip are read

**Implements:** GSS-1, GSS-2, GSS-2a, GSS-3, GSS-3a, GSS-4, GSS-6, GSS-7

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`, `.cspell/brick-part-data.txt`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: `credits::readme(version, fits)`.
- Produces: the same function, with more text under "Reading a connection point". The private constant `LINES`. No signature changes.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/credits.rs
<<<<<<< find
#[test]
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
=======
#[test]
fn the_readme_says_how_a_shaft_a_hole_and_a_clip_are_read() {
    let readme = credits::readme(Version::parse("2.0.5").unwrap(), &Fits::default());
    for expected in [
        // What the points are, and their lines.
        "what is said above of the lengths in `secs` holds for that `length` too.",
        "- It runs toward the point's -y, through the sections in the order of `secs`.",
        "- It starts at `position`, or has its middle there when `center` is `true`. A `center` left out is `false`.",
        // Whose rules these are, and what is left out.
        "LDCad's page on them\nis https://www.melkert.net/LDCad/tech/meta.",
        "What this readme says the designer does is not on that page: it is how\none brick designer that reads these releases joins parts, and a reader can choose otherwise.",
        "This readme does not say which shafts fit which holes and\nclips: how wide, how deep or how far askew.",
        // The words that a point can have.
        "designer joins a shaft to a hole or a clip only when both have the same one, or neither has any.",
        "so the designer lets a joined pair\n  slide when either of the two says `true`.",
        "The designer also takes a clip to slide unless it says `false`, which\n  differs from LDCad's page, since a bar can be held anywhere along its length.",
        "Joining does not need it. The designer uses a few to choose what it offers while a part is being placed",
        "- `mirror` matters only to the converter that makes these files.",
        "The designer does\n  not read it.",
        // Which ends are closed, and how a stud goes in.
        "`caps` says which ends of a `cyl` point's line are closed, as LDCad's page has it. End A is where the line starts,\nand end B is the far one:",
        "- `none`: both are open.\n- `one`: B is closed on a hole, and A on a shaft.\n- `two`: both are closed.\n- `A` or `B`: that one is closed.",
        "In a hole whose `caps` is `A` the mouth is end B: the stud's foot is\nthere, and the two lines run opposite ways.",
        // One bore listed twice.
        "The designer takes two mouths at one place that face the same way as one, for one stud, and lets a shaft in when\nany of the holes does.",
        // A stud's hollow.
        "A stud's hollow takes a bar, and is written in one of two ways. The designer takes both as a hole like any other:",
        "- As a hole of its own, `R 4 4`, that starts at the top of the stud and runs down into it, as on Technic brick\n  `3700`.",
        "- As the narrow last section of a hole open at both ends that comes up through the part: `R 4 8`, after `R 6 20`,\n  on `3062b`. A bar enters it from the top, at the hole's end B.",
        "An `id` does not tell it: `studO` is on most hollows, and also on the studs round them.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(
        readme.find("## Reading a connection point").unwrap() < readme.find("`caps` says which ends").unwrap()
            && readme.find("`caps` says which ends").unwrap() < readme.find("## Hinges").unwrap()
    );
}

#[test]
fn the_readme_says_what_a_tube_point_is_and_how_a_reader_takes_one() {
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --locked --test credits`
Expected: FAIL: `the_readme_says_how_a_shaft_a_hole_and_a_clip_are_read` does not find its first sentence.

- [ ] **Step 3: Write the text**

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
connhole
=======
connhol
connhole
>>>>>>> replace
```

```rust edit path=src/package/credits.rs
<<<<<<< find
/// The readme's part on hinges: which finger points make one,
=======
/// The rest of that part, on shafts, holes and clips: where a point's line runs, what the words in its `values` mean,
/// which ends are closed and how a stud's hollow is written, and which of it is only what the designer does (GSS-1 to
/// GSS-4, GSS-6).
const LINES: &str = "\
A point of type `cyl` is a shaft when its `gender` is `M`, such as a stud, a pin, an axle or a bar, and a hole
when it is `F`. A point of type `clp` is a clip, which holds a shaft: it has one `radius` and one `length` in
place of `secs`, and what is said above of the lengths in `secs` holds for that `length` too. Each of these
points has a line, and a shaft lies along the line of the hole or the clip it is in:

- It runs toward the point's -y, through the sections in the order of `secs`.
- It starts at `position`, or has its middle there when `center` is `true`. A `center` left out is `false`.

The words in `values` are those of the program LDCad, which the Shadow Library is made for. LDCad's page on them
is https://www.melkert.net/LDCad/tech/meta. What this readme says the designer does is not on that page: it is how
one brick designer that reads these releases joins parts, and a reader can choose otherwise. Where a line starts
is not on it either, and was read off the points. This readme does not say which shafts fit which holes and
clips: how wide, how deep or how far askew.

- `group`, on some points, limits what a point joins to points with the same `group`, as LDCad's page says. The
  designer joins a shaft to a hole or a clip only when both have the same one, or neither has any.
- `slide` is `true` on a point smooth enough for a part to slide along its line, and `false` when it is left out,
  as LDCad's page says. It is often on a hole and not on what goes in it, so the designer lets a joined pair
  slide when either of the two says `true`. The designer also takes a clip to slide unless it says `false`, which
  differs from LDCad's page, since a bar can be held anywhere along its length. A shaft that says `true` slides
  even in a clip that says `false`.
- `id` is a name by which the library's files drop a point they would otherwise take over, as LDCad's page says.
  Joining does not need it. The designer uses a few to choose what it offers while a part is being placed: a
  stud also fits a Technic pin or axle hole, `connhole`, `connhol3`, `axleHole` or `axleHole3`, and it does not
  offer those as places for a stud.
- `mirror` matters only to the converter that makes these files.
- `match`, on `gen` points, is `group` or `size`, and seems to say whether sizes are compared. LDCad's page does
  not have it, and it is missing from many points, some of which fit a partner of another size. The designer does
  not read it.

`caps` says which ends of a `cyl` point's line are closed, as LDCad's page has it. End A is where the line starts,
and end B is the far one:

- `none`: both are open.
- `one`: B is closed on a hole, and A on a shaft.
- `two`: both are closed.
- `A` or `B`: that one is closed.

A stud's line runs from its foot to its tip. In most holes for a stud end A is the mouth: the stud's foot is
there, and the two lines run the same way. In a hole whose `caps` is `A` the mouth is end B: the stud's foot is
there, and the two lines run opposite ways. The bore inside many hats, hair pieces and helmets is written so, as
in hair piece `10048`. A hole open at both ends is entered from either, so a shaft's line may run either way in
it. The designer does not read a shaft's `caps`.

One bore can be listed as more than one hole, with different `caps`. Round brick `3062b` has the hole
`R 6 20   R 4 8`, open at both ends, and on the same line a hole `R 6 4`, stretched to 20 LDU, whose `caps` is `A`.
The designer takes two mouths at one place that face the same way as one, for one stud, and lets a shaft in when
any of the holes does.

A stud's hollow takes a bar, and is written in one of two ways. The designer takes both as a hole like any other:

- As a hole of its own, `R 4 4`, that starts at the top of the stud and runs down into it, as on Technic brick
  `3700`.
- As the narrow last section of a hole open at both ends that comes up through the part: `R 4 8`, after `R 6 20`,
  on `3062b`. A bar enters it from the top, at the hole's end B.

So a reader needs no way to tell a stud's hollow from another hole of radius 4, such as the one for the pivot of
hinge base `2429`. An `id` does not tell it: `studO` is on most hollows, and also on the studs round them.";

/// The readme's part on hinges: which finger points make one,
>>>>>>> replace
<<<<<<< find
{POINTS}
=======
{POINTS}

{LINES}
>>>>>>> replace
<<<<<<< find
/// exact a point's directions are, what the entries of a hinge and a ball hold, what a tube point is, how tires,
/// wheels, glass and frames join by the points `fits` tells of, and what a suspect grid is, with the threshold
/// this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a).
=======
/// exact a point's directions are, how a shaft, a hole and a clip are read, what the entries of a hinge and a ball
/// hold, what a tube point is, how tires, wheels, glass and frames join by the points `fits` tells of, and what a
/// suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6,
/// FMT-2, FIL-6, TRL-2, RND-3a, GSS-1).
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --locked --test credits`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add src/package/credits.rs tests/credits.rs .cspell/brick-part-data.txt
git commit -m "docs(package): say how a shaft, a hole and a clip are read"
```
Expected: the format and the check report nothing to fix; the commit is made.

### Task 2: Say how the other made-to-fit points join

**Implements:** GSS-5, GSS-5a, GSS-7

**Test:** `cargo test --locked --test credits`

**Files:**
- Modify: `src/package/credits.rs`
- Test: `tests/credits.rs`

**Interfaces:**
- Consumes: Task 1's `LINES`, which says who the designer is.
- Produces: the readme's part "Other made-to-fit points". The private constant `OTHER_FITS`. No signature changes.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/credits.rs
<<<<<<< find
#[test]
fn copies_the_license_texts_from_the_sources() {
=======
#[test]
fn the_readme_says_how_other_made_to_fit_points_join() {
    let readme = credits::readme(Version::parse("2.0.5").unwrap(), &Fits::default());
    for expected in [
        // Which points, and whose rules these are.
        "## Other made-to-fit points\n",
        "This part is about the points of type `gen` that are neither balls with a `placement` of `free` nor fit points.",
        "LDCad's page says only that\nsuch points match by `group` alone, and that `bounding` helps to choose between pairs that are close together.",
        "The\nrest of this is what the designer does (see above), but for two pieces of advice, which are this project's own.",
        // Which two join.
        "- Two such points join when one's `gender` is `M` and the other's `F`, and they have the same `group`, or neither\n  has one. One with a `group` and one without never join.",
        "A few groups have points of one `gender` only, and\n  those join nothing.",
        "joins only a socket, which is `sph` too, and only one with the\n  same `bounding`.",
        "This holds too when just one of the\n  two is `free`.",
        "join whatever their `bounding`, since parts that fit can differ in\n  it: window `60592` and its lattice pane `38320` do, by half an LDU.",
        "Without a `group`, they join only when their\n  `bounding` is the same.",
        // How the two are placed.
        "- Put the positions of points of other shapes at one place and their y directions the same way. Their x directions\n  are the same way too, or opposite. When either `bounding` starts with `cyl`, any turn about y is right.",
        // Points that are taken, and groups that let too much through.
        "- A point takes one partner at a time. `filled` is set only on fit points, so an assembly can list other points\n  that are taken and do not say so. This project's advice: look for a partner in the same part that is in place\n  already, and take both as used.",
        "This project's advice: with a choice of partners, take one with the\n  same `bounding` first.",
        // Where the part on balls sends a reader.
        "balls that are not `free` included. The part on other made-to-fit points, below, says how.",
    ] {
        assert!(readme.contains(expected), "{expected}\n---\n{readme}");
    }
    assert!(!readme.contains("is not said here"), "it is said now");
    let (fits, own, grids) = (
        readme.find("## Tires on wheels").unwrap(),
        readme.find("## Other made-to-fit points").unwrap(),
        readme.find("## Suspect grids").unwrap(),
    );
    assert!(fits < own && own < grids);
}

#[test]
fn copies_the_license_texts_from_the_sources() {
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --locked --test credits`
Expected: FAIL: `the_readme_says_how_other_made_to_fit_points_join` does not find the part's heading.

- [ ] **Step 3: Write the text, and take out the sentence it makes untrue**

```rust edit path=src/package/credits.rs
<<<<<<< find
other type itself, balls that are not `free` included.
=======
other type itself, balls that are not `free` included. The part on other made-to-fit points, below, says how.
>>>>>>> replace
<<<<<<< find
How to join any other `gen` point that is no ball is not said here.

Two fit points join
=======
Two fit points join
>>>>>>> replace
<<<<<<< find
/// The readme's part on fit points, with the library groups
=======
/// The readme's part on the other `gen` points: which two join and how they are placed, and which of it is only what
/// the designer does or this project's advice (GSS-5).
const OTHER_FITS: &str = "\
## Other made-to-fit points

This part is about the points of type `gen` that are neither balls with a `placement` of `free` nor fit points.
They mark shapes that go only with a few others, such as a drawer or a battery box. LDCad's page says only that
such points match by `group` alone, and that `bounding` helps to choose between pairs that are close together. The
rest of this is what the designer does (see above), but for two pieces of advice, which are this project's own.

- Two such points join when one's `gender` is `M` and the other's `F`, and they have the same `group`, or neither
  has one. One with a `group` and one without never join. A few groups have points of one `gender` only, and
  those join nothing.
- A ball, whose `bounding` is `sph` and a radius, joins only a socket, which is `sph` too, and only one with the
  same `bounding`. Put their positions at one place: they may point any way. This holds too when just one of the
  two is `free`.
- Points of other shapes that have a `group` join whatever their `bounding`, since parts that fit can differ in
  it: window `60592` and its lattice pane `38320` do, by half an LDU. Without a `group`, they join only when their
  `bounding` is the same.
- Put the positions of points of other shapes at one place and their y directions the same way. Their x directions
  are the same way too, or opposite. When either `bounding` starts with `cyl`, any turn about y is right.
- A point takes one partner at a time. `filled` is set only on fit points, so an assembly can list other points
  that are taken and do not say so. This project's advice: look for a partner in the same part that is in place
  already, and take both as used.
- The same `group` can let two parts through that do not fit. Drawer `4536` has the `group` of the bigger cabinet
  `2`, but goes in cupboards such as `4532`. This project's advice: with a choice of partners, take one with the
  same `bounding` first. A reader keeps no `group` names of its own, as with fit points.";

/// The readme's part on fit points, with the library groups
>>>>>>> replace
<<<<<<< find
{fit_points}

## Suspect
=======
{fit_points}

{OTHER_FITS}

## Suspect
>>>>>>> replace
<<<<<<< find
/// exact a point's directions are, how a shaft, a hole and a clip are read, what the entries of a hinge and a ball
/// hold, what a tube point is, how tires, wheels, glass and frames join by the points `fits` tells of, and what a
/// suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9, OUT-10, NAM-4, NAM-5, LKP-5, LKP-6,
/// FMT-2, FIL-6, TRL-2, RND-3a, GSS-1).
=======
/// exact a point's directions are, how a shaft, a hole and a clip are read, what the entries of a hinge and a ball
/// hold, what a tube point is, how tires, wheels, glass and frames join by the points `fits` tells of, how the other
/// made-to-fit points join, and what a suspect grid is, with the threshold this release used (PKG-2, OUT-8, OUT-9,
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a, GSS-1, GSS-5).
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the whole suite**

Run: `cargo test --locked --test credits`
Expected: PASS.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
git add src/package/credits.rs tests/credits.rs
git commit -m "docs(package): say how the other made-to-fit points join"
```
Expected: the format and the check report nothing to fix; the commit is made.

### Task 3: A build has the new text, and the same data as 2.0.4

**Implements:** GSS-8

**Check:** Build release 2.0.4 again from this branch, into a scratch folder, from the kept sources that `sources/pins.json` names, with release 2.0.3 as the one before. Nothing is published from it. Compare what is in its archive with the archive of the released 2.0.4: every file is the same but `README.md`. A throwaway script reads each part the readme names as an example out of the build's `connections/`, and each of these holds: `3700` has holes `R 4 4` 4 LDU above its studs' feet; `3062b` has a hole `R 6 20   R 4 8` with `caps` `none` and a hole `R 6 4`, stretched to 20 LDU, with `caps` `A`, on one line; `10048` has a hole `R 6 4` with `caps` `A`, whose far end is the mouth at the bottom of the hair; `2429` has a hole `R 4 4` with no `id` that is not in a stud; `60592` and `38320` have `gen` points of one `group`, opposite `gender` and different `bounding`; `4536`, `4532` and `2` have `gen` points of one `group`, and only the first two the same `bounding`. Then the owner opens the build's `README.md` as rendered Markdown and reads "Reading a connection point" and "Other made-to-fit points": the lists show as lists, and it is clear for each rule whether it is LDCad's, the designer's or this project's advice. A sentence that is wrong or unclear is a defect to fix before validation.

**Interfaces:**
- Consumes: the `build` command on the pinned sources; release 2.0.4's archive, and release 2.0.3's files.
- Produces: nothing; the owner's check.
