# Let a tire join its wheel and glass its frame

<!-- cspell:words minifig minifigs -->

**Status:** draft.

**Work item:** `2026-12-18-parts-with-no-connection-file`. No issue.

**Amends:** `docs/specs/2026-12-18-joint-stops-design.md`: PNT-2 and PNT-4 (what the file of points placed by
hand takes, and when an entry is no longer needed: HAN-1, HAN-3) and VER-4 (which parts given points by hand
the review page draws: PAG-3). `docs/specs/2026-12-14-part-data-converter-design.md`: OUT-4 (an assembly's
points: FUL-1), CHK-4 (points in the middle of a wheel: CHE-3) and CHK-9 (the review page draws pairs: PAG-1).
Where this spec and an earlier one disagree, this one wins; the rest of them stands. Requirement numbers not
defined here are theirs (CHK, OUT: the converter spec; JNT, PNT, VER: the joint spec).

**Whose decisions these are:** the owner owns this repository and approves this spec. A choice marked
**session's call** was made by the assistant session that wrote it, and the owner can change it.

## Intent

A **brick designer**, a program that lets a person build a set on screen, reads this project's releases. It
joins two parts where their connection points meet. A part with no such point can never be joined: it is
always loose, and stays behind when the thing it sits on moves. In release 2.0.3 that is 1,325 of 8,336 parts.
For 1,303 of them the source of the points, the LDCad Shadow Library, has nothing. This project already uses
its latest commit, and its open pull requests cover two of them.

Most of the 1,325 hardly appear in real sets. In the 12 set models measured, about 39,800 placed parts, 55
have no usable point: a window glass (`60602`, 46 times), two tires (`44771` and `23799`, 4 each) and a cape.
So this work gives points to two families, tires and window glass, and to the wheels and frames they go in.
Those have connection files, but the ones looked at have no point that a tire or fixed glass could join.

The bar is the owner's: a set can be built step by step as its instructions print it.

**Nothing changes in the designer when this ships.** It joins only studs today. Reading these points is part
of its own queued work on more kinds of connection.

**Terms used here:**

- **LDraw** is the free library of drawn brick parts that this project converts. The **Shadow Library** adds
  to its files where parts join.
- A part's **connection file** lists its connection points. The **run report** says how a build went. The
  **review page** is a web page a build makes for the owner to look at before publishing. All three are the
  converter spec's (OUT-4, RUN-3, CHK-9).
- **LDU** is LDraw's unit, 0.4 mm. An **assembly** is an LDraw part made of other parts, such as a wheel with
  its tire on. A part an assembly uses mirrored is reached by a **mirrored reference**.
- A **connection point** has a `type`, a `position`, an `orientation` (nine numbers, a matrix row by row,
  whose columns are its x, y and z directions) and `values`, a map of whatever else is said of it.
- A **fit point** is a connection point of the Shadow Library's type `gen`, a made-to-fit shape, that says
  where a tire, a wheel, window glass or a frame joins its partner. Among its `values`, `group` is a name
  shared by parts that fit, `gender` is `M` or `F`, and `bounding` is its shape: `cyl` with a radius and half
  a length for tires and wheels, `box` with half its size along x, y and z for glass and frames, all in LDU.
  This work adds them by hand. The Shadow Library's own count only when their `group` is on the list of
  **library groups** that `by-hand/points.json` keeps (HAN-6): its three `rim` groups at first, and any name
  taken over under GLS-3 or HAN-3. Its other `gen` points are not fit points here.
- A **wheel** is any part in the release that a tire sits on, whatever LDraw calls it: Technic bushes such as
  `6577` are some.
- A **pair** is two parts with fit points of the same `group` and opposite `gender`: a tire (`F`) and a wheel
  (`M`), or glass (`M`) and a frame (`F`). These are the genders the Shadow Library uses.
- A **rim group** is the tires and wheels that share a `group`.
- **Placed by hand** means written in `by-hand/points.json`, which holds points the Shadow Library lacks.
- **The builder** is whoever plans and carries out this spec.
- **The recon** is a count made on 2026-12-22 with throwaway scripts on release 2.0.3, LDraw update 2026-11
  and the Shadow Library at its pinned commit. Nobody has looked at the parts. Every number needed is quoted
  here.

## Goals, non-goals and anti-goals

**Goals:**

- Every tire and every window glass with no connection file in 2.0.3 (89 parts whose `category` in
  `index.json` is LDraw's word for tire, spelled with a y, and 16 whose `category` is `Glass`) either gets a
  fit point or is on a list that says why not.
- Every wheel and frame that one of them goes in has the matching fit point.
- A reader can put a tire on its wheel, or glass in its frame, from the release alone.
- The owner sees the pairs put together before publishing.

**Non-goals:**

- Points for any other part without them: minifig, animal, fabric, electric and Technic parts. Owner's
  decision. None of the 55 placements is a Technic part, and nothing says which of them matter; one met in a
  real build can be queued then.
- Changing the designer.
- Glass that opens. The Shadow Library writes it as a hinge, and it has its points.
- Glass that has points already but whose frame may not (such as `2494`). Session's call: the goal is the
  parts with none.
- A general rule for pairing the Shadow Library's other `gen` points. That is the queued item
  `2026-12-18-connection-points-a-reader-guesses`.

**Anti-goals,** failures even if it technically works:

- A tire or glass that joins in the wrong place, and nobody was shown it.
- A point of the Shadow Library changed in the part it was written for.
- A release that the designer of today refuses, or reads differently.

## Requirements

### Fit points for tires and wheels

- **TIR-1** A tire's fit point is at the middle of the part of its inside that sits on the wheel. A wheel's is
  where that middle comes when the tire is on. The y direction of each lies along the axle, and all three
  directions are one unit long, square to each other and right-handed. Putting the two points together puts
  the tire on.
- **TIR-2** Tires and wheels are in one rim group when:
  1. an LDraw assembly has one on the other. An assembly is any file of the library's `parts/` that places
     both, itself or through the files it uses, with a print taken for its plain part. A tire is on the wheel
     that shares its axle line, within 1 LDU, and whose rim is nearest along it; or
  2. no assembly has the tire on any wheel, but the tire has the same inside as a tire that item 1 put in the
     group: its smallest radius within 0.5 LDU, and the width at that radius (where the radius is within 0.75
     LDU of the smallest) within 2 LDU; or
  3. the builder finds, from the parts' drawn shapes, that the wheel or the tire fits the group.

  Groups that share a member are one group. Two groups whose tires only have the same inside stay apart,
  unless the builder sees from the shapes that their wheels are alike: joining them by the numbers alone would
  chain groups together, and put a train wheel's tire with small car tires. When a tire fits two groups by
  item 2, the builder picks, or makes the two one. The builder settles all of these without asking, and says
  why in the entry's note (HAN-2); the owner sees each on the review page (PAG-1). A tire may so come to fit a
  wheel it was never sold with. Session's call. The recon found about 37 groups by item 1, holding 67 tires
  and about as many wheels. Of the 89 tires, 63 are in an assembly, 15 more match by item 2, `44771` among
  them, and 11 do neither. The numbers alone cannot replace known pairs: wheel `50944` takes tires whose
  smallest radii are 9.81 and 11.77 LDU.
- **TIR-3** A rim group's name is the Shadow Library's when one of its tires has one (`rim8_6`, `rim42_31`,
  `rim47_31`). A name that only a wheel has is not taken over, since it can be wrong: wheel `6014a` has
  `rim8_6`, copied with the rest of a smaller wheel's points, though its tires' insides are 11.77 LDU in
  radius and those of `rim8_6` 7.85. Otherwise the name follows that library's convention, `rimAA_BB`: the
  smallest radius on the wheel, where the tire touches it, and the distance between the ridges that hold the
  tire, in whole LDU. When two groups would get one name, the one whose first tire comes later by name gets a
  letter after it. Two groups that hold different names of the Shadow Library's are never made one: a part
  placed by hand that would join them goes in the one its assembly fits best, and its note says so. The recon
  has no such part. The name is only a name: readers compare it as text and take no size from it.
- **TIR-4** Where the places in the group's assemblies differ, the points are set so that every assembly's
  tire comes within 1 LDU of where the assembly has it. When that cannot be done, the entry's note says which
  assembly was followed and why. In the recon it can be done for every wheel. LDraw's assemblies win over set
  models: set 42077-1 has `44771` 3 LDU along the axle from where LDraw has that wheel's other tire. Session's
  call. A wheel that is itself an assembly, such as `715`, gets its point from the plain part in it that has
  the rim, when the release has that part.
- **TIR-5** A tire for which no wheel is found gets no point. In the recon 11 tires have neither an assembly
  nor a match: `2997`, `32078`, `32196`, `46335`, `574`, `6292`, `6578`, `6578c01`, `70490`, `7860`, `80279`.
  Each is looked at under TIR-2 item 3 before it is given up.
- **TIR-6** The goal of a fit point on every wheel a tire goes in needs more than the assemblies: about 40
  parts named "Wheel Rim" are in none with a tire, such as `44292`, of the same named size (20 x 30) as wheels
  that are. They are looked at under TIR-2 item 3 too. One that fits no group is left as it is, and need not
  be listed.

### Fit points for glass and frames

- **GLS-1** Glass and its frame each have a fit point at the middle of the pane, with the same `position` and
  the same `orientation` once the glass is in place. Putting the two together, all three directions alike,
  puts the glass in. The z direction is square to the pane. The three are one unit long, square to each other
  and right-handed.
- **GLS-2** The frames are found in LDraw's assemblies where there is one. Seven glasses have one, and each
  shares its frame's origin and directions: `11297` in `11293`, `30186` in `30185`, `4034` in `4033`, `4036`
  in `4035`, `46103` in `45406`, `60602` in `60593`, `89649` in `89648`. For the other nine (`15537`, `2918`,
  `30321`, `35157`, `3762`, `4448`, `4862`, `65066`, `7757`) the builder looks for the frame by name and
  shape, as in TIR-2. Glass with no frame found gets no point.
- **GLS-3** A frame has one fit point for each opening, whatever number of glasses can go there, so an opening
  that holds one glass is not offered another. Glasses that go in one frame's opening, and the frames that
  take one glass, share a `group`: `glass` and the part name of the first of its glasses by name, as
  `glass60602`. When the Shadow Library already gives the frame or the glass a group for this fit, that name
  is used, as `win-1-2-2`, which frame `60032` has, would be for a glass that fits it. Session's call.

### Placed by hand

- **HAN-1** `by-hand/points.json` takes fit points beside the finger, ball and tube points it takes today. A
  `gen` point whose `bounding` starts with `sph` is a ball, as today, and any other is taken for a fit point.
  The build refuses one that has no `group`; whose `gender` is not `M` or `F`; whose `bounding` is not `cyl`
  or `box` with its sizes; whose `mirror` is not `cor`, without which a mirrored part would lose it; whose
  `match` is not `group`, the Shadow Library's way of saying that sizes are not compared; or whose directions
  are not one unit long, square to each other and right-handed. All fit points are placed here, and none is
  worked out by the build. Session's call: 26 of the 89 tires and nine of the 16 glasses are in no assembly,
  so the hand-kept file is needed anyway, and one way in is simpler than two.
- **HAN-2** Each entry's note says where the place came from: the assembly, the matching tire, or what was
  seen in the drawing. As for every point placed by hand, the point is marked `added` in the part's file, and
  the entry is reported stale when the part's LDraw files change (PNT-3, PNT-4). For that, the `by-hand
  record` command keeps the checksums of those files, and is run for each part given a point.
- **HAN-3** When the Shadow Library gives a part a `gen` point of its own with the same `gender` and the same
  shape (`cyl` or `box`) in `bounding`, wherever it stands, the entry's points of that kind are not applied,
  and the run report lists the entry as no longer needed, as PNT-4 does by kind. An entry can say in a field
  `beside` which `group` of the library's it is placed beside on purpose, and a point of that group does not
  count: `6014a` needs it for `rim8_6`. For a library point without a `group`, `beside` is `null`. The
  library's `group` may differ from the one used here. The pair then no longer joins, and CHE-2 lists it.
  Whoever updates the sources then gives the partners the library's name in `by-hand/points.json`, and adds
  that name to its library groups (HAN-6).
- **HAN-4** Tires and glass left without a point are listed under `without`, as parts looked at for fingers
  and balls are, with `tire` or `glass` as the `kind` and why. The run report counts them.
- **HAN-5** `by-hand/README.md` says how to place a fit point, with one tire and one glass as examples.
- **HAN-6** `by-hand/points.json` keeps the list of library groups: the names of the Shadow Library's groups
  whose points count as fit points in this spec. The build writes the readme's list from it (REL-2), and
  refuses a name on it that no point of the Shadow Library has. Session's call.

### Assemblies that are already full

- **FUL-1** In an assembly that holds both halves of a pair, put together, both points stay in the connection
  file and gain the field `filled`, set to `true`, so a reader can leave them alone and puts no second tire on
  a wheel that has one. The halves count as put together when their positions are within 3 LDU and, for a
  tire, their y directions lie along one line. This holds for every fit point, the Shadow Library's included:
  `4624c01` today offers a wheel that already has its tire. Two rim points of one `gender` in one part are one
  **seat**, a place for one tire, when they are on one axle line, within 1 LDU, and within 15 LDU of each
  other along it. When a seat is filled, all its points are marked, as both of `6014a`'s are in `6014ac01`:
  its own is 6 LDU from the Shadow Library's. Two wheels on one axle are further apart: 34.5 LDU at the least
  in the recon. So `122c01`, a plate with two bare wheels, has two seats. Nothing else of a point changes.
  This is what JNT-4 does for hinges and balls, where a joint already made makes no other. Session's call.
- **FUL-2** An assembly with one half only, such as a wheel on its axle with no tire, keeps the point without
  the field. Where there are several wheels and tires, a tire's wheel is the one TIR-2 item 1 gives, here and
  in CHE-1 and CHE-2.

### Checks

- **CHE-1** For every LDraw assembly that holds both parts of a pair with a point placed by hand, the build
  compares where the points put the tire or glass with where the assembly has it. The run report lists each
  that is more than 1 LDU apart along any axis, or whose axle or pane is turned by more than 1 degree, with
  both places. Turning a tire about its axle, or putting it on the other way round, does not count. It never
  fails a build, since a sources update can move an assembly. Session's call.
- **CHE-2** The run report lists each fit point placed by hand that no part in the release pairs with, and
  each LDraw assembly in which a tire and the wheel it is on, or glass and frame, both have fit points but not
  the same `group`, and each part whose points by hand HAN-3 leaves out while the library's `group` is not
  among the library groups. In the release that first has these points all three lists are empty. The builder
  sees to that before handing the work over; a list that is not empty never fails a build.
- **CHE-3** A fit point placed by hand is not checked against its part's surface (CHK-4): it stands in the
  empty middle of a tire, a wheel or a frame's opening, and most would be listed and hide real faults. It is
  still checked against the part's box. Session's call.
- **CHE-4** The run report counts the fit points placed by hand, by family; the pairs; the assemblies checked
  by CHE-1; and the points FUL-1 marked as filled.
- **CHE-5** Tests hold: each reason HAN-1 refuses a point; a fit point through a mirrored reference; one no
  longer needed; an assembly with both halves, one half, and two of each; one seat with two points, and two
  seats on one axle; an assembly that agrees and one that does not; a point with no partner; and the points of
  `44771`, its wheel `15038`, `60602` and its frame `60593`. Those four also join the reference connection
  points (CHK-5), so a later build that changes one fails.

### The review page

- **PAG-1** The review page draws pairs put together by their points, one part see-through, beside the hinge
  and ball joints it draws today. Owner's decision: every glass in its frame, and one tire for each rim group:
  the first by name that an assembly has on a wheel. Session's call: also every tire, wheel and frame that no
  assembly has with a partner, since CHE-1 cannot check it and nothing else would show it wrong. In the recon
  that is about 15 tires more, and as many of the 40 or so wheels of TIR-6 as find a group. Where the builder
  made two groups one, one pair across them too: the first tire by name of the one on the first wheel by name
  of the other. And every pair that CHE-1 lists as out of place, in every release.
- **PAG-2** Each pair says its two part names, its `group`, and whether an assembly has the two together and
  agrees (CHE-1), disagrees, or none has them. Where a part has several partners, one is drawn: the first by
  name that an assembly has with it, or else the first by name. The same build draws the same pairs.
- **PAG-3** A pair is drawn in the first release that has either of its points or in which one changed, when
  one is stale, and when CHE-1 lists it. A part whose only new points by hand are fit points does not also
  join the page's list of single parts for that, or well over a hundred would. It still joins for any other
  reason. Session's call.

### The release

- **REL-1** The format version stays 2: the type `gen` is in every release so far, and a reader ignores what
  it does not know.
- **REL-2** The release's readme says how a reader joins a tire to a wheel and glass to a frame:
  - which points are meant: type `gen` with a `bounding` that starts with `cyl` (a tire's or a wheel's) or
    `box` (glass or a frame), and either `added` or a `group` among the library groups, which the readme lists
    (HAN-6). How to join its other `gen` points is still not said;
  - two such points join when `group` is the same and `gender` opposite. A group's name can change in a later
    release, so a reader keeps none of its own. The sizes in `bounding` are not compared, since a tire's and
    its wheel's differ;
  - for `cyl`, the positions meet and the y directions lie along one line. Any turn about it is right, and so
    is either way round;
  - for `box`, the positions and all three directions meet;
  - a point takes one partner at a time, and one marked `filled` takes none (FUL-1). Rim points that make one
    seat (FUL-1, with its numbers) take one tire between them, as the two of wheel `6014a` do, one of which is
    the Shadow Library's mistake;
  - `filled` is new, so every full assembly is among the parts with changed connection points in
    `changes.json`, but no point moved;
  - a frame such as `60593` also has a hinge point for glass that opens. The two share one opening, so once
    either is used the other is not free. The points do not say so; the parts' solid grids show it;
  - a set model by someone else may have a tire a few LDU from its place, as 42077-1 does, so a reader that
    looks for joined parts in one should allow for that along the axle.
- **REL-3** The tires and glass left without a point are named in the readme, so a reader knows they are not
  forgotten.

## Alternatives considered

- **Match by measured size alone,** the Shadow Library's stated aim for its `rim` names. Rejected on the
  recon: real pairs do not share the numbers (TIR-2), so true fits would be lost. It is kept for tires no
  assembly has.
- **Have the build work the points out from the assemblies.** Rejected: it misses `44771`, one of the two
  tires the measured sets use, and nine glasses, so a hand-kept file would be needed beside it. The assemblies
  serve better as a check that a point typed by hand is where it was meant to be, and that a sources update
  has not moved it (CHE-1).
- **Only the three parts the sets use.** Rejected: 12 sets are a small sample. The owner agreed to both
  families, and once the rule and checks exist another tire costs little.
- **Send the points to the Shadow Library and wait.** Rejected as the only route: one of its pull requests has
  waited since September. Nothing here prevents offering them later, and HAN-3 handles their arrival.
- **A new point type of this project's own,** as for tubes. Rejected: the Shadow Library already writes a tire
  on its wheel and glass in its frame with `gen`, so a reader would need two rules for one thing.
- **Take the points out of full assemblies.** Rejected: it would drop the Shadow Library's own points, and a
  mark says the same. Leaving it to the reader was rejected too: each would have to find the pairs inside a
  part.

## Risks

- **A point is present but wrong.** CHE-1 compares with LDraw, PAG-1 shows the owner what LDraw cannot check,
  and the glass and one of the tires the set models use, with their partners, are held by references (CHE-5).
- **The Shadow Library's wrong point on `6014a` stays,** since its points are not changed, so a reader can
  still put a `rim8_6` tire on that wheel. The readme says so (REL-2). Telling that library is the owner's to
  do.
- **LDraw and the Shadow Library disagree.** They do for tire `32003` on wheel `32004b`, by 2 LDU along the
  axle. Both points are the Shadow Library's, so they stay, and FUL-1's 3 LDU covers the assembly.
- **A group is too wide,** and a tire joins a wheel it does not really fit. Accepted: the owner's bar is that
  a real step can be done, and a wrong tire is the person's choice.
- **The data is wrong in a way only a reader would find,** since no reader uses it yet. REL-2 gives the rule,
  and the build pairs by that same rule for the checks and the page, so the rule itself is tried here.
- **A group name changes later** and breaks a reader that kept it. The names are data, and REL-2 says to
  compare them, not to store them.
- **The page grows too large to look at.** The recon expects about 35 tires, 15 more unchecked ones, up to 40
  wheels and at most 16 glasses, once; later releases draw only what changed (PAG-3). Its file grows too: a
  tire's or wheel's shape is 30 kB on average before packing. So the page holds each shape once, however many
  pairs use it.

## Left to the builder

- How the points are first found: by script, by eye or both. The scripts of the recon are not in the
  repository: `recon-rim.py` and `recon-pairs.py`, in the folder `yak work report-folder` prints.
- The names of code, run report fields and the page's headings, and the page's layout.
- The `bounding` sizes, which describe the part and are not compared.
- How many plans this takes, and their order. The by-hand file and its checks come before the points, and
  `60602`, `44771` and `23799`, with their partners, before the rest: they are 54 of the 55 placements and try
  the whole way through.
