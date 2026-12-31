# Draw the old names 32531 and 32532 the way round their bricks were

<!-- cspell:words rabevers -->

**Status:** draft.

**Work item:** `2026-12-31-renamed-bricks-turned-wrong`. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: TBL-4, which gives each old name the position and
rotation LDraw's file gives it. For two names it no longer does (RDR-1). Every other requirement there stands.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. The owner
asked for the fault to be queued, and left the choices to the assistant session that wrote this spec. So every choice
here is the **session's call**, and the owner can change any of them while reviewing.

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
published sets. Counting pairs of parts that reach 2 LDU or more into each other (an LDU is LDraw's unit, 0.4 mm):

| Old name | Bricks | Set files | Pairs with the turn | Pairs without it |
|---|---|---|---|---|
| `32531` | 31 | 10030-1, 10179-1, 10256-1 | 97 | 1 |
| `32532` | 5 | 10179-1, 10256-1, both files of 21318-1 | 16 | 0 |

**The redirects are wrong, not the sets.** Before they were redirects, `32531.dat` and `32532.dat` held the bricks
themselves. Those files, published in Update 2004-04 and still in the library at Update 2020-02, face the same way as
today's `32531a` and `32532a`. Compared with the new part, placed with and without the turn:

| Old name | Corners of the old shape on the new part, with the turn | Without it |
|---|---|---|
| `32531` | 16% | 99% |
| `32532` | 13% | 99% |

The boxes around old and new are the same without the turn, and 20 LDU apart with it. The old files came from a public
mirror of the library, `github.com/rabevers/ldraw-parts-library`, at commit `6c84326`.

**No other wrong turn was found.** The same comparison was made for each redirect whose old shape is in a copy of the
library from 2017, 2018 or 2020: 410 of them, 30 of which move or turn the part. Only these two fit clearly better
without what the redirect does.

## Goals, non-goals and anti-goals

**Goals:**

- A design that uses `32531` or `32532` draws the brick the way round the old file had it.
- When LDraw corrects its files, the converter follows LDraw again without a change here, and says that the correction
  can be removed.
- LDraw hears of the fault.

**Non-goals:**

- Looking for wrong turns on every build.
- Any other redirect.
- Listing the two in the release's change list, which does not cover changed placements today. The handover gives the
  owner a sentence for the release's notes instead, saying that the two old names now draw their bricks unturned.

**Anti-goals,** failures even if it technically works:

- Any other name's entry in `renames.json` or `lookup.json` changing.
- A brick turned wrongly by the correction, once LDraw has corrected its file.

## Requirements

### The correction

- **RDR-1** A fixed list in `src/tables/renames.rs` holds the two old names. Each entry gives the new name, and the
  position and rotation LDraw's file is known to have wrong, which are those under Intent. When the old name's file is
  a redirect that places exactly that part with exactly that position and rotation, the converter uses the origin and
  no turn instead. In every other case it uses what the file says.
- **RDR-2** The correction is made to the redirect's own step, before chains of renames are combined, so a name that
  leads to `32531` or `32532` comes out right too. None does in the pinned library. It is made wherever the converter
  works out the renames from the library, not only in the `tables` command.
- **RDR-3** In `lookup.json` the two entries become `["r", "32531a"]` and `["r", "32532a"]`, since a placement that
  moves nothing is left out. In `renames.json` each has position `0 0 0` and rotation `1 0 0, 0 1 0, 0 0 1`.

### Saying when an entry can go

- **RDR-4** An entry of the list that is not used is reported, with the old name and why: the file is gone, is no
  longer a redirect that can be followed, or places another part or places it differently. The `tables` command prints
  one line for each, which says to remove the entry from `src/tables/renames.rs`. `tables.json` and the run report,
  `run-report.json`, list them. It does not fail the build. Nothing is said of an entry that is used.

### Tests and documents

- **RDR-5** Tests, on small made-up libraries as `tests/renames.rs` has them, show that:
  - each of the two names, with LDraw's wrong file, leads to its new part unmoved and unturned;
  - a rename that leads to one of them, with a placement of its own, keeps only its own placement;
  - with the file's turn changed or taken out, or with the file leading to another part, the file's own placement is
    used and the entry is reported;
  - with the file gone, the entry is reported;
  - another redirect with the same turn keeps it.

  A test of the run report shows that it lists an unused entry.
- **RDR-6** `README.md` says, where it describes `renames.json` and `tables.json`, that two redirects are corrected and
  where unused corrections are listed. The step of `CONTRIBUTING.md` that says what to read in `run-report.json` before
  publishing names the new list. Comments in the code that say an old name is always placed as its file places it are
  corrected.

### How it is shown to work

- **RDR-7** Before the work is handed over, the `tables` command is run by the converter as it was and as changed, on
  the same inputs: the LDraw library and Rebrickable files that `sources/pins.json` names, one `shapes.json` for the
  whole library, and the `renames.json` of release 2.0.7 as `--previous`. `renames.json` and `names.json`, from which
  `lookup.json` is written, differ in the entries of `32531` and `32532` and nothing else. No entry is reported as
  unused.

  The `overlap` command is then run on each result, with the pinned set models and the same solid grids, which the
  `grids` command makes once for the whole library, since this change does not touch them. As changed, it finds fewer
  overlapping pairs that hold a `32531a` or a `32532a`.

  The owner's look is at one of the sets above that uses the old names, such as 10179-1, in a program that draws from
  the package, with the package built from this branch: the open-centered bricks line up with their neighbors. If the
  program cannot take a package that is not released, the look waits for the next release, and the handover says so.

### Telling LDraw

- **RDR-8** The builder drafts a report to LDraw, in English, for the owner to post: which two files are wrong, the
  line each should have (`1 16 0 0 0 1 0 0 0 1 0 0 0 1 32531a.dat`, and the same with `32532a.dat`), and the evidence
  under Intent. It is kept with the work item's reports, outside the repository. The builder posts nothing, and the
  correction does not wait for LDraw.

## Alternatives considered

- **Only report it to LDraw.** The bricks stay sideways until LDraw publishes a corrected file and the pins move to it,
  and nobody here controls when.
- **Correct the two always, whatever LDraw's file says.** Less code, but if LDraw gives the old name another part or
  another placement, the list would override it and nothing would say so.
- **Fail the build when an entry is no longer used.** An unused entry does no harm, so it should not hold up a release.
- **Look for wrong turns on every build.** It needs old copies of the library, which are not among the pinned sources,
  and the search already made found only these two.
- **Keep the list in `by-hand/`.** Those files hold points and stops that are added often, with commands to record and
  check them. Two entries do not need that. The four prints drawn turned from their plain part are a list in the source
  too (`TURNED` in `src/tables/names.rs`).

## Risks

- **A design made since the redirects appeared, and lined up by eye with the wrong turn.** Its brick faces the other
  way after this. None of the sets checked shows it. Accepted.
- **Other wrong redirects.** For 46 that move or turn a part, no old shape was found, so their placement is untested.
  They stay as LDraw gives them. Accepted. One more, `s8`, a sticker that leads to `191936e`, matched its old shape
  poorly, but its file was redrawn in 2018 and its box is the same, so it is left alone.
- **LDraw turns `32531a` or `32532a` itself, and leaves the redirect as it is.** The redirect would then be right and
  the correction wrong, and RDR-4 would not notice. It is unlikely, since it would turn the part in every design that
  uses the new name. Accepted.
- **LDraw deletes a redirect before a release has this correction.** The old name would then be carried forward from
  release 2.0.7 with its wrong turn (TBL-5). It takes a new library in the pins before the next release. Accepted.
  After that release, what is carried forward is right.

## Left to the builder

- The shape of the list in the code, the names of the new fields in `tables.json` and the run report, and the wording
  of the line RDR-4 prints.
- How the numbers in the file are compared with those in the list.
