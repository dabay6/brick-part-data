# List a point at every open tube under a part

<!-- cspell:words jfil minifig stug -->

**Status:** draft.

**Work item:** `2026-12-20-tube-sockets-under-parts`. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: OUT-4 (a part's points are no
longer only the Shadow Library's and those placed by hand: TUB-1, GTH-1), LIC-2 and LIC-3 (where
tube points come from and which license covers them: TRL-3), CHK-4a (GTH-8), CHK-5 (TCK-2), CHK-9
(the review page's sample and its list: PGE-2, PGE-3), REP-2 (GTH-7) and RUN-3 (TCK-3, TRL-5). And
`docs/specs/2026-12-18-joint-stops-design.md`: PNT-2 and PNT-4 (the file of points placed by hand
takes tube points, and one of those carries no `mirror` value: HND-1; PNT-3 too) and FIL-6 (what the
release's readme says of a point: TRL-2). It relies on FMT-2 of
`docs/specs/2026-12-17-names-that-reach-a-shape-design.md`, which says a reader ignores connection
points of types it does not know, so a new type needs no new format version. Where this spec and an
earlier one disagree, this one wins; every other requirement of them stands. Requirement numbers not
defined here are the converter spec's (CHK, LIC, OUT, PKG, REP, RUN), the joint spec's (FIL, PNT,
VER) or the names spec's (FMT). Words those specs define are used here as they define them: a part's
solid grid, an assembly, the index, the lookup, the run report, the review page and its sample, a
reference list, a sources update, the credits, and a part's category.

**Whose decisions these are:** the owner is the person who owns this repository and approves this
spec. A choice marked **session's call** was made by the assistant session that wrote this spec, not
by the owner, who can change it while reviewing.

## Intent

A brick designer that reads this project's releases (**the designer**) lets a person build a set
step by step. The owner built a small set, 30708-1, from its printed instructions. Step 8 could not
be done: the two studs of a rounded 1 x 2 plate (`35480`) go up into two round tubes under a 4 x 4
round corner plate (`30565`), half a stud off the usual stud positions. The part data lists no point
at a tube, so no reader can know a stud fits there.

The source of the connection points, the LDCad Shadow Library, leaves tubes out on purpose. Its file
for the tube holds the line for the tube's socket, but commented out, so that nothing reads it, with
its author's note: "Needs multi matching feature to prevent unwanted snapping when combined with
e.g. plates." A part that took every tube as
a socket would snap half a stud off all the time. So this project has to list the tubes itself, and
mark them so that a reader takes one only when it means to.

The designer is another project of the owner's, with a spec of its own for using tubes, which is
approved. The converter spec keeps that project's repository out of anything committed here (its
anti-goals), so that spec is quoted below and not named. The designer will take a tube only while
the person asks for it, by a key on the keyboard, and its spec asks five things of the release that
first lists tubes (**the tube release**):

1. The designer as it is today reads no stud and no socket from a tube point. It reads only points
   whose `type` is `cyl` and drops every other, so a point whose `type` is `tube`, the form that
   spec assumes, gives it nothing.
2. The format version stays 2, since that designer refuses any other.
3. Every tube point has a `position` of three numbers and an `orientation` of nine. That designer
   refuses a part's whole connection file for one point without them.
4. The `position` is the tube's mouth, and a stud enters along minus Y of the `orientation`, as it
   enters an ordinary socket.
5. No tube point stands where an ordinary socket of the same part already has its mouth, facing the
   same way.

The tube release does the first four. It does not do the fifth, by the owner's decision (GTH-5), and
that spec is amended to match before the designer's tube work is planned.

**The bar** is the owner's: a set can be built step by step as its instructions print it. A real
tube left out is the failure that bites, since a step cannot be done. A tube listed where no real
stud fits costs less, since the designer takes a tube only while its key is used. So the converter
lists a tube when in doubt. The owner names the other side as a standing risk: a designer letting
someone build what cannot be built in real life.

**Terms used here:**

- **LDU** is LDraw's unit, 0.4 mm. A stud is 20 LDU from the next, and 4 LDU high. LDraw's -y is up.
- A **connection point** is a place on a part where another part joins: a `type`, a `position`, an
  `orientation` (nine numbers, a matrix row by row, whose columns are the point's x, y and z
  directions in the part's coordinates) and `values`, a map of whatever else is said of it.
- A **tube** is the hollow round post on the underside of a part two or more studs wide, standing
  between four stud positions. The stud of another part fits inside it. Its **mouth** is the middle
  of its open end.
- A **tube file** is one of the LDraw files that draw a tube (TUB-3). Parts draw their tubes by
  referencing one, often turned over and stretched: a brick's tube is five times as long as a
  plate's.
- A **tube point** is a connection point of type `tube` (TUB-1).
- An **ordinary socket** is a connection point the designer reads as a socket for a stud today. Its
  `type` is `cyl`, and two entries of its `values` say the rest. `gender` is `F`, a hole and not a
  peg. `secs` lists the sections of the point's shape along its line, each a letter for its form
  (`R` round, `S` square, and others), a radius and a length, as in `R 6 4`; the first section is
  round, with a radius within 0.01 of 6 and a length of 4 or more. Numbers are compared as numbers,
  so `R 6.0 20.0` counts. Its mouth is its `position`.
- **Inheritance** is how a part gets its points (OUT-4): the points of every file it references,
  each placed by its reference, then those of its own Shadow Library file.
- **The recon** is a count made on 2026-12-21 with throwaway scripts, on LDraw update 2026-11, the
  Shadow Library at its pinned commit and a local build of release 2.0.1 (8,336 parts, 6,893
  connection files, 173,260 points). Its numbers are quoted below. None was checked by eye on a
  drawn part. The notes and scripts are kept with this work item's reports, which are not among the
  repository's files; every number a requirement leans on is quoted here.
- **The builder** is whoever writes this spec's plans and carries them out.
- **A full build** is the `build` command run on the real sources: the files of the sources release
  that `sources/pins.json` names, and the unpacked archive of release 2.0.1 as the release before.
  Both are downloaded from this repository's releases, read and never changed, into a folder under
  `target/`, which git ignores, as the checks of the earlier plans did. It takes about 20 minutes.

## Goals, non-goals and anti-goals

**Goals:**

- The next release lists a tube point at the mouth of every tube a part draws with a tube file, but
  for two kinds the requirements name: one that repeats another (GTH-6), and one stretched out of
  shape (GTH-3).
- `30565` has its six, so a designer that takes tubes can do step 8 of set 30708-1.
- A reader that does not know tubes reads from the tube release, for every part, the points it read
  from 2.0.1: none is changed, moved or given another place in its file. The one thing new to it is
  that 118 parts have a connection file where they had none (GTH-8), in which it finds no point it
  knows.
- The owner sees tubes drawn on parts before publishing, since nobody has looked at them yet.
- A tube the build misses can be added by hand, without a change to the converter.
- The review page's list is easier to find a part in: its parts stand under their categories.
- The review page draws the same picture of a part or a joint each time it is opened.

**Non-goals:**

- Telling whether a real stud fits a tube. A tube point is written whether or not something of the
  part fills the tube. Owner's decision: telling whether parts overlap is the reader's work, which
  also sees the parts nearby, and the release ships each part's solid grid for it.
- Finding tubes a part draws without a tube file. The recon looked only at places between four
  ordinary sockets of one part: 313 such places on 120 parts have a cylinder of the tube's size
  drawn by other means (6 x 6 round plates with a hole, bricks with a reinforced underside), and
  2,582 places on 269 parts have nothing the scripts could find, mostly large bricks and plates
  whose undersides are open. Nobody looked at either group. HND-1 lets one that matters be added;
  this work places none. Owner's decision: they are the queued item
  `2026-12-21-tubes-drawn-without-a-tube-file`, with the partial tubes of TUB-4.
- The other tube-like files (TUB-4).
- The 430 sockets the Shadow Library gives from their closed end, inside minifig hair and hats. They
  are the queued item `2026-12-21-sockets-closed-at-the-near-end`.
- Taking a tube point out for one part. A wrong one costs little, and the fix is a change to the
  converter. Session's call.
- Giving the 1,300 or so other parts with no connection file their points:
  `2026-12-18-parts-with-no-connection-file`.
- Changing the designer.

**Anti-goals,** failures even if it technically works:

- A tube that a part draws with a tube file, round and a stud wide, that a reader cannot find: no
  tube point stands at its mouth.
- A release that changes a point that a reader that does not know tubes reads, or its place in its
  file.
- A tube point a reader could take for an ordinary socket.
- A tube point that makes a reader refuse the part's whole file.
- Tube points passed off as the Shadow Library's.

## Requirements

### What a tube point is

- **TUB-1** A tube point has `type` `tube`, a `position`, an `orientation` and `values`, which is an
  empty map and is always written. It has no other field, but `added` when it was placed by hand
  (HND-1). The tube under the middle of a 2 x 2 plate (`3022`) is:

  ```json
  { "type": "tube", "position": [0, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} }
  ```

  `tube` is this project's own type name. The Shadow Library's types (`cyl`, `fgr`, `gen` and the
  like) have none for it. Session's call on the empty `values`: the converter's own reader of a
  connection file, and the review page, need the field to be there.
- **TUB-2** The `position` is the tube's mouth. Minus Y of the `orientation` points from the mouth
  into the tube, so a stud enters along it. The `orientation` keeps the scale its references gave
  it, as every point's does, so a reader makes the direction one unit long: the three tubes of a 2 x
  4 brick (`3001`) have the y direction `[0, 5, 0]`. Its three directions are right-handed. For
  `3022` it is exactly the identity above.
- **TUB-3** The tube files are fourteen files of the LDraw library's `p/` folder: `stud4.dat` ("Stud
  Tube Open"), `stud4a.dat` (without base edges), `stud4h.dat` (with extended hole), and the eleven
  with fillets, `stud4f1n`, `stud4f1s`, `stud4f1w`, `stud4f2n`, `stud4f2s`, `stud4f2w`, `stud4f3n`,
  `stud4f3s`, `stud4f4n`, `stud4f4s` and `stud4f5n`. In each one's own coordinates the tube meets
  the part at y = 0 and its bore, 6 LDU in radius, opens at y = -4: read in all fourteen files of
  update 2026-11. So each has its mouth at `[0, -4, 0]`, and the way into the tube from there is
  toward the file's +y. By the recon, converted parts use these files 16,156 times, on 1,787 parts.
  Session's call on the list.
- **TUB-4** These files of `p/` are not tube files, and give no tube point. Session's call.
  - `stud3`, `stud3a`: solid posts under parts one stud wide. Nothing fits inside.
  - `stud4s`, `stud4s2`: a sloped collar that lengthens a `stud4a` up to a sloped ceiling. Each of
    the 169 the recon found sits on the line of a tube file's tube, so none is a mouth of its own.
  - `stud2s`, `stud2s2`: sliced tubes under inverted slopes, at stud positions.
  - `stud4o`, `stud4od`, `stud4oda`, `stud16`, `stud16a`, `stud16od`: the bore alone, and the split
    tube inside hair and hats. The Shadow Library gives most of them a socket already; they are the
    queued item named in the non-goals.
  - `stud18a`, `stud21a`, `stud22a`, `stud23`, `stud23d`: snap, slot, split and square tubes, in
    turntables, two motors and minifig hips. 65 uses, not looked at closely.
  - the group files, `stug4-2x2` and the other names that start `stug4-` or `stug3-` (25 files):
    each only places tube files or solid posts side by side, and a part gets the tube points of the
    tube files in it by inheritance (GTH-1).
  - the joints of a tube to a fillet, the names that start `st4jfil` (4 files): a piece of wall,
    not a tube.
  - the partial tubes, the names that start with a fraction, as `3-4stud4` and `2-4stud4` do (12
    files): a quarter, a half or three quarters of a tube's wall, used 311 times in 95 files of
    `parts/`, where a wall cuts a tube or a part is drawn in halves. A tube built from them is a
    tube drawn without a tube file (non-goals), and a point for it is placed by hand (HND-1). One
    of the 12, `2-4stud4f1w`, has a description that starts "Half Stud Tube".
- **TUB-5** The build reports each file directly in `p/` whose description starts "Stud Tube" and
  that neither list above covers, by its name or by the start of its name, so a tube file a later
  LDraw update adds is not passed over in silence. In update 2026-11, 71 files have such a
  description and the two lists cover them all, so the build reports none. The folder `p/8` inside
  it holds the tube files drawn coarser, and `p/48`, the finer drawings, holds none. In update
  2026-11 nothing leads a part to one of those: every file of `parts/` and `p/` was searched for a
  reference to a tube file's name under `p/8` or `p/48`, and to the old names `stu24.dat` and the
  like that stand for them, and no file has one. So they are not tube files, and the build reports a
  part that comes to reach one, as it reports a new tube file. It also reports each tube file whose
  Shadow Library file, the one of the same name, has come to give any point at all, where today each
  gives none: its author's note says tubes are to be switched on one day, and a release would then
  hold both. All three are reported on the build's output, in the run report (TCK-3) and at the top
  of the review page's list, which is what the owner looks over before publishing. None fails the
  build. The owner then decides what the lists or the rule become, before publishing that release.

### How a part gets its tube points

- **GTH-1** Each tube file has one tube point of its own, as if its Shadow Library file gave it. It
  stands at the file's mouth, `[0, -4, 0]` in the file's coordinates, and its `orientation` is
  `[-1, 0, 0, 0, -1, 0, 0, 0, 1]`. Its y direction is the file's -y, so that minus Y points toward
  the file's +y, into the tube (TUB-2); its x direction is turned with it, so that the three are
  right-handed. A plate references the file turned over, which is a mirrored reference; GTH-2 then
  gives `3022`'s point the identity. A part gets the point by inheritance, as it gets every point of
  a file it references, through files that group tubes (`stug4-2x2.dat` and the like) and through
  the parts of an assembly. Session's call: inheritance already carries a file's points to every
  part that uses it, with the rules for a turned, mirrored or stretched reference written and
  tested.
- **GTH-2** A tube point passes a mirrored reference, and its x direction is flipped back so that it
  stays right-handed, as a `cyl` point's is. Nearly every tube is referenced mirrored, turned over
  under its part.
- **GTH-3** A tube point passes a reference that stretches or shortens it along its own y direction,
  whatever the amount. So a tube shorter than a stud is listed too (33 on 17 parts in the recon, the
  shortest half a stud high), by the owner's bar. It passes as long as its x and z directions each
  stay within 1 in 100 of one unit long, in every file on its way to the part. Past that the tube is
  no longer round, or no longer a stud wide, and is dropped: one of the 16,156, in `98220`, where it
  is twice as wide. The 1 in 100 is this rule's own. Inheritance takes a direction for scaled when
  its length changes by one part in a million, and a reference whose numbers are rounded, as one
  that turns a part by an angle is, changes it by more: 96 tubes on 16 parts in the recon come out
  0.9998 or 0.9999 wide, and would be lost by that test. The test stays as it is for every other
  type, so that no other point changes. A tube point whose y direction comes out shorter than 0.01
  is dropped too, since a reader cannot make a direction of no length one unit long. So is one a
  reference has skewed, so that two of its directions are out of square by more than 1 in 100 (the
  cosine of the angle between them): minus Y would no longer run along the tube. The recon has none
  of either; the most any tube is out of square is 8 in a million. Each tube this rule drops is
  counted for every part it would have reached (TCK-3), as the recon counted: the number dropped
  travels with a file's points to every file that references it, so it is the same in every build,
  however often and on however many threads a file is gathered. Session's call on the numbers.
- **GTH-4** A Shadow Library line that clears a part's inherited points (`SNAP_CLEAR`) clears no
  tube point. The line was written for the Shadow Library's own points, and the tube is still drawn.
- **GTH-5** A tube point is written also where the part already has an ordinary socket at the tube's
  mouth, facing the same way. The Shadow Library's own file for such a part gives the tube as a
  socket, which a reader takes without being asked: 575 tubes on 404 parts in the recon, counted as
  a socket within 0.5 LDU of the mouth whose minus Y direction is within 8 degrees of the tube
  point's. So every tube of a tube file has a tube point, the tubes of a part are its tube points,
  and the converter sets a tube point against no point of another type. Owner's decision, on
  2026-12-21. The designer's spec asks the opposite as its fifth condition (Intent) and is amended.
  Its own rule for reading tubes already takes a tube point at the mouth of a socket it knows as no
  tube, so those places behave there as they do today; the readme tells other readers to do the same
  (TRL-2).
- **GTH-6** Of two tube points of one part within 0.5 LDU of each other and facing within 8 degrees
  of the same way, only the first gathered is kept. Seven tubes in the recon repeat another. Six are
  drawn twice exactly alike (four in `45341`, two in `7808`), and the converter already writes two
  identical points once. The seventh, in `2677`, is drawn twice turned about its own line, so its
  two points differ in their x and z directions, which mean nothing for a round tube; only this rule
  makes them one. Session's call on the two numbers, which are those the recon counted with; 0.5 LDU
  is also how near the designer wants a stud to a socket.
- **GTH-7** In a part's file, every point the part has without tubes keeps the place it has without
  them, and the tube points follow, in the order they were gathered. `joints/joints.json` names a
  point by its place in its part's file (FIL-1), and readers number points the same way, so this is
  a rule and not a matter of taste. The rule is that the Shadow Library's points and those placed by
  hand keep their places, not that tubes are last for good: a later type this project works out may
  follow them. The order of a file's points is the same in every build from the same commit,
  toolchain and sources, whatever the thread count or the machine: a part's points are gathered in
  the order its files give them. REP-1 does not promise that, since a content checksum (OUT-2a)
  sorts the points, so the test of REP-2 comes to compare the order of each part's points too.
- **GTH-8** A part whose only points are tube points gets a connection file like any other, and its
  entries in the index and the lookup say it has one. In the recon 118 parts with no file today,
  with 357 tubes between them, get one. All told the recon expects 16,148 tube points on 1,786
  parts: the 16,156 uses less the 7 of GTH-6 and the 1 of GTH-3, which is the only tube of `98220`.
  CHK-4a, which lists a part LDraw changed after the Shadow Library was made, counts a part only
  when it has a point that is not a tube point: a tube point comes from the LDraw files themselves,
  and cannot be out of step with them.
- **GTH-9** A tube point is checked against its part's shape as every point is (CHK-4). A mouth is 6
  LDU from its own rim, inside the 8 LDU the check allows.

### Tubes placed by hand

- **HND-1** `by-hand/points.json`, which holds the finger and ball points the Shadow Library lacks
  (PNT-2), also takes tube points: an entry's point with `type` `tube`, the mouth as `position`, an
  `orientation` whose minus Y points into the tube, and empty `values`. Its y direction is as long
  as the tube is high over 4 LDU, 1 for a plate's tube and 5 for a brick's, so that what the readme
  says of a tube's length (TRL-2) holds for it too. The build no longer refuses a point of this type
  there. It still refuses one a reader could not use, as it refuses a point of the wrong type today:
  one whose `values` are not empty, whose y direction is shorter than 0.01, whose x or z direction
  is more than 1 in 100 from one unit long, whose directions are out of square by more than GTH-3
  allows, or whose three directions are left-handed. It is marked `added` in the part's file,
  belongs to the part as PNT-3 says, comes among the tube points (GTH-7), and passes references as
  GTH-2 and GTH-3 say. Unlike the finger and ball points of that file, it carries no `mirror` value,
  and passes a mirrored reference anyway. It is a tube point like any other to GTH-6: one that
  repeats a tube point gathered before it is left out. When that happens in the part its entry
  names, the build says so on its output, naming the part and the position as the entry gives them,
  and counts it (TCK-3), so its entry can be removed. Where it is left out only in an assembly that
  uses the part, nothing is said: the entry is still needed. PNT-4's list of entries no longer
  needed is not changed for it, and stays one of finger and ball points. Stale and lost entries
  follow PNT-4 unchanged. This work places none. Session's call: without it the first set that needs
  a tube drawn without a tube file would need a converter change.
- **HND-2** `by-hand/README.md` says how to write a tube point, with an example, and what the build
  prints when one is left out. Its sentence that the points there give `mirror` as `cor` comes to
  say that of finger and ball points only.

### The release

- **TRL-1** The format version stays 2 (FMT-2). The tube release's version follows PKG-3: 2.0.2 when
  it is built from the sources of 2.0.1.
- **TRL-2** The release's readme gains a part on tubes, and its line on `connections/<part>.json`
  says: a point with `added` was placed by hand, whatever its type; a point of type `tube` without
  it was worked out by brick-part-data from the LDraw files; every other point is the Shadow
  Library's. The part on tubes says:
  - what a tube is, that `position` is its mouth, and that a stud enters along minus Y of the
    `orientation`, which a reader makes one unit long;
  - that the length of that direction, times 4 LDU, is the length of the tube as its tube file
    draws it: 4 for a plate's and 20 for a brick's, and less than a stud's 4 for a few. A tube under
    a sloped ceiling is longer than that on its high side (TUB-4);
  - that `tube` is this project's own type, and why the Shadow Library leaves tubes out: a reader
    that took them all the time would snap parts half a stud off, so a reader should take one only
    when the person asks;
  - that a stud seated in a tube is a join like any other;
  - that a tube point does not promise the tube is empty or that a real stud fits: another piece of
    an assembly may sit in it, and the part's solid grid shows that;
  - that the tubes of a part are its tube points, and that some 575 of them stand where the part
    also has an ordinary socket at the same mouth, facing the same way (GTH-5), with what an
    ordinary socket is; a reader should take such a pair as one place, the socket's;
  - that a tube a part draws without one of the tube files may be missing;
  - that tube points follow the Shadow Library's points and those placed by hand in a file, so
    adding them moved no point (GTH-7).
- **TRL-3** `connections/` stays under CC BY-SA 4.0 as a whole, tube points included, and the
  credits and the readme's license list say that tube points are worked out from the LDraw library's
  files and offered under that license with the rest of the folder. Session's call: one license for
  the folder is what OUT-7 set it apart for; the LDraw files are under CC BY, which allows work made
  from them to be shared under CC BY-SA with their authors credited; and each part's authors, the
  tube files' among them, are already in the index and the credits (LIC-2a).
- **TRL-4** `changes.json` is made as before (PKG-4): by content checksum, so the tube release lists
  every part that gained a tube point among the parts whose connection points changed, the 118 that
  had no file with the rest. A content checksum sorts a part's points, so the change list cannot
  show a point that only moved in its file. Whether anything but tubes changed, or moved, is the run
  report's to say (TCK-4).
- **TRL-5** The run report, which is attached to each release beside the archive, also gives the
  number of files in the archive and of names in `lookup.json`. It has the number of connection
  files already (RUN-3), and TCK-3 adds the tube points. The designer's checks name a release by its
  version and its counts, so nobody should have to count them. Session's call on which counts, and
  on the run report. The other place for them was the notes of the draft release, which the build
  workflow's second job writes (RUN-4, RUN-5); that job is the only one that can write to the
  repository (RUN-6), and it stays as it is.
- **TRL-6** This repository's `README.md`, where it describes the `connections` command, and
  `references/README.md`, where it says where the files in `points/` come from, say the same of tube
  points as the release's readme does.

### Checks

- **TCK-1** Tests hold: a tube point through a mirrored reference, a lengthening one, a widening one
  and a file that groups tubes (GTH-1 to GTH-3); a `SNAP_CLEAR` that keeps it and still clears a
  `cyl` point inherited with it (GTH-4); one kept where an ordinary socket stands at its mouth
  (GTH-5); a repeat (GTH-6); the order, with Shadow Library points and points by hand in the same
  part (GTH-7); a part with only tube points (GTH-8); a tube point by hand read, marked `added`, and
  left out where it repeats one (HND-1); the joints of a part the same with its tube points as
  without; the tube points of the four parts of TCK-2; a part with only tube points left out of
  CHK-4a's list (GTH-8); the same points in the same order at two thread counts (GTH-7); a tube
  point kept through a reference that turns it 45 degrees with its numbers written to four decimals,
  one dropped for a y direction of no length and one for a skewed reference, and each drop counted
  for every part that uses the file (GTH-3); a point by hand refused for each reason of HND-1; a
  part counted by TCK-4 for a point that only moved, one for a file lost, one for a file gained with
  a point that is not a tube point, and one not counted for a file gained with tube points only; the
  two sample groups of PGE-2, with their sizes, a part whose points did not change left out, and the
  same picks for the same version; the two counts of TRL-5; and each report of TUB-5: a new tube
  file, a tube file whose Shadow Library file gives a point, and a part that reaches a tube file's
  coarser copy.
- **TCK-2** Four parts join the list of reference connection points (CHK-5), each with a file in
  `references/points/` that holds all its points, tube points among them, so the build fails when
  one is changed, lost or added. Their tube points are:
  - `3022`: one, at `[0, 8, 0]`, with the identity as its `orientation`;
  - `3020` (plate 2 x 4): three, at `[-20, 8, 0]`, `[0, 8, 0]` and `[20, 8, 0]`;
  - `3001` (brick 2 x 4): three, at `[-20, 24, 0]`, `[0, 24, 0]` and `[20, 24, 0]`, each with
    `[1, 0, 0, 0, 5, 0, 0, 0, 1]`;
  - `30565`: six, at `[-20, 8, -20]`, `[-20, 8, 0]`, `[0, 8, 0]`, `[-20, 8, 20]`, `[0, 8, 20]` and
    `[20, 8, 20]`.

  The positions were read from the parts' LDraw files for this spec, and tests hold them (TCK-1).
  The files are made as `references/README.md` says a part is added, with the `references remake`
  command. That command takes a part's points straight from inheritance today, without tubes. It
  comes to write them as a build writes the part's file, tube points included and GTH-6 and GTH-7
  applied, or a remade reference would fail a build that is right. A reference does not hold a
  point's place in its file, since the comparison takes the points in any order; the order is held
  by TCK-1 and seen by TCK-4. None of the four parts has a point
  placed by hand, and what the command does with those is not changed here. A reference holds a
  value steady; the owner sees that it is right on the review page, where a part on a reference list
  is always drawn (CHK-9). A reference file may name, under `types`, the types of point it covers.
  The three files there already name `cyl` alone, so a tube point on one of their parts is not
  compared, and they stay as they are. The four new files name none, and cover every point.
- **TCK-3** The run report gains a part on tubes: how many tube points were written, on how many
  parts; the parts whose file holds only tube points; how many tubes GTH-6 left out; the number of
  those left out that were placed by hand (HND-1); the tubes GTH-3 dropped, by part; and what TUB-5
  found. The `connections` command prints the first two numbers. All of it reaches the run report
  through the list that command writes of every part, `connections.json` in the build's folder,
  which the run report already reads for what it says of connection points. GTH-6 is applied part by
  part, as each part's file is written, so the list says for each part how many tube points its file
  holds, how many GTH-6 left out, and how many GTH-3 dropped on the way to it. What TUB-5 found is
  of the library and not of a part, and stands in the list once. The sample of PGE-2 is made from
  the same list.
- **TCK-4** When a build has the release before, its run report says how many parts have points
  other than tube points that are not that release's: for each part both releases have a connection
  file for, the points of each file that are not tube points are set side by side, in the order the
  files hold them, and the part is counted when they differ in content or in order. A part that had
  a connection file in the release before and has none now is counted too, and so is a part that has
  one now and had none, unless every point of the new file is a tube point (GTH-8). The report names
  the first 50 such parts. This is reported and never fails a build: a later release may change
  other points on purpose, and a sources update always does. The build already unpacks the release
  before and reads its connection files, for the joints. In the tube release, built from the sources
  of 2.0.1, the number is 0, and `changes.json` counts no joint added, removed or changed. The owner
  sees both on the draft the build workflow made, before publishing it, and `CONTRIBUTING.md`, where
  it says what to read in the run report, names them. Session's call.
- **TCK-5** The builder sets the first full build's numbers beside the recon's (GTH-3, GTH-6,
  GTH-8) and says, where one is off by more than 5 in 100, why. The tubes GTH-3 dropped are named
  part by part, whatever their number: the recon expects one, in `98220`.

### The review page

- **PGE-1** A tube point is drawn in a color of its own, apart from the three the page uses for a
  point by its `gender`, and the page says of a part with tube points how many it has and which
  color they are.
- **PGE-2** The sample (CHK-9) also takes two more groups, each picked at random with the version as
  the seed, as its other groups are: up to 20 of the parts with a tube point whose connection points
  are new or changed since the release before; and, beside those, up to 10 of the parts whose file
  holds only tube points and is new or changed since the release before. In the tube release every
  part with a tube can be picked; later few can, so the page does not carry 30 more parts for good.
  The four parts of TCK-2 are always there as reference parts, `30565` of set 30708-1 among them,
  and a part given a tube point by hand joins as VER-4 says. Session's call on the numbers; the
  owner agreed to the 20.
- **PGE-3** The page's list groups the sampled parts: a heading for each LDraw category (Plate,
  Brick, Slope, Minifig and so on) in alphabetical order, and under it that category's parts in the
  order the list has today: by part name as the index gives it (`3020`, `3022`, `30565`), compared
  as text. The joints follow the parts as they do today. Owner's decision. It is kept to that:
  grouping that needs more than a heading for each category is its own work item.
- **PGE-4** The drawing area takes the room the text above it leaves, and no more. Today it cannot
  get smaller than it first was: when the text above it is tall, as for a joint with many buttons,
  the page grows past the window, and the picture of the same part or joint comes out at a slightly
  different size from one opening of the page to the next. The page of release 2.0.1, opened twice,
  differed in 72 of its 166 pictures of joints. The fault is in the page's layout (`STYLE` in
  `src/checks/review.rs`): in a trial on the loaded page, letting the area shrink and cutting off
  what overflows it (`#view { min-height: 0; overflow: hidden; }`) left no picture different. With
  this work the page never grows past the window, and each part and joint gives the same picture
  every time. This is the queued work item `2026-12-20-review-page-drawing-area-cannot-shrink`,
  whose record holds what is said here; it is folded in at the owner's suggestion since this work
  already changes the page, and the owner closes that item once this is merged.
- **PGE-5** How the page's changes are shown done. The viewer's tests (`npm run viewer:test`) hold
  the order and the headings of PGE-3, and which color a tube point gets (PGE-1). Today only the
  viewer's file reading has tests, since the rest draws as it loads; the grouping and the choice of
  color are written where a test can load them without drawing. PGE-4 is shown by the builder, once,
  on a page built with this work. A throwaway script drives a browser: it opens the page, presses
  each part's and each joint's button in turn, waits until the drawing is done, and saves the
  drawing area as an image; then it does the same on a second opening of the page, in a window of
  the same size. The two images of every part and joint are the same, pixel for pixel, and the page
  is never taller than its window. The script is not kept in the repository, and the builder gives
  the owner the result with the plan's other checks. No kept test holds PGE-4: one would only repeat
  the two lines of style that mend it. Session's call.

## Alternatives considered

- **A `cyl` socket with an `id` to mark it, as the Shadow Library's own switched-off line has it.**
  Rejected: the designer as it is reads every `cyl` socket of that size, so it would take tubes all
  the time. That is the unwanted snapping the Shadow Library's author left them out for.
- **Tubes in a file of their own in the archive.** Rejected: a tube is a place on a part like any
  connection point, a reader would look in two places, and FMT-2 already makes a new type safe in
  the file there is.
- **A second walk over each part's drawing, looking for tube files.** The first idea. Rejected: it
  would need its own answers for turned, mirrored and stretched references, which inheritance
  already has.
- **Tube points that carry `mirror` and `scale` values,** so that inheritance passes them by its
  existing rules. Rejected: the values would be published on every tube point to serve the converter
  alone, and the form the designer assumes has none. Session's call.
- **An orientation made one unit long.** Rejected: every other point keeps its references' scale,
  and one kind written differently is one more thing a reader has to know.
- **No tube point where the part's solid grid shows the bore filled.** The session's first call,
  about 875 tubes on 80 parts. Dropped by the owner: 569 of them are filled only in part, which is
  "in doubt" by the bar; it is an overlap judgment, which the converter leaves to the reader; and it
  brought a list, a section of the review page and unsettled cases for 80 parts.
- **Finding tubes drawn without a tube file,** by looking for cylinders of a tube's size. Rejected:
  there is no sure way to tell such a tube from any other cylinder.
- **Turning round the 430 sockets given from their closed end in this work.** Rejected: it changes
  ordinary sockets a reader already has, which the tube release must not do.
- **The comparison with the release before made once, by the builder, and not in every build.** The
  session's second call, after the first reader of this spec called a lasting check too much for one
  release. Rejected: a release is built only from the default branch, at the commit the work was
  merged into and not the one the builder checked, and the build already reads the release before's
  connection files, so the comparison costs it little.
- **Tube points first, or where they were gathered.** Rejected: every joint and every reader's
  numbering of the part's points would move (GTH-7).
- **A build that fails when a point of another type follows a tube point.** The session's first
  call. Rejected: the converter makes the order itself, a test holds it, and TCK-4 checks the rule
  that matters, that no other point moved, on the whole release.
- **No tube point where the part already has an ordinary socket at the mouth,** as the designer's
  spec asks, which is how this spec was first written. Rejected by the owner: the converter would
  need a rule that sets tube points against sockets, with its tests and its counts, and "the tubes
  of a part" would be its tube points and some of its sockets. The designer's own rule already takes
  such a tube point as no tube, so nothing is lost there, and its spec is amended.

## Risks

- **Nobody has looked at the tubes on drawn parts.** The numbers come from throwaway scripts. Four
  parts are held by references (TCK-2), the review page draws those and up to 30 more each release
  (PGE-2), the builder sets the build's numbers beside the recon's (TCK-5), and CHK-4 lists any tube
  point that is off its part.
- **A real tube has no point,** because its part draws it without a tube file. This is the failure
  the owner's bar names, and this work does not look for it: see the non-goals. No step of the
  owner's set needs one. HND-1 mends a part once someone meets it.
- **A tube point where no real stud fits:** the bore filled by another piece of an assembly, or
  something right before the mouth (19 tubes on 9 parts in the recon, 12 V train track). The
  designer takes a tube only when asked, the readme says a tube point is no promise (TRL-2), and the
  solid grid is there for a reader to check.
- **The change to inheritance moves or drops another point.** Tests hold the order (TCK-1), the run
  report of the release itself says how many parts have another point changed or moved (TCK-4), and
  the references there already are still compared.
- **The Shadow Library switches its own tube socket on.** Its position would be the tube's closed
  end, so a part would have a socket and a tube point for one tube. A sources update runs no build,
  so TUB-5 reports it at the first build after: on the draft's review page, above the list the owner
  looks over before publishing.
- **A later LDraw update adds a tube file.** TUB-5 reports it.
- **A reader takes both the socket and the tube point at one mouth** (GTH-5), and joins a stud there
  twice or counts two places. The designer's spec reads a tube point at a socket it knows as no
  tube, and the readme tells every reader to (TRL-2). A reader that does not know tubes sees no
  tube point at all.
- **Tube points under CC BY-SA though made from CC BY files.** TRL-3 gives the reasoning; the owner
  can choose otherwise before approving.
- **The archive grows.** About 16,150 points of some 150 bytes each, as written, is 2 to 3 MB before
  compression, in an archive of over 100 MB.

## Left to the builder

- **Two plans, in this order** (session's call), the second stacked on the first: the two changes to
  the review page that have nothing to do with tubes (PGE-3, PGE-4); then the tubes, with everything
  else here. So the change the owner reads to see that no other point moved holds only tube work,
  and the page the owner looks the tubes over on already draws each part at one size.
- How the tube files' points are handed to inheritance, and how its rules come to pass them (GTH-2
  to GTH-4), as long as a published tube point has empty `values`.
- Where GTH-6 and GTH-7 are applied, as long as they hold for every converted part, assemblies
  included.
- The names of the run report's new fields, the sample's reasons as the page words them, the tube
  color, and what the build prints for TUB-5 and HND-1.

Four steps need a full build, or the real sources, and cannot run on the made-up files the tests
write. All four are the builder's, in the plan's checks; none is left for the owner to run.

- The four reference files of TCK-2. `references remake` writes into each the commit of the
  converter that made it, so they are made once the tube code is committed, and the test of their
  tube points (TCK-1) comes after them in the plan.
- The first full build's numbers (TCK-5), with TCK-4's count of 0.
- The proof of PGE-4 (PGE-5), on the page of a full build, once in the first plan. A headless
  browser that draws the page's pictures serves, as it did when the fault was found.
- The page the owner looks the tubes over on: the builder hands over the `review.html` of the
  second plan's full build.

## Amendments

### 2026-12-21: The groups of the review page's list open and close

After this spec was approved, while its first plan waited to be validated, the owner asked for more
on the review page's list: "in the next plan can we also make the categories collapsible?" PGE-3
gives the list a heading for each category and no more, so this is new. The page of the first plan's
full build shows why it is wanted. Its list holds 212 parts under 46 category headings, then 24
joints under "Joints", each with its notes under its name, and the way from Animal down to Plate is
long.

Words used in this entry:

- A **group** is one heading of the list with the buttons under it: a category with its parts
  (PGE-3), or "Joints" with the joints.
- A group is **closed** when only its heading shows, and **open** when its buttons show too.
- **What the page shows first** is what it draws when it is opened, before anything is pressed.
  Today, and after this entry, that is what the first button of the list names: the first part of
  the first category, or the first joint when the sample has no parts. A sample with neither parts
  nor joints has no button and no group, and the page shows nothing, as today.
- The button of what is shown is **marked**, as today: the page gives it the `aria-current`
  attribute, and the page's style tints a button that has it.
- **The second plan** is the tubes plan that "Left to the builder" names. The first, with PGE-3 and
  PGE-4, is merged.

This entry adds to PGE-3 and PGE-5. PGE-3 ends by keeping the grouping to a heading for each
category, anything more being its own work item. The owner asked for this much more in this work, so
that sentence gives way to this entry, and still holds for any grouping beyond it. The requirements
go in the second plan, as the owner asked. That plan was kept to tube work so that the owner can
read from it that no other point moved. These requirements change the page's own files, `review/`
and the page's style in `src/checks/review.rs`, and one step of `CONTRIBUTING.md` (PGE-8). None of
those makes a point or orders one.

What the entry is for, beside the spec's goals:

- **Goal:** the list is short when the page opens, so the way down to a category is short.
- **Non-goals:** remembering which groups were open, and any grouping beyond this entry (PGE-3).
- **Anti-goal:** a sampled part, a joint, or what TUB-5 found, that no press brings into sight.

Alternatives weighed:

- **Every group open when the page opens, with closing as the extra.** Rejected by the owner: the
  list would open as long as it is today.
- **Every group closed, the first too.** Rejected by the owner: the page shows the first part of the
  first category when it opens, and that part's button would be out of sight.
- **One group open at a time,** each opening closing the one before. Rejected: looking one part over
  against another of a different category would mean opening the two groups again and again.
  Session's call.
- **Remembering which groups were open** from one opening of the page to the next. Rejected: the
  page is one draft release's, looked over and put away, and it keeps nothing today. Session's call.
- **Groups opened and closed by a script of the page's own.** Rejected: the browser's own element
  does it, from the keyboard too, and tells a screen reader. Session's call.
- **No control for all the groups at once.** Rejected: see PGE-8.
- **A control that opens every group and none that closes them,** the page being opened again for
  that. The session's second draft. Rejected: a page opened again shows its first part, so the part
  or joint being looked at, and the stop it was turned to, are lost.

- **PGE-6** Each group opens and closes. A group is the browser's own element for a part of a page
  that opens and closes (HTML's `details`, with the group's heading as its `summary`). Pressing the
  heading then closes the group when it is open and opens it when it is closed, changes no other
  group, works from the keyboard as with the mouse, and tells a screen reader whether the group is
  open. No script of the page does any of that: the page sets only how the groups start, and what
  the controls of PGE-8 do. When the page opens, the first group of the list is open and every other
  group is closed. The first group is the one that holds what the page shows first. Owner's
  decision: "they should all be collapsed, except animals, since the review page defaults to the 1st
  part in that group". The session reads "animals" as whichever category comes first in the sample,
  since that is the one whose first part is shown; in the first plan's full build it is Animal. The
  rest of this requirement is the session's call, the browser's own element included:
  - The list is one run of groups: the categories in the order of PGE-3, then "Joints" when the
    sample has joints. "Joints" is a group like a category. It starts closed, unless the sample has
    no parts, when it is the first group.
  - Closing a group changes nothing of what is shown. The drawing and the text beside the list stay,
    and the button of what is shown is still marked when its group is opened again.
  - What stands above the first heading is in no group, so no closed group hides it: the page's
    title, the list of files the draft release must hold, what TUB-5 found, and last the controls of
    PGE-8.
  - The page remembers nothing: opened again, it starts as this requirement says.
- **PGE-7** Each heading says, after its name, how many buttons its group holds: the parts of a
  category, the joints of "Joints". A closed group then still says how much is in it. Session's
  call.
- **PGE-8** Right above the first heading the page has two controls. The first opens every group.
  The second leaves open only the group that holds the button of what is shown: it closes every
  other group, and opens that one when it is closed. They are there whatever the sample holds. They
  go with how the groups start (PGE-6), and stand or fall with that. Session's call. The page is
  there to be looked over before a draft is published, and on the first plan's page that would be a
  press on each of 45 closed categories and on "Joints". Two more things lean on the first control.
  The parts PGE-2 adds for their tubes, up to 30, and the four reference parts of TCK-2 beside them,
  lie in whichever categories they happen to have, and why a part was sampled is said under its
  button, which a closed group hides. And the owner knows a part by its number, not its category:
  with every group open the browser's own search finds a part's button as it does today. Whether a
  browser's search looks inside a closed group differs from one browser to the next, and none was
  tried for this entry, so a search made while groups are closed may find nothing for a part that is
  in the sample. The second control is the way back. With every group open the list is as long as it
  was after the first plan, and a page opened again shows its first part, so the part or joint being
  looked at, and the stop it was turned to, would be lost. `CONTRIBUTING.md`, in the first step of
  "To publish a draft", where it says to look over the parts and the joints, comes to say that the
  groups start closed, that the first control opens them all, and to press it before searching the
  page for a part by its number.
- **PGE-9** How PGE-6 to PGE-8 are shown done. The viewer's tests (PGE-5) hold the order of the
  groups, the categories and then "Joints"; how many buttons each has; which group is first, for a
  sample with parts and for one with joints only; that a sample with parts and no joints has no
  "Joints" group; and that a sample with neither has no group. The page makes its headings, its
  buttons and how the groups start from that same order, which is written where a test can load it
  without drawing, and builds on the grouping of PGE-3 and not on a second one beside it. Whether
  how many buttons a group has, and whether it starts open, are kept with the groups or worked out
  from them is the builder's. What only the page can show, the builder shows once, on the page of
  the second plan's full build, with a headless browser as PGE-5 used. In that showing a button is
  shown when a person could see and press it, and hidden when not. How the script reads that is the
  builder's, but not from a group's `open` attribute alone, and not from a button having a box: a
  browser may keep a box for a button inside a closed group. That was not tried for this entry, so
  the showing starts by reading its measure on the page as it opens, where the first step below says
  what is shown, and by saving a picture of the list as it opens and one with every group open, for
  the owner to see. A measure that reads the two alike is changed before the other steps lean on it.
  A press is one a person could make, with the pointer on something drawn; the first plan's script
  pressed its buttons from script, which acts on a button that is out of sight too. The showing is:
  - when the page opens, the buttons of one group are shown, the marked button is among them, and
    those of every other group are hidden;
  - the heading of a group that started closed, pressed, shows that group's buttons; one of them,
    pressed, shows its part; the heading, pressed again, hides them; and no other group changed with
    either press of the heading;
  - the first control of PGE-8 shows every button, and the second then hides all but those of the
    group that holds the marked button; with that group closed by its heading, the second control
    shows its buttons again;
  - with every group open, the page is no taller than its window, for a part and for the joint with
    the most stops, so the style this entry adds has not undone PGE-4, which no kept test holds;
  - the full build has nothing of TUB-5's to show, so the builder also opens one page that has: a
    copy of the full build's page with one made-up find written into the data the page carries, or a
    page built by hand from made-up sources with the bundled viewer, thrown away with the script
    either way. On it, what TUB-5 found is shown above the first heading with the groups as they
    start. The page the build's own test makes does not serve: it carries a stand-in for the viewer.

  No page with a sample of joints only, or an empty one, is opened: the tests hold which group is
  first, and the page starts from that order. The owner sees the same on the `review.html` the
  builder hands over. No kept test holds what the controls do, or that a group's heading is written
  so that the browser opens and closes it. Session's call, as in PGE-5. As there, the script that
  drives the browser is not kept in the repository, and the builder gives the owner the result with
  the plan's other checks. "Left to the builder" above lists four steps that need a full build; this
  showing is a fifth, the builder's like the others, among the second plan's checks.

Risks:

- **A part is harder to come upon.** Its button is out of sight until its group is open, and a new
  tube part nobody thought to look for is one of those. The first control of PGE-8 opens every
  group, and the publishing steps say so.
- **A search finds nothing for a part that is in the sample,** made while the part's group is
  closed, in a browser whose search skips closed groups. The publishing step says to open every
  group before searching (PGE-8).
- **What TUB-5 found goes unseen.** It is what the owner must read before publishing. PGE-6 keeps it
  above the groups, where no closed group hides it, and PGE-9 shows that once.
- **The style for the groups undoes PGE-4,** which stands in the same piece of style and has no kept
  test. PGE-9 reads the page's height again.

Left to the builder: how the run of groups is written, how a heading words its number, and what the
two controls of PGE-8 say and look like.
