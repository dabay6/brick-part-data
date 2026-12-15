# brick-part-data

Converts openly licensed brick part libraries into files a web page can draw and fit together:
each part's shape, its connection points, and its solid form.

The converter is being built. So far it keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from, and gathers their connection points from the LDCad Shadow Library. From an unpacked
LDraw library, all parts, or one:

```sh
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder>
cargo run --release -- shapes --ldraw <library>/ldraw --out <folder> --part 3001
```

The shapes go in `<folder>/shapes/`, and `<folder>/shapes.json` lists every part converted, with
its shape's checksums and credits, or why it has none.

From an unpacked LDraw library, an unpacked Shadow Library and the pins file, which says which LDraw
update the Shadow Library covers:

```sh
cargo run --release -- connections --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --out <folder>
```

Each part's points go in `<folder>/connections/<part>.json`, a folder of their own since they are
under the Shadow Library's CC BY-SA 4.0 license. `<folder>/connections.json` lists every part with
its file's checksums, the points that are not on its shape, and whether LDraw changed the part after
the Shadow Library was made, or why it has no points.

The converted data will be published as versioned downloads, each with the licenses and credits
of the libraries it was built from.
