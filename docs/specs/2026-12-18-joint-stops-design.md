# Say where a hinge or ball joint stops, and add the points that need it

<!-- cspell:words lightsaber genderofs towballs -->

**Status:** draft.

**Work item:** `2026-12-17-connection-points-missing-for-joints`. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: OUT-4 (a part's points are no longer
only what the Shadow Library gives: PNT-2, JNT-3; and the converter now says which finger and ball
points pair, which OUT-4 left wholly to the reader: JNT-1, JNT-2), OUT-1c and PKG-4 (FIL-1a), PKG-2 (a new
file in the archive, FIL-1), LIC-2 and LIC-3 (its license, FIL-5), RUN-2 (what fails the build: PNT-4,
FIX-4, VER-1), RUN-3 (VER-3) and CHK-9 (VER-4). It relies on
OUT-9 there and on FMT-2 of `docs/specs/2026-12-17-names-that-reach-a-shape-design.md`, which let a
release add fields and files without a new format version. Where this spec and an earlier one disagree,
this one wins; every other requirement of both stands. Requirement numbers not defined here are the
converter spec's (CHK, CNV, LIC, OUT, PKG, REP, RUN, SRC, TBL) or the names spec's (FMT, LKP).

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
  `M` a finger, `F` a gap. The stretches run in the order `seq` gives them toward -y, as LDCad says of a
  `cyl` point's `secs`. The row is centered on the point unless `center` is `false`; then it starts at the
  point and runs toward -y. LDCad's documentation does not say this of fingers; it was read off the shapes of
  `4715` and `30263`, the only parts in 2.0.0 whose `seq` reads differently from its two ends. Two of
  `30263`'s four points, at x 29 and 51, have their widths written backwards in the library. `radius` is the
  size of the fingers' tips, and `group`, when given, a name that limits which points join.
- A **ball point** is a connection point of type `gen` whose `bounding` is `sph <radius>`: a ball
  (`gender` `M`) or its socket (`F`), centered on the point. `placement` `free` marks one that turns
  freely.
- A **joint** is a point of one part joined to a point of another: two finger points (a **hinge
  joint**) or two ball points (a **ball joint**). Its two parts are its **halves**.
- **The trial** is throwaway code, outside this repository, that worked out the stops of the owner's two
  examples and of `4275b` with `4276b`, and a page to turn them on. Its figures are given below.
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
- Parts with no connection file at all, such as tires: `2026-12-18-parts-with-no-connection-file`.
- Things a reader still guesses, such as which of the other `gen` points pair by their `group` names:
  `2026-12-18-connection-points-a-reader-guesses`.
- Turntables, clips, and pins or bars in holes get no stops. Session's call.
- Balls for sockets (towballs) that sit 1 to 3 LDU off-center in two published set models. The same ball and socket sit
  exactly centered elsewhere in the same models, so this is where the models put the parts, not the data.
- Angles checked against real parts. The owner had none to hand, so stops were judged on screen, and the
  release's readme says so (FIL-6).
- Changing the reader.

**Anti-goals,** failures even if it technically works:

- A joint that cannot move, or stops well short of where it really does, because of a wrong stop. A joint
  with no stop is better than one with a wrong one.
- A guessed stop published as if it had been worked out.
- A stop that shows one half visibly inside the other, but for the small cases STP-4 and STP-5a
  accept.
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
  JNT-1 or JNT-2 with the parts it really joins. Where those parts have no
  point in the release, or ball points not marked `free`, there is nothing to pair with: the point then
  gets the sizes measured from its own shape, `free` for a ball that turns, and a `group` of its own, the part's
  name, so that it pairs with nothing by chance, and the entry says so. No other part gets a point, or
  has one changed, for its sake. Session's call. In the part's connection file it also has the field
  `added: true`, so a reader can tell it from the Shadow Library's. It belongs to the part as a point of the
  part's own Shadow Library file would, so an assembly that uses the part inherits it, and it is written to
  be kept through a mirrored reference (`mirror` `cor`).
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
     width is within 0.5 LDU of it. Locking hinges are written this way. Each such gap is a joint of
     its own.

  Two points that fit both are joined by item 1. Measured on 2.0.0: about 2,700 pairs of parts, 1,300 of them
  locking hinges; counted by point and gap, 4,730 joints.
- **JNT-2** Two ball points make a ball joint when they have the same `group` (or neither has one) and
  the same `bounding`, opposite `gender`, and both have `placement` `free`. Measured on 2.0.0: about 2,160
  pairs of parts, 3,122 joints. Points not marked free are mostly fixed fittings, such as train magnets and horse
  bodies. Session's call.
- **JNT-3** Each ball point in JNT-2 gains two fields, each a direction in the part's coordinates. `out` is
  the way a ball's stem leaves it, or a socket opens. `up` is the part's own up (LDraw's -y) made square to
  `out`, or, when `out` lies within 5 degrees of up or down, the part's z made square to it. The ball points'
  own orientation gives neither. The build works `out` out from the part's shape around the point. Where it
  finds no single direction (a ball in the middle of an axle), the point has neither field, and its joints
  are not worked out (STP-6). FIX-1 can give `out` by hand. The two fields are part of the content checksum
  (OUT-2a), so the release that adds them lists every such part as having changed connection points, and its
  readme says that no point moved.
- **JNT-4** A joint already made inside one part, as in an assembly that holds both halves, is not open to
  another part. Two points of one part that fit by JNT-1 or JNT-2 are such a joint when the places STP-3 or
  STP-5 would put together, the middles of two rows, a finger's middle and its gap's, or two balls' centers,
  are within 1 LDU of each other, and, for fingers, their y directions lie along one line. Neither point
  then makes another joint, but for a row with several gaps, which loses only the gap that is filled.
- **JNT-5** Points of one part that are alike in everything JNT-1 or JNT-2 compares, and within 1 LDU of each
  other (for fingers, along the same line too), count as one: the first in the connection file. `14417` holds
  its ball point twice in 2.0.0, and two other parts do the same. The connection file itself keeps both.

### Working out the stops

- **STP-1** The build works out the stops of every pair of points that makes a joint by JNT-1 or JNT-2,
  between parts that each have a shape. A part with no shape is in no joint, and is not listed. The two halves are put together at their points, one is turned,
  and the two are compared as solids. Owner's decision: stops are kept for each pair, not for each part.
- **STP-2** A solid is the part's shape filled in on a grid of cubes of 0.125 LDU: the cubes its surface
  passes through, and all that a flood from outside does not reach. It is filled as the solid grid is
  (OUT-5), except that no layer is taken off. How deep a cube is in a solid is the distance from its center to
  the center of the nearest cube outside the solid, less one cube (0.125 LDU), so a cube on the surface is
  about 0 deep. The trial's last measurements filled the parts exactly this way. Cubes are centered on whole
  multiples of 0.125 LDU in the part's own coordinates. The halves
  **meet** when a cube of either half that is deeper than the allowance has its center, once the halves are
  placed, nearest to a cube of the other that is deeper than it too. The allowance is 0.15 LDU for a
  hinge joint and 0.3 LDU for a ball joint, both the owner's decision. The owner first chose 0.15 for both, and looked
  at the ball's stops on screen; closer measurements then showed that the drawn ball rubs its socket
  there and sticks. It still catches in some directions at 0.2, turns from 0.25 up, and has nearly the same
  stops from there to 0.4, so 0.3 leaves room on both sides. The owner had
  found the ball hard to move on the page, and prefers easy movement to the smaller overlap.
  The build may use coarser solids or fewer steps to find where a stop is near, as long as each published
  stop, before STP-4, is within 1 degree of the one this rule gives when every whole degree is tried. A test
  holds that for a fixed list of joints.
- **STP-3** For a hinge joint, the **first half** is the one whose row starts with a finger, or the single
  finger of JNT-1 item 2. The halves are put together with their points' y directions along one line and the
  middles of their rows at one place; a single finger's middle goes to the middle of its gap instead. With
  the first half held still, the **angle** is the turn about its y direction, by the right-hand rule, from its
  x direction to the second half's. The entry lists every **free range** of angles in which the halves do not
  meet, in whole degrees: the first and the last whole degree at which they do not. A range starts from -180
  up to 179 and ends above its start, so one that crosses 0 reads -108 to 108, and one that crosses 180 reads
  72 to 288. Listing every range needs no starting angle: some pairs lie on top of each other at 0.
- **STP-3a** The halves may go together with their y directions the same way (`same`) or opposite ways
  (`opposite`). `same` is always worked out. `opposite` is too when the row reads the same from either end,
  in widths and in fingers and gaps, and always for a single finger. Each way has its own free ranges. For
  `4275b` with `4276b`, once PNT-1 gives them their points, lying flat is `opposite` at 0.
- **STP-4** The free ranges of a hinge joint are then tidied, in this order:
  1. Two free ranges whose nearer ends are 6 degrees or less apart are joined. So narrow a stretch is a bump in
     the drawn shapes, or a click the real joint turns past. When
     the two ends of a single range are that near, it becomes 0 to 360. Session's call.
  2. A free range 6 degrees wide or less is dropped, as a chance gap between drawn shapes. Session's call.
  3. An end within 3 degrees of a multiple of 90 is set to exactly that angle. Owner's decision. The two steps
     before it mean this can neither close a stop nor empty a range.
  4. A range that now starts at 180 is written from -180, its end 360 less.
- **STP-5** For a ball joint, the ball is the first half. The halves start with the two `out` directions the
  same way and the two `up` directions the same way. The entry gives how far the ball can tilt from there
  before the halves meet, in whole degrees, in 16 directions. Direction 0 is toward the socket's `up`, and the
  others follow at every 22.5 degrees, by the right-hand rule about the socket's `out`. So for `14418`
  directions 0 and 8 are up and down, and 4 and 12 are side to side. A reader can draw the limit as a closed
  curve and take values between by straight interpolation. A ball that never meets its socket in a direction
  has 180 there, the most a tilt can be, and one with 180 in all 16 turns freely. Session's call on the form.
- **STP-5a** A ball may also turn about its own stem, and where its part then lies can change the stop. The
  tilt is worked out twice: from the start above, and with the ball first turned a quarter about its `out`. The
  larger is kept. At the other turn the halves may then show slightly inside each other, which is chosen
  over holding back a ball that could go on. For `14417` in `14418` the two differ by 4 degrees at most, and
  VER-3 lists the joints where they differ by more than 10, for a correction (FIX-1) or a second look. Turning
  about the stem has no stop. Session's call.
- **STP-5b** A ball that catches on its drawn socket must not pass for one with a tight stop. Each tilt under 20
  degrees is worked out again at an allowance of 0.4 LDU. When any gains more than 10 degrees, the joint is
  not worked out (`catches`, STP-6). A wider catch goes unseen: the run report lists the ball joints with a
  tilt under 20 degrees that passed this test. Session's call.
- **STP-6** A joint is **not worked out**, with a reason from a fixed list, when:
  - a ball point has no `out` (`no-direction`);
  - a half has no solid to trust (`no-solid`): its solid grid is missing or suspect (OUT-5a, OUT-8), or, of
    the solid grid's cubes within 10 LDU of the joint, more than a tenth are not solid in STP-2's solid. For a
    hinge, that is 10 LDU from any place on its line along the row. A drawn shape with a gap fills in hollow, and
    a hollow half would meet nothing and seem to turn freely. In the trial's six parts no cube failed this;
  - the halves meet at every angle, no free range is left after STP-4, or a ball tilts less than 5 degrees
    in every one of its 16 directions (`blocked`);
  - a ball catches on its drawn socket (`catches`, STP-5b);
  - its solid in STP-2 would be over the size limit the builder sets, or the owner left its kind out to save time (VER-6)
    (`skipped`);
  - a correction says its stops are not to be trusted (`by-hand`).

  In a hinge joint the reason is given for each way of going together, `same` and `opposite`, apart: one may
  be `blocked` and the other have free ranges. Such a pair is listed with its reason and no stops. A reader treats it as free.

### What a release holds

- **FIL-1** The archive gains one file, `joints/joints.json`, with the format version, the release
  version and every joint, keyed by the two parts' names, the first half's first. An entry names the two
  points by their place in each part's connection file, from 0; for JNT-1 item 2, which gap it is, counted
  from 0 in the order of `seq`; and its free ranges under `same` and `opposite` (STP-3a), its 16 tilts
  (STP-5), or the reason it has none (STP-6). A pair of points that makes no joint is not listed. Session's
  call.
- **FIL-1a** A later build reads this file from the release before (VER-3), so its names and their meaning
  are kept as OUT-1c keeps the index's. The first release with this file
  has nothing to compare, and both say so. The change list counts the joints added, removed and changed. A joint
  is the same one in both releases when its parts' names are, its points' positions are within 1 LDU, and its gap
  is the same; the points' places in their lists, which can move, are not compared.
- **FIL-2** A hinge joint with no stop, in one way of going together, has the one range 0 to 360 for it, so "turns freely" and "not worked
  out" look different.
- **FIL-3** Parts are named as `index.json` names them. A design's own name for a part is looked up in
  `lookup.json` first (LKP-6), so a print has the stops of its plain part and an old name those of the part it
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
  release has no friction or click steps; and what `added`, `out` and `up` mean.

### Corrections by hand

- **FIX-1** A file committed to this repository corrects what the build works out: for a pair of points,
  its free ranges or tilts, or that they are not to be trusted (STP-6, `by-hand`); for a ball point, its `out`. Each entry has a
  reason, and names a point by its part, type and position, not by its place in a list, which can move,
  and, where they apply, the gap and the way (`same` or `opposite`).
  Owner's decision that there is such a table. It starts empty, or with only what the first build shows
  it needs.
- **FIX-2** A correction replaces the worked-out value, and the joint's entry says it was set by hand.
- **FIX-3** Corrections follow the one upkeep rule PNT-4 has: each records the source files of its parts, and
  one whose files have changed still applies and is listed as stale.
- **FIX-4** A correction that names a part or a point the build does not have is treated as PNT-4 treats such
  an entry: a mistake fails the build, and one lost to changed source files is left out and listed.

### Checks

- **VER-1** The build fails when one of these is wrong: `3938` on `3937`, `same`, has the one free
  range 0 to 90, exactly; `4275b` with `4276b`, `opposite`, has the one free range -108 to 108, each end give
  or take 2; `14417` in `14418` tilts 99 degrees in directions 0 and 8 (up and down) and 39 in directions 4 and
  12 (side to side), give or take 3. The values are the build's own, before any correction. Each check
  records the source files of its two parts, and when one has changed, a wrong value is reported as stale
  and does not fail the build, as CHK-2a does for a reference, so a sources update is not stopped. The
  first is the owner's. The others are the trial's figures, which the owner looked at on screen and called
  close enough.
- **VER-2** Tests hold: a mirrored finger point kept, one with `mirror` `none` dropped, and one that
  repeats a point left out; each rule of JNT-1 and JNT-2, with a pair that must not match; a
  range across 0 and one across 180; two ranges joined, one range whose own ends nearly meet, and
  one dropped (STP-4); a ball that catches (STP-5b); a shape hollow only at its joint (STP-6); a point held twice (JNT-5); an assembly with one of a row's two gaps filled (JNT-4); the order of an
  uneven `seq`, centered and not (`30263` at x -51, `4715`); an end rounded to a right angle, and one 4 degrees away that is not; a correction
  replacing a value; and an entry of PNT-2 giving way to the Shadow Library.
- **VER-3** The run report gives: how many joints of each kind have stops, turn freely, or are not worked
  out, by reason; the stale, lost and unneeded entries of PNT-4, FIX-3 and FIX-4; the ball
  joints whose two tilts differ by more than 10 degrees in some direction (STP-5a); those with a tilt under 20 degrees (STP-5b); the size of `joints.json` as it
  is and with gzip; the time this step took; and the joints whose stops changed by more than 5 degrees
  since the release before.
- **VER-4** The review page's sample (CHK-9) takes every part given a point by hand in this work the first
  time, and up to 20 joints picked at random with the version as the seed, each drawn at its stops. The
  three pairs of VER-1 are always drawn.
- **VER-5** Two builds from the same sources, with the same converter, give the same joints with the same
  values in the same order (REP-1).
- **VER-6** Working out the stops takes at most 60 minutes on GitHub's standard runner (4 threads), which
  leaves the build well inside its 180-minute limit, and stays within its memory. Release 2.0.0's whole build
  took 3 minutes there. The trial, trying every degree on one
  thread of a laptop, took about 1 second for a hinge joint one way round and 10 for a ball joint. Looking first
  every 4 degrees on cubes of 0.25 LDU, and then at full detail near each change, gave the same stops for
  all three pairs, in a quarter to half a second and 1.1 seconds. Filling in a part takes about 2. 2.0.0 has
  4,730 hinge joints, each worked out both ways at most, 3,122 ball joints and 582 parts to fill in. That is
  2 to 3 hours of one laptop thread, or 30 to 45 minutes on four. The runner's threads may be slower, so the
  limit is likely but not shown. The builder measures the step on the runner before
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
  rounding. On the page the owner saw, the ball at 0.15 reached 96 and 36, by chance (STP-2):

  | Allowance (LDU) | `3938` on `3937` | `4275b` with `4276b` | `14417` in `14418`, up and down | side to side |
  |---|---|---|---|---|
  | 0.1 | -1 to 91 | 103 each way | 5 each way | 5 each way |
  | 0.15 (chosen for hinges) | -2 to 92 | 108 each way | sticks at 10 | sticks at 7 |
  | 0.25 | -4 to 93 | 112 each way | 98 to 100 each way | 39 each way |
  | 0.3 (chosen for balls) | -4 to 93 | 113 each way | 99 each way | 39 each way |
- **No rounding to right angles.** Rejected by the owner, who wants the hinge brick to stop at exactly 0 and 90.
- **Stops inside each part's connection file.** Rejected: a stop belongs to two parts, so it would be
  written twice or looked for in two places.

## Risks

- **A wrong stop is published and nobody sees it.** LDraw shapes are drawings, and real parts bend. VER-1
  holds three known pairs, VER-4 draws a sample each release, VER-3 lists what changed, and FIX-1
  mends a pair. The readme says the stops come from drawn shapes.
- **The allowances suit three pairs and not others.** A pair whose drawn halves overlap by more than that
  everywhere comes out as `blocked` or `catches`, which a reader treats as free, so the failure is a missing
  stop and not a stuck joint. VER-3 counts them, and lists the ball joints with small tilts. A large share is a finding for the owner before the release.
- **Rounding hides a real stop at 92 degrees.** The error is at most 3 degrees, and FIX-1 can set the
  true one.
- **PNT-1 departs from LDCad's documented default, and was not tried in LDCad itself.** The change adds
  points to 26 parts. They are listed in the change list as changed connection points, and CHK-4 reports
  any that do not lie on their part.
- **A point placed by hand is wrong.** Each is on the review page the first time (VER-4), and CHK-4 covers it
  as any other.
- **The list of pairs grows faster than the parts do,** since it multiplies. Judging by
  made-up entries, the file for 2.0.0's 7,852 joints is about 700 KB, 170 KB with gzip. VER-3 gives its size and the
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
- The size limit for a solid of STP-2. Only the part of a shape within the other half's reach of the joint
  needs filling in.
- How the review page draws a joint at its stops.

## Amendments

### 2026-12-19: A larger allowance for locking hinges

<!-- cspell:words lckHng -->

STP-2 gives every hinge joint an allowance of 0.15 LDU. The owner chose it on plain hinges; the trial
left locking hinges out. Below, a **locking hinge** is a hinge joint whose two finger points have the `group`
`lckHng`, whichever item of JNT-1 pairs them: its fingers carry teeth that click from one position to the next.
Every other hinge joint is a **plain hinge**, such as a single finger in a gap with no `group`.

Drawn, the teeth of a locking hinge's halves overlap between clicks by more than 0.15 LDU. The halves then count
as meeting at nearly every angle, the joint comes out as `blocked` (STP-6), and a reader treats it as free.

A first version of this step worked out every hinge joint on the data with the points of PNT-1 and PNT-2 added,
trying every whole degree. There are 5,116: 2,464 locking and 2,652 plain. The figures below are after the tidying
of STP-4. A joint is called **stuck** here when every way of going together that is worked out for it (STP-3a) is
`blocked`.

At 0.15, 2,336 of the 2,464 locking hinges are stuck. Each is worked out both as `same` and as `opposite`, which
makes 4,928 ways. At larger allowances:

| Allowance (LDU) | Ways `blocked` | Ways with 1 or 2 free ranges | With 3 or more | Widest range of a way, median | `30383` in `30365`, `same` |
|---|---|---|---|---|---|
| 0.2 | 224 | 128 | 4,576 | 8 degrees | 4 ranges |
| 0.25 | 224 | 44 | 4,660 | 12 degrees | 7 ranges |
| 0.3 (chosen) | 216 | 4,712 | 0 | 189 degrees | -53 to 90 |
| 0.4 | 208 | 4,720 | 0 | 193 degrees | -54 to 95 |

At 0.2 and 0.25 nearly every locking hinge is free only in narrow ranges. In the two pairs looked at,
`30383` in `30365` and `44301b` in `44302b`, they lie round the click positions, 22.5 degrees apart. Click steps are not part of
this work (Non-goals). At 0.3 the halves still meet at the clicks, but over 3 to 5 degrees at a time, which STP-4 joins across: `44301b` in
`44302b`, `same`, is free from 175 to 365. In a sample of 440
locking hinges, the ranges are still split at 0.265, have joined at 0.28, and are the same in number up to 0.35. So 0.3
is past the change by at least 0.02, and a larger allowance changes little: from 0.3 to 0.4, 4,414 of the 4,712 ways keep
their ranges with every end within 5 degrees. 0.3 is also the allowance of a ball joint. At 0.3, 12 ways still have no
range wider than 22 degrees, about one click; every other is wider than 45. The 12 are treated as not worked out
(STP-8). The 216 ways still `blocked` at 0.3 include 96 locking hinges that are stuck. Why was not
looked into, and they are left so.

Alternatives weighed:

- **0.3 for every hinge.** Rejected: `4275b` with `4276b` then turns 113 degrees each way, outside what VER-1
  allows, and the owner chose 0.15 for plain hinges by looking at them.
- **0.15 for every hinge, as it was.** Rejected: 95 in 100 locking hinges would have no stops.
- **A smaller allowance for locking hinges, with ranges joined across a click.** STP-4 joins ranges 6 degrees or less
  apart. At 0.25 the gaps between clicks are 11 or 12 degrees in `30383` in `30365`, so the limit would have to double.
  Rejected: any real stop that narrow would be joined over too, where a larger allowance still finds a place in which the
  halves go deep into each other. Session's call.
- **0.3 for a plain hinge only when it is stuck at 0.15.** It would give 155 more joints stops and change none that has
  them. Rejected: one kind of hinge would have stops by two rules, and nobody has looked at a stop of the second. A
  correction (FIX-1) can serve a pair that matters. Session's call, for the owner to change.

What stays as it is: 1,320 of the 2,652 plain hinges are stuck. A reader treats them as free, and a correction can give a pair its stops (FIX-1). The
run report counts all `blocked` hinges together (VER-3).

- 912 are joints of the control stick, six files that differ only in color: `73587a`, and `73587p01` to
  `73587p05`. Each file holds the base and the stick already joined, so nothing else fits there. JNT-4 does not see the
  joint as made, because the two points are 2 LDU apart and it looks within 1. JNT-4 is left as it is: the
  joints are listed as `blocked` and mislead no one who would not build them.
- Of the other 408, 155 would have stops at 0.3, and 203, those among them, at 0.5. Why
  was not looked into.

Three things this changes in what the spec says above:

- A locking hinge can show up to 0.3 LDU (0.12 mm) of one half's teeth inside the other's between clicks. That is
  one more small case the anti-goal on visible overlap accepts. The owner chose it from the figures here,
  not on screen; the review page draws a pair (VER-7).
- The non-goal on click steps says the shapes do not show them. For locking hinges the ranges at 0.25 suggest
  that they do. That is for the queued item it names, and click steps stay out of this work.
- JNT-1 and VER-6 count 4,730 hinge joints, from 2.0.0; with the added points there are 5,116. Trying every degree
  for all of them, with STP-7 and STP-8, took 13 minutes on four threads and 4.2 GB at most, for this step alone and not
  on the runner. 3,676 of the joints then have a free range at least one way. VER-6 allows 60 minutes on the runner, which has 16 GB. The limit still looks likely, and is still to be
  measured there.

The measurements, and the code that made them, are kept with this work item's reports, as `hinge-allowance.md`.

The requirements:

- **STP-7** The allowance of STP-2 is 0.3 LDU for a hinge joint whose two finger points have the `group`
  `lckHng`, by either item of JNT-1. For every other hinge joint it stays 0.15 LDU. Everything else in
  STP-2 stands. Owner's decision.
- **STP-8** One way of a locking hinge is not worked out, with the reason `catches` of STP-6, when STP-4 leaves it no free
  range wider than 22 degrees. Its drawn teeth hold it at one click, and no stop is better than a wrong one. Session's
  call.
- **VER-7** The build checks a fourth pair beside the three of VER-1, in the same way and with the same rule for
  changed source files: `30383` in `30365`, `same`, has one free range, from -53, give or take 2, to 90 or at most 94. The
  halves meet at 94, so the end is 93 before STP-4 sets it to 90, and a change of one degree could leave it at 94. VER-4
  draws the pair with the others. The check holds the value steady, and does not show that it is right: the owner
  looks at it on the review page before the first release with stops. Session's call.
- **VER-8** Tests hold which allowance a hinge joint gets: 0.3 for the `group` `lckHng` by item 1 of JNT-1 and by item
  2, and 0.15 for a single finger in a gap with no `group` and for another `group`. A test holds STP-8, with a plain hinge
  as narrow that keeps its range. The fixed list of STP-2, if the build takes a shortcut, has a locking hinge in it.
