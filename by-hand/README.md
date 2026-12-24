# Set by hand

What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges,
  the ball points of ball joints, the tube points of tubes a part draws without a tube file, and the fit
  points of tires, wheels, window glass and frames. Each entry under `parts` names a part, says in `note`
  how its points were placed, and gives them as a connection-point file holds them. `without` lists the
  parts looked at and given no finger, ball, tire or glass point, with why. `library_groups` names the
  Shadow Library's own groups whose points are fit points too: a build refuses a name no point of that
  library has, and the release's readme lists them.
- `stops.json` holds what is known about joints. `checks` names pairs of hinge halves whose stops are known, with
  the lowest and the highest angle their one free range may start and end at: a build fails when one stops
  elsewhere. `corrections` replaces what a build works out for one hinge, one way of going together.
  `ball_checks` and `ball_corrections` are the same for ball joints, and `outs` corrects the way a ball's stem
  leaves it, or a socket opens.
- `sources.json` keeps the SHA-256 of every LDraw file each part named in the other two was made from when
  what is set for it was last looked at. A command writes it; don't edit it.

A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. A finger or ball point gives `mirror` as `cor`, so a part that
uses this one mirrored keeps it. A tube point gives no values, and is kept mirrored all the same.

## Placing a tube point

A build gives a part a tube point at each tube it draws with a tube file, `stud4.dat` and the like. A
tube drawn in another way has none, and is placed here: `type` is `tube`, `position` is the tube's
mouth, the middle of its open end, and `values` is empty. Minus Y of the `orientation`, its second
column turned round, points from the mouth into the tube. That column is as long as the tube is high
over 4 LDU: 1 for a plate's tube, 5 for a brick's. A tube that is not as high all the way round, as
under a sloped ceiling, is measured where it is lowest. The first and third columns are one unit long and
square to it, and the three are right-handed. This is a tube under a plate, with its mouth at the
plate's underside:

```json
{ "type": "tube", "position": [10, 8, 0], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1], "values": {} }
```

A build refuses a tube point with values, with a second column shorter than 0.01, with a first or third
column more than 1 in 100 from one unit long, with two columns out of square by more than 1 in 100, or
with left-handed columns. When the part already has a tube point within 0.5 LDU that faces within 8
degrees of the same way, the build leaves the one placed here out and prints, with the part and the
position as written here:

```text
3020: the tube point placed by hand at 10 8 0 is left out: it repeats a tube point the part already has, so its entry can be removed
```

The run report counts those too. Remove the point then. Nothing is printed when it is left out only in
another part that holds this one: the entry is still needed.

Four parts were looked at and given none, `11213`, `35443`, `35446` and `89523`. Each draws half tubes
without a tube file, and closes them with a straight wall through the tube's middle, so no stud goes in.

## Placing a fit point

A tire joins its wheel, and glass its frame, where a fit point of each meet. `type` is `gen`, and all five
`values` are needed:

- `group` is a name shared by the parts that fit: for tires and wheels `rim`, the smallest radius on the
  wheel where the tire touches it and the distance between the ridges that hold the tire, in whole LDU, as in
  `rim65_76`; for glass and frames `glass` and the first glass by name, as in `glass60602`. When the Shadow
  Library has a name for the fit, use that one, and list it under `library_groups`.
- `gender` is `F` for a tire or a frame, and `M` for a wheel or glass.
- `bounding` is the shape: `cyl` with a radius and half a length for a tire or a wheel, `box` with half its
  size along x, y and z for glass or a frame, in LDU. The sizes describe the part, and nothing compares them.
- `mirror` is `cor`, and `match` is `group`.

A tire's point is at the middle of the part of its inside that sits on the wheel, and the wheel's is where
that middle comes when the tire is on. A tire with two beads of different sizes has its point halfway between
them. The y direction, the second column of the `orientation`, lies along the axle. This is a tire whose axle
is z:

```json
{ "type": "gen", "position": [0, 0, 0], "orientation": [1, 0, 0, 0, 0, -1, 0, 1, 0],
  "values": { "bounding": "cyl 65 38", "gender": "F", "group": "rim65_76", "match": "group", "mirror": "cor" } }
```

Glass and its frame each have a point at the middle of the pane, the same place and the same three directions
once the glass is in, with z square to the pane. Glass that bends round several faces has its point at the middle
of the box around it, with the directions as drawn. A frame with several openings has a point for each. This is
glass in the x and y directions:

```json
{ "type": "gen", "position": [0, 33.5, -5], "orientation": [1, 0, 0, 0, 1, 0, 0, 0, 1],
  "values": { "bounding": "box 16.5 31.5 2", "gender": "M", "group": "glass60602", "match": "group", "mirror": "cor" } }
```

A build refuses a fit point with one of these values missing or wrong, or whose three directions are not one
unit long, square to each other and right-handed. The note says where the place came from: the LDraw assembly
that has the two together, a tire with the same inside, or what the drawing shows.

When the Shadow Library's own point of the same kind stands in a part, the entry's gives way to it. To keep
both, give the entry `beside`, with the `group` of that library's point, or `null` when it has none:

```json
{ "part": "6014a", "beside": "rim8_6", "note": "...", "points": [] }
```

The build compares each pair with every LDraw assembly that has the two together, and prints one that is more
than 1 LDU or 1 degree off, a point no part joins, and an assembly whose two parts are of different groups.
None of these fails the build. The run report lists them under `fits`.

## Correcting a hinge

An entry of `corrections` names each half's point by part, type and position, the half whose row starts
with a finger first, as `joints/joints.json` in a release has them; a `gap`, when that half is a single finger;
and the `way`, `same` or `opposite`. `stops` gives the free ranges, or `"by-hand"` when what is worked out is not
to be trusted, so that the hinge has no known stop. `why` says why.

```json
{
  "halves": [
    { "part": "3938", "type": "fgr", "position": [0, 10, 0] },
    { "part": "3937", "type": "fgr", "position": [0, 10, 0] }
  ],
  "way": "same",
  "stops": [[0, 90]],
  "why": "Measured on the real parts."
}
```

Then run the command below for both parts. The checks look at what the build worked out, before any correction.

## Correcting a ball joint

An entry of `ball_corrections` names the ball's point, then the socket's, in the same way. `tilts` gives how
far the ball tilts in each of the 16 directions, from 0 to 180 degrees, or `"by-hand"`. An entry of
`ball_checks` gives the least and the most a ball may tilt, by direction.

```json
{
  "halves": [
    { "part": "14417", "type": "gen", "position": [0, 4, -20] },
    { "part": "14418", "type": "gen", "position": [30, 4, 0] }
  ],
  "tilts": "by-hand",
  "why": "The drawn socket is too tight."
}
```

When a joint is wrong because a point's `out` is, or is not worked out because a point has none, correct
that instead: an entry of `outs` has the `point`, its `out` in the part's coordinates, of any length, and `why`.
Every joint of the point is then worked out from it.

```json
{
  "point": { "part": "32474", "type": "gen", "position": [0, 0, 0] },
  "out": [0, 0, 1],
  "why": "Its other stem is never in a socket."
}
```

## Upkeep

The build's output and its run report say what became of the entries:

- **No longer needed:** the Shadow Library now gives the part its own point of that kind, and the build
  uses that one. Remove the entry's points of that kind. When it was a fit point, the partners may be of
  another group than the Shadow Library's: give them its name, and add the name to `library_groups`. The build
  prints the part until then.
- **Stale:** an LDraw file of the part has changed. The build still adds the points, and the part is on
  the review page. Look at it there, correct the points if they are off, then keep its files as they
  are now:

  ```sh
  brick-part-data by-hand record --ldraw <ldraw> --part 44568
  ```

- **Lost:** the part is no longer converted, and its files have changed or gone, as when LDraw renames
  it. The build leaves the points out. Give the entry the part's new name, or remove it. Then run the
  command above, which also drops the files of any part nothing is set for: for the new name, or, after a
  removal, for any part that is not stale.

An entry for a part that is not converted, though none of its files changed, is a mistake, and fails
the build. To add a part, write its entry, then run the command above for it.

Corrections and checks of joints follow the same rule. A stale correction still applies, and a lost one is left
out: the build and its run report list both. A correction that names no joint or ball point, though none of its
parts' files changed, fails the build. A stale check that comes out wrong is reported, and does not fail it.

## License

The files in this folder are under CC BY-SA 4.0, https://creativecommons.org/licenses/by-sa/4.0/, the
license of the LDCad Shadow Library, https://github.com/RolandMelkert/LDCadShadowLibrary, whose
points they add to.
