# Draw the old names 32531 and 32532 the way round their bricks were

<!-- cspell:words rabevers -->

**Status:** draft.

**Work item:** `2026-12-31-renamed-bricks-turned-wrong`. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: TBL-4, which gives each old name the position and
rotation LDraw's file gives it, and TBL-5, which carries the previous release's old names forward as they are. For two
names neither does any longer (RDR-1, RDR-2). Every other requirement there stands.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. The owner
asked for the fault to be queued, and left the choices to the assistant session that wrote this spec. So every choice
here is the **session's call**, and the owner can change any of them while reviewing. **The builder** is whoever carries
this spec out, and **the handover** is their message to the owner when the work is done.

## Intent

This repository converts the LDraw brick library into a package of part data that a program opening a brick design
draws from. When LDraw replaces a part's number, it leaves a **redirect** under the old one: a small file, described
as `~Moved to <new name>`, that places the new part, maybe moved or turned. The converter copies that placement into
two of the package's files, `renames.json` and `lookup.json`, so that a design using the old name draws the new part
where the old one was.

Two redirects turn the new part when they should not:

| Old name | New name | The part | The redirect's file |
|---|---|---|---|
| `32531` | `32531a` | Technic brick 4 x 6 with an open center | Update 2022-05 |
| `32532` | `32532a` | Technic brick 6 x 8 with an open center | Update 2023-03 |

Both place it at the origin with the rotation `0 0 -1, 0 1 0, 1 0 0` (row by row), a quarter turn about the vertical
axis. A design that uses the old name gets the brick sideways, through its neighbors. In release 2.0.7 this shows in
published sets. The work item counted pairs of parts that reach 2 LDU or more into each other (an LDU is LDraw's unit,
0.4 mm). The build's own check, in RDR-7, counts otherwise and gives other numbers:

| Old name | Bricks | Set files | Pairs with the turn | Pairs without it |
|---|---|---|---|---|
| `32531` | 31 | 10030-1, 10179-1, 10256-1 | 97 | 1 |
| `32532` | 5 | 10179-1, 10256-1, both files of 21318-1 | 16 | 0 |

**The redirects are wrong, not the sets.** Before they were redirects, `32531.dat` and `32532.dat` held the bricks
themselves. Those files, published in Update 2004-04 and still in the library at Update 2020-02, face the same way as
today's `32531a` and `32532a`. The table compares each old shape with the new part, placed with and without the turn. A
corner of the old shape counts as on the new part when the new part has a corner in the same cell of a grid of 1 LDU
cubes, or in a neighboring one:

| Old name | Corners of the old shape on the new part, with the turn | Without it |
|---|---|---|
| `32531` | 16% | 99% |
| `32532` | 13% | 99% |

The boxes around old and new are the same without the turn, and 20 LDU apart with it. The old files came from a public
mirror of the library, `github.com/rabevers/ldraw-parts-library`, at commit `6c84326`. Both, and the script that
compared them, `audit.py`, are kept with the work item's reports, outside the repository, in the folder that
`yak work report-folder` prints.

**No other wrong turn was found.** The same comparison was made for each redirect whose old shape is in a copy of the
library from 2017, 2018 or 2020: 410 of them, 30 of which move or turn the part. Only these two fit clearly better
without what the redirect does. `audit.py` prints both shares for each of the 30.

## Goals, non-goals and anti-goals

**Goals:**

- A design that uses `32531` or `32532` draws the brick the way round the old file had it.
- When LDraw corrects its files, the converter follows LDraw again without a change here, and says that the correction
  can be removed.
- LDraw hears of the fault.

**Non-goals:**

- Looking for wrong turns on every build.
- Any other redirect.
- Listing the two in the release's change list, which does not cover changed placements today. PKG-3 of the
  converter's spec says a turn is in the renames table and the change list, but the list has only parts of the release
  before that are now old names, and these two already were. The renames table does show the change, and the handover
  gives the owner a sentence for the release's notes, saying that the two old names now draw their bricks unturned.

**Anti-goals,** failures even if it technically works:

- Any other name's entry in `renames.json` or `lookup.json` changing.
- A brick turned wrongly by the correction, once LDraw has corrected its file.

## Requirements

### The correction

- **RDR-1** A fixed list in `src/tables/renames.rs` holds the two old names. Each entry gives the new name, and the
  position and rotation LDraw's file is known to have wrong, which are those under Intent. When the old name's file is
  a redirect that places exactly that part with exactly that position and rotation, in no fixed color (LDraw's color
  16), the converter uses the origin and no turn instead. The numbers must be equal, with no tolerance, since they are
  whole numbers in the file. In every other case the converter uses what the file says.
- **RDR-2** The correction is made to the redirect's own step, before chains of renames are combined, so a name that
  leads to `32531` or `32532` comes out right too. None does in the pinned library, the one `sources/pins.json` names.
  The same correction is made to an entry carried forward from the previous release's `renames.json` because LDraw has
  deleted its file (TBL-5), since release 2.0.7 holds the wrong turns. A carried
  entry of another name, which led through one of the two and so has the turn mixed into its own placement, is not
  corrected; 2.0.7 holds none. The correction is made wherever the converter works out the renames from the library,
  not only in the `tables` command.
- **RDR-3** In `lookup.json` the two entries become `["r", "32531a"]` and `["r", "32532a"]`: `"r"` marks an old name
  drawn as another part, and a placement that moves nothing is left out. In `renames.json` each has position `0 0 0`
  and rotation `1 0 0, 0 1 0, 0 0 1`.

### Saying when an entry can go

- **RDR-4** An entry of the list is unused when neither the old name's file nor an entry carried forward for it matches
  RDR-1: the file is gone and no wrong turn was carried forward, is no longer a redirect that can be followed, or places
  another part or places it differently. An entry that matches is used, whatever then becomes of the name. An unused
  entry is reported with the old name and why. The `tables` command, and `build`, which runs the same step, print one
  line for each. It says to remove the entry from `src/tables/renames.rs`, and, when the file is there but places
  something else, to check first that what LDraw's file now says is right. The other commands that work out the renames
  print nothing, as they do today of files left out. `tables.json` and the run report, `run-report.json`, list the
  unused entries too. It does not fail the build. Nothing is said of an entry that is used.

### Tests and documents

- **RDR-5** Tests, on small made-up libraries as `tests/renames.rs` has them, show that:
  - each of the two names, with LDraw's wrong file, leads to its new part unmoved and unturned;
  - a rename that leads to one of them, with a placement of its own, keeps only its own placement;
  - with the file's turn changed or taken out, or with the file leading to another part, the file's own placement is
    used and the entry is reported;
  - with the file gone, a wrong turn in the previous release's table is corrected, and with a right one there, or no
    entry, the list's entry is reported;
  - another redirect with the same turn keeps it.

  A test of the run report shows that it lists an unused entry. The made-up libraries of other tests hold neither name,
  so the `tables` command reports both entries there. Tests that compare all it prints, or the whole of `tables.json`,
  as `tests/tables.rs` does, are changed to expect that.
- **RDR-6** `README.md` says, where it describes `renames.json` and `tables.json`, that two redirects are corrected and
  where unused corrections are listed. The step of `CONTRIBUTING.md` that says what to read in `run-report.json` before
  publishing names the new list. The readme inside the release's archive (`src/package/credits.rs`) says, where it
  describes `renames.json`, that two old names are placed otherwise than LDraw's files place them, and why.
  Comments in the code that say an old name is always placed as its file places it are corrected.

### How it is shown to work

- **RDR-7** Before the work is handed over, the `tables` command is run by the converter as it was and as changed, on
  the same inputs: the LDraw library and Rebrickable files that `sources/pins.json` names, one `shapes.json`, which
  the `shapes` command makes for the whole library, and as `--previous` the `renames.json` in the archive of release
  2.0.7, from this repository's GitHub releases. `renames.json` and `names.json`, from which `lookup.json` is written,
  differ in the entries of `32531` and `32532` and nothing else. No entry is reported as unused.

  The `overlap` command is then run on each result, with the pinned set models and the same solid grids (the cubes
  each part fills), which the `grids` command makes once for the whole library, since this change does not touch them.
  Each run's folder holds its own `names.json` beside those grids. The command counts pairs of parts that share a
  cube, however little, and only where their grids line up:

  | `overlap.json` | As it was | As changed |
  |---|---|---|
  | Overlapping pairs | 392 | 299 |
  | Of those, pairs with a `32531a` or a `32532a` | 93 | 0 |
  | Share of checked pairs | 0.3027% | 0.2307% |

  The first column is also what release 2.0.7 reports. The second was measured for this spec by running the command
  on an earlier build's grids, with the two turns taken out of `names.json` by hand. Every other overlapping pair stays
  as it is.

  That settles it, so the owner has no step to carry out before the work is accepted. Once the next release is out, one
  of the sets above, such as 10179-1, can be looked at in the designer, the owner's program that draws from this
  package: the open-centered bricks sit in line with their neighbors. The handover says so.

### Telling LDraw

- **RDR-8** The builder drafts a report to LDraw, in English, for the owner to post: which two files are wrong, the
  line each should have (`1 16 0 0 0 1 0 0 0 1 0 0 0 1 32531a.dat`, which places the part in no fixed color, at the
  origin, unturned; and the same with `32532a.dat`), and the evidence under Intent. It is kept with the work item's
  reports, outside the repository. The builder posts nothing, and the correction does not wait for LDraw.

## Alternatives considered

- **Only report it to LDraw.** The bricks stay sideways until LDraw publishes a corrected file and the pins move to it,
  and nobody here controls when.
- **Correct the two always, whatever LDraw's file says.** Less code, but if LDraw gives the old name another part or
  another placement, the list would override it and nothing would say so.
- **Fail the build when an entry is no longer used.** An unused entry does no harm, so it should not hold up a release.
- **Look for wrong turns on every build.** It needs old copies of the library, which are not among the pinned sources,
  and the search already made found only these two.
- **Keep the list in `by-hand/`.** Those files hold connection points and the angles at which joints stop, which are
  added often, with a command to record and a check for them. Two entries do not need that. The four prints
  drawn turned from their plain part are a list in the source too (`TURNED` in `src/tables/names.rs`).

## Risks

- **A design made since the redirects appeared, and lined up by eye with the wrong turn.** Its brick faces the other
  way after this. None of the sets checked shows it. Accepted.
- **Other wrong redirects.** For 46 that move or turn a part, no old shape was found, so their placement is untested.
  They stay as LDraw gives them. Accepted. One more, `s8`, a sticker that leads to `191936e`, matched its old shape
  poorly, 42% as placed and 79% under a half turn, but its file was redrawn in 2018 and its box is the same, so it is
  left alone.
- **LDraw turns `32531a` or `32532a` itself, and leaves the redirect as it is.** The redirect would then be right and
  the correction wrong, and RDR-4 would not notice. It is unlikely, since it would turn the part in every design that
  uses the new name. Accepted.

## Left to the builder

- The shape of the list in the code, the names of the new fields in `tables.json` and the run report, and the wording
  of the line RDR-4 prints.
