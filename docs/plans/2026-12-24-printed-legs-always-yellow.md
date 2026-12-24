# Draw the 52 printed minifig legs in the color they are placed in: implementation plan

<!-- LDraw's own words. -->
<!-- cspell:words minifig colour -->

**Goal:** The 52 printed legs `73200p…` draw as the plain legs in the color a design places them in, not always yellow.

**Architecture:** `select` in `src/tables/names.rs` finds a print's plain part by following its plain name through the renames table. It keeps the part, position and rotation it finds there and now leaves out the color. The lookup is written from those ends, so it follows with no change of its own.

**Spec:** docs/specs/2026-12-24-printed-legs-always-yellow-design.md

**Implements:** CLR-1 to CLR-6

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- Only the 52 entries `73200p…` change, each to `["p", "3815c01"]` (CLR-3). `73200` keeps color 14.
- The rule holds for every print, with no list of names (CLR-1).
- The lookup's format and what `changes.json` covers stay as they are.

## Decisions

Each is the session's call.

- **The color is dropped where the plain name is followed,** in `select`, and not in `Placed::of`, which the renames themselves use and which must keep it.
- **`Placed::then` keeps its code.** Only its comment changes, since both placements can no longer fix a color.
- **No new lookup test.** `tests/lookup.rs` already covers how an end is written with and without a color, and that code does not change. The live check reads the real entries.

## Review focus

- **The plain name's own entry losing its color.** The first test in Task 1 also checks the plain name.
- **The placement lost with the color.** Both tests use a rename that moves and turns its part.
- **A color fixed by a rename that leads to the print lost too.** The second test in Task 1 pins it.
- **The real library.** The tests use made-up files. Task 2 compares every name of the pinned library.

### Task 1: Leave the plain name's color out of a print's end

**Implements:** CLR-1, CLR-2, CLR-3, CLR-4, CLR-5

**Test:** `cargo test --locked --test names`

**Files:**
- Modify: `src/tables/names.rs`
- Test: `tests/names.rs`

**Interfaces:**
- Consumes: `Placed::of` and `Placed::at_origin` (`src/tables/names.rs`); `end_in`, `file` and `places` (`tests/names.rs`).
- Produces: no new item. A print's end has no color, unless a rename that leads to the print fixes one.

- [ ] **Step 1: Write the failing tests: a print takes no color from its plain name, and keeps the one a rename that leads to it fixes**

```rust edit path=tests/names.rs
<<<<<<< find
//! in its place as a rename or as the plain part of a print, placed and colored as its chain says, or
//! at no shape with a reason. TRN-1 and TRN-2: a print the list turns has its plain part placed turned.
=======
//! in its place as a rename or as the plain part of a print, placed and colored as its chain says, or
//! at no shape with a reason. TRN-1 and TRN-2: a print the list turns has its plain part placed turned.
//! CLR-1 and CLR-2: a print takes no color from its plain name, only from a rename that leads to it.
>>>>>>> replace
<<<<<<< find
            file("~Moved to loop1", "Part", &places(16, "0 0 0", UNTURNED, "loop1.dat")),
        ),
    ]
}
=======
            file("~Moved to loop1", "Part", &places(16, "0 0 0", UNTURNED, "loop1.dat")),
        ),
    ]
}

/// The plain legs; the yellow legs, which place them moved and turned; a print named after the yellow
/// legs; and that print in red.
fn legs() -> [(&'static str, String); 4] {
    [
        ("3815c01", file("~Minifig Hips and Legs (Obsolete)", "Shortcut", FACE)),
        (
            "73200",
            file(
                "~_Minifig Hips and Legs (Complete) Yellow (Obsolete)",
                "Shortcut Physical_Colour",
                &places(14, "10 -8 20", TURNED, "3815c01.dat"),
            ),
        ),
        (
            "73200p40",
            file(
                "~Minifig Hips and Legs with Pouch and Amulet Pattern (Obsolete)",
                "Shortcut",
                FACE,
            ),
        ),
        (
            "4000",
            file(
                "Minifig Hips and Legs with Pouch and Amulet Pattern Red",
                "Shortcut Physical_Colour",
                &places(4, "0 0 0", UNTURNED, "73200p40.dat"),
            ),
        ),
    ]
}
>>>>>>> replace
<<<<<<< find
#[test]
fn ends_at_failed_every_name_whose_part_has_no_shape() {
=======
#[test]
fn leaves_the_color_of_its_plain_name_out_of_a_print() {
    let at = |color| placed("3815c01", [10.0, -8.0, 20.0], QUARTER, color);
    assert_eq!(end_in(&legs(), "73200p40"), End::StandIn(at(None)));
    assert_eq!(end_in(&legs(), "73200"), End::Renamed(at(Some(14))));
}

#[test]
fn draws_a_print_in_the_color_of_the_rename_that_leads_to_it() {
    assert_eq!(
        end_in(&legs(), "4000"),
        End::StandIn(placed("3815c01", [10.0, -8.0, 20.0], QUARTER, Some(4)))
    );
}

#[test]
fn ends_at_failed_every_name_whose_part_has_no_shape() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --locked --test names
```

Expected: the two new tests fail, each with `color: Some(14)` where none or `Some(4)` is wanted; every other test passes.

- [ ] **Step 3: Drop the color, and correct the comments**

```rust edit path=src/tables/names.rs
<<<<<<< find
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2, TRN-1, TRN-2).
=======
//! its chain says, or at no shape with a reason (NAM-1 to NAM-3, KND-1, KND-4, PTP-1, PTP-2, TRN-1, TRN-2).
//! A print takes no color from its plain name, only from a rename that leads to the print (CLR-1, CLR-2).
>>>>>>> replace
<<<<<<< find
    /// `next`, as this placement places it: `next`'s part, moved and turned by both, in the color
    /// nearer the part when both fix one, as TBL-4 combines a chain of renames (NAM-2).
=======
    /// `next`, as this placement places it: `next`'s part, moved and turned by both, in the color one of
    /// them fixes, if any (NAM-2). Never do both: `next` is a print's plain part, with no color (CLR-1).
>>>>>>> replace
<<<<<<< find
    /// A stand-in of the kind "plain part of a print": drawn as the plain part, placed and colored as
    /// its chain says.
=======
    /// A stand-in of the kind "plain part of a print": drawn as the plain part, placed as its chain
    /// says, in the color of the rename that leads to the print, when one fixes it (CLR-1, CLR-2).
>>>>>>> replace
<<<<<<< find
            Some(rename) => Placed::of(rename),
            None => Placed::at_origin(plain),
=======
            // The color is the plain name's own, such as the yellow of 73200, and not the print's (CLR-1).
            Some(rename) => Placed {
                color: None,
                ..Placed::of(rename)
            },
            None => Placed::at_origin(plain),
>>>>>>> replace
```

- [ ] **Step 4: Run the tests, then commit**

```sh
cargo test --locked --test names
yak stack format
yak stack check
git add src/tables/names.rs tests/names.rs
git commit -m "fix(tables): draw a print in its placed color, not its plain name's"
```

Expected: all tests pass, no problem is reported, and one commit holds the two files.

### Task 2: Live check

**Implements:** CLR-6

**Check:** The `tables` command is run twice in a scratch folder, once by the converter as it is on `main` and once by this branch's, with nothing published. Both runs read the same inputs: the LDraw library and Rebrickable files that `sources/pins.json` names, one `shapes.json` that the `shapes` command wrote for the whole library, and the `renames.json` of release 2.0.4 as the previous one. Comparing the two `names.json` files shows a change for exactly 52 names, all `73200p…`, and in each only that `color` 14 is gone. `73200` still has color 14, and the 78 color files that lead to a print keep theirs. The owner needs to run nothing. Seeing red printed legs in the designer waits for the next release.
