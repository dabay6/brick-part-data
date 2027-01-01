# brick-part-data

Converts openly licensed brick part libraries into files a web page can draw and fit together:
each part's shape, its connection points, its solid form, and where a hinge or a ball joint of two
parts stops.

The converter keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies, its obsolete parts, the helper files a rename leads to and
its printed parts that have no plain part into GLB shapes, each checked against the LDraw files it
came from, gathers their connection points from the LDCad Shadow Library and the few placed by hand in
`by-hand/`, adds a point of its own at each open tube under a part, fills each shape into a
solid grid for telling when parts overlap, works out which parts make a hinge or a ball joint and the
angles at which it stops, writes the tables that lead renamed parts and
Rebrickable's part and color numbers to them, packages it all as a release, checks a build against
references committed in `references/` and its solid grids on real set models, builds a whole
release in one run, with a report of it, and makes each release on GitHub as a draft for the owner to
publish. From an unpacked LDraw library, all parts, or one:

```sh
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder>
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder> --part 3001
```

The shapes go in `<folder>/shapes/`, and `<folder>/shapes.json` lists every part converted, with
its shape's checksums and credits, or why it has none, and whether a parts picker offers it: not an
obsolete part, nor a helper file converted only because a rename leads to it. Which helper files a
rename leads to comes from the renames table: give the one the `tables` command wrote with
`--renames <folder>/renames.json`, as the `build` command does, or the command works one out from the
library alone. The `connections` and `grids` commands below take `--renames` the same way.

From an unpacked LDraw library, an unpacked Shadow Library and the pins file, which says which LDraw
update the Shadow Library covers:

```sh
cargo run --release -- connections --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --out <folder>
```

Each part's points go in `<folder>/connections/<part>.json`, a folder of their own since they are
under the Shadow Library's CC BY-SA 4.0 license. `<folder>/connections.json` lists every part with
its file's checksums, the points that are not on its shape, and whether LDraw changed the part after
the Shadow Library was made, or why it has no points. The command also adds the points in `by-hand/`,
which the Shadow Library lacks, or those in the folder `--by-hand` names. Each is marked `added` in its
part's file, and `<folder>/connections.json` says which parts were given them, and which entries are
stale, lost or no longer needed (see `by-hand/README.md`). A tire's, a wheel's, a window glass's or a frame's
point is marked `filled` in an assembly that holds its partner already, so that a reader puts no second tire on
a wheel that has one. A ball, or a socket for one, that turns freely also
gets the way its stem leaves it, or it opens, as `out`, worked out from the part's shape.

A part also gets a point of type `tube` at each open tube it draws with one of LDraw's tube files,
`stud4.dat` and the like. `tube` is this project's own type: the Shadow Library leaves tubes out on
purpose, since a reader that took them all the time would snap parts half a stud off, so the points are
worked out from the LDraw files alone. A tube point's `position` is the tube's mouth, a stud enters along
minus Y of its `orientation`, whose length times 4 LDU is the tube's length, and its `values` are empty. It
is written also where the part has an ordinary socket at the same mouth, and it does not promise that the
tube is empty. A tube a part draws without one of the tube files has none, unless one is placed for it in
`by-hand/`. In a part's file the tube points follow its other points, each tube once, so no other point
moves. `<folder>/connections.json` says for each part how many tube points its file holds, how many were
left out as repeats, and how many a reference took out of shape; and, under `tube_finds`, what the command
found that its rules for tubes do not cover: a file of `p/` described as a stud tube that is on neither of
its lists, a tube file the Shadow Library has come to give a point, and a part that reaches a tube file's
coarser copy. It prints those too, and none fails it. A release's `README.md` says how a reader takes a
tube point.

From an unpacked LDraw library, all parts, or one:

```sh
cargo run --release -- grids --ldraw <library>/ldraw --out <folder>
```

Each part's solid grid goes in `<folder>/grids/<part>.grid`: 24 bytes giving the position of its
first cube, in LDU, and its size in cubes, then one bit a cube. Each cube is 1 LDU on a side and
centered on whole LDU, and the grid is the part's solid shrunk by half an LDU all round, so parts
that touch or press together share no cube. `<folder>/grids.json` lists every part with its grid's
checksums, its size and whether it is suspect, or why it has none.

From an unpacked LDraw library, and the folder the three commands above wrote into:

```sh
cargo run --release -- joints --ldraw <library>/ldraw --build <folder>
```

It finds every two finger points that make a hinge, fills in both parts with cubes of 1/8 LDU, and turns one
about the hinge's line, a degree at a time, to find the angles at which the two do not meet. It finds every ball
and socket that make a ball joint too, and tilts the ball in 16 directions until the two meet. All parts take
about 20 minutes on four threads and 5 GB of memory. `<folder>/joints.json` lists every hinge with its free
ranges and every ball joint with its tilts, or why they are not known. The command checks the pairs whose
stops are known and puts in the corrections, both from `by-hand/stops.json` (see `by-hand/README.md`), and
fails, once the list is written, when a known pair stops elsewhere though its LDraw files have not changed.

From an unpacked LDraw library, the folder holding Rebrickable's five files from the sources release,
and the list the `shapes` command wrote:

```sh
cargo run --release -- tables --ldraw <library>/ldraw --rebrickable <sources> \
  --shapes <folder>/shapes.json --out <folder>
```

`<folder>/renames.json` leads every redirect, alias and physical-color file in the library to the
part it stands for, with the position, rotation and color the file places it in, so a design that
names an old file opens on the current part. Two redirects, `32531` and `32532`, turn their brick a quarter
turn that the brick they stood for did not have, so a short list in `src/tables/renames.rs` corrects them, for as
long as LDraw's files have that turn. Given the previous release's renames table with
`--previous`, it also carries forward the renames whose files LDraw has since deleted.
`<folder>/catalog.json` gives each of Rebrickable's part numbers the LDraw name it is drawn as, or
none, and each of its color numbers its LDraw color. The name is the one Rebrickable maps the number to,
which may be an old name or a print: what it draws is where that name ends, so a print has one plain
part everywhere. Only a number whose mapped name draws nothing, or that has none, takes a name found
another way: the name equal to its number, or the name of the part Rebrickable says it is a print of,
marked `shown_plain`. `<folder>/tables.json` lists the files left out of the renames and the carried renames
dropped, each with the reason, and under `unused_corrections` each correction on that list that was not used, with
why and what to do about it. `<folder>/names.json` says where every name a design can use ends:
at a part drawn as itself, at a part drawn in its place as a rename or as the plain part of a
print, with how it is placed and colored, or at no shape, with why. The `package` command below
turns it into the release's `lookup.json`, which is what a program opening a design reads: the
renames table and the index are for builds, change lists, a part's category and credits. A program that
searches the parts reads the release's `search.json`, which `package` makes too. The archive's readme says
how a reader goes through each.

From the folder those four commands and the `overlap` command below wrote into, the unpacked LDraw
library and Shadow Library, the pins file, and the release's version:

```sh
cargo run --release -- package --build <folder> --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --version 2.0.0 --out <release>
```

It writes the index, the lookup, the search file, the joints, the color table, the change list, the credits,
a readme and the license texts into `<folder>`, then packs them with every part's files into
`<release>/part-data-2.0.0.zip`, beside a `SHA256SUMS` that lists its checksum. The lookup maps every name
a design can use to what it draws, in a few characters: a part drawn as itself, with which files it has; a
part drawn in its place, as a rename or as the plain part of a print, with how it is placed and colored;
or no shape, with why. The search file, `search.json`, gives every part to pick its description, and leads
Rebrickable's part numbers and the numbers LDraw has replaced to those parts; the numbers of prints that are
drawn as their plain part are listed apart, by that part. The command fails, once all is written, when the
lookup lacks a name a design can use, holds a name that leads to no part drawn as itself, or does not agree
with the index on a part's files. The index gives every part's files with their checksums, whether its grid
is suspect, its authors
and licenses, and why it lacks any output; it also records the converter's commit, the Rust toolchain and
the pins it was built from, and the check results the next release compares against: the overlap check's
share and pairs, the set models' names with no shape, and the share of Rebrickable's part numbers that
reach a shape. The version is `MAJOR.MINOR.PATCH`: MAJOR is the index's format version, MINOR goes up when
the sources change, and PATCH when only the converter does. Given the previous release's index with
`--previous`, in its unpacked archive, the command checks the version follows it and lists the parts
added, removed, renamed and changed since, and counts Rebrickable's part numbers that draw another part,
which `<folder>/redrawn.json` and the run report list, and the joints added, removed and changed, as long
as that release has a joints file, with those whose stops moved by more than 5 degrees in
`<folder>/moved-stops.json`; the first release of a format version is `<format>.0.0`, and this format's is
`2.0.0`.

From the folder the `shapes`, `connections` and `grids` commands wrote into, and the unpacked LDraw
library and Shadow Library:

```sh
cargo run --release -- references check --build <folder> --ldraw <library>/ldraw --shadow <shadow library>
```

It compares the shapes and connection points of the parts in `references/` with their references,
and places pairs of them as `references/placements.json` says to see whether their solid grids share
a cube. What it found goes in `<folder>/references.json`. It fails when a part differs from its
reference, unless a source file the reference was made from has changed since: then the reference is
stale, and is reported instead, until it is remade (see `references/README.md`).

From the folder the `grids` and `tables` commands wrote into, the folder holding the set models from
the sources release, and the pins file, which names them:

```sh
cargo run --release -- overlap --build <folder> --models <sources> --pins sources/pins.json
```

It places the parts of each set model where the model places them, each as the part its name ends at in
`<folder>/names.json`, a print as its plain part, and checks every pair whose boxes meet and whose solid
grids line up cube for cube: one turned from the other by quarter turns, and moved by whole LDU. What it
found goes in `<folder>/overlap.json`: the share of checked pairs that share a cube, the pairs that do,
the pairs and parts it skipped, by why, and how many of the names the models place have no shape, by why.
The index records those counts for the next release to compare with. A part a model carries itself is
skipped, and is not one of them. It fails only when `limits.json` sets a limit and the share is above it.
The limit is 0.5568%: release 1.0.0's measured share, 0.3068%, plus 0.25 percentage points, and it
changes only by a pull request that gives the reason.

From the folder the `tables` command wrote into, and the unpacked LDraw library:

```sh
cargo run --release -- prints --build <folder> --ldraw <library>/ldraw
```

It compares the bounding box of each print with that of the plain part it stands in as, to catch a plain
part picked wrongly from the print's name. `<folder>/prints.json` lists each print that reaches more than
4 LDU beyond its plain part on any side, or lies apart from it, and its own shape goes in
`<folder>/prints/` for the review page. It does not fail for those, and the release's archive holds neither.

LDraw draws a few prints turned from their plain part, so a short list in `src/tables/names.rs` turns the plain
part to match. For each print on it the command counts the corners of the plain part that match a corner of the
print, as turned and without the turn. A right turn, with 95% or more, is not mentioned. The command fails when
a turn is wrong: the share without it is at least 20 percentage points higher. It only reports a turn in doubt, and
a listed print whose turn is not used, with why. `<folder>/prints.json` holds these under `turns` and
`unused_turns`. The folder must come from the same version of the converter as the command.

To build a whole release in one run, from the folder holding the kept sources, as the sources release
keeps them, and the pins file, once the review page's viewer is bundled:

```sh
npm ci
npm run viewer
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 2.0.0 \
  --work <empty folder> --out <release>
```

It checks every source against its pins and the version against the release before, unpacks the libraries
into `<empty folder>`, runs each command above on every part, and packages the release into `<release>`,
beside `run-report.json`: the sources, how many parts have each output, every part that failed one and
why, what each check found set against the release before, each of Rebrickable's part numbers that draws
another part than in that release, the ten largest files, and the run's wall time, processor, threads and
peak memory; and `review.html`, a page to open by double-clicking that draws a sample of the parts, their
connection points and their solid grids, a sample of the joints at their stops, and new tires on their wheels
and glass in its frame, put together, and lists the files
the draft release must hold, for looking over before the release is published. Given the previous
release's unpacked archive with `--previous`, it carries its renames forward and lists the changes since;
given also the folder its archive and run report were downloaded into, with `--previous-assets`, the run
report sets the archive's size and the wall time against that release's. The run report also gives the
size of `lookup.json` and of `search.json` as they are, with gzip and with brotli, how many parts and numbers
`search.json` holds, how many parts are converted because they are obsolete, a helper file a rename leads to,
or printed with no plain part, and how many of those have
connection points, each printed part converted as its own shape, and each print that does not sit on its
plain part. It counts the hinges and the ball joints that have stops, never stop, or are not worked out, by
reason, and gives the size of `joints.json`, how long the step took, the joints whose stops moved, the
ball joints whose tilts change by more than 10 degrees with a turn about the stem, and those that tilt
under 20 degrees some way. The page's sample takes some of each of these. It fails, once all is written,
when a part differs from a reference that is not stale, a placement is wrong, the share of overlapping
pairs is above the limit, the lookup's check fails, a joint whose stops are known stops elsewhere, a
print listed as turned from its plain part no longer is, or `3660`, a common old part that once led
nowhere, does not end at an exact shape.

A release is built on GitHub by the **Build a release** workflow, started by hand with the release's
version as its only input. It fetches the sources release the pins name and the latest published
release, runs `build` on GitHub's standard Linux runner, and makes a draft release `v<version>` holding
the archive, its `SHA256SUMS`, `run-report.json` and `review.html`. Nothing is published until the
owner has looked over the review page; CONTRIBUTING.md says how.
