# Set by hand

What a build takes from this folder, since no source gives it.

- `points.json` holds connection points the LDCad Shadow Library lacks: the finger points of hinges
  and the ball points of ball joints. Each entry under `parts` names a part, says in `note` how its
  points were placed, and gives them as a connection-point file holds them. `without` lists the parts
  looked at and given none, with why.
- `sources.json` keeps the SHA-256 of every LDraw file each of those parts was made from when its
  points were last looked at. A command writes it; don't edit it.

A build adds the points to each part's own and marks them `added` in the part's file. Their positions
are in LDU, in the part's coordinates. They give `mirror` as `cor`, so a part that uses this one
mirrored keeps them.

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
  command above, which also drops the files of any part with no entry: for the new name, or, after a
  removal, for any part that is not stale.

An entry for a part that is not converted, though none of its files changed, is a mistake, and fails
the build. To add a part, write its entry, then run the command above for it.

## License

The files in this folder are under CC BY-SA 4.0, https://creativecommons.org/licenses/by-sa/4.0/, the
license of the LDCad Shadow Library, https://github.com/RolandMelkert/LDCadShadowLibrary, whose
points they add to.
