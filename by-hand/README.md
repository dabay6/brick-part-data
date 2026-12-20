# Set by hand

What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges
  and the ball points of ball joints. Each entry under `parts` names a part, says in `note` how its
  points were placed, and gives them as a connection-point file holds them. `without` lists the parts
  looked at and given none, with why.
- `stops.json` holds what is known about joints. `checks` names pairs of hinge halves whose stops are known, with
  the lowest and the highest angle their one free range may start and end at: a build fails when one stops
  elsewhere. `corrections` replaces what a build works out for one hinge, one way of going together.
  `ball_checks` and `ball_corrections` are the same for ball joints, and `outs` corrects the way a ball's stem
  leaves it, or a socket opens.
- `sources.json` keeps the SHA-256 of every LDraw file each part named in the other two was made from when
  what is set for it was last looked at. A command writes it; don't edit it.

A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. They give `mirror` as `cor`, so a part that uses this one
mirrored keeps them.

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
  uses that one. Remove the entry's points of that kind.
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
