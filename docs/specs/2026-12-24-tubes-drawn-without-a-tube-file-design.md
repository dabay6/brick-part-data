# Place a tube point at tubes a part draws without a tube file

**Status:** draft.

**Work item:** `2026-12-21-tubes-drawn-without-a-tube-file`. No issue.

**Amends:** `docs/specs/2026-12-21-tube-points-under-parts-design.md` ("the tube spec"): its non-goal "Finding tubes
a part draws without a tube file", the sentence of HND-1 that says that work places none, and what TRL-2 has the
release's readme say of such tubes, and of a tube point and a socket at one mouth, with the reader's rule in GTH-5
(TXT-1). Every other requirement of it stands. GTH and HND numbers here are its.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. The owner
queued this work, and asked that it be done from the work item's record without more questions. So every choice here
is the **session's call**, made by the assistant session that wrote it, unless it says "owner's decision". The owner
can change any of them while reviewing.

## Intent

A **release** of this project is data about brick parts, made from the LDraw part library. For each part that has any,
it lists **connection points**: places where another part joins. A brick designer that reads the releases (**the
designer**) uses them to snap parts together.

Under a part two or more studs wide stand hollow round **tubes**, between the places where studs go in. A stud also
fits inside a tube, half a stud off the usual places. Release 2.0.2 began to list a **tube point** for each. The build
finds a tube by the LDraw file that draws it: `stud4.dat` or one of 13 others, the **tube files**. Some parts draw
their tubes from loose cylinders and rings, or from files that hold a piece of a tube. Those tubes get no point, so a
person who builds a set cannot put a stud there.

On four wing plates, `54383`, `54384`, `50304` and `50305`, it does more harm. The Shadow Library, which most
connection points come from, lists two tubes of each wing as ordinary sockets. The designer takes an ordinary socket
without being asked, so these wings land half a stud off. The designer has a rule for this: while the person has not
asked for tubes, it does not land on a socket that has a tube point at its mouth and another ordinary socket beside
it. That rule cannot work here, because the tube point is missing.

This work places the missing points by hand, in `by-hand/points.json`. That file has taken tube points since the tube
spec (HND-1), and a build adds them to the parts.

**The bar** is the owner's, from the tube spec: a set can be built step by step as its instructions print it. A real
tube left out is the failure that bites. A tube listed where no stud fits costs less, since the designer takes a tube
only when asked.

**Terms used here:**

- **LDU** is LDraw's unit, 0.4 mm. A stud is 6 LDU in radius and 4 high, and 20 from the next. LDraw's -y is up.
- A tube's **bore** is the hole inside it, 6 LDU in radius. Its **mouth** is the middle of its open end.
- An **ordinary socket** is a connection point where a stud goes in: type `cyl`, `gender` `F`, its first section round
  and 6 in radius. It has a line, which starts at its `position` and runs toward minus Y of its `orientation`. For most
  the start is the mouth. When its `caps` is `A` the start is closed, and the mouth is the far end. The tube spec knew
  only the first kind. The two sockets of each wing plate named above are of the second: on `54383` one starts at
  `[10, 4, -20]`, inside the part, and opens at `[10, 8, -20]`, at its underside.
- A tube is **whole** when its bore and its rim go all the way round, and **cut** when a wall of the part, or a missing
  piece, interrupts them.
- A part's **solid grid** is a file of the release that says which cubes, 1 LDU wide, the part fills.
- An **assembly** is an LDraw part made of other parts. A part gets the points of every part it holds (**inherits**
  them), those placed by hand included.
- An **entry** is what `by-hand/points.json` holds for one part: its name, a `note` on how its points were placed, and
  the points.
- The **review page** is a page a build makes, on which the owner looks at drawn parts before publishing a release. It
  always has every part whose entry is new or changed since the release before.
- **The count** is a search made on 2026-12-24 with throwaway scripts, on release 2.0.5 and LDraw update 2026-11.
  Nobody has looked at its finds on a drawn part. The scripts and their rows are not in the repository. They are in the
  folder `recon/` of the work item's report folder, which `yak work report-folder` prints. There `candidates.json` has
  one row for each candidate below: the part, the mouth, the direction into the tube, its length in LDU, whether it is
  whole or cut, and whether the part inherits it. The length joins the pieces of 6 LDU radius that follow each other
  from the mouth, since five parts (`3049a`, `3137`, `4320`, `43720` and `43721`) draw their bore in several.
  `left-out.json` has the 178 cut tubes of the table's third row.
- **The converter** is this repository's program, which makes a release. A **converted** part is one the release has.
- A **full build** is its `build` command run on the real sources: the files of the sources release that
  `sources/pins.json` names, and an unpacked earlier release to compare with. It takes about 20 minutes, and writes
  the release, the review page and `run-report.json`, the **run report**. `CONTRIBUTING.md`, under "Releasing", says
  what the run report holds.
- **The builder** is whoever writes this spec's plan and carries it out. The **live check** is the builder's run of the
  finished work before the owner's, as `.claude/rules/yak/live-check.md` says, with its results in an evidence file.

## What the count found

It looked for a bore 6 LDU in radius with a rim from 6 to 8, drawn with LDraw's own cylinder and ring files (`4-4cyli`,
`4-4ring3` and their like, whole or in part), alone or inside another file, that has an ordinary socket of the same
part half a stud off, facing the same way, and no tube point at its mouth. "A socket at the mouth" in the table is an
ordinary socket whose `position` is the tube's mouth. The wing plates' sockets start at the other end, so their tubes
are in the first row.

| Tubes | Count | On parts | How many a stud would hit | Here |
|---|---|---|---|---|
| Whole | 172 | 41 | 3 | placed |
| Cut, at least half drawn, nothing solid near the middle | 180 | 77 | 67, by up to 19 in 100 of the stud | placed |
| Cut, at least half drawn, something solid near the middle | 178 | 66 | all, most by 15 in 100 or more | left out |
| Less than half drawn, with no ordinary socket at the mouth | 74 | 38 | not measured | left out |
| Whole, with an ordinary socket at the mouth facing the same way | 13 | 9 | none | placed |
| Cut, at least half drawn, the same | 3 | 2 | none | placed |

"Near the middle" is within 4 LDU of the tube's line, inside the bore or right before the mouth. The fourth column
puts a stud, 4 LDU deep, in each tube and compares it with the part's solid grid. For scale, a stud hits the part in
266 of 3,033 tubes that the build finds itself, in a random sample of parts.

The last two rows, on `30183`, `41761`, `42021`, `5518`, `57792`, `6065`, `67361` and `6051c01` to `6051c04`, are
tubes the Shadow Library gives as ordinary sockets. By GTH-5 such a tube has a tube point too, and the designer's rule
for the wings needs it there as well. The count also finds two studs of the tree `2518c01` in this way. They are no
tubes, and are not in the table.

The four rows marked "placed" are **the candidates**: 368 tubes on 124 parts. Of those parts, 18 are assemblies that
inherit all of theirs from another of the 124. So 106 parts need an entry, with 344 points between them. Another 13
converted parts, assemblies that hold `422`, `3137` or `60474`, inherit points too: `122c01` to `122c07`,
`3137c01` to `3137c05`, and `61485c01`. The last section lists the 124. The two halves of the boat bows
`6051c01` to `6051c04` are not converted, so each of the four has an entry of its own.

## Goals, non-goals and anti-goals

**Goals:**

- Each candidate that proves to be a real tube on the drawn part has a tube point in the next release.
- The four wing plates have a tube point at each of the two tubes that are listed as ordinary sockets.
- No other point of any part changes.

**Non-goals:**

- The tubes the count's table leaves out. One that a set needs can be placed by hand later.
- Round holes with no ordinary socket beside them, such as Technic holes and the holes in hats and animals.
- The 2,582 places, mostly under large bricks and plates, where the tube spec's own count found no cylinder at all.
- Changing the converter, or the ordinary sockets the wing plates have.
- Changing the designer. It takes the points by moving to the release that has them. The wings also land a plate too
  high when upside down. That has another cause, and stays with the designer.
- A release of its own. The points ship with the next release, which the owner starts.

**Anti-goals,** failures even if it technically works:

- A tube point at something that is no tube, kept because a script found it and nobody looked.
- A point in a release that has moved, changed or gone because of this work.

## Requirements

### The points

- **DRW-1** `by-hand/points.json` has an entry with a tube point for each candidate, on the part that draws it, but
  for those DRW-3 takes out. An assembly that inherits its points gets no entry. Each point is written as HND-1 and
  `by-hand/README.md` say: the mouth as `position`, minus Y of the `orientation` pointing into the tube, a y direction
  as long as the tube is high over 4 LDU, and empty `values`. The builder may draft the entries with a throwaway script
  from `candidates.json`. The plan carries every entry in full, so it does not depend on that file. If the file is gone
  before then, `rings.py`, run as its first lines say, and the rules above make it again.
- **DRW-2** The four wing plates have at least these, each with `[1, 0, 0, 0, 1, 0, 0, 0, 1]` as `orientation`. They
  are whole tubes, read from the parts' files:

  | Part | Mouths |
  |---|---|
  | `54383` | `[10, 8, -20]` and `[-10, 8, 40]` |
  | `54384` | `[-10, 8, -20]` and `[10, 8, 40]` |
  | `50304` | `[10, 8, -40]` and `[-10, 8, 20]` |
  | `50305` | `[-10, 8, -40]` and `[10, 8, 20]` |

- **DRW-3** The builder looks at every part with an entry on a review page built with this work, from the side its
  tubes open to. A point stays when it stands at the open end of a round bore that a stud could be pushed into, with
  the point's direction into the bore. It comes out when what is drawn there is something else, such as a hole for a
  pin or a lamp, or when a stud plainly cannot go in. When in doubt it stays, by the owner's bar. A position,
  direction or length that is off is corrected. The page draws a point as a ball with a line along plus Y of its
  `orientation`. So the line of a right tube point stands out of the mouth, away from the tube. The line has one length
  for every point: a tube's length is checked against the part's LDraw file, for the five parts named under "The
  count" and wherever the drawn tube does not look as long as its entry says. A corrected point is looked at again.
  Three whole tubes need a close look, since a third of the stud would hit the part: the one at `[0, 56, 0]` of the
  motor case `u9327c01`, and the same tube in `21980` and `21980c01`, which inherit it.
- **DRW-4** An entry's `note` says that its points are at tubes the part draws without a tube file, and whether they
  are whole or cut. When a candidate of the part was taken out, the note says which and why. A part that loses all its
  candidates has no entry. The section "Placing a tube point" of `by-hand/README.md` gets a list of those parts, with
  why, so nobody has to look again. With no such part, it gets none. (`without`, in
  `by-hand/points.json`, does not take tubes, and changing that would be a change to the converter.)
- **DRW-5** `by-hand/sources.json` has the files of each new part, written by the `by-hand record` command.

### What the documents say

- **TXT-1** The release's readme (`TUBES` in `src/package/credits.rs`) changes as follows, and `tests/credits.rs`
  checks both:
  - It says that a tube a part draws without a tube file has a point when it was placed by hand, marked `added`, and may
    be missing otherwise.
  - It tells a reader today to take a tube point and an ordinary socket at one mouth, facing the same way, as one place,
    the socket's, which it takes without being asked. A reader that does so puts the wings half a stud off. The readme
    comes to say what the designer does. The two are one place. When the part has another ordinary socket beside it,
    that place is a tube's, and a reader takes it only when the person asks. With none beside it, it stays the
    socket's. A socket is beside it when its mouth is less than 20 LDU away, it faces the same way, and it has no tube
    point at its own mouth. (Those round a tube are 10 LDU off in both level directions, so about 14 LDU away.)
  - It says how to compare a socket whose `caps` is `A`: both its mouth and its direction are turned round. Its mouth is
    its line's far end, and a stud enters it along plus Y of its `orientation`, not minus Y. So on `54383` the socket
    that starts at `[10, 4, -20]` and the tube point at `[10, 8, -20]` have one mouth and face the same way.
  - The number of such pairs ("Some 650") goes, since this work changes it.
- **TXT-2** This repository's `README.md` already says that such a tube has a point only when one is placed by hand,
  and stays as it is.

### Checks

- **CHD-1** A test in `tests/by_hand_points.rs` holds the names of the parts that have tube points placed by hand, how
  many points they have together, and the eight points of DRW-2 in full. So a point lost by a later edit fails the
  tests. The test there that wants `mirror` on every point
  (`every_point_has_the_values_its_mates_pair_by`) fails for a tube point today, which carries no values. It is changed
  to pass over them.
- **CHD-2** Once the entries are final, the builder runs a full build from the sources `sources/pins.json` names, with
  release 2.0.5, or a later one if there is one, as the release before. The numbers of that release are in
  its own `run-report.json`, a file beside the archive on its GitHub release. The build passes, and its run report shows:
  - as many parts given points by hand as before, plus the new entries, and none of the new ones stale or lost, as
    `by-hand/README.md` explains those words;
  - no tube point placed by hand left out as a repeat (HND-1);
  - `other_points.parts` 0, the number of parts whose points other than tube points changed, and no joint added,
    removed or changed in `changes.json`;
  - none of the new points under `points_off_part`, the points that are not at their part's surface;
  - more tube points than the release before by as many as the entries give, counting each part that inherits them.

  When the release before was built from other code or sources than this branch starts from, the builder says which of
  these differ for that reason.
- **CHD-3** The builder's report to the owner, the live check's evidence file, lists every candidate taken out or
  corrected, with why. The owner looks at the parts on the review page before publishing, as for every release.

## Alternatives considered

- **Teach the converter to find a tube by its shape.** It would find tubes that LDraw adds later. Rejected: it needs a
  rule to tell a tube from a Technic hole or the hole in a hat, and more code to keep, for about 124 parts. Someone
  would still have to look at what it finds.
- **Add `stud4o` and `stud4od`, files that draw a bore alone, to the tube files.** Rejected: it reaches 38 of the 172
  whole tubes, and also puts tube points in hats and animals.
- **Mend the wing plates in the designer.** Rejected: its rule for such a socket is there already, and lacks only the
  tube point. The part does draw a tube there, so the gap is in this data.
- **Place only the wing plates' points.** Rejected: the owner queued the tubes drawn without a tube file as a whole,
  and the rest go the same way for little more than the time to look at them.
- **Place all 358 cut tubes that are at least half drawn and have no socket at the mouth.** The owner's decision in the
  tube spec points this way: a tube is listed even when something fills it, since telling whether parts overlap is the
  reader's work. Not taken for the 178 more: that decision was about tubes the build finds by itself, where leaving one
  out takes a rule in the converter. Here each point is placed on purpose, 47 more parts would need a look, and the
  part reaches to within 4 LDU of the middle of each. A stud goes into the part at 67 of the 180 cut tubes that are
  placed too, but only at its edge. The owner was asked about these 178 and left the choice to the session. One that a
  set turns out to need can be added by hand later.
- **Add the files that hold a piece of a tube** (`2-4stud4`, `3-4stud4` and the like) **to the tube files.** The build
  would then find their tubes by itself, later ones too. Rejected: they draw 79 of the 368 candidates, so most would
  still be placed by hand, the wing plates' among them. They also draw 127 of the 178 cut tubes left out and 26 that are
  less than half drawn, and the build could not tell these apart.

## Risks

- **A point at something that is no tube.** DRW-3 has every part looked at, and the owner sees them again on the
  review page. With tubes off, the designer does not offer the point.
- **A real tube is still missing:** one the table leaves out, or one the count could not see because no ordinary
  socket is beside it, or because it is drawn face by face. The readme says so (TXT-1), and one more entry mends it.
- **A tube that LDraw adds later in this way is not found.** Accepted: that is the price of placing by hand.
- **LDraw changes a part.** The build reports its entry as stale, or as lost when the part is gone, as for every point
  placed by hand. When LDraw comes to draw the tube with a tube file, the build prints that the entry repeats it.
- **The wings still land wrong in the designer.** That its rule covers them was read from its spec and code, not run.
  The points are right either way, and the designer's own item on the wings stays open until it has tried them.

## Left to the builder

- The words of the notes and of the documents' sentences, and the order of the entries, in keeping with the file.
- Whether the points go in with one commit or several.
- How to go through the parts on the review page.

## The candidates by part

The 106 parts that need an entry, with the number of tubes where it is more than one:

`11213` (8), `11290` (3), `11833` (4), `12622` (2), `12622p01` (2), `12622p02` (2), `14181` (4), `17485`, `22391`,
`22888` (4), `2350a`, `2350b`, `2350c`, `24599` (2), `2680a` (4), `2680b` (4), `2681` (4), `27191c01`, `2856` (6),
`28738` (2), `2904`, `29115` (2), `2928`, `30183`, `30246`, `3049a`, `3137`, `3396`, `3544` (2), `35443` (4), `35446`
(8), `3545` (2), `41767`, `41768`, `41769a`, `41769b`, `41770a`, `41770b`, `41948` (4), `42021` (2), `422`, `42862`,
`4320`, `43720` (2), `43721` (2), `44665` (3), `46524` (2), `47122` (21), `47397` (2), `47398` (2), `47405` (4),
`47407` (2), `47432` (2), `47452`, `47454` (2), `47846` (3), `47855` (9), `48165`, `48169`, `48170`, `48171`, `48172`,
`48205` (3), `48208` (3), `49612` (2), `49743`, `49949` (6), `50304` (2), `50305` (2), `52040` (12), `54383` (2),
`54384` (2), `54929c01`, `5518`, `5651` (2), `57792` (2), `58124c02`, `60474` (4), `6051c01` (2), `6051c02` (2),
`6051c03` (2), `6051c04` (2), `6061b` (6), `6065`, `6222` (8), `62501c01`, `6259` (3), `65426`, `65429`, `67361`,
`74569` (4), `74569p01` (4), `76795` (2), `78443`, `78444`, `80015` (2), `87081` (4), `87559`, `89523` (8), `91405`
(49), `92340` (8), `95188`, `98286`, `t1001c01` (21), `u9251`, `u9327c01`.

The 18 assemblies that inherit theirs:

`21980`, `21980c01`, `26910`, `2928c01`, `2928c02`, `41761`, `4320c01`, `4320c02`, `4320c03`, `4320c04`, `4320c05`,
`47643`, `49743c01`, `58118`, `6061a`, `60656`, `98286c01`, `u9158`.
