# Part-data converter, plan 9 of 10: the owner's review page: implementation plan

**Goal:** Make every build write the owner's review page: one self-contained HTML file, beside the archive and the run report, that opens by double-clicking and draws a sample of the parts, picked with the version as the seed, with their connection points as markers and their solid grids as an overlay the owner can turn on.

**Architecture:** Two new children of the library's `checks` area. `sample` picks the parts CHK-9 names, from the build's index, its change list and the run report. `review` writes the page: each sampled part's shape and grid files, gzipped, in base64, its connection points and the color table, in one JSON script element escaped so no text from the sources can end it, followed by the viewer's script. The viewer is TypeScript in a new `review/` folder, drawn with three.js and bundled with it by esbuild into `target/review/viewer.js` (`npm run viewer`); the `build` command reads that file before any work and writes the page after the run report.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** CHK-9

Plan 9 of 10 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 reference checks, 8 the overlap check on set models, the coverage, the index's check results and the run report, 9 the review page, 10 publishing. This plan carries CHK-9, as plan 8 set out. Plan 10 carries RUN-4, RUN-5, RUN-6 for the data release, and RUN-7: its workflow runs `build`, attaches the review page to the draft release with the archive, `SHA256SUMS` and the run report, and adds to the page the list of assets the draft must hold (RUN-5). The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no crate: the page's files are gzipped with `flate2`, already in `Cargo.toml`.
- The Node tools are pinned to one exact version each in `package.json`, with `package-lock.json` committed, as cspell is.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`, and, from Task 2, `npm run viewer:types` and `npm run viewer:test`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written.
- CHK-9: each build makes a review page, one self-contained HTML file attached to the draft release, which opens by double-clicking with no server. It shows each sampled part's GLB in an existing web 3D viewer that decodes meshopt, with its name, its description and its connection points drawn as markers, and its solid grid as an overlay the owner can turn on. All text from LDraw or Shadow Library files is escaped before it goes into the page. The sample is: every part on the reference lists, 60 parts picked at random with the version as the seed, up to 40 parts whose shape changed since the previous release, picked at random, and the parts OUT-5a, CHK-2a and CHK-4a add.
- OUT-5a: up to 20 suspect grids join the sample. CHK-2a: a part with a stale reference is added. CHK-4: up to 20 parts with a point off the part join. CHK-4a: up to 20 parts updated after the Shadow Library join.
- RUN-1: the same command builds a release locally from a folder of sources and in the build workflow.
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- **The viewer is three.js 0.187.0,** its `GLTFLoader` with the meshopt decoder three.js ships and its `OrbitControls`, written in TypeScript in `review/`. Session's call, the spec's "which web 3D viewer" left to the builder. `<model-viewer>` was weighed: it draws a GLB well, but the markers and the grid overlay need the scene itself, and it loads its meshopt decoder from an address, which a page opened from disk cannot count on. three.js is what `<model-viewer>` draws with.
- **The viewer is bundled when a build runs, not committed.** `npm run viewer` bundles `review/viewer.ts` and three.js with esbuild 0.28.2 into one minified script, `target/review/viewer.js` (about 660 KB), which Git ignores. Committing 660 KB of generated code would put it in every diff and leave nothing to check it against its source. three.js's and the meshopt decoder's MIT notices stay in the bundle: three.js's are `@license` comments esbuild keeps, and the decoder's is a `/*!` comment `viewer.ts` carries, since the decoder's own header is a plain comment the minifier drops. Session's call.
- **TypeScript, checked with TypeScript 7.0.2 and tested with Node's own runner.** `npm run viewer:types` checks `review/` (strict, with `@types/three` 0.187.0 and `@types/node` 22.20.8 for the tests); `npm run viewer:test` runs `review/*.test.ts` with `node --test`, which runs TypeScript as it is on the Node 22.18 the project already needs. `package.json` becomes `"type": "module"`, so Node reads the `.ts` files as modules. Dependabot moves three.js and its types in one pull request, since types for another version break the type check. Session's call.
- **`build --viewer <file>`,** by default `target/review/viewer.js`, is read before any work, with the other refusals: without it, `build` fails at once saying `npm run viewer` makes it, rather than after the whole build. Session's call.
- **The page holds everything.** Each sampled part's GLB and grid file are gzipped and written in base64: a suspect grid is a large box of mostly empty cubes, and on the pinned sources the 20 suspect grids alone came to 54 MB as stored, the whole page to 60 MB, against 4.6 MB gzipped. The browser undoes the gzip with its own `DecompressionStream`; Node's tests use the same. Connection points are written as their files list them, and the color table as `colors.json` holds it. Session's call.
- **Escaping.** The page's data is JSON in a `<script type="application/json">` element, with every `<`, `>`, `&`, U+2028 and U+2029 written as a `\u` escape, which in JSON occur only inside strings, so nothing in a description or a point's values can end the element. The viewer puts every text into the page with `textContent`, never as HTML. A viewer script that holds `</script` or `<!--` is refused. A Content-Security-Policy in the page allows only its own inline script and style and the WebAssembly the meshopt decoder compiles from bytes it carries; nothing is fetched. Session's call.
- **The sample.** "At random" is: the parts sorted by the SHA-256 of the version, the reason and the part's name, one a line, and the first taken; so a build picks the same parts again, another version picks others, and each reason picks independently. The 60 random parts come from every part with a shape, since a part with none has nothing to draw; the shape changes come from the change list's `changed` entries naming `shape`; "on a reference list" is every part with a shape or a connection-point reference in the build's `references.json`; every part with a stale reference joins; up to 20 each, picked the same way, of the run report's suspect grids, parts with a point off the part and parts updated after the Shadow Library. A part picked for several reasons is listed once, with each reason, and the page lists the parts by name. Session's call: CHK-9 names the groups, not how a random pick is made.
- **How a part is drawn.** LDraw's -y is up, so the part is turned half a turn about x. Each material, named `ldraw:<color>` by the GLB, takes its color and opacity from the color table, as plastic: glTF takes a material whose metalness is not given as metal, which draws nearly black with nothing to reflect. The main color, 16, is drawn as Light Bluish Gray (71), and the edge color, 24, as its edge color. A connection point is a ball of 1.5 LDU with an 8 LDU line along the y axis of its orientation, the axis LDCad gives a snap: red for a male point, blue for a female one, green for one with no gender; markers draw over the shape, so points inside it show. Session's call.
- **The grid overlay** is the grid's outer cubes, the solid cubes with a face on a cube that is not solid, drawn as see-through orange 1 LDU cubes, at most 300,000, the page saying how many of how many. They are found only when the owner first switches the grid on, since a grid of up to 120 million cubes takes seconds to read; while the grid shows, the shape is drawn see-through, since the grid lies inside it. Session's call.
- **The page is written after the run report,** as `review.html` beside it in `--out`, since the sample reads the run report. The build prints how many parts it holds and where. Session's call.
- During planning the code was compiled and run on a scratch copy of the branch: each task's stage passes the gates, and the plan's blocks applied in order give exactly the files tested. On the pinned sources release, `build` made 1.0.0 in 84 s on 16 threads, with a peak of 2.6 GB, and a review page of 181 parts in 4.6 MB: 61 on the reference lists, 60 at random, 20 each with a suspect grid, a point off the part and an update after the Shadow Library; none stale and no changed shapes, since it is the first release. Opened from disk in Chrome, the page drew the parts tried (10350c01, 3001) with their points, and 3001's grid of 17,558 outer cubes inside its see-through shape.

## Review focus

- **The page in a real browser.** No automated test opens the page: Task 6 is the owner's look at it, opened from disk. The parts to try are a brick (its studs red, its sockets blue), a Technic part, a part listed with a suspect grid (its overlay few cubes in a large box), and a large assembly.
- **A large grid.** The overlay reads the whole grid in the browser on first use; a grid near the 120 million cube limit takes some seconds and draws only the first 300,000 outer cubes. On the pinned sources the largest sampled grid holds 64 million cubes.
- **Text from the sources.** The escaping of the page's JSON is tested in Task 4. That the viewer writes text only with `textContent` is read in Task 2's code; nothing tests it.
- **The bundle's notices.** Task 2's `npm run viewer` output keeps three.js's `@license` comments and the decoder's `/*!` comment; nothing tests it.
- **A browser without `DecompressionStream` or `'wasm-unsafe-eval'`.** Both are in Chrome, Edge, Firefox and Safari released since 2023; an older browser shows that the shape did not load.

### Task 1: Read the files the page holds, and a grid's outer cubes

**Implements:** CHK-9

**Test:** `npm run viewer:test`

**Files:** `review/files.test.ts`, `package.json`, `package-lock.json` (generated), `review/files.ts`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: the grid file `src/grids/fill.rs` writes (plan 4): 24 bytes of origin and size, then one bit a cube.
- Produces: `review/files.ts`: `unpack(text): Promise<Uint8Array>`, a file the page holds, gzipped, in base64; `readGrid(bytes): Grid`; `outerCubes(grid, most): { centers, count }`. Task 2's viewer draws with them. `package.json`'s scripts `viewer`, `viewer:types` and `viewer:test`.

- [ ] **Step 1: Write the failing test**

```ts path=review/files.test.ts
// CHK-9: the review page unpacks the files it holds, reads a part's grid file and finds the cubes it
// draws as the grid's overlay.

import assert from "node:assert/strict";
import { test } from "node:test";
import { gzipSync } from "node:zlib";

import { outerCubes, readGrid, unpack } from "./files.ts";

/** A grid file: the header for `origin` and `size`, then `bits`. */
function file(origin: number[], size: number[], bits: number[]): Uint8Array {
  const bytes = new Uint8Array(24 + bits.length);
  const view = new DataView(bytes.buffer);
  origin.forEach((value, at) => view.setInt32(4 * at, value, true));
  size.forEach((value, at) => view.setUint32(12 + 4 * at, value, true));
  bytes.set(bits, 24);
  return bytes;
}

test("reads the header and the bits", () => {
  const grid = readGrid(file([-1, 2, -3], [2, 1, 1], [0b10]));
  assert.deepEqual(grid.origin, [-1, 2, -3]);
  assert.deepEqual(grid.size, [2, 1, 1]);
  assert.deepEqual([...grid.bits], [0b10]);
});

test("refuses a file shorter than its header or its cubes", () => {
  assert.throws(() => readGrid(new Uint8Array(23)), /needs 24 bytes of header, this one has 23/);
  assert.throws(() => readGrid(file([0, 0, 0], [3, 3, 1], [0xff])), /a grid of 3 x 3 x 1 cubes needs 2 bytes/);
});

test("gives every solid cube with a face open, in the part's coordinates", () => {
  // A 3x3x3 block, every cube solid: all but the middle one have a face open.
  const block = readGrid(file([10, 20, 30], [3, 3, 3], [0xff, 0xff, 0xff, 0x07]));
  const { centers, count } = outerCubes(block, 100);
  assert.equal(count, 26);
  assert.equal(centers.length, 26 * 3);
  assert.deepEqual([...centers.subarray(0, 3)], [10, 20, 30]);
  const middle = [11, 21, 31];
  for (let at = 0; at < centers.length; at += 3) {
    assert.notDeepEqual([...centers.subarray(at, at + 3)], middle);
  }
});

test("gives at most the number asked for, and counts them all", () => {
  const row = readGrid(file([0, 0, 0], [4, 1, 1], [0b1011]));
  const { centers, count } = outerCubes(row, 2);
  assert.equal(count, 3);
  assert.deepEqual([...centers], [0, 0, 0, 1, 0, 0]);
});

test("unpacks a file gzipped in base64", async () => {
  const bytes = Uint8Array.from({ length: 1000 }, (_, at) => at % 7);
  const text = gzipSync(bytes).toString("base64");
  assert.deepEqual(await unpack(text), bytes);
});

test("refuses text that is not gzip", async () => {
  await assert.rejects(unpack(btoa("not gzip")));
});
```

- [ ] **Step 2: Run it, and see it fail**

```bash
npm run viewer:test
```

Expected: fails: `package.json` has no `viewer:test` script yet.

- [ ] **Step 3: Write the code**

```json path=package.json
{
  "name": "brick-part-data-checks",
  "private": true,
  "description": "The tools here not written in Rust: the spelling check, and the review page's viewer and its tests (CONTRIBUTING.md).",
  "license": "MIT",
  "type": "module",
  "engines": {
    "node": ">=22.18.0"
  },
  "scripts": {
    "spell": "cspell --no-progress --gitignore --dot \"**\"",
    "viewer": "esbuild review/viewer.ts --bundle --minify --format=iife --target=es2022 --legal-comments=inline --outfile=target/review/viewer.js",
    "viewer:types": "tsc --project review",
    "viewer:test": "node --test \"review/*.test.ts\""
  },
  "devDependencies": {
    "@types/node": "22.20.8",
    "@types/three": "0.187.0",
    "cspell": "10.7.0",
    "esbuild": "0.28.2",
    "three": "0.187.0",
    "typescript": "7.0.2"
  }
}
```

```ts path=review/files.ts
/**
 * Reading the files the review page holds: each gzipped, in base64.
 */

/**
 * A part's solid grid, read from its file as `src/grids/fill.rs` writes it: 24 bytes of header, the
 * first cube's center and the size in cubes along x, y and z, each a little-endian 32-bit integer,
 * then one bit a cube, the cube at (x, y, z) at bit `x + size_x * (y + size_y * z)`, counted from the
 * lowest bit of the first byte.
 */
export interface Grid {
  /** The center of the first cube, in LDU in the part's coordinates. */
  origin: [number, number, number];
  /** The size in cubes along x, y and z. */
  size: [number, number, number];
  /** One bit a cube. */
  bits: Uint8Array;
}

/** The bytes of a grid file's header. */
const HEADER_BYTES = 24;

/**
 * Reads a grid's file.
 *
 * @param bytes - The file.
 * @returns The grid.
 * @throws When the file holds fewer bytes than its header's size needs.
 */
export function readGrid(bytes: Uint8Array): Grid {
  if (bytes.length < HEADER_BYTES) {
    throw new Error(`a grid file needs ${HEADER_BYTES} bytes of header, this one has ${bytes.length}`);
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const origin: [number, number, number] = [view.getInt32(0, true), view.getInt32(4, true), view.getInt32(8, true)];
  const size: [number, number, number] = [view.getUint32(12, true), view.getUint32(16, true), view.getUint32(20, true)];
  const needed = Math.ceil((size[0] * size[1] * size[2]) / 8);
  if (bytes.length - HEADER_BYTES < needed) {
    throw new Error(`a grid of ${size.join(" x ")} cubes needs ${needed} bytes of cubes`);
  }
  return { origin, size, bits: bytes.subarray(HEADER_BYTES, HEADER_BYTES + needed) };
}

/**
 * Whether the cube at (x, y, z), counted from the grid's first cube, is solid; a cube outside the
 * grid is not.
 *
 * @param grid - The grid.
 * @param x - The cube's place along x.
 * @param y - The cube's place along y.
 * @param z - The cube's place along z.
 * @returns Whether it is solid.
 */
function solid(grid: Grid, x: number, y: number, z: number): boolean {
  const [sx, sy, sz] = grid.size;
  if (x < 0 || y < 0 || z < 0 || x >= sx || y >= sy || z >= sz) {
    return false;
  }
  const index = x + sx * (y + sy * z);
  return (grid.bits[index >> 3] & (1 << (index & 7))) !== 0;
}

/** The six neighbors of a cube that share a face with it. */
const FACES = [
  [1, 0, 0],
  [-1, 0, 0],
  [0, 1, 0],
  [0, -1, 0],
  [0, 0, 1],
  [0, 0, -1],
];

/**
 * The centers, in LDU in the part's coordinates, of the solid cubes that share a face with a cube
 * that is not solid: the cubes that can be seen from outside the grid's solid. At most `most` are
 * given; the count says how many there are.
 *
 * @param grid - The grid.
 * @param most - How many centers to give at most.
 * @returns The centers, three numbers a cube, and how many such cubes the grid holds.
 */
export function outerCubes(grid: Grid, most: number): { centers: Int32Array; count: number } {
  const [sx, sy, sz] = grid.size;
  const found: number[] = [];
  let count = 0;
  for (let z = 0; z < sz; z++) {
    for (let y = 0; y < sy; y++) {
      for (let x = 0; x < sx; x++) {
        if (!solid(grid, x, y, z) || FACES.every(([dx, dy, dz]) => solid(grid, x + dx, y + dy, z + dz))) {
          continue;
        }
        count++;
        if (count <= most) {
          found.push(grid.origin[0] + x, grid.origin[1] + y, grid.origin[2] + z);
        }
      }
    }
  }
  return { centers: Int32Array.from(found), count };
}

/**
 * A file the page holds, gzipped, in base64.
 *
 * @param text - The file, gzipped, in base64.
 * @returns The file's bytes.
 * @throws When the text is not base64 or what it holds is not gzip.
 */
export async function unpack(text: string): Promise<Uint8Array> {
  const binary = atob(text);
  const packed = new Uint8Array(binary.length);
  for (let at = 0; at < binary.length; at++) {
    packed[at] = binary.charCodeAt(at);
  }
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
```

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
serde
submodel
=======
serde
subarray
submodel
>>>>>>> replace
```

- [ ] **Step 4: Install the Node tools**

```bash
npm install --no-audit --no-fund
```

Expected: `package-lock.json` gains three 0.187.0, @types/three 0.187.0, esbuild 0.28.2, typescript 7.0.2 and @types/node 22.20.8 and what they bring; cspell stays at 10.7.0 (`git diff package-lock.json` changes no version already there).

- [ ] **Step 5: Run the test, and see it pass**

```bash
npm run viewer:test
```

Expected: `# pass 6`, `# fail 0`.

- [ ] **Step 6: Commit**

```bash
git add review/files.test.ts review/files.ts package.json package-lock.json .cspell/brick-part-data.txt
git commit -m "feat(review): read the files the review page holds"
```

### Task 2: The viewer, its checks, and the docs for it

**Implements:** CHK-9

**Test:** `npm run viewer:types && npm run viewer`

**Files:** `review/tsconfig.json`, `review/viewer.ts`, `.github/workflows/ci.yml`, `.github/dependabot.yml`, `CONTRIBUTING.md`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: Task 1's `unpack`, `readGrid` and `outerCubes`; the page's elements `#parts`, `#part`, `#view` and `#data`, which Task 4 writes, and the JSON in `#data`: `{ version, colors, parts: [{ name, description, category, why, missing, shape, points, grid }] }`.
- Produces: `target/review/viewer.js`, the bundle `npm run viewer` writes, which Task 5's `build` reads.

- [ ] **Step 1: Run the check, and see it fail**

```bash
npm run viewer:types && npm run viewer
```

Expected: fails: `tsc` finds no `review/tsconfig.json`.

- [ ] **Step 2: Write the code**

```json path=review/tsconfig.json
{
  "compilerOptions": {
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "preserve",
    "moduleResolution": "bundler",
    "types": ["node"],
    "strict": true,
    "noEmit": true,
    "allowImportingTsExtensions": true,
    "verbatimModuleSyntax": true,
    "erasableSyntaxOnly": true,
    "skipLibCheck": true
  },
  "include": ["*.ts"]
}
```

```ts path=review/viewer.ts
/**
 * The review page's viewer (CHK-9): lists the sampled parts, and draws the chosen one with three.js,
 * its shape from its GLB, its connection points as markers, and, when asked, its solid grid. Every
 * text from the sources goes into the page as text, never as HTML. `npm run viewer` bundles this file
 * and three.js into the one script the `build` command puts in the page.
 */

/*! The meshopt decoder, part of meshoptimizer: Copyright (C) 2016-2026, by Arseny Kapoulkine. MIT License. */

import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";

import { outerCubes, readGrid, unpack } from "./files.ts";

/** A connection point, as its file holds it. */
interface Point {
  type: string;
  position: [number, number, number];
  orientation: number[];
  values: Record<string, string>;
}

/** An LDraw color, as the color table holds it. */
interface Color {
  code: number;
  value: string;
  edge: string;
  alpha: number;
}

/** A sampled part, as the page holds it. */
interface Part {
  name: string;
  description: string;
  category: string;
  why: string[];
  missing: Record<string, string>;
  shape: string | null;
  points: Point[] | null;
  grid: string | null;
}

/** What the page holds. */
interface Data {
  version: string;
  colors: Color[];
  parts: Part[];
}

/** LDraw's main color, which a part takes from where it is used. */
const MAIN = 16;
/** LDraw's edge color, the edge color of the main color. */
const EDGE = 24;
/** The color the main color is drawn in: Light Bluish Gray. */
const MAIN_SHOWN = 71;
/** How opaque the shape is drawn while its solid grid is shown inside it. */
const SEE_THROUGH = 0.2;
/** The most cubes of a grid drawn at once. */
const MOST_CUBES = 300_000;
/** The color of a connection point by its gender. */
const GENDERS: Record<string, number> = { M: 0xd01012, F: 0x1060d0 };
/** The color of a connection point with no gender. */
const NO_GENDER = 0x10a040;
/** How long a connection point's axis is drawn, in LDU. */
const AXIS_LENGTH = 8;

/**
 * The page's element with `id`.
 *
 * @param id - The element's id.
 * @returns The element.
 * @throws When the page has no such element.
 */
function element(id: string): HTMLElement {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`the page has no #${id}`);
  }
  return found;
}

/**
 * A new element holding `text` as text.
 *
 * @param tag - The element's tag.
 * @param text - Its text.
 * @returns The element.
 */
function text<K extends keyof HTMLElementTagNameMap>(tag: K, text: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  made.textContent = text;
  return made;
}

/** What the page holds. */
const data = JSON.parse(element("data").textContent ?? "") as Data;
/** The color table, by number. */
const colors = new Map(data.colors.map((color) => [color.code, color]));
/** The color the main color is drawn in, and its edge color. */
const main = colors.get(MAIN_SHOWN) ?? { code: MAIN, value: "#a0a5a9", edge: "#333333", alpha: 255 };

/** Where the part is drawn. */
const view = element("view");
/** Draws the scene into `view`. */
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
view.append(renderer.domElement);
/** What is drawn: the lights, the camera and the part shown. */
const scene = new THREE.Scene();
scene.background = new THREE.Color(0xf4f4f4);
scene.add(new THREE.HemisphereLight(0xffffff, 0x808080, 2));
/** The camera the owner turns around the part. */
const camera = new THREE.PerspectiveCamera(40, 1, 1, 100_000);
/** A light that moves with the camera, so the side looked at is lit. */
const light = new THREE.DirectionalLight(0xffffff, 1.5);
light.position.set(1, 2, 3);
camera.add(light);
scene.add(camera);
/** Turns, moves and zooms the camera with the mouse. */
const controls = new OrbitControls(camera, renderer.domElement);
/** The part shown: turned so LDraw's -y is up. */
const shown = new THREE.Group();
shown.rotation.x = Math.PI;
scene.add(shown);
/** Reads a GLB, decoding its meshopt compression. */
const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);

/** Sizes the drawing to its box. */
function resize(): void {
  const { clientWidth: width, clientHeight: height } = view;
  renderer.setSize(width, height);
  camera.aspect = width / Math.max(height, 1);
  camera.updateProjectionMatrix();
}
new ResizeObserver(resize).observe(view);
renderer.setAnimationLoop(() => {
  controls.update();
  renderer.render(scene, camera);
});

/**
 * The color a material named `ldraw:<number>` is drawn in.
 *
 * @param name - The material's name.
 * @param line - Whether the material draws edge lines.
 * @returns The color, and how opaque it is from 0 to 1.
 */
function colorOf(name: string, line: boolean): { color: string; opacity: number } {
  const code = Number(name.replace("ldraw:", ""));
  if (code === EDGE) {
    return { color: main.edge, opacity: 1 };
  }
  const color = code === MAIN ? main : colors.get(code);
  if (!color) {
    return { color: line ? main.edge : main.value, opacity: 1 };
  }
  return { color: color.value, opacity: color.alpha / 255 };
}

/**
 * Colors each material of a shape from the color table, as plastic: glTF takes a material with no
 * metalness given as metal, which draws dark with no surroundings to reflect.
 *
 * @param shape - The shape, as the GLTF loader gives it.
 */
function paint(shape: THREE.Object3D): void {
  shape.traverse((object) => {
    if (object instanceof THREE.Mesh || object instanceof THREE.LineSegments) {
      const material = object.material as THREE.MeshStandardMaterial | THREE.LineBasicMaterial;
      const { color, opacity } = colorOf(material.name, object instanceof THREE.LineSegments);
      material.color.set(color);
      material.opacity = opacity;
      material.transparent = opacity < 1;
      material.userData.opacity = opacity;
      if (material instanceof THREE.MeshStandardMaterial) {
        material.metalness = 0;
        material.roughness = 0.5;
      }
    }
  });
}

/**
 * Draws the shape see-through, so the solid grid inside it shows, or as it was.
 *
 * @param shape - The shape.
 * @param through - Whether to draw it see-through.
 */
function seeThrough(shape: THREE.Object3D, through: boolean): void {
  shape.traverse((object) => {
    const material = object instanceof THREE.Mesh ? (object.material as THREE.MeshStandardMaterial) : null;
    const opacity: unknown = material?.userData.opacity;
    if (material && typeof opacity === "number") {
      material.opacity = through ? Math.min(opacity, SEE_THROUGH) : opacity;
      material.transparent = material.opacity < 1;
      material.depthWrite = !through;
    }
  });
}

/**
 * Markers for a part's connection points: a ball at each, and a line along its axis, the y axis of its
 * orientation as LDCad gives it, colored by its gender.
 *
 * @param points - The points.
 * @returns The markers.
 */
function markers(points: Point[]): THREE.Group {
  const group = new THREE.Group();
  const ball = new THREE.SphereGeometry(1.5, 12, 8);
  for (const point of points) {
    const color = GENDERS[point.values.gender ?? ""] ?? NO_GENDER;
    const at = new THREE.Vector3(...point.position);
    const marker = new THREE.Mesh(ball, new THREE.MeshBasicMaterial({ color, depthTest: false }));
    marker.position.copy(at);
    marker.renderOrder = 2;
    const turn = point.orientation;
    const axis = new THREE.Vector3(turn[1], turn[4], turn[7]).normalize();
    const end = at.clone().addScaledVector(axis, AXIS_LENGTH);
    const line = new THREE.Line(
      new THREE.BufferGeometry().setFromPoints([at, end]),
      new THREE.LineBasicMaterial({ color, depthTest: false }),
    );
    line.renderOrder = 2;
    group.add(marker, line);
  }
  return group;
}

/**
 * The solid grid's outer cubes, see-through, and how many of them are drawn of how many.
 *
 * @param packed - The grid's file, gzipped, in base64.
 * @returns The cubes, and a note when not all are drawn.
 */
async function gridCubes(packed: string): Promise<{ cubes: THREE.InstancedMesh; note: string }> {
  const { centers, count } = outerCubes(readGrid(await unpack(packed)), MOST_CUBES);
  const drawn = centers.length / 3;
  const cubes = new THREE.InstancedMesh(
    new THREE.BoxGeometry(1, 1, 1),
    new THREE.MeshBasicMaterial({ color: 0xff8000, transparent: true, opacity: 0.35, depthWrite: false }),
    drawn,
  );
  const place = new THREE.Matrix4();
  for (let at = 0; at < drawn; at++) {
    cubes.setMatrixAt(at, place.makeTranslation(centers[3 * at], centers[3 * at + 1], centers[3 * at + 2]));
  }
  cubes.renderOrder = 1;
  const note = drawn < count ? `${drawn} of its ${count} outer cubes drawn` : `${count} outer cubes`;
  return { cubes, note };
}

/** Frees what the part shown holds, and takes it off. */
function clear(): void {
  shown.traverse((object) => {
    if (object instanceof THREE.Mesh || object instanceof THREE.Line) {
      object.geometry.dispose();
      (object.material as THREE.Material).dispose();
    }
  });
  shown.clear();
}

/** Points the camera at the part shown, from above and in front. */
function frame(): void {
  const box = new THREE.Box3().setFromObject(shown);
  if (box.isEmpty()) {
    return;
  }
  const center = box.getCenter(new THREE.Vector3());
  const radius = Math.max(box.getSize(new THREE.Vector3()).length() / 2, 10);
  camera.position.copy(center).add(new THREE.Vector3(1, 0.8, 1.4).normalize().multiplyScalar(radius * 3));
  camera.near = radius / 100;
  camera.far = radius * 100;
  camera.updateProjectionMatrix();
  controls.target.copy(center);
}

/** How many times `show` has been called: what loads after another part was chosen is dropped. */
let shows = 0;

/**
 * Adds a switch for the part's solid grid to `header`. The grid's cubes are found the first time it
 * is switched on.
 *
 * @param header - Where the switch goes.
 * @param packed - The grid's file, gzipped, in base64.
 * @param showing - Which call of `show` the grid is for.
 */
function gridSwitch(header: HTMLElement, packed: string, showing: number): void {
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  const label = text("label", " Show the solid grid");
  label.prepend(toggle);
  header.append(label);
  let cubes: Promise<THREE.InstancedMesh> | null = null;
  toggle.addEventListener("change", () => {
    cubes ??= gridCubes(packed).then(({ cubes: made, note }) => {
      label.append(` (${note})`);
      if (showing === shows) {
        shown.add(made);
      }
      return made;
    });
    void cubes.then((made) => {
      made.visible = toggle.checked;
      seeThrough(shown, toggle.checked);
    });
  });
}

/**
 * Shows `part`: its name, description and category, why it is in the sample and any output it lacks,
 * then its shape, its connection points and a switch for its solid grid.
 *
 * @param part - The part.
 */
async function show(part: Part): Promise<void> {
  const showing = ++shows;
  clear();
  const header = element("part");
  header.replaceChildren(
    text("h1", `${part.name}: ${part.description}`),
    text("p", `${part.category}. In the sample: ${part.why.join("; ")}.`),
    ...Object.entries(part.missing).map(([output, reason]) => text("p", `No ${output}: ${reason}.`)),
  );
  if (part.points) {
    header.append(text("p", `${part.points.length} connection points.`));
    shown.add(markers(part.points));
  }
  if (part.grid) {
    gridSwitch(header, part.grid, showing);
  }
  if (part.shape) {
    try {
      const bytes = await unpack(part.shape);
      const gltf = await loader.parseAsync(bytes.buffer as ArrayBuffer, "");
      if (showing !== shows) {
        return;
      }
      paint(gltf.scene);
      shown.add(gltf.scene);
    } catch (error) {
      if (showing === shows) {
        header.append(text("p", `The shape did not load: ${String(error)}`));
      }
    }
  }
  frame();
}

/** Lists the parts, each a button that shows it, and shows the first. */
function list(): void {
  document.title = `Part data ${data.version}: review of ${data.parts.length} parts`;
  const nav = element("parts");
  const buttons = data.parts.map((part) => {
    const button = text("button", part.name);
    button.append(text("small", part.description), text("small", part.why.join("; ")));
    button.addEventListener("click", () => {
      for (const other of buttons) {
        other.removeAttribute("aria-current");
      }
      button.setAttribute("aria-current", "true");
      void show(part);
    });
    return button;
  });
  nav.replaceChildren(text("h2", document.title), ...buttons);
  buttons[0]?.click();
}

list();
```

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
# The gates, on every pull request and every push to main: formatting, lints, tests and spelling (CONTRIBUTING.md).
name: CI
=======
# The gates, on every pull request and every push to main: formatting, lints, tests, spelling, and the review
# page's viewer (CONTRIBUTING.md).
name: CI
>>>>>>> replace
<<<<<<< find
  gates:
    name: Format, lint, test and spell
    runs-on: ubuntu-24.04
=======
  gates:
    name: Format, lint, test, spell and check the viewer
    runs-on: ubuntu-24.04
>>>>>>> replace
<<<<<<< find
          package-manager-cache: false
      - name: Spelling
        run: |
          npm ci --no-audit --no-fund
          npm run spell
=======
          package-manager-cache: false
      - name: Node tools
        run: npm ci --no-audit --no-fund
      - name: Spelling
        run: npm run spell
      - name: Review page viewer
        run: |
          npm run viewer:types
          npm run viewer:test
          npm run viewer
>>>>>>> replace
```

```yaml edit path=.github/dependabot.yml
<<<<<<< find
      interval: weekly
  - package-ecosystem: github-actions
=======
      interval: weekly
    # three.js and its types move together, so the viewer's types always match it.
    groups:
      three:
        patterns:
          - three
          - "@types/three"
  - package-ecosystem: github-actions
>>>>>>> replace
```

````md edit path=CONTRIBUTING.md
<<<<<<< find
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check only. Run `npm ci` once to install it.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. cspell is pinned the same way in `package.json`, with `package-lock.json` committed.

=======
  version by itself the first time it runs here.
- Node 22.18 or later, for the spelling check and the review page's viewer. Run `npm ci` once to install them.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and `Cargo.lock` is
committed. The Node tools are pinned the same way in `package.json`, with `package-lock.json` committed.

>>>>>>> replace
<<<<<<< find

Four commands. All four pass before a change is reviewable, and CI runs them on every pull request.

=======

Six commands. All six pass before a change is reviewable, and CI runs them on every pull request.

>>>>>>> replace
<<<<<<< find
npm run spell
```
=======
npm run spell
npm run viewer:types
npm run viewer:test
```
>>>>>>> replace
<<<<<<< find
which an approval keeps as it was written, is the one file skipped.
=======
which an approval keeps as it was written, is the one file skipped.

### The review page's viewer

The review page each build makes (CHK-9 in the design spec) draws its parts with three.js, through the
TypeScript in `review/`. `npm run viewer` bundles it, with three.js, into the one script
`target/review/viewer.js`, which the `build` command reads and puts in the page; a build refuses to start
without it. `npm run viewer:types` checks its types with TypeScript, and `npm run viewer:test` runs its tests
with Node's own test runner. three.js and its types, `@types/three`, move together, at the same version.
>>>>>>> replace
````

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
autotests
=======
arseny
autotests
>>>>>>> replace
<<<<<<< find
flate
hexdigit
=======
flate
gltf
hexdigit
>>>>>>> replace
<<<<<<< find
jessiman
ldcad
=======
jessiman
kapoulkine
ldcad
>>>>>>> replace
<<<<<<< find
meshoptimizer
nofile
=======
meshoptimizer
metalness
nofile
>>>>>>> replace
```

- [ ] **Step 3: Run the check, and see it pass**

```bash
npm run viewer:types && npm run viewer && npm run spell
```

Expected: no type error; `target/review/viewer.js  659.6kb`; `CSpell: ... Issues found: 0`.

- [ ] **Step 4: Commit**

```bash
git add review/tsconfig.json review/viewer.ts .github/workflows/ci.yml .github/dependabot.yml CONTRIBUTING.md .cspell/brick-part-data.txt
git commit -m "feat(review): draw the sampled parts with three.js"
```

### Task 3: Pick the review sample

**Implements:** CHK-9

**Test:** `cargo test --locked --test sample`

**Files:** `tests/sample.rs`, `src/checks/sample.rs`, `src/checks.rs`

**Interfaces:**
- Consumes: `checks::report::RunReport` (plan 8): its suspect grids, points off their parts, parts updated after the Shadow Library, and the reference report with `stale_parts`; the build's `index.json` and `changes.json` (plan 6); `sources::pins::sha256_bytes` (plan 1).
- Produces: `checks::sample::{Candidates, Candidates::gather, Sampled, pick, why, RANDOM, CHANGED, LISTED}`: `pick(version, &candidates) -> Vec<Sampled>`, sorted by name, each with its reasons. Task 5's `build` gathers and picks.

- [ ] **Step 1: Write the failing test**

```rust path=tests/sample.rs
//! CHK-9: the review sample holds every part on the reference lists and with a stale reference, 60
//! parts at random, up to 40 whose shape changed and up to 20 of each of the run report's lists, picked
//! the same way again for the same version.

use brick_part_data::checks::sample::{CHANGED, Candidates, LISTED, RANDOM, Sampled, pick, why};

fn names(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|at| format!("{prefix}{at}")).collect()
}

fn with(sample: &[Sampled], reason: &str) -> Vec<String> {
    sample
        .iter()
        .filter(|part| part.why.iter().any(|why| why == reason))
        .map(|part| part.name.clone())
        .collect()
}

fn many() -> Candidates {
    Candidates {
        shapes: names("s", 500),
        references: names("r", 3),
        changed: names("c", 100),
        stale: names("t", 30),
        suspect: names("g", 50),
        off_part: names("o", 50),
        updated: names("u", 50),
    }
}

#[test]
fn takes_every_reference_and_stale_part_and_at_most_its_share_of_the_rest() {
    let sample = pick("1.2.0", &many());
    assert_eq!(with(&sample, why::REFERENCE), names("r", 3));
    assert_eq!(with(&sample, why::STALE).len(), 30);
    assert_eq!(with(&sample, why::RANDOM).len(), RANDOM);
    assert_eq!(with(&sample, why::CHANGED).len(), CHANGED);
    for reason in [why::SUSPECT, why::OFF_PART, why::UPDATED] {
        assert_eq!(with(&sample, reason).len(), LISTED, "{reason}");
    }
    assert_eq!(sample.len(), 3 + 30 + RANDOM + CHANGED + 3 * LISTED);
}

#[test]
fn takes_every_part_of_a_list_shorter_than_its_share() {
    let candidates = Candidates {
        shapes: names("s", 5),
        changed: names("c", 2),
        suspect: names("g", 1),
        ..Candidates::default()
    };
    let sample = pick("1.0.0", &candidates);
    assert_eq!(with(&sample, why::RANDOM), names("s", 5));
    assert_eq!(with(&sample, why::CHANGED), names("c", 2));
    assert_eq!(with(&sample, why::SUSPECT), ["g0"]);
}

#[test]
fn picks_the_same_parts_for_the_same_version_and_others_for_another() {
    let candidates = many();
    assert_eq!(pick("1.2.0", &candidates), pick("1.2.0", &candidates));
    assert_ne!(
        with(&pick("1.2.0", &candidates), why::RANDOM),
        with(&pick("1.2.1", &candidates), why::RANDOM)
    );
}

#[test]
fn lists_a_part_once_by_name_with_every_reason() {
    let candidates = Candidates {
        shapes: vec!["3001".to_owned(), "3003".to_owned()],
        references: vec!["3003".to_owned()],
        suspect: vec!["3003".to_owned()],
        ..Candidates::default()
    };
    assert_eq!(
        pick("1.0.0", &candidates),
        [
            Sampled {
                name: "3001".to_owned(),
                why: vec![why::RANDOM.to_owned()],
            },
            Sampled {
                name: "3003".to_owned(),
                why: vec![
                    why::REFERENCE.to_owned(),
                    why::RANDOM.to_owned(),
                    why::SUSPECT.to_owned()
                ],
            },
        ]
    );
}
```

- [ ] **Step 2: Run it, and see it fail**

```bash
cargo test --locked --test sample
```

Expected: fails to compile: `brick_part_data::checks` has no `sample`.

- [ ] **Step 3: Write the code**

```rust path=src/checks/sample.rs
//! The review sample: the parts the owner looks at before publishing a release (CHK-9). Every part on
//! the reference lists; 60 parts at random; up to 40 whose shape changed since the release before, at
//! random; every part with a stale reference (CHK-2a); and up to 20 each, at random, of the parts with
//! a suspect grid (OUT-5a), a connection point off the part (CHK-4) and connection points out of step
//! with their shape (CHK-4a). The release version seeds every random pick, so a build picks the same
//! parts again.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::report::RunReport;
use crate::package::changes::CHANGES_FILE;
use crate::package::index::INDEX_FILE;
use crate::sources::pins::sha256_bytes;

/// How many parts are picked at random from every part with a shape.
pub const RANDOM: usize = 60;
/// How many of the parts whose shape changed are picked, at most.
pub const CHANGED: usize = 40;
/// How many parts each of the run report's lists adds, at most.
pub const LISTED: usize = 20;

pub mod why {
    //! Why a part is in the sample: one of these, or several.

    /// The part is on a reference list (CHK-2, CHK-5).
    pub const REFERENCE: &str = "on a reference list";
    /// The part was picked at random.
    pub const RANDOM: &str = "picked at random";
    /// The part's shape changed since the release before.
    pub const CHANGED: &str = "its shape changed since the release before";
    /// A reference of the part is stale (CHK-2a).
    pub const STALE: &str = "a reference of it is stale";
    /// The part's grid is suspect (OUT-5a).
    pub const SUSPECT: &str = "its grid is suspect";
    /// A connection point of the part is off it (CHK-4).
    pub const OFF_PART: &str = "a connection point is off the part";
    /// The part was updated after the update the Shadow Library covers (CHK-4a).
    pub const UPDATED: &str = "LDraw changed it after the Shadow Library";
}

/// The parts the sample is picked from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Candidates {
    /// Every part with a shape.
    pub shapes: Vec<String>,
    /// The parts on the reference lists.
    pub references: Vec<String>,
    /// The parts whose shape changed since the release before.
    pub changed: Vec<String>,
    /// The parts with a stale reference.
    pub stale: Vec<String>,
    /// The parts with a suspect grid.
    pub suspect: Vec<String>,
    /// The parts with a connection point off the part.
    pub off_part: Vec<String>,
    /// The parts with connection points whose own file LDraw updated after the Shadow Library.
    pub updated: Vec<String>,
}

/// A part in the sample, with every reason it is there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sampled {
    /// The part's name.
    pub name: String,
    /// Why it is in the sample, in the order the reasons are listed above.
    pub why: Vec<String>,
}

#[derive(Deserialize)]
struct IndexView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    shape: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ChangesView {
    changed: Vec<ChangedView>,
}

#[derive(Deserialize)]
struct ChangedView {
    name: String,
    outputs: Vec<String>,
}

impl Candidates {
    /// The candidates of the build in `build`, whose run report is `report`: the parts with a shape
    /// from its index, the changed shapes from its change list, and the rest from the run report.
    ///
    /// # Errors
    ///
    /// Fails when the index or the change list is missing or does not read.
    pub fn gather(build: &Path, report: &RunReport) -> Result<Self> {
        let index: IndexView = read(&build.join(INDEX_FILE))?;
        let changes: ChangesView = read(&build.join(CHANGES_FILE))?;
        let references = &report.references.report;
        let on_lists: BTreeSet<String> = references
            .shapes
            .iter()
            .chain(&references.points)
            .map(|outcome| outcome.part.clone())
            .collect();
        let off_part: BTreeSet<String> = report.points_off_part.iter().map(|off| off.part.clone()).collect();
        Ok(Self {
            shapes: index
                .parts
                .into_iter()
                .filter(|part| part.shape.is_some())
                .map(|part| part.name)
                .collect(),
            references: on_lists.into_iter().collect(),
            changed: changes
                .changed
                .into_iter()
                .filter(|changed| changed.outputs.iter().any(|output| output == "shape"))
                .map(|changed| changed.name)
                .collect(),
            stale: references.stale_parts().into_iter().map(str::to_owned).collect(),
            suspect: report.suspect_grids.clone(),
            off_part: off_part.into_iter().collect(),
            updated: report.updated_after_shadow.keys().cloned().collect(),
        })
    }
}

/// The sample of `candidates` for the release `version`, sorted by name, each part once with every
/// reason it is there.
#[must_use]
pub fn pick(version: &str, candidates: &Candidates) -> Vec<Sampled> {
    let groups: [(&str, &[String], Option<usize>); 7] = [
        (why::REFERENCE, &candidates.references, None),
        (why::RANDOM, &candidates.shapes, Some(RANDOM)),
        (why::CHANGED, &candidates.changed, Some(CHANGED)),
        (why::STALE, &candidates.stale, None),
        (why::SUSPECT, &candidates.suspect, Some(LISTED)),
        (why::OFF_PART, &candidates.off_part, Some(LISTED)),
        (why::UPDATED, &candidates.updated, Some(LISTED)),
    ];
    let mut sample: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (reason, names, most) in groups {
        let names = match most {
            Some(most) => at_random(version, reason, names, most),
            None => names.iter().map(String::as_str).collect(),
        };
        for name in names {
            let why = sample.entry(name).or_default();
            if !why.iter().any(|given| given == reason) {
                why.push(reason.to_owned());
            }
        }
    }
    sample
        .into_iter()
        .map(|(name, why)| Sampled {
            name: name.to_owned(),
            why,
        })
        .collect()
}

/// `most` of `names` at random, seeded by the version and the reason: those whose SHA-256 of the
/// version, the reason and the name, one a line, comes first.
fn at_random<'a>(version: &str, reason: &str, names: &'a [String], most: usize) -> Vec<&'a str> {
    let mut ranked: Vec<(String, &str)> = names
        .iter()
        .map(|name| {
            (
                sha256_bytes(format!("{version}\n{reason}\n{name}").as_bytes()),
                name.as_str(),
            )
        })
        .collect();
    ranked.sort_unstable();
    ranked.into_iter().take(most).map(|(_, name)| name).collect()
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
```

```rust edit path=src/checks.rs
<<<<<<< find
//! The checks of a whole build: the solid grids on real set models (CHK-7), the results a later
//! build compares against (OUT-1b, CHK-8), and the run report (RUN-3).
=======
//! The checks of a whole build: the solid grids on real set models (CHK-7), the results a later
//! build compares against (OUT-1b, CHK-8), the run report (RUN-3), and the owner's review page and
//! the sample it shows (CHK-9).
>>>>>>> replace
<<<<<<< find
pub mod results;
=======
pub mod results;
pub mod sample;
>>>>>>> replace
```

- [ ] **Step 4: Run the test, and see it pass**

```bash
cargo test --locked --test sample
```

Expected: `test result: ok. 4 passed`.

- [ ] **Step 5: Commit**

```bash
git add tests/sample.rs src/checks/sample.rs src/checks.rs
git commit -m "feat(checks): pick the parts the owner reviews"
```

### Task 4: Write the review page

**Implements:** CHK-9

**Test:** `cargo test --locked --test review`

**Files:** `tests/review.rs`, `src/checks/review.rs`, `src/checks.rs`

**Interfaces:**
- Consumes: Task 3's `Sampled`; the build's `index.json`, `colors.json` and the shape, connection-point and grid files it names (plans 2 to 6).
- Produces: `checks::review::{write, page, script_json, gzip, base64, REVIEW_FILE, VIEWER_FILE}`: `write(build, version, sample, viewer, out) -> Result<PathBuf>` writes `<out>/review.html`. Task 5's `build` calls it.

- [ ] **Step 1: Write the failing test**

```rust path=tests/review.rs
//! CHK-9: the review page is one HTML file holding each sampled part's shape, connection points and
//! grid, the color table and the viewer, with all text from the sources escaped.

use std::fs;
use std::io::Read;
use std::path::Path;

use brick_part_data::checks::review::{self, REVIEW_FILE, base64, gzip, page, script_json};
use brick_part_data::checks::sample::Sampled;
use flate2::read::GzDecoder;
use serde_json::{Value, json};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

/// A build of two parts: 3001 with a shape, connection points and a grid, and 3002, whose description
/// holds markup, with a shape only.
fn build(dir: &Path) {
    let index = json!({ "parts": [
        { "name": "3001", "description": "Brick  2 x  4", "category": "Brick",
          "shape": { "file": "shapes/3001.glb" }, "connections": { "file": "connections/3001.json" },
          "grid": { "file": "grids/3001.grid" } },
        { "name": "3002", "description": "Brick </script><b>&", "category": "Brick",
          "shape": { "file": "shapes/3002.glb" },
          "missing": { "grid": "its grid has no solid cube" } },
    ] });
    let points = json!({ "points": [
        { "type": "cyl", "position": [0.0, 0.0, 0.0], "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
          "values": { "gender": "M" } },
    ] });
    let colors = json!({ "colors": [ { "code": 4, "name": "Red", "value": "#B40000", "edge": "#333333",
                                       "alpha": 255, "finish": "solid" } ] });
    write_files(
        dir,
        &[
            ("index.json", &index.to_string()),
            ("colors.json", &colors.to_string()),
            ("shapes/3001.glb", "glTF"),
            ("shapes/3002.glb", "glTF2"),
            ("connections/3001.json", &points.to_string()),
            ("grids/3001.grid", "cubes"),
        ],
    );
}

fn sampled(name: &str, why: &str) -> Sampled {
    Sampled {
        name: name.to_owned(),
        why: vec![why.to_owned()],
    }
}

/// The JSON a page holds.
fn data(page: &str) -> Value {
    let (_, rest) = page
        .split_once("<script type=\"application/json\" id=\"data\">")
        .unwrap();
    let (json, _) = rest.split_once("</script>").unwrap();
    serde_json::from_str(json).unwrap()
}

#[test]
fn writes_each_sampled_part_with_its_files_and_the_colors() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let sample = [
        sampled("3001", "picked at random"),
        sampled("3002", "its grid is suspect"),
    ];
    let path = review::write(dir.path(), "1.0.0", &sample, "viewer();", dir.path()).unwrap();
    assert_eq!(path, dir.path().join(REVIEW_FILE));
    let page = fs::read_to_string(&path).unwrap();
    assert!(page.starts_with("<!DOCTYPE html>\n"));
    assert!(page.contains("<script>\nviewer();\n</script>"));
    let data = data(&page);
    assert_eq!(data["version"], "1.0.0");
    assert_eq!(data["colors"][0]["code"], 4);
    assert_eq!(
        data["parts"][0],
        json!({ "name": "3001", "description": "Brick  2 x  4", "category": "Brick",
                "why": ["picked at random"], "missing": {},
                "shape": base64(&gzip(b"glTF")), "grid": base64(&gzip(b"cubes")),
                "points": [ { "type": "cyl", "position": [0.0, 0.0, 0.0],
                              "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                              "values": { "gender": "M" } } ] })
    );
    assert_eq!(data["parts"][1]["points"], Value::Null);
    assert_eq!(data["parts"][1]["grid"], Value::Null);
    assert_eq!(data["parts"][1]["missing"]["grid"], "its grid has no solid cube");
}

#[test]
fn escapes_the_sources_text_so_it_cannot_end_the_script() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let path = review::write(dir.path(), "1.0.0", &[sampled("3002", "")], "", dir.path()).unwrap();
    let page = fs::read_to_string(path).unwrap();
    assert!(page.contains(r#""description":"Brick \u003c/script\u003e\u003cb\u003e\u0026""#));
    assert!(!page.contains("</script><b>"));
    assert_eq!(data(&page)["parts"][0]["description"], "Brick </script><b>&");
    assert_eq!(script_json("\"a\u{2028}b\u{2029}\""), r#""a\u2028b\u2029""#);
}

#[test]
fn refuses_a_part_not_in_the_index() {
    let dir = tempfile::tempdir().unwrap();
    build(dir.path());
    let error = review::write(dir.path(), "1.0.0", &[sampled("9999", "")], "", dir.path()).unwrap_err();
    assert_eq!(error.to_string(), "the sampled part 9999 is not in the index");
}

#[test]
fn refuses_a_viewer_that_could_end_its_script_early() {
    for viewer in ["a = '</SCRIPT>';", "a = '<!--';"] {
        assert!(page("{}", viewer).is_err(), "{viewer}");
    }
    assert!(page("{}", "a = '<\\/script>';").is_ok());
}

#[test]
fn gzips_what_gunzip_gives_back() {
    let bytes: Vec<u8> = (0..10_000_u32).map(|at| u8::try_from(at % 7).unwrap()).collect();
    let packed = gzip(&bytes);
    assert!(packed.len() < bytes.len() / 10);
    let mut unpacked = Vec::new();
    GzDecoder::new(packed.as_slice()).read_to_end(&mut unpacked).unwrap();
    assert_eq!(unpacked, bytes);
}

#[test]
fn writes_base64_with_padding() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (b"fo", "Zm8="),
        (b"foo", "Zm9v"),
        (b"foobar", "Zm9vYmFy"),
        (&[0xfb, 0xff], "+/8="),
    ] {
        assert_eq!(base64(bytes), text);
    }
}
```

- [ ] **Step 2: Run it, and see it fail**

```bash
cargo test --locked --test review
```

Expected: fails to compile: `brick_part_data::checks` has no `review`.

- [ ] **Step 3: Write the code**

```rust path=src/checks/review.rs
//! The review page (CHK-9): one self-contained HTML file the owner opens by double-clicking, with no
//! server, to look over the sample before publishing the release. It holds each sampled part's shape
//! and solid grid files, gzipped, since a suspect grid is mostly empty cubes, its connection points,
//! the color table, and the viewer, a bundle of three.js that the
//! `npm run viewer` script makes from `review/viewer.ts`. Text from the sources reaches the page only
//! inside its JSON, with every character that could end the script escaped, and the viewer writes it
//! into the page as text, never as HTML.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::checks::sample::Sampled;
use crate::package::colors::COLORS_FILE;
use crate::package::index::INDEX_FILE;

/// The review page, inside the folder the archive is written into.
pub const REVIEW_FILE: &str = "review.html";
/// Where the `npm run viewer` script writes the viewer.
pub const VIEWER_FILE: &str = "target/review/viewer.js";

/// What the page holds, as its JSON.
#[derive(Serialize)]
struct Data<'a> {
    version: &'a str,
    colors: Value,
    parts: Vec<Part<'a>>,
}

/// A sampled part, as the page holds it.
#[derive(Serialize)]
struct Part<'a> {
    name: &'a str,
    description: String,
    category: String,
    why: &'a [String],
    missing: BTreeMap<String, String>,
    /// The GLB, gzipped, in base64.
    shape: Option<String>,
    /// The connection points, as their file lists them.
    points: Option<Value>,
    /// The grid's file, gzipped, in base64.
    grid: Option<String>,
}

#[derive(Deserialize)]
struct IndexView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    description: String,
    category: String,
    shape: Option<FileView>,
    connections: Option<FileView>,
    grid: Option<FileView>,
    #[serde(default)]
    missing: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct FileView {
    file: String,
}

/// Writes the review page of the build in `build`, release `version`, for `sample`, into `out`, with
/// `viewer`, the viewer's script. Returns the page's path.
///
/// # Errors
///
/// Fails when a sampled part is not in the index, a file of the build cannot be read, the viewer's
/// script could end its script element, or the page cannot be written.
pub fn write(build: &Path, version: &str, sample: &[Sampled], viewer: &str, out: &Path) -> Result<PathBuf> {
    let index: IndexView = serde_json::from_str(&read_text(&build.join(INDEX_FILE))?)
        .with_context(|| format!("reading {}", build.join(INDEX_FILE).display()))?;
    let mut by_name: BTreeMap<String, PartView> =
        index.parts.into_iter().map(|part| (part.name.clone(), part)).collect();
    let mut parts = Vec::with_capacity(sample.len());
    for sampled in sample {
        let part = by_name
            .remove(&sampled.name)
            .with_context(|| format!("the sampled part {} is not in the index", sampled.name))?;
        let points = match &part.connections {
            Some(file) => {
                let text = read_text(&build.join(&file.file))?;
                let mut value: Value = serde_json::from_str(&text).with_context(|| format!("reading {}", file.file))?;
                Some(value["points"].take())
            }
            None => None,
        };
        parts.push(Part {
            name: &sampled.name,
            description: part.description,
            category: part.category,
            why: &sampled.why,
            missing: part.missing,
            shape: part.shape.map(|file| read_packed(build, &file)).transpose()?,
            points,
            grid: part.grid.map(|file| read_packed(build, &file)).transpose()?,
        });
    }
    let mut colors: Value = serde_json::from_str(&read_text(&build.join(COLORS_FILE))?)
        .with_context(|| format!("reading {}", build.join(COLORS_FILE).display()))?;
    let data = Data {
        version,
        colors: colors["colors"].take(),
        parts,
    };
    let page = page(&serde_json::to_string(&data)?, viewer)?;
    let path = out.join(REVIEW_FILE);
    fs::write(&path, page).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// The page, holding `data`, JSON, and `viewer`, the viewer's script.
///
/// # Errors
///
/// Fails when the viewer's script holds `</script` or `<!--`, either of which could end its script
/// element early.
pub fn page(data: &str, viewer: &str) -> Result<String> {
    let lower = viewer.to_ascii_lowercase();
    if lower.contains("</script") || lower.contains("<!--") {
        bail!("the viewer's script holds `</script` or `<!--`, which would end it early in the page");
    }
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{POLICY}\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Part data review</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n\
         <nav id=\"parts\"></nav>\n<main>\n<header id=\"part\"></header>\n<div id=\"view\"></div>\n</main>\n\
         <script type=\"application/json\" id=\"data\">{}</script>\n<script>\n{viewer}\n</script>\n\
         </body>\n</html>\n",
        script_json(data)
    ))
}

/// What the page may load and run: its own inline script and style, and the WebAssembly the meshopt
/// decoder compiles from bytes it carries. Nothing is fetched.
const POLICY: &str = "default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; \
                      style-src 'unsafe-inline'; img-src data: blob:";

/// The page's layout: the list of parts on the left, the part on the right.
const STYLE: &str = "body { margin: 0; display: flex; height: 100vh; font: 14px system-ui, sans-serif; }
nav { width: 22rem; overflow-y: auto; border-right: 1px solid #ccc; }
nav button { display: block; width: 100%; padding: 0.4rem 0.6rem; border: 0; border-bottom: 1px solid #eee;
  background: none; text-align: left; font: inherit; cursor: pointer; }
nav button[aria-current] { background: #dde8f5; }
nav small { display: block; color: #555; }
main { flex: 1; display: flex; flex-direction: column; min-width: 0; }
header { padding: 0.6rem 1rem; border-bottom: 1px solid #ccc; }
header h1 { margin: 0 0 0.2rem; font-size: 1.1rem; }
header p { margin: 0.2rem 0; }
#view { flex: 1; position: relative; }
#view canvas { display: block; }
";

/// JSON made safe to stand inside a script element: every `<`, `>` and `&`, and the two line
/// separators JavaScript once refused in strings, written as escapes. In JSON they occur only inside
/// strings, where an escape means the same character.
#[must_use]
pub fn script_json(json: &str) -> String {
    let mut safe = String::with_capacity(json.len());
    for character in json.chars() {
        match character {
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                let _ = write!(safe, "\\u{:04x}", u32::from(character));
            }
            _ => safe.push(character),
        }
    }
    safe
}

/// `bytes` gzipped.
///
/// # Panics
///
/// Never: gzip writes only into memory here, which cannot fail.
#[must_use]
pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(bytes)
        .expect("gzip writes only into memory, which cannot fail");
    encoder
        .finish()
        .expect("gzip writes only into memory, which cannot fail")
}

/// `bytes` in base64, with padding (RFC 4648).
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |word, (at, &byte)| word | u32::from(byte) << (16 - 8 * at));
        for at in 0..4 {
            if at <= chunk.len() {
                let six = (word >> (18 - 6 * at)) & 0x3f;
                text.push(char::from(ALPHABET[six as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// The file `file` of the build in `build`, gzipped, in base64.
fn read_packed(build: &Path, file: &FileView) -> Result<String> {
    let path = build.join(&file.file);
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(base64(&gzip(&bytes)))
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}
```

```rust edit path=src/checks.rs
<<<<<<< find
pub mod results;
pub mod sample;
=======
pub mod results;
pub mod review;
pub mod sample;
>>>>>>> replace
```

- [ ] **Step 4: Run the test, and see it pass**

```bash
cargo test --locked --test review
```

Expected: `test result: ok. 6 passed`.

- [ ] **Step 5: Commit**

```bash
git add tests/review.rs src/checks/review.rs src/checks.rs
git commit -m "feat(checks): write the review page"
```

### Task 5: Make the review page in every build

**Implements:** CHK-9

**Test:** `cargo test --locked --test build`

**Files:** `tests/build.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: Task 3's `Candidates::gather` and `pick`, Task 4's `review::write` and `VIEWER_FILE`, plan 8's run report.
- Produces: `build --viewer <file>`, by default `target/review/viewer.js`, read before any work; `<out>/review.html`, which plan 10's workflow attaches to the draft release.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/build.rs
<<<<<<< find
//! RUN-1, RUN-2 and RUN-3: the build command makes a release from the kept sources in one run, writes
//! the run report beside its archive, and fails only once all is written, when a reference check or
//! the overlap check fails; it refuses sources that do not match their pins before any work.

=======
//! RUN-1, RUN-2, RUN-3 and CHK-9: the build command makes a release from the kept sources in one run,
//! writes the run report and the review page beside its archive, and fails only once all is written,
//! when a reference check or the overlap check fails; it refuses sources that do not match their pins,
//! or a missing viewer, before any work.

>>>>>>> replace
<<<<<<< find
/// 2x2 a stud; Rebrickable's files; and a set model that stacks two 2x2 bricks, one through the
/// redirect, and puts the 1x2 inside the lower one. Also empty references and no limit.
fn sources(dir: &Path) {
=======
/// 2x2 a stud; Rebrickable's files; and a set model that stacks two 2x2 bricks, one through the
/// redirect, and puts the 1x2 inside the lower one. Also empty references, no limit and a viewer.
fn sources(dir: &Path) {
>>>>>>> replace
<<<<<<< find
            ("limits.json", r#"{ "overlap_percent": null }"#),
        ],
=======
            ("limits.json", r#"{ "overlap_percent": null }"#),
            ("viewer.js", "viewer();"),
        ],
>>>>>>> replace
<<<<<<< find
        ])
        .args(["--work", "work", "--out", "release"])
        .current_dir(dir)
=======
        ])
        .args(["--viewer", "viewer.js", "--work", "work", "--out", "release"])
        .current_dir(dir)
>>>>>>> replace
<<<<<<< find
    let release = dir.path().join("release");
    for file in ["part-data-1.0.0.zip", "SHA256SUMS", "run-report.json"] {
        assert!(release.join(file).is_file(), "{file}");
=======
    let release = dir.path().join("release");
    for file in ["part-data-1.0.0.zip", "SHA256SUMS", "run-report.json", "review.html"] {
        assert!(release.join(file).is_file(), "{file}");
>>>>>>> replace
<<<<<<< find
    assert!(stdout.contains("1.0.0: built in "), "{stdout}");
    let index = json(&dir.path().join("work/build/index.json"));
=======
    assert!(stdout.contains("1.0.0: built in "), "{stdout}");
    assert!(stdout.contains("2 parts to review in "), "{stdout}");
    let page = fs::read_to_string(release.join("review.html")).unwrap();
    assert!(page.contains("\"name\":\"3003\""), "{page}");
    assert!(page.contains("\"name\":\"3004\""), "{page}");
    assert!(page.contains("<script>\nviewer();\n</script>"), "{page}");
    let index = json(&dir.path().join("work/build/index.json"));
>>>>>>> replace
<<<<<<< find
#[test]
fn refuses_before_any_work_a_version_out_of_order() {
=======
#[test]
fn refuses_before_any_work_without_the_viewer() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    fs::remove_file(dir.path().join("viewer.js")).unwrap();
    let output = build(dir.path(), "1.0.0");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("the review page's viewer is made by `npm run viewer`"));
    assert!(!dir.path().join("work").exists());
}

#[test]
fn refuses_before_any_work_a_version_out_of_order() {
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

```bash
cargo test --locked --test build
```

Expected: all five fail: `build` refuses the unknown `--viewer` before anything else.

- [ ] **Step 3: Write the code**

```rust edit path=src/main.rs
<<<<<<< find
use brick_part_data::checks::report::{self as run_report, Run};
use brick_part_data::checks::{overlap, results};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
=======
use brick_part_data::checks::report::{self as run_report, Run};
use brick_part_data::checks::sample::{self, Candidates};
use brick_part_data::checks::{overlap, results, review};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
>>>>>>> replace
<<<<<<< find
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report beside it. Fails, once all is
    /// written, when a part differs from a reference that is not stale, a placement is wrong, or the
    /// share of overlapping pairs is above the committed limit.
    Build(BuildArgs),
=======
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report and the review page beside it.
    /// Fails, once all is written, when a part differs from a reference that is not stale, a
    /// placement is wrong, or the share of overlapping pairs is above the committed limit.
    Build(BuildArgs),
>>>>>>> replace
<<<<<<< find
    limits: PathBuf,
    /// A missing or empty folder to unpack the sources and build the parts in.
=======
    limits: PathBuf,
    /// The review page's viewer, as `npm run viewer` writes it.
    #[arg(long, default_value = review::VIEWER_FILE)]
    viewer: PathBuf,
    /// A missing or empty folder to unpack the sources and build the parts in.
>>>>>>> replace
<<<<<<< find
    work: PathBuf,
    /// The folder to write the archive, its `SHA256SUMS` and the run report into.
    #[arg(long)]
=======
    work: PathBuf,
    /// The folder to write the archive, its `SHA256SUMS`, the run report and the review page into.
    #[arg(long)]
>>>>>>> replace
<<<<<<< find
    release_version(&args.version, &pins, previous.as_ref())?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
=======
    release_version(&args.version, &pins, previous.as_ref())?;
    let viewer = read(&args.viewer).context("the review page's viewer is made by `npm run viewer`")?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
>>>>>>> replace
<<<<<<< find
    run_report::write(&report, &args.out)?;
    println!(
=======
    run_report::write(&report, &args.out)?;
    let sampled = sample::pick(&report.version, &Candidates::gather(&build, &report)?);
    let page = review::write(&build, &report.version, &sampled, &viewer, &args.out)?;
    println!(
>>>>>>> replace
<<<<<<< find
    );
    let failures: Vec<&str> = [(references.fails(), DIFFERS), (overlap.fails(), ABOVE_LIMIT)]
=======
    );
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [(references.fails(), DIFFERS), (overlap.fails(), ABOVE_LIMIT)]
>>>>>>> replace
```

````md edit path=README.md
<<<<<<< find
To build a whole release in one run, from the folder holding the kept sources, as the sources release
keeps them, and the pins file:

```sh
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 \
=======
To build a whole release in one run, from the folder holding the kept sources, as the sources release
keeps them, and the pins file, once the review page's viewer is bundled:

```sh
npm ci
npm run viewer
cargo run --release -- build --sources <sources> --pins sources/pins.json --version 1.0.0 \
>>>>>>> replace
<<<<<<< find
failed one and why, what each check found set against the release before, the ten largest files, and
the run's wall time, processor, threads and peak memory. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
=======
failed one and why, what each check found set against the release before, the ten largest files, and
the run's wall time, processor, threads and peak memory; and `review.html`, a page to open by
double-clicking that draws a sample of the parts, their connection points and their solid grids, for
looking over before the release is published. Given the previous release's unpacked
archive with `--previous`, it carries its renames forward and lists the changes since. It fails, once
>>>>>>> replace
````

- [ ] **Step 4: Run the test, and see it pass**

```bash
cargo test --locked --test build
```

Expected: `test result: ok. 5 passed`.

- [ ] **Step 5: Run every gate**

```bash
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell && npm run viewer:types && npm run viewer:test
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```bash
git add tests/build.rs src/main.rs README.md
git commit -m "feat(build): write the review page beside the run report"
```

### Task 6: The owner looks at a review page

**Implements:** CHK-9

**Check:** On a build of the pinned sources (`npm ci`, `npm run viewer`, then `build` as the README says), open `review.html` by double-clicking it, with no server. The list on the left names each part with its description and why it is in the sample; choosing one draws its shape in gray plastic, with red and blue markers on a brick's studs and sockets; turning on "Show the solid grid" shows orange cubes inside the see-through shape, and a suspect grid shows few cubes in a large box. A part's description shows as text, never as markup.
