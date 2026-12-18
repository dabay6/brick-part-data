# Say where a hinge or ball joint stops, and add the points that need it

<!-- cspell:words lightsaber genderofs Towballs -->

**Status:** draft.

**Work item:** `2026-12-17-connection-points-missing-for-joints`. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: OUT-4 (a part's points are no longer
only what the Shadow Library gives: PNT-2, JNT-3; and the converter now says which finger and ball
points pair, which OUT-4 left wholly to the reader: JNT-1, JNT-2), OUT-1c and PKG-4 (FIL-1a), PKG-2 (a new
file in the archive, FIL-1), LIC-2 and LIC-3 (its license, FIL-5), RUN-2 (what fails the build: PNT-4,
FIX-4, VER-1), RUN-3 (VER-3) and CHK-9 (VER-4). It relies on
OUT-9 there and on FMT-2 of `docs/specs/2026-12-17-names-that-reach-a-shape-design.md`, which let a
release add fields and files without a new format version. Where this spec and an earlier one disagree,
this one wins; every other requirement of both stands.

**Whose decisions these are:** the owner is the person who owns this repository and approves this
spec. A choice marked **session's call** was made by the assistant session that wrote this spec, not
by the owner, who can change it while reviewing.

## Intent

A brick designer that reads this project's releases (**the reader**) lets a person turn a hinge or a
ball joint. Nothing in a release says where the joint stops, so a hinge swings straight through the
part it is joined to. The owner met this in a throwaway designer and gave two examples:

- A hinge brick and its top (`3937` and `3938`). Folded down, the top should stop when it meets the
  hinge brick's body. The designer turned it on through.
- A plate with a ball (`14417`) in a plate with a socket (`14418`). The socket should let it swing up
  and down, and only a little from side to side.

In both, what stops the joint is its own two halves meeting. That is the same in every design, so it
belongs in the part data. A joint stopping against some other part nearby depends on the design, and is
the reader's overlap check to make.

The source of the connection points, the LDCad Shadow Library, has nowhere to record a stop. This
project has to work them out.

Some joints also lack the point to turn about. In release 2.0.0, 22 parts named for their fingers have
a connection file with no finger point, and 24 parts named for a ball or socket have one with no ball
point. `4275b` and `4276b`, two common hinge plates, are among them and cannot be joined at all. Why,
as measured on 2026-12-18:

- Eight lose the point in this converter. The Shadow Library gives the fingers on a shared file the part
  uses mirrored, and the converter drops a mirrored finger point.
- Seven are hinges the Shadow Library gives no finger point, and all 24 ball parts have none there.
- Six are lightsaber hilts, whose "fingers" are not a hinge. One, `19086`, is unclear.

**Terms used here:**

- **LDU** is LDraw's unit, 0.4 mm. A stud is 20 LDU from the next.
- A **connection point** is a place on a part where another part joins, with a position, an orientation
  (three directions, x, y and z) and values.
- A **finger point** is a connection point of type `fgr`: a row of interlocking hinge fingers along the
  point's y direction, which is the line the hinge turns about. `seq` gives the width of each stretch
  along the row. The stretches are by turns a finger and a gap, and `genderofs` says which the first is:
  `M` a finger, `F` a gap. The row is centered on the point unless `center` is `false`. `radius` is the
  size of the fingers' tips, and `group`, when given, a name that limits which points join.
- A **ball point** is a connection point of type `gen` whose `bounding` is `sph <radius>`: a ball
  (`gender` `M`) or its socket (`F`), centered on the point. `placement` `free` marks one that turns
  freely.
- A **joint** is a point of one part joined to a point of another: two finger points (a **hinge
  joint**) or two ball points (a **ball joint**). Its two parts are its **halves**.
- A **stop** is where turning a joint further would push its halves into each other.

## Goals, non-goals and anti-goals

**Goals:**

- A reader can look up any two parts that make a hinge or ball joint and learn how far it turns.
- `3937` and `3938` turn from 0 to 90 degrees, exactly.
- `4275b` and `4276b`, and the other parts listed here, have the points they join by.
- A stop is worked out from the parts' shapes by the build, so new parts get theirs without anyone
  writing them down.
- A reader can tell a joint found to turn freely from one whose stops are not known.

**Non-goals:**

- Click steps, rest angles and friction. The shapes do not show them. They are the queued item
  `2026-12-18-joint-click-steps-and-friction`.
- Parts with no connection file at all, such as tyres: `2026-12-18-parts-with-no-connection-file`.
- Things a reader still guesses, such as which made-to-fit names pair:
  `2026-12-18-connection-points-a-reader-guesses`.
- Turntables, clips, and pins or bars in holes get no stops. Session's call.
- Towballs that sit 1 to 3 LDU off-center in two published set models. The same ball and socket sit
  exactly centered elsewhere in the same models, so this is where the models put the parts, not the data.
- Angles checked against real parts. The owner had none to hand, so stops were judged on screen, and the
  release's readme says so (FIL-6).
- Changing the reader.

**Anti-goals,** failures even if it technically works:

- A joint that cannot move, or stops well short of where it really does, because of a wrong stop. A joint
  with no stop is better than one with a wrong one.
- A guessed stop published as if it had been worked out.
- A stop that shows one half visibly inside the other, but for the one case STP-5 accepts.
- A reader that must understand this project's shapes or the Shadow Library to use a stop.

## Requirements

### The missing points

- **PNT-1** A finger point that reaches a part through a mirrored reference, and gives no `mirror` value,
  is kept: its x direction is flipped back, as the converter already does for a `cyl` point
  (`through` in `src/connections/inherit.rs`). One whose `mirror` is `none` is still dropped, and a point
  that reaches a part through a scaled reference is treated as before. LDCad's documentation gives `none` as
  the default for fingers, so this departs from it on purpose: a mirrored row of fingers is
  still a row of fingers, with its line and its stretches unchanged.
- **PNT-1a** A finger point kept by PNT-1 is left out when the part already has a finger point within 2
  LDU of it whose y direction lies along the same line. Measured on 2.0.0: 31 parts have a mirrored
  finger point, and 5 of them (`15680`, `15875`, `2698c01`, `92250`, `92818`) already have one at that
  place.
- **PNT-2** Points the Shadow Library lacks are written by hand in a file committed to this repository,
  and added to the part's own when its connection points are gathered. Each entry names the part, gives
  one or more points as a connection file holds them, says in a line how the point was placed, and
  records the source files the part is made from, as the files in `references/` do (CHK-2a). Owner's
  decision to include all of these parts:
  - finger points: `44568`, `50337`, `51482`, `53923`, `65132`, `65133`, `95120`;
  - ball points: `100943`, `2578a`, `30395`, `32476`, `3779`, `41668`, `47297`, `47972`, `50922`,
    `51482`, `60176`, `61053`, `61054`, `62386`, `67695`, `67696`, `90605`, `90607`, `90608`, `90613`,
    `90615`, `90616`, `90634`, `93571`.
- **PNT-2a** When one of these parts proves, on looking at its shape, to have no joint of the kind it is
  listed for, it gets no entry, and the file says why. `19086` is looked at the same way and gets an
  entry only if its fingers are a hinge. Session's call.
- **PNT-3** A point added by hand uses the values its matching parts use (`group`, `seq`, `radius` and
  `genderofs` for fingers; `group`, `bounding`, `gender` and `placement` for a ball), so that it pairs by
  JNT-1 or JNT-2 with the parts it really joins. In the part's connection file it also has the field
  `added: true`, so a reader can tell it from the Shadow Library's.
- **PNT-4** When the Shadow Library itself comes to give a part a finger point, or a ball point, of its own, the part's entry for that kind is not
  applied, and the run report lists it as no longer needed. When a source file the entry records has
  changed, the entry is still applied, the run report lists it as stale, and the part joins the review
  sample (CHK-9). An entry that names a part the build does not convert fails the build when the library
  still has the files the entry records, unchanged, since the entry is then a mistake. When they have
  changed or gone, as when LDraw renames the part, the entry is left out and the run report lists it as lost,
  so a sources update is never stopped by it. Session's call.

### Which points make a joint

- **JNT-1** Two finger points make a hinge joint when they have the same `group` (or neither has one),
  the same `radius` (or neither has one), and either:
  1. the same `seq` and opposite `genderofs`; or
  2. one is a single finger (`seq` of one width, `genderofs` `M`) and the other's row has a gap whose
     width is within 0.5 LDU of it. Locking hinges are written this way. The single finger sits in the
     middle of that gap, and each such gap is a joint of its own.

  Measured on 2.0.0: about 2,700 pairs of parts, 1,300 of them locking hinges.
- **JNT-2** Two ball points make a ball joint when they have the same `group` (or neither has one) and
  the same `bounding`, opposite `gender`, and both have `placement` `free`. Measured on 2.0.0: about 2,160
  pairs of parts. Points not marked free are mostly fixed fittings, such as train magnets and horse
  bodies. Session's call.
- **JNT-3** Each ball point in JNT-2 gains a field `out`: the direction, in the part's coordinates, in
  which a ball's stem leaves it or a socket opens. The ball points' own orientation does not give this.
  The build works it out from the part's shape around the point. Where it finds no single direction (a ball
  in the middle of an axle), there is no `out`, and the point's joints are not worked out (STP-6). FIX-1 can
  give it by hand.
- **JNT-4** A point that already has its other half at the same place in the same part, as in an assembly
  that holds both halves of a joint, makes no joint with another part.

### Working out the stops

- **STP-1** The build works out the stops of every pair of points that makes a joint by JNT-1 or JNT-2,
  between parts that each have a shape. The two halves are put together at their points, one is turned,
  and the two are compared as solids. Owner's decision: stops are kept for each pair, not for each part.
- **STP-2** A solid is the part's shape filled in on a grid of cubes of 0.125 LDU, as the solid grid is
  (OUT-5), but finer. How deep a place is inside a solid is its distance to the part's surface. The halves
  **meet** when some place is deeper than the allowance in both at once. The allowance is 0.15 LDU for a
  hinge joint (owner's decision) and 0.25 LDU for a ball joint. The owner first chose 0.15 for both, and looked
  at the ball's stops on screen; a closer measurement then showed that the drawn ball rubs its socket
  at about 0.15, so it sticks or turns by chance there. From 0.2 up it turns, and its stops hardly change.
  The build may use coarser solids or fewer steps to find where a stop is near, as long as each published
  stop is the one this rule gives.
- **STP-3** For a hinge joint, the two points' positions are put together with their y directions along
  the same line, and the **angle** is the turn about that line from the first half's x direction to the second's, by the
  right-hand rule about the first half's y direction, from 0 up to 360 degrees. The entry lists every
  **free range** of angles in which the halves do not meet, to the nearest whole degree. A range may run
  past 360 (as 288 to 432), so each is one unbroken stretch. Listing every range needs no starting angle:
  some pairs, such as `4275b` and `4276b`, lie on top of each other at 0.
- **STP-3a** Two rows of fingers may go together with their y directions the same way or opposite ways.
  Both are worked out when the row reads the same from either end, and listed apart. When it does not,
  only the way in which fingers meet gaps is.
- **STP-4** An end of a free range within 3 degrees of 0, 90, 180, 270 or 360 degrees is set to exactly
  that angle. Owner's decision. Then a range narrower than 5 degrees is dropped, since it is a chance gap
  between drawn shapes (session's call).
- **STP-5** For a ball joint, the halves start in line: the ball's `out` and the socket's `out` point the
  same way. The entry gives how far the ball can tilt from there before the halves meet, to the nearest
  whole degree, in 16 directions spaced evenly about the socket's `out`, so a reader can draw the limit as
  a closed curve and take values between by straight interpolation. A ball may also turn about its own stem,
  and where its part then lies can change the stop. The tilt is worked out at two such turns a quarter
  apart, and the larger is kept: at the other turn the halves may then show slightly inside each other, which
  is chosen over holding back a ball that could go on. For `14417` in `14418` the two differ by 4 degrees at
  most, and VER-3 lists the joints where they differ by more than 10, for a correction (FIX-1) or a second
  look. Turning about the stem has no stop. Session's call on the form.
- **STP-5a** Directions about the socket's `out` are measured from a reference direction the entry gives, so
  a reader needs no rule of its own to place them.
- **STP-6** A joint is **not worked out**, with a reason from a fixed list, when:
  - a ball point has no `out` (`no-direction`);
  - a half has no solid to trust (`no-solid`): its solid grid is missing or suspect (OUT-5a, OUT-8), or its
    solid in STP-2 fills less than half the space its solid grid does. A drawn shape with a gap fills in
    hollow, and a hollow half would meet nothing and seem to turn freely;
  - the halves meet at every angle, no free range is left after STP-4, or a ball meets its socket before it
    tilts 5 degrees in any direction (`blocked`);
  - its solid in STP-2 would be too big to fill in, or the owner left its kind out to save time (VER-6)
    (`skipped`).

  Such a pair is listed with its reason and no stops. A reader treats it as free.

### What a release holds

- **FIL-1** The archive gains one file, `joints/joints.json`, with the format version, the release
  version and every joint, keyed by the two parts' names. An entry names the two points by their place in
  each part's connection file, from 0, and holds free ranges (STP-3), tilts (STP-5), or the reason there
  are none (STP-6). A pair of points that makes no joint is not listed. The halves are ordered the same
  way in every entry: the finger-first or ball half first, and in a JNT-1 item 2 joint the single finger
  first. Session's call.
- **FIL-1a** A later build reads this file from the release before (VER-3), so its names and their meaning
  are kept as OUT-1c keeps the index's. The change list counts the joints added, removed and changed. A joint
  is the same one in both releases when its parts' names are, and its points' positions are within 1 LDU; the
  points' places in their lists, which can move, are not compared.
- **FIL-2** A hinge joint with no stop has the one range 0 to 360, so "turns freely" and "not worked
  out" look different.
- **FIL-3** Parts are named as `index.json` names them. A design's own name for a part is looked up in
  `lookup.json` first, so a print has the stops of its plain part and an old name those of the part it
  leads to.
- **FIL-4** This is no format change (FMT-2, OUT-9): the next release after the points land, and the next
  after the stops do, are PATCH releases of format 2, or MINOR when the sources changed too (PKG-3).
- **FIL-5** `joints/` is under CC BY-SA 4.0, since a joint is made from the Shadow Library's points, and
  the credits and the readme say so. The hand-written files in this repository (PNT-2, FIX-1) are offered
  under the same license. Session's call.
- **FIL-6** The release's readme says: what a joint entry holds and how to apply it; which finger and ball points pair (JNT-1, JNT-2),
  and that the reader still pairs every other kind itself; that a pair not
  listed, or not worked out, has no known stop and turns freely; that a joint a design places outside
  every free range is not to be moved or refused, only left without a stop; that stops cover the joint's
  own two halves and nothing else nearby; that they come from drawn shapes, not from real parts; that a
  release has no friction or click steps; and what `added` and `out` mean.

### Corrections by hand

- **FIX-1** A file committed to this repository corrects what the build works out: for a pair of points,
  its free ranges or tilts, or that it has none to give; for a ball point, its `out`. Each entry has a
  reason, and names a point by its part, type and position, not by its place in a list, which can move.
  Owner's decision that there is such a table. It starts empty, or with only what the first build shows
  it needs.
- **FIX-2** A correction replaces the worked-out value, and the joint's entry says it was set by hand.
- **FIX-3** Corrections follow the one upkeep rule PNT-4 has: each records the source files of its parts, and
  one whose files have changed still applies and is listed as stale.
- **FIX-4** A correction that names a part or a point the build does not have is treated as PNT-4 treats such
  an entry: a mistake fails the build, and one lost to changed source files is left out and listed.

### Checks

- **VER-1** The build fails when one of these is wrong: `3938` on `3937` has the free range 0 to 90
  degrees, exactly; `4275b` with `4276b` turns 108 degrees each way from lying flat, give or take 2;
  `14417` in `14418` tilts 99 degrees up and down and 38 from side to side, give or take 3. The
  first is the owner's. The others are the trial's figures, which the owner looked at on screen and called
  close enough.
- **VER-2** Tests hold: a mirrored finger point kept, one with `mirror` `none` dropped, and one that
  repeats a point left out; each rule of JNT-1 and JNT-2, with a pair that must not match; a
  range across 360; an end rounded to a right angle, and one 4 degrees away that is not; a correction
  replacing a value; and an entry of PNT-2 giving way to the Shadow Library.
- **VER-3** The run report gives: how many joints of each kind have stops, turn freely, or are not worked
  out, by reason; the stale, lost and unneeded entries of PNT-4, FIX-3 and FIX-4; the ball
  joints whose two tilts differ by more than 10 degrees in some direction (STP-5); the size of `joints.json` as it
  is and with gzip; the time this step took; and the joints whose stops changed by more than 5 degrees
  since the release before.
- **VER-4** The review page's sample (CHK-9) takes every part given a point by hand in this work the first
  time, and up to 20 joints picked at random with the version as the seed, each drawn at its stops. The
  three pairs of VER-1 are always drawn.
- **VER-5** The files are the same on every build from the same sources (REP-1).
- **VER-6** Working out the stops takes at most 60 minutes on GitHub's standard runner (4 threads), which
  leaves the build well inside its 180-minute limit, and stays within its memory. Release 2.0.0's whole build
  took 3 minutes there. A trial at the full detail of STP-2, trying every degree for hinges and every second
  degree for balls, took about 1 second of one thread for a hinge pair, 6 for a ball pair and 2 to fill in
  a part, on a laptop. It tested only each solid's outermost places deeper than the allowance, and
  stopped at the first that met. For every pair that is about 5 hours of one thread, or 75 minutes on four,
  before any searching for an end in fewer steps. The builder measures the step on the runner before
  building what depends on it. If it cannot fit, the owner decides which joints to leave out;
  accuracy is not traded for it.

## Alternatives considered

- **Each part states the angles its body blocks, and the reader combines two halves.** Agreed first, then
  replaced by the owner: where two halves meet also depends on how far each reaches from the line and
  where along it, so combining angles gives stops where the halves never touch.
- **Each part gives an outline of its reach around the joint.** It would work for any two parts, with no list of
  pairs. Rejected: every reader would have to work out the meeting itself, and a ball's outline is harder
  still.
- **Stops written by hand only.** Exact where someone has the parts, but about 4,900 pairs need one, and
  each library update adds more. The owner chose the build, with a table for corrections.
- **The reader compares the solid grids while turning.** The grids of a release are 1 LDU cubes, made to
  be compared at quarter turns. They are too coarse to place a stop, and every reader would do the work again.
- **The reader pairs the points itself,** as OUT-4 had it and as the converter spec's alternatives argue
  against a second copy of its matching. Stops for a pair cannot be worked out without knowing the pairs, so
  the converter decides them for these two kinds only, and the readme states the rules (FIL-6).
- **An allowance of 0.3, 0.5 or 1.0 LDU for hinges.** Compared on a throwaway page. At 1.0 the hinge brick's top
  goes to 104 degrees and visibly into the base; at 0.3 it turns from -4 to 93. Measured figures, before
  rounding. The ball's at 0.15 came out by chance (STP-2); measured again it stuck at 14 degrees, and at 0.25
  it gives 99 and 38:

  | Allowance (LDU) | `3938` on `3937` | `4275b` with `4276b` | `14417` in `14418`, up and down | side to side |
  |---|---|---|---|---|
  | 0.1 | -1 to 91 | 103 each way | 5 each way | 5 each way |
  | 0.15 (chosen for hinges) | -2 to 92 | 108 each way | 97 each way | 38 each way |
  | 0.3 | -4 to 93 | 113 each way | 99 each way | 39 each way |
- **No rounding to right angles.** Rejected by the owner, who wants the hinge brick to stop at exactly 0 and 90.
- **Stops inside each part's connection file.** Rejected: a stop belongs to two parts, so it would be
  written twice or looked for in two places.

## Risks

- **A wrong stop is published and nobody sees it.** LDraw shapes are drawings, and real parts bend. VER-1
  holds three known pairs, VER-4 draws a sample each release, VER-3 lists what changed, and FIX-1
  mends a pair. The readme says the stops come from drawn shapes.
- **The allowances suit three pairs and not others.** A pair whose drawn halves overlap by more than that
  everywhere comes out as `blocked`, which a reader treats as free, so the failure is a missing stop and
  not a stuck joint. VER-3 counts them. A large share is a finding for the owner before the release.
- **Rounding hides a real stop at 92 degrees.** The error is at most 3 degrees, and FIX-1 can set the
  true one.
- **PNT-1 departs from LDCad's documented default, and was not tried in LDCad itself.** The change adds
  points to 26 parts. They are listed in the change list as changed connection points, and CHK-4 reports
  any that do not lie on their part.
- **A point placed by hand is wrong.** Each is on the review page the first time (VER-4), and CHK-4 covers it
  as any other.
- **The list of pairs grows faster than the parts do,** since it multiplies. With made-up
  entries for today's pairs the file is about 420 KB, 105 KB with gzip. VER-3 gives its size and the
  step's time, and VER-6 sets the limit.
- **Pairs no one would build** are worked out too, such as a hat meant for one figure on another's head.
  They cost time and space but mislead no one.
- **Hand-written files are read as trusted input.** They are committed and reviewed as code is, and an entry
  that names nothing fails the build.

## Left to the builder

- **Three plans, in this order** (session's call), each stacked on the one before and able to be released
  without the next: the missing points (PNT-1 to PNT-4); hinge joints, with the file, the corrections and the
  checks; then ball joints (JNT-2, JNT-3, STP-5). Each brings the parts of VER-1 to VER-4 that cover it.
- The names and layout of the two hand-written files, and the key names inside `joints.json`.
- How `out` is worked out (JNT-3), as long as `14417` and `14418` come out right and a ball with two
  stems gets none.
- How to make STP-1 fast enough: coarser solids first, only the parts of a shape within the other's reach,
  searching for an end instead of trying every angle, or working out once the joints whose shapes are the
  same.
- Which command works out the stops and where its code lives, following the commands the converter has.
- How the review page draws a joint at its stops.
