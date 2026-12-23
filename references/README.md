# References

What a build's outputs are checked against before a release, by `brick-part-data references check`.

- `shapes/` holds one file a part: every triangle the part's LDraw files resolve to, each as its
  LDraw color and its three corners in LDU. A build's shape for the part must hold each of them,
  as the shape checks compare it with the part's own triangles (CHK-2). There are at least 50:
  bricks, plates, tiles, slopes, curved parts, Technic parts and assemblies.
- `points/` holds one file a part: the part's connection points, as the build's connection-point
  files hold them. A build's points for the part must match them (CHK-5). `types`, when present,
  names the kinds of point the file covers; points of other kinds are not compared. A file that
  names none covers every kind, tube points among them: a point of type `tube` stands at the mouth
  of an open tube under the part, and brick-part-data works it out from the part's LDraw files,
  since the Shadow Library leaves tubes out.
- `placements.json` places pairs of these parts by hand, each as a position and a rotation in LDU,
  as an LDraw reference gives them (-y is up), and says whether their solid grids share a cube
  when placed so (CHK-6). The pairs are the two-scenario demo's: a 2x2 brick square on another,
  and a Technic pin seated in a Technic brick's hole with a second brick on its free end; and the
  same parts pushed into each other, which must share cubes.

Each file in `shapes/` and `points/` keeps the SHA-256 of every source file it was made from:
`ldraw` for the LDraw files, `shadow` for the Shadow Library files looked for, `null` for one that
was absent. `made_by` says what made it.

## How they were made

The files in `shapes/` and `points/` were made once, from the sources release
`sources-2026-12-15-1`, by the spikes' Python converter, which is not kept in this repository.
It made them apart from this converter, so that the shape check does not compare the converter
with itself.

When a sources update changes a file a reference was made from, the check reports the reference as
stale, still compares it, and does not fail the build on it (CHK-2a). Once the owner has looked at
the part on the review page, remake its references from what the converter makes of it now, and
commit them in a commit that names the parts:

```sh
brick-part-data references remake --ldraw <ldraw> --shadow <shadow library> --part 3001
```

A remade reference says `made_by` the converter at its commit. The run report gives the share of
shape references the Python converter still made. A file remade in `points/` holds the part's
points as a build writes them: the Shadow Library's points, those placed by hand in `by-hand/`, or in
the folder `--by-hand` names, then the tube points, each tube once. It names no `types`, so it covers every kind.

The command remakes only the references a part already has. To add a part to a list, once the owner
has looked at it, write `{}` as its file in `shapes/` or `points/`, then remake it.

## Licenses

The files in `shapes/` come from the LDraw Parts Library, https://library.ldraw.org: each file is
under the licenses of the LDraw files it was made from, CC BY 4.0 or CC BY 2.0, and names their
authors under `credits`. The files in `points/` come from the LDCad Shadow Library,
https://github.com/RolandMelkert/LDCadShadowLibrary, under CC BY-SA 4.0, placed by the LDraw files
of the part. A tube point in them is worked out from the LDraw library's files alone, and is offered
under CC BY-SA 4.0 with the rest of its file, and so is a point marked `added`, placed by hand.
`placements.json` is this repository's, under its MIT license.
