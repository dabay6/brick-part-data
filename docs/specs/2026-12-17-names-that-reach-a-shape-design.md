# Every part name a design uses reaches a shape or a stated reason, through a slim lookup

<!-- cspell:words colour licence -->

**Status:** draft.

**Work item:** `2026-12-17-names-that-reach-no-shape`. It also covers the queued item
`2026-12-17-index-too-big-for-one-design`, folded in by the owner so both land in one format change.
No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md`: its non-goals (printed files and
helper files are no longer all left out), CNV-2 (which files are converted), OUT-1 (the reader's
rule for what it does not know, with OUT-9), OUT-2 (each index entry gains `pick`, KND-4), TBL-1 and TBL-3 (what
the Rebrickable table holds, PTP-3), TBL-2 (replaced by PTP-3), PKG-2 (a new file in the archive),
PKG-3 (FMT-2), PKG-4 (PTP-4), OUT-1b and OUT-1c (CHK-12, PTP-4), RUN-2 (CHK-10, CHK-11 and CHK-12
fail the build), CHK-7 (CHK-17), CHK-9 (CHK-13, CHK-15), and the checks (new ones below). Every other requirement there stands. Where
this spec and that one disagree, this one wins. That spec's amendment of 2026-12-16 (OUT-8 to OUT-10, suspect grids) stands; release 1.0.1 followed it, so the release before this work's first is 1.0.1.

**Whose decisions these are:** the owner is the person who owns this repository and approves this
spec. A choice marked **session's call** was made by the assistant session that wrote this spec, not
by the owner, who can change it while reviewing.

## Intent

Release 1.0.0 publishes shapes for 7,821 LDraw parts and assemblies, a renames table and a
Rebrickable table. A program that opens an LDraw design file (a set model saved by another tool)
must draw each part the file names. In this spec that program is called **the reader**. Two things
go wrong for it today.

**Names that reach no shape.** A design file names parts by their LDraw file name (`3001`,
`3001p01`, `3660`). In 1.0.0 many such names lead nowhere. All figures were measured on 2026-12-17
against the 1.0.0 package and the LDraw library it pins (`complete.zip`, sha256 starting
`5aa29ab0`).

- 796 of 2,034 renames lead to a name the index does not list: 425 to a printed part, 165 to a
  sticker, 204 to a file whose description starts with `~`, and 2 to a flexible section. The
  converter leaves those targets out on purpose (CNV-2), so a reader that follows a rename ends on a
  name with nothing behind it.
- CNV-2 drops every file whose description starts with `~`. Besides the `~Moved to` redirects, the
  library has 2,288 such `Part` or `Shortcut` files: 534 marked "(Obsolete)", and about 1,750 helper
  fragments that other parts are built from (`~Winch 2 x 4 x 2 Base`, motor halves). `3660`, a very
  common inverted slope, is `~Moved to 3660a`, and `3660a` is an obsolete `~` file, so neither draws.
- Nothing maps a printed part's LDraw name (`3001p01`) to its plain part (`3001`). The only route in
  the package is the Rebrickable table (TBL-2), keyed by Rebrickable numbers, which a design file
  does not use.
- CNV-2's test for "Pattern" also catches 34 plain parts whose description says "without Pattern"
  (`92241`, "Figure Friends Girl Torso without Pattern"), so they and the 79 printed parts built on
  them have no shape.

Six published set models were opened with a throwaway reader written to try this data (the "trial
reader"). Three of them had 2, 56 and 149 parts with no shape for these reasons, out of 1,845, 3,037
and 3,050. The other three were dominated by parts the design files carry themselves, which is not
this work's concern. Counts by reason were not kept; CHK-12 records them from 2.0.0 on.

**An index too big for one design.** `index.json` is 9.6 MB and `renames.json` 0.6 MB (2.2 MB
together with gzip). A design of 1,843 parts used 136 distinct shapes. A reader on a phone wants one
small file that says, for every name, which files to fetch, and then only those files.

Nothing reads the 1.0.0 layout yet, so changing the format now costs no reader anything; later it
would. This work makes one format change (format version 2) that fixes both.

## Goals, non-goals and anti-goals

**Goals:**

- Every name a design can use (NAM-1) ends, in the data, at exactly one of: an exact shape, a
  stand-in shape whose kind is stated, or no shape with a reason from a fixed list. The reader
  never follows a chain or guesses from a name.
- `3660`, and every other rename that today leads to an obsolete part, draws.
- A printed part's name draws as its plain part, found at build time and checked against what is
  converted, and the same plain part everywhere the package names one.
- A lookup small enough to fetch whole on a phone: about 76 KB with gzip, estimated.
- Room for a later release to add connection-point types or fields (such as hinge points or how far
  a joint turns) without another format version.

**Non-goals:**

- The about 1,750 `~` helper fragments that nothing leads to. A name that reaches one ends at "not
  converted". The checks count how often the test models do (CHK-12), so they can be added later.
- Stickers and flexible sections. They end at no shape with a reason. A sticker never becomes the
  part it sits on, because its file does not say which part that is.
- A "current equivalent" for an obsolete part (`3660b` for `3660a`). LDraw does not state which
  parts are equivalent. A later release may add it as a hint, only where the library's own data
  says so, and it never decides what is drawn.
- Missing connection points (finger hinges, joint ranges, the 1,360 parts with no connection file).
  That is the queued item `2026-12-17-connection-points-missing-for-joints`; this spec only leaves
  room for it (FMT-2).
- Anything the reader does with the data: markers, the "shown plain" label, a parts picker.

**Anti-goals,** failures even if it technically works:

- A substitute shape shown as if it were exact. A stand-in always says it is one.
- A name in the lookup that points at a name the lookup does not hold, or at a file the package
  does not hold.
- A printed part that stands in as one plain part in the lookup and a different one in the
  Rebrickable table.
- An obsolete or helper part offered to someone building a new design.
- The reader having to understand LDraw names, chains or suffixes to draw a design.
- A machine, a person's computer, or another project's repository or work item named in anything
  committed (as the converter spec already says).

## Requirements

### Which names, and where each ends

- **NAM-1** The names a design can use are: every file name in the library's `parts/` folder (not
  its `s/` or `textures/` folders inside it, and not `p/`), and every old name in the renames table,
  including those TBL-5 carries forward. Names are matched as CNV-3 says (case and slash ignored),
  without the `.dat` extension, and written lower case. A reader turns a design file's part reference
  into a lookup key the same way: lower case, `\` read as `/`, a trailing `.dat` removed. A
  reference that still holds a `/` (such as `s/3001s01`) is not a name of NAM-1 and is not in the
  lookup. The package readme says so (LKP-6).
- **NAM-2** At build time the converter follows every chain (rename to rename, rename to print,
  print to plain, plain to rename) to its end, so each name of NAM-1 ends at exactly one of:
  1. **exact:** a converted part that has a shape, drawn as itself;
  2. **stand-in:** a converted part that has a shape, drawn in place of the name, with the kind of
     stand-in stated. The only kind for now is "plain part of a print";
  3. **no shape:** with one reason from this fixed list: `sticker`, `flexible-section` (a piece of a
     bendable part), `not-converted` (a helper fragment or any other file left out on purpose),
     `failed`
     (the part is meant to be converted but has no shape because its build failed, RUN-2).
  A name whose chain ends at a part with no shape ends at `failed`, whatever led to it: a print whose
  plain part failed is `failed`. A print with no plain part selected for conversion is converted as its own shape
  (KND-1 item 3), so there is no "no plain part" reason.
  Each rename on the way has a position, rotation and maybe a colour (TBL-4). The end carries them
  combined along the whole chain, as TBL-4 already combines a chain of renames: a rename that leads
  to a print, and a print whose plain name is itself a rename (`73200bpx1`, whose plain name
  `73200b` is an alias), both end at a stand-in carrying the combined position, rotation and colour.
  A print adds no position or rotation of its own (PTP-2).
- **NAM-2a** Ends are worked out in steps, each using only what the steps before it settled, so
  nothing is circular:
  1. Every file is classified (KND-2). Plain parts, plain assemblies and the obsolete helper files
     (kind helper, KND-1 item 1) are **selected** for conversion. A `~` file classified as printed or
     sticker is not selected here.
  2. Every rename is followed through renames only (TBL-4). A helper file that a rename chain ends
     at is selected (KND-1 item 2). Prints and stickers play no part in this step.
  3. For each printed file, its plain name (KND-3) is followed through renames only. If that ends at
     a selected file, that file is the print's plain part, and the print ends at a stand-in. Otherwise
     (no plain name, a plain name that ends at another printed file, a sticker or nothing) the print
     has no plain part. A print with no plain part is selected by KND-1 item 3 when its description
     does not start with `~`. A `~` print with no plain part is selected when it is obsolete or a
     rename chain ends at it (KND-1 items 1 and 2, applied to prints here), and otherwise ends at
     `not-converted`. A sticker, `~` or not, ends at `sticker`. Session's call: a print whose plain
     name is another print (such as a printed-only part) is drawn as its own shape, since the other
     print's decoration is not its plain part.
  The converter then builds every selected file. A selected file whose shape fails ends at `failed`,
  and so does every name whose end is that file.
- **NAM-3** A loop in a rename chain is cut as TBL-4 says, and its names end at `not-converted` and are
  listed in the run report. So does any other redirect, alias or physical-colour file the renames
  table leaves out (one that does not hold exactly one reference, leads to no file, or cannot be
  read): its name ends at `not-converted`, and the run report lists it with the reason.
- **NAM-4** The package readme tells readers that a name the lookup does not hold is not known to
  this release, to be shown as having no shape. Session's call. Reason: such a name is a file the
  library does not have (a part the design file carries itself, or a typing error), and the lookup
  cannot list every possible name.
- **NAM-5** The package readme tells readers to take file paths only from what the lookup gives for
  a name it holds (LKP-3), never by building a path from a name in a design file. Session's call.
  Reason: a design file is outside input, and a name such as `../x` must never become a path.

### Which files are converted

- **KND-1** CNV-2 changes so that, in addition to plain parts and plain assemblies, these `Part` and
  `Shortcut` files are converted:
  1. a `~` file whose description contains "(Obsolete)", case ignored;
  2. a `~` file that a chain of renames leads to (through renames only, NAM-2a step 2), and that is
     not a redirect;
  3. a printed file (KND-2a) whose description does not start with `~` and that has no plain part
     selected for conversion (NAM-2a step 3): its name carries no print code (KND-3), such as `809` (a baseplate with a dot pattern)
     and `97122` (a printed fabric curtain), or its plain name leads to no exact part, such as
     `u572p01`, whose plain file is not in the library. Each is drawn as its own shape. Measured on
     the pinned library, leaving `~` files out: about 30 have no print code, and the name alone finds
     no plain part for 486; the assembly suffix, renames, the "without Pattern" fix (KND-2a) and the
     newly converted `~` parts recover some of those, so a few hundred at most are converted here.
  A printed file, `~` or not, first goes to its plain part when it has one selected (NAM-2a), and
  then ends at a stand-in. Only a printed file with no selected plain part can be converted: one that does not
  start with `~` by item 3, one that starts with `~` only by items 1 or 2 (then not for picking,
  KND-4); any other `~` printed file ends at `not-converted`. A sticker, `~` or not, is never
  converted and ends at `sticker`.
  `~Moved to` files stay renames and are never converted. Owner's decisions: obsolete parts show
  their own shape (exact), never a "current equivalent"; only obsolete and rename-target `~` files,
  not the other helper fragments; printed-only parts as their own shape. Session's call: "printed
  only" is tested by whether a plain part is selected for conversion (NAM-2a), not by the name alone, so that `809` and
  `u572p01`, which are alike in having no plain part, are treated alike.
- **KND-2** The kind of a `Part` or `Shortcut` file is decided in this order (other types keep their
  kinds as CNV-2 gives them, so an alias stays an alias whatever its description says): redirect (`~Moved to`), then sticker, then
  printed, then helper (`~`), then plain or assembly by type. So an obsolete sticker is a sticker,
  and an obsolete printed file is a print, which goes to its plain part when it has one (KND-1). Today's
  classifier (`src/ldraw/classify.rs`) tests `~` first; that order changes. Session's call.
- **KND-2a** A description is "printed" when it contains "pattern", case ignored, as CNV-2 tests it
  today (so "Patterned" still counts), except where it is part of "without pattern" or "no pattern".
  It is a "sticker" when it contains "sticker", case ignored, with the same exception. Only the
  exception is new, so nothing CNV-2 catches today stops being caught except those phrases. Session's call. This fixes
  the 34 plain parts CNV-2 drops today (`92241`). The builder checks the library for other
  descriptions that the words catch wrongly and adds each kind found to the known-cases test.
- **KND-3** A name **carries a print code** when it ends in `p` followed by 2 to 4 letters or digits,
  optionally followed by an assembly suffix `c` and two digits (`3001p01`, `973p1a`,
  `u9496p01c01`). Its **plain name** is the name with the print code removed, the assembly suffix
  kept (`3001`, `973`, `u9496c01`).
- **KND-4** A part converted by KND-1 items 1 and 2 is marked **not for picking**, in the lookup
  (LKP-2) and in `index.json`, which parts pickers read: each index entry keeps its `kind` (`plain`
  or `assembly`) and gains `pick`, false for a part converted by KND-1 items 1 or 2 (`3660a` is
  both, and is false), true otherwise. A part's `kind` stays its LDraw type (`Part` is `plain`,
  `Shortcut` is `assembly`), whichever item converted it. Printed-only parts (KND-1 item 3) are
  offered for picking: their printed form is the only form they exist in. Session's call on the
  printed-only parts. How the Rebrickable table treats not-for-picking parts is in PTP-3.
- **KND-5** A part's category, where it has no `!CATEGORY` line and is taken from the description's
  first word, has a leading `~` removed (`~Brick` is `Brick`). Session's call.
- **KND-6** The known-cases test of CNV-2 gains: an obsolete part (`3660a`), a rename-target `~`
  part, a helper fragment that is not converted (`~Winch 2 x 4 x 2 Base`'s file), an obsolete
  printed file with a plain part (a stand-in), an obsolete sticker (`sticker`), a plain part
  described "without Pattern" (`92241`), and a printed-only part (`809`).

### Print to plain

- **PTP-1** A printed file's plain part is found at build time, as NAM-2a step 3 says: its plain
  name (KND-3), followed through renames, accepted only if it ends at a file selected for
  conversion. If that plain part then fails, the printed name ends at `failed`. A printed file with
  no plain part is converted as its own shape (KND-1 item 3). Owner's
  decision. Measured on the pinned library: the
  name part of this rule finds a plain part for 7,536 of 8,022 printed files, and in every
  disagreement checked by hand (about 30 sampled from 248 against the library's sub-file links and
  224 against Rebrickable) it was the right one. Handling the assembly suffix and following renames
  recover about 140 more.
- **PTP-2** The print code is cut from the name only; the plain part is placed at the printed
  part's own position and rotation (LDraw draws a print and its plain part about the same origin).
  CHK-13 checks this.
- **PTP-3** The Rebrickable table gives each Rebrickable part an LDraw name, and the lookup alone
  decides what that name draws, so there is one route from a print to its plain part by
  construction. The name is the LDraw file Rebrickable maps (TBL-1), even when that name ends at a
  not-for-picking part, because Rebrickable chose it. Only for a Rebrickable part whose mapped file
  is not in the lookup or ends at no shape (a sticker, for example), or that has no mapped file, is
  a name found another way, as TBL-2 does today for missing, printed and sticker files: the equal number TBL-1 allows, then Rebrickable's "print of" row (`P`
  in `part_relationships.csv.gz`) giving the name of the part it is a print of. A name found another
  way is used only if it ends at an exact or stand-in part that is for picking (a stand-in is for
  picking when its plain part is); that is also what
  "published" now means wherever TBL-1 and TBL-3 say it. The table's `file` field holds the name as
  found, which may be a rename or a print; a reader sends it through the lookup like any design
  name (LKP-6). The table's `renamed` and `print_of` fields go: following renames and prints is the
  lookup's job. In their place, an entry whose name came from a "print of" row carries
  `shown_plain: true`, because its name is the plain part of a different Rebrickable part, so a
  reader can say it is shown plain, as a stand-in from the lookup says. The build reads the previous
  release's Rebrickable table, as it reads its index and renames table (OUT-1c, TBL-5), for PTP-4. A part whose
  name is not in the lookup, or with no name, is listed with no name (TBL-3). A part whose mapped
  name ends at no shape, and for which no other name is found, keeps its mapped name: the lookup then
  gives the reason it has no shape. Session's call. TBL-2 is replaced by
  this rule. Owner's decision on one route; session's call on doing it through the lookup:
  Rebrickable's rows cross moulds (`925p0z` goes to `3008`, but `925` is a different 1 x 8 brick),
  and two routes could send one print to two plain parts.
- **PTP-4** The run report lists each Rebrickable part whose drawn part differs from the previous
  release's, so the switch to one route is visible. The drawn part is the exact part its name ends
  at in the lookup; in a format-1 release (1.0.0, 1.0.1), it is the table's `file`, which was already the drawn
  part. To make this
  possible for later releases, OUT-1c's protected list gains the Rebrickable table's part numbers and
  `file` names and the lookup's names and entries. The change list (PKG-4) says only that the
  Rebrickable table changed and how many parts, pointing to the run report.

### The lookup

- **LKP-1** Each build writes `lookup.json` at the top of the archive (PKG-2 gains it). It holds the
  format version (OUT-1), the release version, and a map from every name of NAM-1 to an entry
  (LKP-2). Owner's decision on the layout (a JSON map with short entries, file paths derived from
  the name, no checksums), from the measured sizes under Alternatives considered. The release stays
  one archive (PKG-1). As the converter spec's intent says, a reader's deploy unpacks one release
  and serves its files, so `lookup.json` and each part's files are then fetched one by one, like any
  other file of the release. Serving stays a non-goal here.
- **LKP-2** An entry is one of:
  - for an **exact** part, a string that always starts with `s` (it has a shape), then `c` if it has connection points,
    then `g` if it has a solid grid, then `-` if it is not for picking (KND-4). For example
    `"scg"`, `"sg-"`. A converted part with no shape is not exact: it is `["n", "failed"]`.
  - for a **rename** that ends at an exact part, `["r", part]`, then a placement when the combined
    position and rotation (NAM-2) are not the identity, then a colour number when the chain has one.
    A placement is twelve numbers: the position x, y, z, then the rotation matrix's nine numbers row
    by row, as `renames.json` writes them. When there is a colour but no placement, the identity
    placement is written so the colour is always the fourth element. Examples: `["r", "3660a"]`;
    `["r", "3002", [0,0,20, 0,0,1, 0,1,0, -1,0,0]]` (moved and turned; the numbers are only an
    illustration); `["r", "3001", [0,0,0, 1,0,0, 0,1,0, 0,0,1], 4]` (a physical-colour file, no
    turn).
  - for a **stand-in**, `["p", part]`, with a placement and colour added as for a rename when the
    chain to it has them. `p` is the kind "plain part of a print"; a later kind gets its own letter.
  - for **no shape**, `["n", reason]` with a reason of NAM-2.
  `part` is always a name whose own entry is an exact part, so the reader looks up at most one more
  entry and never follows a chain. Session's call on the letters.
- **LKP-3** A part's files are `shapes/<name>.glb`, `connections/<name>.json` and
  `grids/<name>.grid`, as in 1.0.0, for exactly the outputs its entry lists. The build checks that
  every derived path exists in the archive and no part file is unlisted (CHK-11).
- **LKP-4** The lookup holds no descriptions, categories, credits or checksums. `index.json` stays
  in the package unchanged in purpose: builds read it (OUT-1c), the change list uses its checksums,
  and parts pickers and the licence use its descriptions, categories and per-part credits (LIC-2a).
  `renames.json` stays too: it is the source the lookup's renames are built from, and TBL-5 and
  PKG-4 read it. Session's call.
- **LKP-5** The package readme tells readers to cache files by release version. Files of one release never change
  (PKG-1), so a different release version in the lookup is the only staleness signal needed.
  Session's call.
- **LKP-6** The package readme says that a reader opening a design goes through `lookup.json`; how
  to turn a part reference into a lookup key (NAM-1); what NAM-4, NAM-5 and LKP-5 say; how to read
  an entry (LKP-2, FMT-2); that the Rebrickable table's `file` names are looked up the same way
  (PTP-3); that a part a design file carries itself is drawn from the design file, and only a name
  the design does not carry is looked up; and that `renames.json` and `index.json` are for builds,
  change lists, pickers and credits. The
  repository's `README.md` says the same where it describes the renames table today.

### The format

- **FMT-1** The format version goes to 2, so the first release of this work is `2.0.0` (PKG-3).
- **FMT-2** OUT-9 (the converter spec's 2026-12-16 amendment) already says a reader ignores fields
  it does not know in every JSON file of a release. This spec adds: a reader also ignores connection
  points of types it does not know. Adding a field, a connection-point type,
  a stand-in kind or a no-shape reason is then not a format change, and a release that only adds one
  is a MINOR or PATCH release. In the lookup, this means: an entry whose first element is a letter
  the reader does not know, or a no-shape reason it does not know, is shown as having no shape; a
  letter it does not know in an exact entry's string is ignored. Removing or changing the meaning of
  anything is still a format change. A reader ignores elements after the ones it knows in a lookup
  entry's array, so a later release may add one. A reader still refuses an unknown format version. Owner's decision, to leave room for the
  connection-points item without a second format change.

### Checks

- **CHK-10** Every name of NAM-1 is in the lookup and ends at one of NAM-2's three ends; every `part`
  in an entry names an exact entry. A name that does not fails the build.
- **CHK-11** Every path LKP-3 derives exists in the archive, and every file in `shapes/`,
  `connections/` and `grids/` belongs to a part the index lists. A part whose shape failed but whose
  connection points or grid were kept (RUN-2 allows this) keeps those files and is listed in the
  index; its lookup entry is `["n", "failed"]`, as a reader cannot draw it. A mismatch fails the build.
- **CHK-12** For the set models of SRC-1, the run report counts the names with no shape, by reason,
  and records the counts in the index's check results (as OUT-1b), so the next build's run report
  compares its counts with them. The comparison is reported, not a gate, and not in the change
  list. For 2.0.0, the before figures are the totals this spec's Intent measured for 1.0.0, not by
  reason; no code
  reads the 1.0.0 layout for this. `3660` ends at an exact shape, and the build fails if not.
- **CHK-13** For each print that stands in for a plain part, the build compares the two shapes'
  bounding boxes. A print whose box reaches more than 4 LDU beyond the plain part's box on any side,
  or that does not overlap it, is listed in the run report, with up to 20 of them added to the review
  sample (CHK-9). Reported, not a gate. Session's call on the numbers.
- **CHK-14** The run report gives: the lookup's size raw, with gzip and with brotli; the archive's
  size and the build's wall time against the previous release; how many parts KND-1 newly converts,
  by item (a part that two items convert, such as `3660a`, counts under the first: item 1, then 2,
  then 3), and how many of them have connection points; and every printed part converted as its
  own shape by KND-1 item 3. Reported, not gates. The owner sees the growth before publishing.
- **CHK-15** The review sample (CHK-9) gains up to 10 parts converted by each item of KND-1 (counted
  as CHK-14 counts them), picked
  at random with the version as the seed. Session's call on the number.
- **CHK-17** CHK-7 resolves each model part through the same name endings as the lookup (NAM-2), not
  only the renames table. A part that ends at a stand-in is checked with its plain part's grid, at the
  placement the end carries; a part with no shape is skipped and counted by its reason. Session's
  call: one way of resolving names, and a print drawn as its plain part has its plain part's solid
  form.
- **CHK-16** A test holds known print-to-plain cases: `3001p01` to `3001`, `u9496p01c01` to
  `u9496c01`, a printed part whose plain name is a rename (`73200bpx1`), a printed part with no plain
  file (`u572p01`, exact as its own shape), a printed-only part (`809`, exact), and a `~` printed
  file with no plain part that is neither obsolete nor a rename target (`not-converted`).

## Alternatives considered

- **Show the current part for an obsolete one** (`3660b` for `3660a`). Rejected by the owner:
  LDraw does not state which parts are equivalent, so someone would have to judge, and a wrong
  substitute shown silently is worse than the exact old shape.
- **Convert all 2,288 `~` files.** Rejected by the owner: the 1,750 helper fragments have no
  connection points, would likely trip the overlap and coverage checks, and add about 30% more parts
  for names designs rarely use. CHK-12 measures how rare.
- **Print to plain from Rebrickable's "print of" rows.** Measured: one plain part for 4,528 of 8,022
  printed files, against 7,536 for the name rule, and it crosses moulds (`925p0z` to `3008`,
  `u9007p06` to `747`). Rejected.
- **Print to plain from the library's own files.** No header names a print's plain part. Matching by
  the sub-files a print shares with a published part finds one candidate for 4,529 and often picks a
  component (hips, a hand) rather than the plain part. Rejected.
- **Print to plain by the description** (the plain part's description is the start of the print's).
  Fails for 2,297 correct pairs, because plain parts are described differently ("Tile 2 x 2 with
  Groove"). Rejected as a check.
- **The name rule in the reader.** Rejected: the reader has no library to check against, so it could
  not tell a missing plain part from a wrong one. The converter runs it once and checks it.
- **Lookup layouts.** Measured on an estimate of the 2.0.0 data (8,861 parts, 7,662 prints with a
  plain part, 2,025 renames, 5,141 no-shape names):

  | Layout | raw | gzip | brotli |
  |---|---|---|---|
  | JSON objects with file paths spelled out | 2,124 KB | 156 KB | 103 KB |
  | JSON map with short entries, paths derived (chosen) | 487 KB | 76 KB | 52 KB |
  | Tab-separated lines, paths derived | 359 KB | 74 KB | 50 KB |
  | Any of the above with a 12-hex checksum per part | +~110% compressed | | |
  | 1.0.0 `index.json` + `renames.json` | 9,998 KB | 2,171 KB | 1,571 KB |

  Text lines were barely smaller and need their own parser and escaping rules; spelled-out objects
  are twice the size compressed. Checksums are not needed, since a release's files never change
  (LKP-5). JSON objects with short field names and derived paths were not measured; the builder may
  measure them and the owner may switch if they come within 10% of the chosen layout.
- **Replace `index.json` with the lookup.** Rejected: builds read the previous index (OUT-1c), and
  credits must stay reachable per part.
- **Fold the connection-points item in.** Not asked for; FMT-2 leaves room for it instead.

## Risks

- **The name rule picks a wrong plain part.** Every pick must be a converted part, the known-cases
  test (CHK-16) pins the patterns, and CHK-13 lists prints whose shape does not sit on their plain
  part's. A wrong pick is a stand-in, which the reader labels as such, not a silent exact shape.
- **Obsolete prints or stickers converted as exact shapes when a plain part exists.** KND-2's order
  and KND-1 prevent it, and KND-6
  tests both cases.
- **The "Pattern" fix catches the wrong files.** KND-2a's exception is narrow, and the builder checks
  the library for other wrong catches.
- **The package and build grow.** Added parts: 534 obsolete, at most 204 rename targets (fewer, as
  they overlap the obsolete ones), 34 "without Pattern" parts, and a few hundred printed-only parts
  (KND-1 item 3). The lookup's size estimate assumed about 1,040 added parts, which is of that
  order.
  CHK-14 reports the growth and the owner sees it before publishing.
- **Newly converted parts with no connection points.** They draw but join nothing. CHK-14 counts
  them; the connection-points item is where they get fixed.
- **Overlap check failures from the new parts.** CHK-7 now resolves model parts through the
  lookup's ends (CHK-17), so it will meet obsolete parts and prints checked as their plain part. If the overlap share rises past its limit, that is a real finding
  the owner sees; the limit changes only by a pull request with the reason, as CHK-7 says.
- **A reader built for format 1.** It refuses format 2 (OUT-1), as intended. Nothing reads 1.0.0
  yet.
- **Rebrickable table entries change.** PTP-4 lists every changed entry in the run report, and the
  change list gives their count.
- **A lookup that drifts from the archive.** CHK-10 and CHK-11 fail the build.
- **Outside input in design files.** NAM-5 keeps names from becoming paths.

## Left to the builder

- The build's order of work: selection (NAM-2a) needs the renames table, including what TBL-5
  carries forward from the previous release, before any shape is built, so the renames step moves
  ahead of the shapes step (today `tables` runs after `shapes`).
- How name endings (NAM-2) are worked out and where in the code that lives, as long as the lookup and
  CHK-7 use the same result. The chain-following of the renames table (`follow` and `Step::then` in
  `src/tables/renames.rs`) is the place to build on. It is not the `Resolver` of
  `src/ldraw/resolve.rs`, which resolves a part's file references.
- The exact list of descriptions KND-2a's check finds, and the known cases added for them.
- The JSON key names of the lookup's top level (format version, release version, the map).
- Measuring JSON objects with short field names against the chosen layout (Alternatives
  considered).
- The order of entries in `lookup.json`, as long as it is the same on every build (REP-1).
