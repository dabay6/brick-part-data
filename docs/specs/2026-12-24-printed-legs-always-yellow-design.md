# Draw the 52 printed minifig legs in the color they are placed in

<!-- cspell:words minifig -->

**Status:** draft.

**Work item:** 2026-12-19-printed-legs-always-yellow. No issue.

**Amends:** `docs/specs/2026-12-17-names-that-reach-a-shape-design.md` ("the names spec"): NAM-2, which says that a print whose plain
name is itself a rename ends at a stand-in carrying that rename's color. It now carries the rename's position and
rotation only (CLR-1). LKP-2, which adds a color to a stand-in's entry when its chain has one, is read the same way:
the color of a print's plain name does not count. Every other requirement there stands, and requirement numbers not
defined here are that spec's.

A choice marked **session's call** was made by the assistant session that wrote this spec, not by the owner, who can
change it while reviewing. The owner had not met this fault, asked that the work go by the work item's notes, and
confirmed the fix and what it leaves out as described here.

## Intent

This repository converts the LDraw brick library into a package of part data that a program opening a brick design
draws from. The package's `lookup.json` says, for every name a design can use, which part to draw, and may add how
the part is placed and one color it is fixed in. With no color there, the part takes the color the design gives it.

A few words are used below as the names spec uses them:

- A **print** is a part with decoration, such as `73200p40`. It is drawn as its **plain part**, blank, on purpose: a
  **stand-in**, whose entry starts with `"p"`.
- A print's **plain name** is its name without the print code, here `73200`. The plain part is found by following
  that name.
- A **rename** is a name that only leads to another part, with a position, a rotation and maybe a color. One sort is
  LDraw's `Physical_Colour` file, which stands for a part in one fixed color.

In release 2.0.4, and since 2.0.0, all 52 names `73200p…`, printed hips and legs of a minifig (LEGO's toy figure),
have this entry:

```json
["p", "3815c01", [0,0,0, 1,0,0, 0,1,0, 0,0,1], 14]
```

`3815c01` is the plain legs, and 14 is yellow. So a design's red printed legs come out yellow.

The yellow is not the prints' own. Their plain name, `73200`, is a `Physical_Colour` file that means "the yellow
legs": it places `3815c01` in color 14. That is right for `73200`. But the converter gives a print everything the
rename of its plain name holds, the color included (`select` in `src/tables/names.rs`). The prints' own files are
ordinary files that say nothing of yellow. In the pinned LDraw library, these 52 are the only prints whose plain name is
fixed in a color.

It was found while a program that reads the package was moved to 2.0.0. The counts in this spec were measured on
2026-12-24, from the `lookup.json` of release 2.0.4 and the LDraw library that `sources/pins.json` pins: each name with a
`"p"` entry and a color was sorted by the type its own file states, and the pieces of the 52 were read from their files.

## Goals, non-goals and anti-goals

**Goals:**

- The 52 printed legs draw as the plain legs in the color the design places them in.

**Non-goals:**

- Showing the color of a single piece. Each of the 52 is made of three pieces: the hips and two legs. In 37 of them
  all three take the placed color. In 14 the hips have a fixed color of their own (never yellow), and in `73200pba`
  one leg is black. The plain legs are one part and an entry holds one color, so all of it takes the placed color.
  Showing more would need new shapes or a new lookup format. Session's call, confirmed by the owner.
- Showing the decoration. A print is drawn blank on purpose.
- Changing the format of the lookup, or what the release's change list covers. `changes.json` does not list changed
  lookup entries today, and will not list these. Session's call.

**Anti-goals,** failures even if it technically works:

- Any other name's entry changing.
- `73200` itself losing its yellow.

## Requirements

- **CLR-1** When a print's plain name is a rename, the print's stand-in takes the rename's part, position and
  rotation, and not its color. This holds for every print, not for a list of names. Session's call.
- **CLR-2** A color still applies when it is fixed by a rename that leads to the print. In 2.0.4, 78 such names have
  a `"p"` entry with a color: each is itself a `Physical_Colour` file that leads to a print, and its entry stays as it
  is.
- **CLR-3** In `lookup.json`, the entry of each of the 52 becomes `["p", "3815c01"]`. The twelve placement numbers go too, since LKP-2
  writes a placement that moves nothing only when a color follows it.
- **CLR-4** Tests on small made-up libraries, as `tests/names.rs` has them, show that:
  - a print whose plain name is a `Physical_Colour` file that also moves and turns its part ends at that part, moved
    and turned, with no color, while the plain name itself keeps its color;
  - a `Physical_Colour` file that leads to such a print ends at the plain part in its own color, not the plain name's.
- **CLR-5** Comments that say a print is colored as its whole chain says are corrected, in `src/tables/names.rs` (the
  file's opening comment, `End::StandIn`'s and `Placed::then`'s, whose case of both placements fixing a color can no
  longer happen) and in the opening comment of `tests/names.rs`.
- **CLR-6** Before the work is handed over, the `tables` command (see `README.md`) is run by the converter as it was
  and as changed, on the same inputs: the LDraw library and Rebrickable files that `sources/pins.json` names; one
  `shapes.json`, which the `shapes` command writes for the whole library; and, as `--previous`, the `renames.json` in
  the archive of release 2.0.4, as a release build has it. The two `names.json` files, from which `lookup.json` is
  written, differ in the 52 names `73200p…` and nothing else, and there only in the color, which is gone.
  (`names.json` always writes the placement, so it stays there.)

## Alternatives considered

- **Leave it.** LDraw marks all 52 "(Obsolete)", so they may be rare in designs; nobody has measured it. But the color
  is plainly wrong, and the fix is small.
- **Keep the color only when the print's own file is a `Physical_Colour` file,** as the work item's note suggests. It
  gives the same result: the converter never classes such a file as a print (KND-2), so for a print the answer is
  always no, and the test would be code that never runs.
- **List the 52 names as exceptions.** It leaves the wrong rule in place for the next such print.
- **Work out a print's color from its own pieces.** Useful only if an entry could color single pieces, which it can't.

## Risks

- **Existing designs change.** Printed legs that came out yellow take their placed color. That is the purpose. It
  reaches designs with the next release, since a published one is never edited. A program that reads the package needs
  no change: `["p", part]` is the commonest form of stand-in entry.
- **A later LDraw print whose plain name is fixed in a color, and which really is that color throughout.** It would
  take the placed color, as any print does whose file fixes its own colors. None exists in the pinned library.
  Accepted.

## Left to the builder

- Where in `src/tables/names.rs` the color is dropped.
- The part names and numbers the tests use.
