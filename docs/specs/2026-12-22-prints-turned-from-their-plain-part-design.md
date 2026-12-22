# Draw prints that are turned from their plain part the right way round

**Status:** draft.

**Work item:** `2026-12-18-prints-turned-from-their-plain-part`. No issue.

**Amends:** `docs/specs/2026-12-17-names-that-reach-a-shape-design.md`: NAM-2 and PTP-2, which say a print adds no
position or rotation of its own (four now add a rotation: TRN-1, TRN-2), and CHK-13, which never fails the build
(it now can, for those four only: TRN-4). And `docs/specs/2026-12-14-part-data-converter-design.md`: RUN-2 (the
build has one more reason to fail, TRN-4). Every other requirement of both stands, and requirement numbers not
defined here (CHK, LKP, NAM, PTP) are the first spec's, but for CHK-7, which is the second's.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. A choice
marked **session's call** was made by the assistant session that wrote this spec, not by the owner, who can change
it while reviewing.

## Intent

This repository converts the LDraw brick library into a package of part data that a program opening a brick design
draws from. A **print** is a part with decoration on it, such as `30231p02`. Its **plain part** is the same part
without decoration, `30231`. The package draws a print as its plain part, blank, on purpose: a **stand-in**. The
file `lookup.json` says, for every name a design can use, which part to draw, and may add a **placement**: where
that part sits and how it is turned, in the name's coordinates.

A print's own file is taken to be drawn about the same origin and the same way round as its plain part's, so a
stand-in gets no turn for being a print (PTP-2). For four prints that is false. LDraw drew them turned, so the
blank part faces the wrong way in a design that uses one. The owner found the first two while checking release
2.0.0.

| Print | Plain part | The turn that makes the plain part fit |
|---|---|---|
| `30230p02` | `30230`, a large insect wing | half a turn about z |
| `30231p02` | `30231`, a small insect wing | half a turn about z |
| `98127pd7f` | `98127`, a short torso for a toy figure with an extension on one side | half a turn about y |
| `309p02` | `309`, a 32 x 32 road baseplate | a quarter turn about y |

The check there is today (CHK-13) compares only the boxes around the two shapes, with 4 LDU allowed (an LDU is
LDraw's unit, 0.4 mm). It lists the two wings and cannot see the other two.

The owner's words for what matters: "The parts matter the prints don't." The blank part must sit where the real
part would, facing the same way. That it is blank is fine.

Three more words from the names spec are used below. A **rename** is an old name that LDraw has replaced by another
part, with a placement of its own. Following a name through renames, and from a print to its plain part, is its
**chain**; where the chain stops, the part it draws and how that part is placed, is the name's **end** (NAM-2).

**The scan** is a throwaway search made on 2026-12-22 for other such prints. It compared the surfaces of all 8,132
prints with those of their plain parts, under every right-angle turn. It found these four and no more. What it did,
and what it could not see, is under "A possible later idea".

## Goals, non-goals and anti-goals

**Goals:**

- The four prints draw their plain part facing the way the print's own file does.
- If LDraw later redraws one of them the usual way round, the build stops instead of turning a part wrongly, or, when
  so much else changed that it cannot tell, says that the turn is in doubt.
- The idea of searching for such prints on every build is written down, for the day it is needed. Owner's request.

**Non-goals:**

- Showing a print's decoration. Owner's decision.
- Searching for turned prints in the build. Owner's decision: a fixed list is enough for four.
- The 103 other prints whose surface differs from their plain part's. No right-angle turn makes them fit, with or
  without a shift, so they are not turned prints. By their names they look like differences of mold or modeling;
  nobody looked at them one by one. Session's call.
- Changing how CHK-13 compares boxes, or its limit. Session's call.
- Changing the format of the lookup, or any program that reads it (see Risks).

**Anti-goals,** failures even if it technically works:

- A print drawn the wrong way round because of an entry in this list.
- Any other name's entry in the lookup changing.

## Requirements

### The turns

- **TRN-1** A fixed list in the converter's source, beside the rule that finds a print's plain part
  (`src/tables/names.rs`), gives each of these prints a rotation. It is the matrix that takes a point of the plain
  part to the print's coordinates, row by row, as the lookup's placements are written:

  | Print | Rotation |
  |---|---|
  | `30230p02` | -1 0 0, 0 -1 0, 0 0 1 |
  | `30231p02` | -1 0 0, 0 -1 0, 0 0 1 |
  | `98127pd7f` | -1 0 0, 0 1 0, 0 0 -1 |
  | `309p02` | 0 0 -1, 0 1 0, 1 0 0 |

  The list holds only turns, with no shift, since none of the four needs one. That it is a fixed list is the
  owner's decision; where it is kept is the session's call.
- **TRN-2** A listed print's stand-in is placed with its rotation. When the chain to the plain part goes through a
  rename, the listed rotation applies outside the rename's own placement: the rename places the part, and the
  listed rotation then turns the result. A name that is a rename to a listed print gets the turn too, combined with
  its own placement as NAM-2 combines any chain.
- **TRN-3** The lookup entry of each of the four is then `["p", <plain part>, <placement>]`, a form LKP-2 already
  allows. For example, `30231p02` becomes `["p", "30231", [0,0,0, -1,0,0, 0,-1,0, 0,0,1]]`. Whatever reads where
  names end inside the build, such as the overlap check (CHK-7), follows the turn as it follows a rename's. On the
  same sources, the only entries that change are those of the four and of names that lead to them.

### The check

- **TRN-4** The step that makes CHK-13's comparison (the `prints` command, which a full build also runs) measures
  each listed print that stands in as a plain part. A placement's **share** is the share of the corners of the plain
  part's triangles that, placed so, each lie within 0.5 LDU of some corner of the print's own triangles, measured in
  a straight line. Only that direction is measured, since the decoration gives the print corners of its own. The
  step works out two shares: as the print's end places the plain part, and as it would be placed without the listed
  rotation. Then:

  - When the share as turned is 95% or more, the turn is right, and nothing is said.
  - When it is under 95% and the share without the turn is at least 20 percentage points higher, the print is no
    longer turned. The command fails, and so does the build, after everything is written, as for the other checks
    that fail it.
  - Otherwise, something was redrawn and the shares do not settle which way the print faces. The turn is still
    applied, and that is reported, but does not fail.

  So only a turn shown to be wrong stops a release. One in doubt is reported, as a stale reference is
  (`references/README.md`). The rule, the measure and its numbers are the session's call. Measured on LDraw update
  2026-11:

  | Print | Share as turned | Share without the turn |
  |---|---|---|
  | `30230p02` | 100% | 41% |
  | `30231p02` | 100% | 41% |
  | `98127pd7f` | 100% | 28% |
  | `309p02` | 100% | 42% |

  The throwaway script that measured these counted each distinct corner once and compared along each axis rather than
  in a straight line (`fit.py`, kept with this work item's reports, outside the repository), so the build's figures
  may differ slightly. The command reads where names end from the build's folder, so the folder must come from the
  same converter. A full build's always does.
- **TRN-5** For each turn that fails or is reported by TRN-4, the step prints one line that names the print and its
  plain part and gives both shares. For one that fails, the line also says to correct or remove the print's entry in
  `src/tables/names.rs`. Session's call.
- **TRN-6** A listed print has one line saying why its turn was not checked, and does not fail the step, when:

  - it no longer stands in as a plain part by itself, for example because its file is gone, it is no longer described
    as printed, its plain part has no shape or is gone (the print is then drawn as its own shape), or LDraw made
    the name a rename, which is then placed as the renames table says. No listed turn is
    applied to it. For a rename, the line names the part it leads to and says that the entry may have to move to that
    name; or
  - its own file does not resolve. CHK-13 lists such a print already, and that line is enough.

  Session's call.
- **TRN-7** `prints.json`, and with it the run report, holds what TRN-5 and TRN-6 print, and nothing for a turn that
  is right. Session's call.

### Tests and documents

- **TRN-8** Tests, on small made-up libraries as the other tests use, show that:
  - each of the four names ends with its listed rotation, and another print of the same plain part has none;
  - the turn combines with a rename on the way to the plain part, and with a rename that leads to the print, each
    tried with a placement that would come out differently in the wrong order;
  - a right turn passes with nothing said; a print that fits much better without its turn fails the
    `prints` command with TRN-5's line; one in doubt has its line and does not fail;
  - a listed print the library does not hold, or whose file does not resolve, has its line and does not fail.
- **TRN-9** The repository's `README.md` says, where it describes the `prints` command and what fails a build, what
  TRN-4 adds. The step of `CONTRIBUTING.md` that tells the owner what to read in `run-report.json` before publishing
  names the listed prints whose turn is in doubt or was not checked. Comments in the code that say a print adds no
  rotation, or that the check never fails, are corrected.

### How it is shown to work

- **TRN-10** Before the work is handed over, the converter as it was and as changed are both run on the files of the
  sources release that `sources/pins.json` names. They are downloaded as the step "Fetch the sources" of
  `.github/workflows/build.yml` does it, and built as the repository's `README.md` says for the `build` command, both
  times against the same previous release, as that workflow does, so that carried renames are compared too. The two
  lookups differ only as TRN-3 says, and the `prints` command passes and says nothing of the four. A test run with the
  four entries left out, or their turns undone, gives the shares without the turn, to compare with TRN-4's table. The
  box check no longer lists the two wings.

  The owner's look comes last. The builder makes a small LDraw design file holding each of the four prints, unturned,
  beside its plain part. The owner opens it twice: in a viewer that draws the LDraw files themselves, which shows how
  each print really faces, and in the designer, a separate program of the owner's that draws from this package, with
  the package built from this branch. In the designer each print is blank, and faces as it does in the viewer: turned
  from the plain part beside it. If the designer cannot take a package that is not released, this look waits for the
  next release, and the handover says so. Session's call on how the look is done.

## A possible later idea

Not part of this work. If turned prints keep turning up, the build could look for them itself. The sign to take
this up is a new turned print found by someone after this work, since each one found by eye suggests others that
were not.

**How the scan worked.** It spread 1,500 sample points over the surface of each print and of its plain part, and
gave the pair a score: the share of one part's samples that lie on the other part's surface, taking the smaller of
the two directions. "On" meant in the same or a neighboring cell of a grid of small cubes. It scored each pair as
drawn today and under the 23 other right-angle turns about the origin. A print whose score rises to about 1 under a
turn is a turned one. An earlier, coarser pass also tried the 24 mirrored placements. The 107 prints that scored
under 0.995 as drawn were tried once more under every turn and mirror with the centers of the two boxes lined up,
which would find a print that is also shifted.

**What it found.** The four prints above went from between 0.52 and 0.94 to 1.000 in the finer pass. None
needed a mirror or a shift. The other 103 of the 107 fitted no better under anything tried.

**What it cost.** The finer pass took 2 minutes 26 seconds on 16 threads, the coarser one 39 seconds. The computer
that builds releases was not timed.

**What it could not see.** Turns at other angles. Differences smaller than its cubes, whose side was 1/400 of the
part's reach from the origin and at least 0.4 LDU in the finer pass, and 1/150 and at least 0.5 LDU in the others, or
so slight that few samples land on them.

**What a build that searches would need** beyond the scan:

- A rule for when a turn is sure enough to report: a score near 1, well above the score as drawn, and a choice when
  two turns fit equally well because the part is symmetric.
- It should report what it finds and leave the list to a person, rather than turn parts by itself.
- It should report only prints that a turn makes fit. Listing all that differ would repeat the same 103 on every
  build and hide a new one among them.

## Alternatives considered

- **Search for turned prints on every build.** It would catch new ones, but it is much more code than four known
  cases need, with thresholds to choose and defend. The owner chose the list, with the search written down above.
- **Work out each print's turn while building, with no list.** The same search, and it would change what ships with
  nobody looking.
- **Publish the four prints' own shapes, decoration included.** They would then face the right way with no turn, but
  four prints would show decoration while all others are blank, and the owner put decoration out of scope.
- **A list with no check.** Smaller, but when LDraw redraws a listed print the usual way round, the list itself
  would turn it wrongly, and nothing would say so.
- **A check that only reports.** Nothing else in the build would then stop a part known to be turned wrongly from
  being released. TRN-4 reports a turn that is only in doubt, and fails one that the shapes show to be wrong.
- **Check the turns with the box comparison there is.** A square baseplate has the same box after a quarter turn,
  so it cannot check `309p02`.
- **Keep the list in `by-hand/`.** Those files hold points and stops that are added often, with their own commands
  to record and check them. Four fixed rotations do not need that.

## Risks

- **LDraw redraws a listed print the usual way round.** The plain part then fits far better without the turn, even if
  some of the mesh changed too, so TRN-4 stops the build, and TRN-5 says what to change. If most of the mesh is new as
  well, the turn is only reported as in doubt. The cost is that a release waits for a small edit, to the entry and to
  the test that holds it (TRN-8).
- **LDraw redraws a listed print some third way, or models it anew.** Neither placement fits well, so the build goes
  on with the listed turn, right or wrong, and reports it. The owner reads that before publishing (TRN-9). A third way
  does not pass for right: `309p02` with its quarter turn the other way has a share of 70%.
- **LDraw gives a listed print a new name.** The new name is not in the list, so it draws the wrong way round again,
  and so does the old one, until the entry is moved. TRN-6's line says so. Accepted: following it by itself is more
  than four names need.
- **A turned print the scan could not see, or a new one in a later LDraw update.** It is drawn the wrong way round,
  as today, until someone notices. Accepted by the owner's choice of a fixed list.
- **A program that ignores the placement of a stand-in.** It would draw the four as it does today. The form is not
  new: 133 of the 8,565 stand-in entries in a local build of release 2.0.1 already carry a placement, and the
  package's readme describes it. (Those entries are more than the 8,132 prints scanned, since renames that lead to a
  print are among them.) The programs themselves are not in this repository, so TRN-10 ends with a look in one.
- **Existing designs change.** The four parts turn in designs already made, to face as their files say. The
  release's change list does not show it, since it lists changes to parts and not to placements. For four names, a
  sentence in the release's notes is enough, if the owner wants one. Session's call.

## Left to the builder

- The shape of the list in the code, and the names of the new fields in `prints.json`.
- How corners near each other are found quickly, and whether a repeated corner counts once or each time.
- The exact wording of the lines of TRN-5 and TRN-6.
- How the tests try a turn that is wrong, given that the list is fixed.
