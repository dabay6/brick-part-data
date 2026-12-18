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
