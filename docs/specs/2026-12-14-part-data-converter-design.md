# Convert LDraw parts into versioned part-data downloads

**Status:** draft.

**Work item:** `2026-12-15-part-data-converter`. No issue.

**Whose decisions these are:** the owner is the person who owns this repository; they approve this
spec, look over each build and publish its release. A choice marked **session's call** was made by
the assistant session that wrote this spec, not by the owner, who can change it while reviewing.

## Intent

A web application lets people design models from real brick parts in the browser: pick a part,
place it in 3D, and it clicks onto other parts at their real connection points (studs, Technic
pins and holes, later clips and bars). It warns when parts overlap, and it lists the parts a design
needs. For every part, the application needs three things: a shape it can draw, the part's connection
points, and a solid form for the overlap check. It also needs a way to get from the part and colour
numbers its catalogue uses (Rebrickable's) to the part files.

None of this exists in a form a browser can use. The shapes are in the LDraw parts library, where one
part is a text file that points at a median of 15 other files, so a browser would have to fetch and
resolve dozens of files for every part. The connection points are in the LDCad Shadow Library, in
LDCad's own files, with values inherited from other files. Solid forms exist nowhere and have to be
computed.

This repository is a public, open converter that turns those libraries into files a web page can
draw and fit together, and publishes them as versioned downloads, with the licences and credits of
the libraries they came from. It is a project of its own, apart from the application that reads its
output. The application's deploy downloads one named version and serves the files. The application
is the first reader, but nothing here is specific to it, and no product is named in the repository,
its file names, its paths or its credits, since the product may be renamed.

Throwaway spikes outside this repository have shown that each step works: real LDraw shapes and
Shadow Library connection points for three parts snapped together correctly in a browser page (the
"two-scenario demo", described in CHK-5), a solid form computed from the shapes found overlaps in 13
real set models, and a converter in Rust ran over the whole set of plain parts in 43 seconds. This
spec turns those spikes into a tool that can be kept.

**Terms used here:**

- **LDraw** is an open standard and library of brick part shapes, in text files. Its unit is the
  **LDU** (LDraw unit): 1 LDU is 0.4 mm. A brick is 24 LDU tall and studs are 20 LDU apart.
- **Resolving** an LDraw file means following its references to other files, applying each
  reference's position, rotation and colour, until only triangles, four-sided faces and edge lines
  are left. **BFC** is LDraw's rule for which side of a face is the front.
- A **plain part** is an official LDraw part file that is not printed, not a sticker, not a helper
  file and not a redirect. A **plain assembly** is LDraw's "Shortcut" file type: several parts
  combined as one, such as a wheel with its tyre. The classification rule is CNV-2.
- A **redirect** is an LDraw file whose description starts `~Moved to`: the part was renamed, and
  the file holds one reference to its new name, sometimes with a rotation, which is what "the part
  was **turned**" means here.
- The **LDCad Shadow Library** (the Shadow Library) adds connection data to LDraw parts. A
  connection point (LDCad calls it a "snap") is a position and orientation with a type: a stud or its
  socket, a pin or its hole, a clip, a bar. A part gets the points of its own Shadow Library file,
  of any file that one includes, and of every LDraw file the part references (a stud primitive brings
  its stud), each moved by that reference's position and rotation, unless the Shadow Library clears
  them: a Shadow Library file can hold a "clear" instruction that removes points the part would
  otherwise get from the files it references, all of them or those with a given name. Collecting
  every point that is left into the part's own coordinates is **inheritance**.
- Every LDraw file starts with a header. Its `!LDRAW_ORG` line gives the file's type: `Part`,
  `Shortcut` (an assembly), `Part Alias` (the same part under a second number), `Physical_Colour`
  (a part fixed in one colour), and others for subparts and primitives. Its `!CATEGORY` line, or
  the description's first word when there is none, gives the part's **category**, such as Brick or
  Technic.
- The **solid grid** of a part is its shape filled in as a grid of 1 LDU cubes. The surface's cubes
  are marked, the empty space is flooded from outside, and what the flood cannot reach is solid. One
  layer is then taken off every side, so parts that only touch, or press together as real parts do,
  share no cube. A surface cube is one that a triangle of the shape passes through. A shape with a
  gap in its surface lets the flood in, so the space behind the gap comes out empty, not solid. Two placed parts overlap when their grids share a cube.
- **meshopt** is a compression for meshes inside a GLB, the binary form of the standard glTF 3D
  file. Browsers decode it with a 29 KB decoder.
- **Rebrickable** is a public catalogue of parts, sets and colours. Its downloadable data maps its
  part and colour numbers to LDraw's.

## Goals, non-goals and anti-goals

**Goals:**

- Every plain part and plain assembly in the official LDraw library (7,849 files in the library the
  spikes used) converted to a shape, its connection points where the Shadow Library has them, and
  its solid grid.
- A table from every Rebrickable part and colour number that reaches a published shape, including
  printed parts, which reach their plain part.
- Every build repeatable from the exact source files it records.
- Releases that are checked before anyone sees them, looked at by the owner before they are
  published, and never changed after.
- A change list with each release, so a reader knows which parts were renamed, turned, added,
  removed or changed.
- Fast enough that a full build is a few minutes, not an hour: the reason the converter is written
  in Rust (see Alternatives considered).

**Non-goals:**

- Printed and sticker part files, helper files, and LDraw's unofficial (not yet reviewed) parts.
  The application shows a printed part as its plain part, and printed and sticker files are 58% of
  LDraw's files.
- Lower-detail shapes, storing studs once instead of in every part, or Draco compression. The
  format version (OUT-1) leaves room to add any of them later.
- Snapping, overlap or any other use of the data. That belongs to the application.
- Serving the files, or compressing them for transfer (brotli or gzip). The application's server
  does that.
- Rebuilding automatically when a library updates.
- Pictures of parts for a part picker.

**Anti-goals,** failures even if it technically works:

- A part that looks misshapen.
- Connection points that work less well than in the two-scenario demo.
- A release that changes after it was published, or that a reader cannot check against its
  checksum.
- A renamed or turned part that silently breaks a saved design in the application: the rename must
  be in the data, with its turn.
- A product name in the repository, a path, a file name or the credits.
- A machine, a person's computer or another repository named in anything committed.
- Credits that leave out an author or a licence the sources require.

## Requirements

### Sources

- **SRC-1** The build reads four sources, each from a pinned copy: the official LDraw parts
  library (shapes, colours, part headers), the LDCad Shadow Library (connection points),
  Rebrickable's downloadable files that map its part and colour numbers to LDraw's, together with
  its part-relationships file (for printed parts, TBL-2), and a fixed list of official set models
  from LDraw's Official Model Repository, used only by CHK-7 and never published.
- **SRC-2** A pins file committed to the repository names, for each source, where its copy is kept,
  the version it is (LDraw's library update name, the Shadow Library's release or commit,
  Rebrickable's download date, each set model's name), and the SHA-256 of each file kept in the
  sources release (SRC-3), such as LDraw's library archive or one Rebrickable file. A build checks every checksum before
  it starts and stops if one differs.
- **SRC-3** The source copies are kept as assets of a release of this repository made for them,
  separate from the data releases, and never changed once made. A sources release is tagged
  `sources-YYYY-MM-DD` and marked as a pre-release, so it is never the repository's "latest"
  release; data releases are tagged `vMAJOR.MINOR.PATCH`. A build fetches sources only from
  there, so it does not depend on the upstream sites being up or unchanged, and an old build can be
  repeated. Session's call: LDraw's complete library and Rebrickable's download are replaced in
  place upstream, so keeping a copy is the only way to pin them. The LDraw library's CC BY licences,
  the Shadow Library's CC BY-SA 4.0, and Rebrickable's terms (any use, section 5.1) allow
  redistributing their files as they are. The set models come from LDraw's Official Model
  Repository; the sources workflow keeps only models whose header names a CC BY licence.
- **SRC-4** Updating the sources is a separate, hand-started workflow: it downloads the current
  files (or, for the Shadow Library, a release or commit given when it is started), makes the
  sources release, and opens a pull request that changes the pins file. Nothing changes the pins
  without that pull request being merged. This workflow is built first, before the converter:
  the first sources release it makes is what the reference files of CHK-2 and CHK-5 are made from.
- **SRC-5** Rebrickable's files (`part_mappings.csv.gz`, its colour mapping, and
  `part_relationships.csv.gz`, listed at https://rebrickable.com/downloads/) are fetched only from
  its Downloads files, which its terms
  (section 5.3) allow to be fetched automatically, once per sources update. Its web pages are never
  read by a program.
- **SRC-6** Unpacking a source archive refuses any entry with an absolute path or a `..` part, and
  unpacks into an empty folder.

### Converting

- **CNV-1** The converter is written in Rust, using existing crates where they exist (meshopt
  compression through bindings to the official meshoptimizer, parallel work, JSON). The LDraw
  resolver and the solid-grid fill are written in this repository.
- **CNV-2** A file in the library's `parts/` folder is converted when its `!LDRAW_ORG` type is
  `Part` or `Shortcut` and its description does not start with `~` (helper files and redirects) and
  does not contain "Sticker" or "Pattern", case ignored. `Part Alias` and `Physical_Colour` files are
  not converted; they reach the part they stand for through TBL-4. Shortcuts are the plain assemblies. This is the rule the spikes used. A test holds a
  list of known files of each kind (plain, assembly, printed, sticker, helper, redirect, alias) and
  checks each is classed as expected.
- **CNV-3** File names are matched without regard to case, and `\` and `/` are the same, as LDraw
  requires, on every operating system.
- **CNV-4** Resolving detects a reference loop, stops that branch, and records the part as failed
  with the loop's file names (RUN-2), rather than recursing without end.
- **CNV-5** Studs are drawn without the logo: the converter uses LDraw's plain stud files, never the
  logo variants.

### Outputs

- **OUT-1** Each build writes an index with a format version, a whole number. The format version
  changes only when a reader written for the old one would read the new files wrongly; a reader
  refuses an index whose format version it does not know.
- **OUT-1a** The index records where the build came from: the converter's commit, and each source's
  version and checksums as the pins file gives them (SRC-2). A reader with only the archive can tell
  what built it, and RUN-4 reads the previous release's sources from here.
- **OUT-1b** The index also records the build's check results that a later build compares against:
  the overlapping pairs and share of CHK-7, and the coverage share of CHK-8.
- **OUT-2** The index lists every converted part by LDraw file name without the extension, lower
  case (`3001`, `3062b`), and for each part: its LDraw description and category, whether it is a
  plain part or an assembly, which of the three outputs it has (shape, connection points, solid
  grid), the reason for any it lacks, its LDraw authors and licence, the SHA-256 of each of its
  files, and for each output a checksum of its decoded content (the triangles and lines, the points,
  the grid bits), which does not change when only the encoding does.
- **OUT-3** A part's shape is one GLB file with meshopt compression, at full detail, with studs in
  the mesh. Positions are stored in 16 bits on a grid of 1/64 LDU; a part too big for 16 bits at
  that step uses the smallest power-of-two step that fits, and the GLB records it in
  a way any glTF reader applies without knowing about it, such as the node's scale. Triangles are
  grouped by colour. Triangles in LDraw's "main colour" (16) form their own group so a reader can
  colour the part. LDraw's edge lines are kept as lines. Shading follows LDraw's BFC rules, and
  smooth shading is computed across faces that meet at a shallow angle and share no LDraw edge
  line. The GLB's copyright field
  names the part file's authors and its licence.
- **OUT-4** A part's connection points are one file holding a flat list: every point the part has
  after inheritance, as the Terms define it (its own file, included files, and the files its LDraw
  references reach, with the Shadow Library's clear rules applied), each with its type, position,
  orientation and every other value the Shadow Library has for it, in LDraw's coordinates (LDU, the
  part's own origin). Nothing the Shadow Library gives is matched or dropped; matching points is the
  reader's job.
- **OUT-5** A part's solid grid is one file: the grid's position in the part's coordinates, its size
  in cubes, and one bit per cube. The cube is 1 LDU, the grid's axes are the part's axes, and its
  corner sits at whole LDU in the part's coordinates, so two parts whose positions differ by whole
  LDU and whose rotations differ by quarter turns have grids that line up cube for cube. A part whose grid would exceed 120 million cubes
  gets no grid, and the index says why. In the library the spikes used, two assemblies did
  (34993c01 and 35011c01).
- **OUT-6** The build writes LDraw's colour table (from the library's `LDConfig.ldr`): for each
  LDraw colour number, its name, its colour, its edge colour and its finish, such as transparent or
  metallic, so a reader can draw the shapes without the LDraw library. Session's call: the shapes
  name colours by LDraw number, and nothing else in the download says what those numbers look like.
- **OUT-7** Connection-point files are kept apart from shapes and solid grids, in their own folder,
  so the share-alike licence (LIC-2) covers only those files.

### Tables

- **TBL-1** The build writes a table from each Rebrickable part number to the LDraw file it is drawn
  with, and from each Rebrickable colour number to an LDraw colour number, taken from Rebrickable's
  mapping files. A part is never matched by an equal number alone: equal numbers name a different
  file for about 1.5% of pieces in real sets.
- **TBL-2** A Rebrickable part whose mapped LDraw file is printed, a sticker, or missing reaches the
  plain part it is a print of, through Rebrickable's part relationships ("print of") and that plain
  part's own mapping. The table marks such entries, so a reader knows the shape is the plain part.
- **TBL-3** A Rebrickable part that reaches no published shape is listed in the table with no file,
  so a reader can tell "not mapped" from "not looked up".
- **TBL-4** The build writes a renames table from every redirect, `Part Alias` and `Physical_Colour`
  file in the library: the old name, which of the three kinds it is, the current name it leads to
  (following chains to the end), its position and rotation, and for `Physical_Colour` files the
  colour, so a saved design or a Rebrickable mapping that names such a file opens on the part it
  stands for, in the same place. TBL-1 resolves its entries through this table. Session's call.

### Release package

- **PKG-1** A data release is one archive, plus a `SHA256SUMS` file listing the SHA-256 of the
  archive. Session's call: about 23,000 files per release are too many to attach separately, and a
  GitHub release allows at most 1,000 assets. The archive unpacks with standard tools.
- **PKG-2** Inside the archive: the index (OUT-1), the colour table (OUT-6), the Rebrickable table
  (TBL-1), the renames table (TBL-4), the change list (PKG-4), the credits (LIC-3), a folder of
  licence texts, a readme saying what is where and which licence covers each folder, and one folder
  each for shapes, connection points and solid grids, each part's file named by its name in the
  index. The run report (RUN-3) is attached to the release beside the archive, not inside it.
- **PKG-3** Release versions are `MAJOR.MINOR.PATCH`. MAJOR is the format version (OUT-1). MINOR
  goes up when the sources change. PATCH goes up when only the converter changes, with the same
  sources. A new MAJOR resets MINOR and PATCH to 0, whether or not the sources changed too; a new
  MINOR resets PATCH to 0. Session's call. A rename or turn does not change MAJOR: it is in the renames table and
  the change list, which a reader moving to a new version reads.
- **PKG-4** Each release has a change list against the release before it: parts added, removed,
  renamed (with any turn), and parts whose shape, connection points or solid grid changed. A name in
  the previous index that is now in the renames table (TBL-4) is a rename to the part it leads to,
  not a removal; any other name no longer in the index is a removal. Changes are found by comparing
  the content checksums (OUT-2) in the two indexes, so a change to the encoding alone marks nothing
  as changed. The first release lists nothing.

### Checks before release

- **CHK-1** Shapes: for every part, the GLB is decoded and its triangles compared with the
  triangles resolving the LDraw files gives. Every triangle the converter keeps is present, each
  corner within half the GLB's position step of the resolved corner. Triangles of zero area and
  exact duplicates are dropped by design; the check counts those dropped and reports them, and
  nothing else may be missing.
- **CHK-2** Shapes have an independent reference: for a fixed list of at least 50 parts, covering
  bricks, plates, slopes, curved and Technic parts, and assemblies, the decoded triangles are
  compared with stored reference meshes, each corner within half the GLB's position step. The
  reference meshes are made once, after the first sources release (SRC-4) and before the converter
  is written, by running the separate Python converter written during the spikes on the LDraw copy
  in that release. That converter matched the Rust spike exactly on every part. It is a throwaway
  that lives on the owner's computer, outside this repository: the owner runs it, or hands it to
  the builder for this one use, and it is not brought into the repository or kept up. The reference
  meshes are committed with the SHA-256 of every LDraw file each was made from. Without this, CHK-1 would only check that
  encoding lost nothing, since the same resolver makes both sides.
- **CHK-2a** When a sources update changes a file a reference (CHK-2 or CHK-5) was made from, the
  reference is reported as stale in the run report instead of failing the build, and the part is
  added to the review sample (CHK-9). After the owner has looked at it, the reference is remade from
  the converter's own output and committed with its new checksums, in a commit that names the
  parts. Session's call: the Python converter is not kept up after the first references are made,
  so a remade reference is checked by
  the owner's eye, not by a second converter, and CHK-2 is fully independent only for references
  whose files have not changed since they were made. The run report gives the share of CHK-2's
  references still made by the Python converter, so the owner sees the check weakening.
- **CHK-3** Every mesh is non-empty, has finite coordinates, and has every index in range.
- **CHK-4** Connection points lie on their parts: each point is inside the part's bounding box grown
  by 1 LDU, and within 8 LDU of the part's surface (a point at a Technic hole's centre is about 6 LDU
  from the hole's wall). Session's call on the numbers; the builder may tune them, reporting why.
- **CHK-5** Reference connection points: for a fixed list of parts, starting with the
  two-scenario demo's parts, 3003 (brick 2x2), 3701 (Technic brick 1x4 with holes) and 2780
  (Technic pin with friction), the converted points are compared with reviewed reference files
  committed in the repository. The demo showed that with these points a 2x2 brick goes onto another
  in exactly nine places (by four, two or one studs), a pin seats in any of the brick's three holes
  from either side, and a second Technic brick goes on the pin's free end by any of its three holes.
  The reference files are made once, like CHK-2's, by the spikes' Python converter on the first
  sources release, checked against the facts below, and committed with the SHA-256 of every Shadow
  Library and LDraw file they came from, so CHK-2a can tell when one is stale.
  The tests check the facts those placements depend on: the 2x2 brick has four studs on top and four
  sockets underneath, 20 LDU apart and lined up with each other; the Technic brick's three holes are
  20 LDU apart with parallel axes; the pin has a connection at each end, along one axis. The
  reference list then grows with more parts as the application uses more kinds of connection. The
  converter does not carry its own copy of the application's matching.
- **CHK-6** Solid grids: placed as in the demo, the reference parts' grids share no cube. The
  placements are written by hand, as a position and rotation in LDU, in the committed reference
  files: a 2x2 brick square on another is the same brick 24 LDU higher (LDraw's -y is up); a pin
  seated in a Technic brick's hole is the pin placed so its connection point and axis meet the
  hole's, as the demo placed it. The converter only applies these placements; it works none out. Placed half a stud off
  sideways, or one plate down into each other, two 2x2 bricks share cubes.
- **CHK-7** Solid grids on real models: the build checks the set models of SRC-1 with the solid
  grids. It checks only pairs of parts whose bounding boxes meet, whose rotations differ by quarter
  turns, and whose positions differ by whole LDU, so the two grids line up cube for cube and
  "share a cube" needs no further rule. Other pairs are skipped and counted. It reports the share of
  checked pairs that overlap, and lists the parts in overlaps that the previous release did not
  have. The overlap spike measured 0.85% on 13 models of 12 sets, including pairs at odd angles,
  so it is no limit for aligned pairs. Until a limit is committed, CHK-7 reports and does not fail
  the build. After the first build, the limit is set to its measured share plus 0.25 percentage
  points, in a pull request the owner merges; from then on a share above the limit fails the build,
  and the limit changes only by a pull request that gives the reason. Session's call on the margin.
- **CHK-8** The run report gives the share of Rebrickable part numbers in the table that reach a
  published shape, and how it compares with the previous release. It is reported, not a gate.
- **CHK-9** The owner's review: each build makes a review page, one self-contained HTML file attached
  to the draft release, which opens by double-clicking with no server. It shows each sampled part's
  GLB in an existing web 3D viewer that decodes meshopt, with its name, its description and its
  connection points drawn as markers. The sample is: every part on the reference lists, 60 parts
  picked at random with the version as the seed, and up to 40 parts whose shape changed since the
  previous release, picked at random. Session's call on the numbers.

### Running and publishing

- **RUN-1** The converter is one command-line program. The same command builds a release locally
  from a folder of sources and in the build workflow, so a contributor can run any build, or any
  single part, without GitHub.
- **RUN-2** A part that fails one output (it cannot be resolved, it has a reference loop, its grid
  is too big, a check fails for it) is still published with the outputs it does have. The index
  records which output it lacks and why, and the run report lists it. A failed check withholds that
  part's failing output. The build as a whole fails only when a source checksum is wrong, a part on
  a reference list (CHK-2, CHK-5, CHK-6) fails against a reference that is not stale (CHK-2a), or
  CHK-7 fails.
- **RUN-3** Each build writes a run report: the source versions, counts of parts with each output,
  every failed part with its reason, the change list in short, the coverage of CHK-8, the overlap
  share of CHK-7, the wall time, the processor and thread count, and the peak memory.
- **RUN-4** A build is started by hand on a GitHub Actions workflow, with the release version as
  its only input. It refuses a version that already has a release, and a version that breaks PKG-3's
  rules when compared with the index of the latest published data release (tagged `v…`; sources
  releases are never compared): a MAJOR that is not the format
  version, a MINOR that did not go up when the pins changed, or a PATCH bump with changed pins. Two
  builds never run at the same time: a second build started while one runs waits for it. With no data release yet, the version must be
  `<format version>.0.0`.
- **RUN-5** The build workflow makes a draft release with the archive, `SHA256SUMS`, the run report
  and the review page. Only the owner publishes it, by hand, after looking over the review page; a
  draft can be deleted instead. A published release is never edited: assets are not replaced and
  tags are not moved. Where GitHub offers immutable releases, the repository turns them on.
- **RUN-6** Only the jobs that make a release (the data release of RUN-5, the sources release of
  SRC-4) or open the pins pull request have permission to write to the repository; every other job
  only reads.
- **RUN-7** The build runs on a standard GitHub-hosted Linux runner for public repositories. The
  spike's figures are the speed baseline: 43 seconds for every plain part and assembly, on an 8-core,
  16-thread laptop processor with 38 GB of memory, against about 11.5 minutes for the same work in
  parallel Python. The build must fit the runner's memory with a margin; the peak is measured on the
  runner early in the build-out. The spike peaked at 12 GB because each thread kept its own cache of
  resolved files. Speed is not an absolute target, and is never bought with
  worse output.

### Licences and credits

- **LIC-1** The converter's code is MIT-licensed, with a `LICENSE` file at the repository's root.
- **LIC-2** The data keeps its sources' licences: shapes, solid grids and the colour table are
  under the licence of the LDraw files they come from (CC BY 4.0, or CC BY 2.0 where a file says
  so); connection-point files are under CC BY-SA 4.0, as the Shadow Library is; the Rebrickable
  table carries a statement that its data is sourced from Rebrickable, as Rebrickable's terms
  (section 5.1) ask. Rebrickable's terms are at https://rebrickable.com/terms/, as read on
  2026-12-15; the section numbers in this spec are from that reading.
- **LIC-3** The credits file names each source with its version, link and licence, says which
  folder each licence covers, and lists every author of every LDraw file used, read from the files'
  headers. Rebrickable's name appears only in that source statement, never in a name, path or file
  name, since it is a trademark (its terms, section 6.1).
- **LIC-4** The credits file says that LEGO is a trademark of the LEGO Group, which does not
  sponsor, authorise or endorse this data. Session's call.

## Alternatives considered

- **Python for the converter.** The spikes' tools were Python (with Node for meshopt), and the
  application's existing data tooling is Python. Rejected on the owner's rule: speed is a
  requirement with quality, matching the application's stack is no reason since this repository is
  separate, and Rust is used where it does not mean writing everything from scratch. The Rust spike
  was about 16 times faster overall (43 s against about 11.5 minutes, at 16 workers each), gave
  identical meshes and solid grids for all 7,849 files, and needed no library that does not exist.
- **Go.** Not tried: the owner's order was Rust first, Go only if Rust meant writing everything from
  scratch, and it did not.
- **TypeScript,** to share a language with the browser that reads the output. Rejected for the same
  speed reason, and because the output's reader is a file format, not shared code.
- **A home-made binary mesh format.** About 3% smaller than GLB once compressed, but no existing tool
  can open or check it.
- **Draco compression.** About 30% smaller than meshopt, but its browser decoder is about 345 KB
  against meshopt's 29 KB, and its decoding cost was not measured.
- **Converting every LDraw file, printed and sticker files included.** Nearly half the data, for
  parts the application shows as their plain part.
- **Attaching every part file to the release.** About 23,000 files is over GitHub's 1,000-asset
  limit and slow to fetch; one archive is checked by one checksum.
- **Fetching sources from upstream at build time.** LDraw's complete library and Rebrickable's
  files are replaced in place, so the same pins could give different bytes, and an upstream outage
  would stop a build.
- **Snap-testing parts with the converter's own matching code.** It would be a second copy of the
  application's matching, which could drift from it. Reference connection points (CHK-5) check the
  data instead. Overlap is treated differently because, for grids that line up cube for cube, it is
  a property of the data itself (two grids share a cube or not) with no rules to copy; CHK-6 and
  CHK-7 test only such placements, and leave odd angles and what to warn about to the application.
- **Failing the whole build when any part fails.** Two parts are already too big for a grid, and
  third-party files will have errors; one bad file would block every release.
- **Rebuilding when a library updates.** A library update can rename or turn a part, which a reader
  has to plan for; a release is made by hand.
- **Equal-number matching from Rebrickable to LDraw.** Wrong for about 1.5% of pieces; Rebrickable's
  mapping reaches a shape for 98.06% of pieces in real sets, against 94.33% for equal numbers.

## Risks

- **Memory on the hosted runner.** The spike peaked at 12 GB with a cache per thread. Handled by the
  measuring on the runner early (RUN-7); how memory is brought down is the builder's.
- **Rebrickable's terms grant no formal licence.** Section 5.1 allows the data "for any purpose,
  including commercial, no licensing/payments required", and asks for a source statement. This is
  the session's reading, not legal advice. If the terms change, the table can be dropped from a
  release without touching the shapes; equal-number matching is the fallback at 94.33%.
- **Rebrickable's download addresses change.** The sources workflow (SRC-4) fails loudly, and
  existing releases are unaffected because they use kept copies (SRC-3).
- **Renamed or turned parts break saved designs.** Handled by the renames table with each turn
  (TBL-4) and the change list (PKG-4). What a design does with them is the application's job.
- **The Shadow Library is mostly one person's work.** Its data may have mistakes, and the converter
  passes them on. The reference checks (CHK-5) catch changes on the reference parts. Other mistakes
  are found by the owner's review or by the application, and fixed upstream.
- **Classification by description has exceptions.** Handled by the known-cases test (CNV-2); a
  misclassified part shows in the counts of the run report and the review page.
- **Large parts lose precision.** A part too big for 16 bits at 1/64 LDU uses a coarser step (OUT-3),
  and CHK-1 checks it against its own step. The run report lists the parts with a coarser step.
- **A random sample cannot find every misshapen part.** The automatic checks (CHK-1 to CHK-3) cover
  every part; the sample adds changed parts and reference parts to the random ones (CHK-9). A part
  found misshapen later is fixed in a PATCH release.
- **False overlaps in the solid grids.** The overlap spike found 0.85% of neighbouring pairs overlap
  in real models, many of them real mistakes in the models, odd angles, or soft parts. CHK-6 and
  CHK-7 stop a build that makes it worse. Deciding which overlaps to warn about is the application's.
- **Malformed source files.** A part that fails is published with what it has (RUN-2); a loop is
  stopped (CNV-4); archive entries cannot escape their folder (SRC-6).
- **A release changing after publishing.** Drafts until the owner publishes, no replacing assets,
  immutable releases where offered, and a checksum a reader checks (RUN-5, PKG-1).
- **Share-alike reaching further than the connection data.** Connection-point files are kept in
  their own folder (OUT-7), and the credits say which licence covers which folder (LIC-3).

## Left to the builder

- The angle below which faces are shaded smoothly (OUT-3).
- The exact name of Rebrickable's colour mapping file (SRC-5), confirmed when the sources workflow
  is written.
- How memory is kept within the runner's (RUN-7): the session expects one cache of resolved files
  shared by all threads, with fewer threads as the fallback.
- The program's name, its commands and options, and the Rust crates used, apart from what CNV-1
  names.
- The pins file's name and layout.
- The archive's compression, and the names of the files and folders inside it, within PKG-2.
- The JSON layout of the index, connection-point files, tables, change list and run report, and the
  binary layout of the solid grid, within OUT-1 to OUT-6.
- Which web 3D viewer the review page uses, as long as it decodes meshopt and opens from a file.
- The parts on the reference lists beyond those this spec names, and the official set models used
  by CHK-7, starting from the 13 the overlap spike used where they are still published.
- How the reference meshes for CHK-2 are stored in the repository, with the credits their LDraw
  files need.
