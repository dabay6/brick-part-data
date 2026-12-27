# A small file for searching the parts

**Status:** draft.

**Work item:** 2026-12-27-parts-search-file. No issue.

**Amends:** `docs/specs/2026-12-14-part-data-converter-design.md` ("the converter spec"): PKG-2, whose list of what the
archive holds gains `search.json`; and `docs/specs/2026-12-17-names-that-reach-a-shape-design.md` ("the names spec"):
KND-4, LKP-4 and LKP-6, which say that parts pickers read `index.json`. A picker that only searches now reads
`search.json`; the index stays for a part's category and credits. Everything else in both
specs stands. Requirement numbers not defined here are the converter spec's.

A choice marked **session's call** was made by the assistant session that wrote this spec, not by the owner, who can
change it while reviewing.

## Intent

This repository converts the LDraw brick library into releases of part data. **The designer** is a separate program of
the owner's that reads a release and lets a person build a set on screen. A person finds a part in it by typing its
number or words of its description.

The owner was building set 30708-1 and typed `99563`, the number that Rebrickable, a site that lists the parts of LEGO
sets, gives the ingot. Nothing came up, because LDraw, and so this data, calls the part `96910`.

A release already holds what would have found it, in files made for other uses:

- `index.json` (11 MB) lists every part with its description. Its `pick` is true for a part that a parts picker should
  offer. Those that also have a shape are the **parts to pick** below. There are 8,046, and today none lacks a shape.
- `lookup.json` (0.6 MB) says what each LDraw name draws. A **replaced number** is an old LDraw name that leads to
  another part (`["r", "96910"]`). A **print** is a part with decoration, and most prints are drawn as their
  **plain part**, the same part without it (`["p", "3626c"]`).
- `catalog.json` (4.8 MB) gives each of Rebrickable's 65,118 part numbers the LDraw name it is drawn as, or none. When
  that name is the plain part's because the print itself could not be drawn, the entry says `shown_plain`.

The part of the designer that will search runs in a web page, among other places, and may work for at most 50 ms in one
go. That is the designer's own rule, which its specs set for the owner's laptop. It can't read the index and the catalog
in that time. So each release gets one small file with only what a search needs. The designer does the searching. Its
own work on this waits for a release that has the file.

How much each source adds, measured by the designer's own work item, 2026-12-22-find-parts-by-old-numbers, on release
2.0.6 over the pieces in all the sets Rebrickable lists, printed parts and stickers left out: 90.4% are found by their
number as it stands, 96.1% with LDraw's replaced numbers too, and 98.5% with Rebrickable's numbers as well. Printed
parts are 2.6% of the pieces that are not stickers. 1.1% of those are found by their number as it stands, and 69.6% when
the plain part counts as found.

The other counts in this spec were measured on 2026-12-27 from the published release 2.0.6, with a script that built a
trial file. The script and the timing program that Risks tells of are kept outside the repository, as `trial.py` and
`time.mjs` in the folder `measure` of the work item's report folder.

## Goals, non-goals and anti-goals

**Goals:**

- A person types a number from a Rebrickable parts list and the right part can be found, also when LDraw calls it
  something else.
- The number of a printed part leads to its plain part, and a reader can tell that the print is missing.
- A number that stands for more than one part to pick leads to every one of them.

**Non-goals:**

- The searching itself, and how a result or a missing print looks. Those are the designer's.
- LDraw's own numbers for prints that are drawn as their plain part, such as `3626cp01`.
- Telling a real number that has no part to pick here from a typing mistake. Neither is in the file, so a search finds
  nothing for both. 22,392 of Rebrickable's printed numbers are such numbers.
- Finding parts that a picker does not offer, which are those LDraw marks obsolete and some helper files. Ten of
  Rebrickable's unprinted numbers lead to one, such as `4522`, a mallet, and `6124`, a magic wand, and so find nothing,
  though the release can draw them. That a number with no part to pick is left out is the owner's decision.
- Rebrickable's names for parts. A person who types "ingot" still finds nothing.
- Saying that a number stands for a part in one fixed color. 239 of the replaced numbers do: `300321` is a red `3003`,
  and leads to `3003` with no color.

**Anti-goals,** failures even if it technically works:

- A program that reads today's releases refusing the new one, or reading it differently.
- A number that leads to a part the file does not list.

## Requirements

### The file

- **FND-1** Each release holds `search.json` at the top of its archive. It is JSON on one line, as `lookup.json` is,
  with these fields. The name and the layout are the session's call.
  - `format_version` and `version`: the release's, as in `lookup.json`, so a reader can tell which release it is from.
  - `source`: a statement that the numbers are sourced in part from Rebrickable, with its address (LIC-2).
  - `parts`: a map from the name of every part to pick to its description.
  - `numbers`: a map from a number to a list of the parts it leads to (FND-3).
  - `without_print`: a map from the name of a plain part to a list of the numbers of its prints (FND-4). It goes the
    other way round from `numbers`, since 23,474 numbers share 1,348 plain parts, and grouped like this they are read
    about twice as fast (see Alternatives considered).

  For example, shortened:

  ```json
  {
    "format_version": 2,
    "version": "2.0.7",
    "source": "...",
    "parts": { "3626c": "...", "3665a": "...", "3665b": "...", "4738a": "...", "4738b": "...", "96910": "..." },
    "numbers": { "3665": ["3665b", "3665a"], "4738a": ["4738b"], "4738b": ["4738a"], "99563": ["96910"] },
    "without_print": { "3626c": ["3626cpr0001", "3626cpr0002"] }
  }
  ```

- **FND-2** A description is the index's, with each run of spaces written as one. LDraw pads numbers with a second space
  ("Tile  1 x  2 Chamfered"), in 4,260 of the descriptions, so a plain text search for "tile 1 x 2" would miss them.
  Session's call.
- **FND-3** `numbers` holds every number that leads to a part to pick under another name:
  - Rebrickable's: the number's `file` in `catalog.json`, followed through `lookup.json` to the part it draws, unless
    the part is shown without its print, which is FND-4's;
  - LDraw's replaced numbers: the `r` entries of `lookup.json`.

  Where the two lead a number to different parts to pick, the list holds both, Rebrickable's first: `3665` leads to
  `3665b`, then `3665a`. That a number brings up every part it stands for is the owner's decision; the order is the
  session's call.
- **FND-4** `without_print` holds, sorted, every Rebrickable number that leads to a part to pick shown without its
  print: its entry in `catalog.json` says `shown_plain`, or its `file` has a `p` entry in `lookup.json`. A number whose
  print is drawn is in `numbers` instead: `10128pr0001` leads to `10128p02`, a Hulk body with the print on it. That a
  reader can tell the two apart is the owner's decision; two maps rather than a mark on each entry is the session's
  call.
- **FND-5** A part whose shape could not be built is not in `parts`, even when the index's `pick` is true for it, as a
  person could not place it. A number that leads to no part to pick is left out of both maps. So is a number of FND-3
  that is the name of the very part it leads to, as `parts` has it already. The two are compared as FND-6 writes them,
  in lower case.
- **FND-6** Every number is written in lower case, as LDraw's names are. 74 of Rebrickable's numbers here have a capital
  letter, such as `1021B`. Numbers that become the same this way, which none do today, are one number that leads to
  each of their parts. Session's call.

### Checks

- **FND-7** The `package` command, which writes `lookup.json`, also writes `search.json`, from the index, the lookup and
  the catalog table of the same build. It needs no check of its own that can fail a build: the lookup's check has
  already compared the lookup with the index, FND-5 keeps out any number that leads elsewhere than to a part in
  `parts`, and the tests of FND-9 hold it to that. Session's call.
- **FND-8** The `package` command prints how many parts `parts` has, how many numbers `numbers` has, and how many
  numbers the lists of `without_print` hold. The `build` command's run report gives the same three among its `counts`,
  beside the number of names in the lookup, and the file's size, plain, with gzip and with brotli, as it does for
  `lookup.json`. None of them has a limit or fails anything. The counts show a sources update that loses numbers, and
  the size stands for the time to read the file. The step of `CONTRIBUTING.md` on checking a draft release names them.
  Session's call.
- **FND-9** Tests on small made-up inputs, as `tests/lookup.rs` has them, cover each case of FND-2 to FND-6, among them
  that a number standing for two parts, one of them not to pick, lists only the other, as `3660` does today, and that a
  number leading to a part that is not to pick, that has no shape, or to none, is in neither map.
- **FND-10** Before the work is handed over, the changed converter makes a whole release with the `build` command, from
  the sources that `sources/pins.json` names, with the latest published release, unpacked, as `--previous`. Today that
  is 2.0.6, which was built from the same sources, so the new version is 2.0.7. This build is a check only: the release
  itself is made later by the release workflow, started by the owner. This repository's `README.md` gives the command
  and what must be built before it, and `.github/workflows/` how a release build gets its two inputs. In its
  `search.json`:
  - `99563` leads to `96910`; `3665` to `3665b`, then `3665a`; `4738a` to `4738b`, and `4738b` to `4738a`; and
    `10128pr0001` to `10128p02`, all in `numbers`;
  - `3626cpr0001` is listed under `3626c` in `without_print`;
  - the counts of FND-8 are 8,046 parts, 2,279 numbers and 23,474 numbers without their print, as in the trial file.

  `lookup.json` and `catalog.json` are the same as those of the release before, but for the version in the lookup. The
  evidence handed to the owner with the work gives each result, and the reason for any that differs.

### What a reader is told

- **FND-11** The format version stays 2 (OUT-1): the file is an addition, and a reader that does not know it reads the
  release as before.
- **FND-12** The release's readme, whose text is in `src/package/credits.rs`, lists the file and says how to
  search with it:
  - To find a number, write what was typed in lower case. Take the parts whose list in `without_print` holds it, then
    those `numbers` gives for it, then the part of that name in `parts`, each part once. So `4738a`, a chest with slots
    in LDraw and without them at Rebrickable, brings up both. 111 numbers are both the name of one part to pick and a
    number for another.
  - To find words, look for them in the descriptions, ignoring case, as those have capitals. How words are matched is up
    to the reader.
  - A part that came from `without_print` is shown as lacking its print.
  - The readme names the last release without the file, which is 2.0.6 unless another comes first.

  Where the readme says that parts pickers read `index.json`, it says instead that a search reads `search.json`, and
  that the index is for a part's category and credits.
- **FND-13** The readme's license list and the release's `CREDITS.md`, written by the same code, name the file under
  both of its sources: the descriptions, names and replaced numbers are from LDraw files, under their licenses, and the
  other numbers are sourced from Rebrickable, under its terms. This repository's `README.md` describes the file where it
  describes the release's others, and its sentence on what parts pickers read changes as the readme's does.

## Alternatives considered

- **Let the designer read `index.json` and `catalog.json`.** No change here, but the two are 16 MB together, far over
  what it can read in 50 ms.
- **Make the file where an application is deployed, from the release's other files.** It needs nothing else, and the
  50 ms binds only the running page. But the designer is a library that applications on several platforms use, each with
  a deploy of its own, and each would need the step. The owner chose to have the data hold it.
- **Add the descriptions and Rebrickable's numbers to `lookup.json`.** Every program that opens a design reads that file
  first, and it would grow to over twice its size for data only a search needs.
- **Leave out LDraw's replaced numbers, which `lookup.json` already has.** It saves about 25 KB, but the reader would
  have to combine two files, and work out Rebrickable's-first itself.
- **Leave out the printed numbers and have the reader cut the print code off,** so that `3626cpr0001` becomes `3626c`.
  It saves two fifths of the file. But, counted on release 2.0.4, 1,623 numbers would still have to be listed as
  exceptions; it finds a part for 683 numbers that the catalog leads to nothing; it accepts mistyped ones, such as
  `3626cpr9999`; and every reader would hold a copy of the rule.
- **Put the printed numbers in a second file,** which a reader could load later or not at all. The owner decided on one
  file, and grouped as they are, reading them with the rest fits in the 50 ms down to four times slower than the
  session's computer (see Risks).
- **Give each printed number an entry of its own in `without_print`,** as `numbers` has. Both maps would then read
  alike. But the file is 1.02 MB instead of 0.80, and the first read, timed as in Risks, takes 12 to 17 ms instead of 8
  to 9, and 58 to 74 ms instead of 30 to 38 with the processor slowed four times. Going through all the lists for one
  number takes about 0.05 ms, so grouping costs a search nothing.
- **Give only Rebrickable's answer when the two sources differ.** Someone who types `4738a`, the name the designer
  itself shows for one part, would get only another. The owner chose to see both.
- **One map, with a mark on each entry whose print is missing.** Nine in ten entries would carry the mark, and the
  printed numbers could not be grouped.

## Risks

- **The file is too slow to read on a weak device.** The trial file is 0.80 MB (0.18 MB with gzip). To time it, a
  throwaway Rust program was compiled to WebAssembly, with the JSON library (`serde_json`) and build settings that the
  designer uses in a web page. It read the whole file into three hash maps, once in each of five fresh starts of Chrome
  159 on the session's computer:

  | Processor | First read | One search of all descriptions |
  |---|---|---|
  | full speed | 8 to 9 ms | 3 to 4 ms |
  | slowed 3 times | 24 to 32 ms | 9 to 11 ms |
  | slowed 4 times | 30 to 38 ms | 12 to 14 ms |
  | slowed 6 times | 53 to 76 ms | 18 to 25 ms |

  So on a device six times slower the first read goes over the 50 ms, once. It was not timed on a phone. If that proves
  a problem, a later release can add the same data split over smaller files, beside this one, for the designer to read
  instead. Adding files is no format change; taking `without_print` out of this one would be (FMT-2 of the names spec).
  Accepted, session's call.
- **Seven printed or patterned numbers come up with nothing to say that the pattern is missing:** `51704pr0001`,
  `973c03h10pr0002`, and `93549pat0001` to `93549pat0005`, a flask with its fluid in five colors. Rebrickable gives each
  an LDraw name that is the plain part, and neither file marks that. There may be a few more: these were found by
  comparing names and descriptions by hand and by script. Catching them would need a rule that guesses the same way, for
  a handful of numbers beside the 23,474 that are marked. Accepted, session's call.
- **Eleven LDraw names come up marked as lacking a print,** because Rebrickable uses the same number for the printed
  part: `36069a` is a plain sail in LDraw, and at Rebrickable the sail with a print. The part found is right either
  way. Accepted, session's call.
- **Rebrickable changes a number.** Its mappings are read from the pinned copy, so the file changes only when the
  sources are updated, as the catalog table does. The run report already lists the numbers that draw another part than
  in the release before.
- **Rebrickable's terms.** The file holds only numbers and which part each leads to, as `catalog.json` does already,
  with the same kind of statement.

## Left to the builder

- Where the code goes, and how it reads the catalog table. `read` in `src/package/drawn.rs` already follows each of the
  table's numbers through the lookup to the part it draws, but does not keep what FND-4 needs.
- The wording of the source statement, the readme and the credits.
- The form of the sizes in the run report. `sizes` in `src/checks/report.rs` measures the lookup's.
