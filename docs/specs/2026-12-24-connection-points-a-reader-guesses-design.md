# Say in the readme what a reader still guesses about connection points

<!-- cspell:ignore tyres connhol -->

**Status:** draft.

**Work item:** `2026-12-18-connection-points-a-reader-guesses`. No issue. It also covers what is left of the queued
item `2026-12-21-sockets-closed-at-the-near-end` (GSS-3).

**Amends:** `docs/specs/2026-12-22-tyres-on-wheels-and-glass-in-frames-design.md`, REL-2: its sentence that how to
join the other `gen` points "is still not said". The rest of REL-2 stands.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. A choice
marked **session's call** was made by the assistant session that wrote it, and the owner can change it.

## Intent

A **release** of this project is data about brick parts. A **reader** is a program that uses it, such as a brick
designer. For each part that has any, a release has a file, `connections/<part>.json`, of **connection points**:
places where another part joins. Most are converted from the LDCad Shadow Library, a companion to the LDraw part
library made for the program LDCad. The converter keeps that library's words, and the release's readme does not
explain all of them. The designer that reads the releases worked the rest out for itself. The next reader would
have to do so again.

On 2026-12-24 the designer's side checked the list this item was queued with. It needs no change to the data. What
is left is four things the readme does not say, and the owner decided that this item only adds them to the readme:

1. when a joined pair can slide (`slide`: GSS-2);
2. which end of a hole is open (`caps`: GSS-3, with GSS-1);
3. how a stud's hollow is written (GSS-4);
4. how the made-to-fit points join that it does not cover yet (GSS-5).

The readme is text in `src/package/credits.rs`: a constant for each of its parts, put together by `readme`.
`tests/credits.rs` checks its sentences.

**Terms used here:**

- **LDU** is LDraw's unit, 0.4 mm. A stud is 6 LDU in radius and 4 high. A bar, such as the handle of a figure's
  tool, is 4 in radius.
- A connection point has a `type`, a `position`, an `orientation` (the point's own x, y and z directions) and
  `values`, a map of words. A direction such as -y below is the point's own, not the part's.
- `cyl` is the type of a **shaft** (`gender` `M`: a stud, a pin, an axle, a bar) or a **hole** (`gender` `F`). `secs`
  lists its sections in order, each a shape, a radius and a length: `R 6 4` is round, 6 in radius and 4 long. `clp`
  is a clip, which holds a shaft.
- `gen` is a **made-to-fit** point, for shapes that go only with a few others. `bounding` is its shape and size, such
  as `sph 8`, a ball of radius 8. `box`, `cube` and `cyl` are the other shapes in use. `group` is a name shared by
  points that fit. The readme already explains two kinds: balls that turn freely, whose `placement` is `free`
  ("Balls and how far they tilt"), and **fit points**, for tires, wheels, window glass and frames ("Tires on wheels
  and glass in frames").
- **LDCad's page** is LDCad's own description of these words, https://www.melkert.net/LDCad/tech/meta, as read on
  2026-12-24.

**Measured** on release 2.0.4:

| What | Count |
|---|---|
| `slide` is `true` | 7,728 of 54,908 holes and 1,735 of 117,966 shafts |
| `slide` is `false` | 16 of 475 clips, and no hole or shaft |
| `caps` of a hole | `one` 43,978, `none` 8,392, `A` 2,521 (on 547 parts), `B` 13, `two` 4 |
| `caps` and `gender` of a `cyl` point | always given |
| `center` of a `cyl` point | `true` on 6,760, left out on the rest |
| A hole `R 4 4` whose `id` is `studO` | 8,838, each at the top of a stud |
| A hole `R 4 4` with no `id` | 68, of which 28 are nowhere near a stud |
| Groups of `gen` points | 118, of which 7 have points of one `gender` only |
| `gen` points with no `group` that are no ball | 21, on 17 parts |

## Goals, non-goals and anti-goals

**Goals:**

- Someone writing a reader learns the four things from the readme, without LDCad or the designer's code.
- They can tell which rules are LDCad's and which are only what a working designer does.

**Non-goals:**

- Changing, adding or removing a connection point. Owner's decision.
- A release of its own. The text ships with the next release. Owner's decision.
- Saying which shafts fit which holes and clips: how wide, how deep, how far askew. The readme says that it leaves
  this out, and where LDCad's page is (GSS-6). Session's call: the four things are what the designer's side asked
  for, and those rules are a reader's own choice.

**Anti-goals,** failures even if it technically works:

- A rule of the designer's stated as if it were LDCad's or a fact about bricks.
- A sentence elsewhere in the readme that contradicts the new text.

## Requirements

GSS-1 to GSS-6 say what the readme says. The words are the builder's. What they say the designer does was read on
2026-12-24 from its specs and its code. The item's brainstorm record names the commit.

### How a `cyl` or a `clp` point is read

These go in the readme's part "Reading a connection point".

- **GSS-1** A `cyl` point has a line. It runs toward -y, through the sections in the order of `secs`. It starts at
  `position`, or has its middle there when `center` is `true`. A `center` that is left out is `false`. That the
  sections run toward -y is on LDCad's page; where the line starts was read off the data. Session's call to add this:
  GSS-3 makes no sense without it. A `clp` point has such a line too, `center` included, with one section, whose size
  is in `radius` and `length`. What the readme says of lengths in `secs` when y is not one unit long holds for its
  `length` too, though no clip in 2.0.4 is stretched. The middle line of a shaft it holds lies along it.
- **GSS-2** `slide` `true` marks a point smooth enough for a part to slide along its line, as LDCad's page says. It is
  often on the hole and not on what goes in it, so the designer lets a joined pair slide when either of the two says
  `true`. Left out, it is `false`, as LDCad's page says, except on a clip: the designer takes a clip to slide unless
  it says `false`, since a bar can be held anywhere along its length. LDCad's page has `false` as the default for
  clips too, and the readme says that this differs. A bar whose `slide` is `true` slides even in a clip that says
  `false`.
- **GSS-2a** Some `cyl` and `clp` points have a `group`, 527 on 247 parts in 2.0.4, such as `horseHead`. A shaft joins
  a hole or a clip only when both have the same `group`, or neither has one. LDCad's page says that a `group` limits
  matches to the same `group`; that one with and one without do not join is how the designer reads it. Session's call
  to add this: a reader without it joins what should not be.
- **GSS-3** `caps` says which ends of the line are closed. End A is where the line starts, end B the far one.
  - `none`: both are open. `two`: both are closed. `A` or `B`: that one is closed.
  - `one`: B is closed on a hole, and A on a shaft.

  This is LDCad's page's. What follows from it is not, and was read off the data. A stud's line runs from its foot
  to its tip. In most holes for a stud end A is the mouth, so a stud in one has its foot at the hole's end A and its
  line runs the same way as the hole's. In a hole with `A` the mouth is end B: the stud's foot is there, and the two
  lines run opposite ways. The bore inside many hats, hair pieces and helmets is written so, as in hair piece
  `10048`. A hole open at both ends is entered from either, so a shaft's line may run either way. A shaft's `caps`
  can be ignored: the designer does.
- **GSS-3a** One bore can be listed as more than one hole, and their `caps` can differ. `3062b` has the hole `R 6 20
  R 4 8`, open at both ends, and on the same line a hole `R 6 4`, stretched to 20 LDU, with `caps` `A`. In 2.0.4, 442
  pairs of holes, on 174 parts, share a mouth. The designer takes two mouths at one place that face the same way as
  one, for one stud, and lets a shaft in when any of the holes does. Session's call to add this: whoever follows
  GSS-3 meets it at once.
- **GSS-4** A stud's hollow takes a bar. It is written in one of two ways, read off the data, and the designer takes
  both as a hole like any other:
  - as a hole of its own, `R 4 4`, that starts at the top of the stud and runs down into it, as on Technic brick
    `3700`; or
  - as the narrow last section of a hole open at both ends that comes up through the part, `R 4 8` after `R 6 20` on
    round brick `3062b`. A bar enters it from the top, at the hole's end B.

  A reader needs no way to tell a stud's hollow from another hole of radius 4, such as the one for the pivot of hinge
  base `2429`. `id` does not tell it: `studO` is on most hollows, and also on the studs round them. An `id` is a name
  by which the library's files drop a point they would otherwise inherit, as LDCad's page says, and joining does not
  need it. The designer uses a few to choose what it offers while a part is being placed. A stud also fits a Technic
  pin or axle hole, for example, and it does not offer those as places for a stud: it knows them by the `id`s
  `connhole`, `connhol3`, `axleHole` and `axleHole3`.

### How made-to-fit points join

- **GSS-5** The readme gets a part of its own after "Tires on wheels and glass in frames", on the `gen` points that
  are neither balls with `placement` `free` nor fit points. It says that of all this LDCad's page has only that such
  points match by `group` alone, with `bounding` used to choose between pairs that are close together, and that the
  rest is what the designer does, but for two pieces of advice that are this project's own, marked below:
  - Two such points join when one's `gender` is `M` and the other's `F`, and they have the same `group`, or neither
    has one. One with a `group` and one without never join.
  - A ball (`sph`) joins only a ball's socket, also `sph`, and the two have the same `bounding`. Their positions are
    at one place, and they may point any way. This holds too when just one of the two is `free`.
  - Points of other shapes that have a `group` join whatever their `bounding`, since parts that fit can differ in it,
    as window `60592` and the lattice pane `38320` do, by half an LDU. Without a `group`, they need the same
    `bounding`.
  - Points of other shapes have their positions at one place and their y directions the same way. Their x directions
    are the same way too, or opposite. When either `bounding` starts with `cyl`, any turn about y will do.
  - A point takes one partner at a time. `filled`, which marks a point that has its partner already, is set only on
    fit points, so an assembly may list others that are taken. This project's advice: look for a
    partner in the same part that is in place already, and take both as used.
  - So the rule can let two through that do not fit: drawer `4536` and the bigger cabinet `2` have the same `group`,
    `drawer`, but `4536` goes in cupboards such as `4532`. This project's advice: with a choice of partners, take one
    with the same `bounding` first. A reader keeps no `group` names of its own, as with fit points.
  - A few groups have points of one `gender` only, and those join nothing.
- **GSS-5a** The sentence "How to join any other `gen` point that is no ball is not said here" goes. The sentence in
  "Balls and how far they tilt" that a reader pairs balls that are not `free` itself stays, and gets a pointer to the
  new part.

### What the readme leaves out

- **GSS-6** "Reading a connection point" says that the readme does not say which shafts fit which holes and clips, and
  gives the address of LDCad's page. It also says what two words that some points hold are worth to a reader. `mirror`
  matters only to the converter. `match`, on `gen` points, is `group` or `size`, and seems to say whether sizes are
  compared. LDCad's page does not have it, and it is missing from many points, some of which fit a partner of another
  size (the tires and wheels of `group` `rim42_31`), so the designer does not read it and GSS-5 does not use it.

### Checks

- **GSS-7** `tests/credits.rs` checks at least a sentence for each of GSS-1, GSS-2, GSS-2a, GSS-3, GSS-3a, GSS-4 and
  GSS-6 and for each point of GSS-5, those that say whose rule it is among them, that the sentence GSS-5a drops is
  gone, and that the new part stands where GSS-5 puts it.
- **GSS-8** The builder checks the parts named as examples against release 2.0.4, or a later one if there is one, from
  this repository's releases on GitHub, and puts what they found in the evidence file of the live check
  (`.claude/rules/yak/live-check.md`). No test does it, since tests run without a release. In `connections/`, each of
  these must hold:
  - `3700` has holes `R 4 4` 4 LDU above its studs' feet, and `3062b` the two holes of GSS-3a;
  - `10048` has a hole `R 6 4` with `caps` `A`, whose far end is the mouth at the bottom of the hair;
  - `2429` has a hole `R 4 4` with no `id` that is not in a stud;
  - `60592` and `38320` have `gen` points of one `group`, opposite `gender` and different `bounding`;
  - `4536`, `4532` and `2` have `gen` points of one `group`, and only the first two the same `bounding`.

## Alternatives considered

- **Change the data:** turn the holes with `caps` `A` round, write every hollow one way, or give both sides of a pair
  their `slide`. Rejected, owner's decision: the designer reads the data right as it is, and a changed point would be
  a change for every reader.
- **Only link LDCad's page.** Rejected: it does not have the designer's rules, and does not say where a line starts.
- **A list of every `group` and what it is for.** Rejected: 118 names that would need checking at each update of the
  library, and a reader needs only to compare them.
- **Always compare `bounding` in a `group`.** Rejected: it would part window `60592` from its lattice pane, and the
  designer does not do it. What it would mend is rare. In 2.0.4, four groups that GSS-5 covers, balls aside, hold more
  than one `bounding`: `win-1-2-2`, the window's; `drawer`, whose two sizes do not fit; `glWnd_1x4x6`, whose 6 wide
  door frame `42205` may not fit its 4 wide glass; and `bumper`, not looked into. The advice in GSS-5 to take the same
  `bounding` first serves the last three.

## Risks

- **The text goes out of date** when the Shadow Library changes. The rules name few parts and groups, and the counts
  stay in this spec.
- **A rule turns out wrong for some part.** Those that are the designer's are marked so, and a reader can choose
  another. The designer joins real set models by them.
- **The designer changes a rule later.** The readme gives its rules as advice, as they were on 2026-12-24 with release
  2.0.4, and a reader that follows them still works. The readme need not follow the designer.
- **LDCad's page moves.** The readme repeats what a reader needs from it, so only the link is lost.

## Left to the builder

- The words, the new part's title, and whether it is a constant of its own.
- Whether the line of a `cyl` point is said before or after the paragraph on lengths in "Reading a connection point".
