// PGE-1: a tube point is drawn in a color of its own, apart from the three a point has by its gender, and
// the page says of a part with tube points how many it has and which color they are.

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Point } from "./types/point.type.ts";

import { pointColor, pointsNote } from "./points.ts";

/** A connection point with only what the page reads to color it. */
function point(type: string, values: Record<string, string> = {}): Point {
  return { type, position: [0, 8, 0], orientation: [1, 0, 0, 0, 1, 0, 0, 0, 1], values };
}

test("draws a point in the color of its gender, or of none", () => {
  assert.equal(pointColor(point("cyl", { gender: "M" })), 0xd01012);
  assert.equal(pointColor(point("cyl", { gender: "F" })), 0x1060d0);
  assert.equal(pointColor(point("fgr", { genderofs: "M" })), 0x10a040);
  assert.equal(pointColor(point("cyl", { gender: "X" })), 0x10a040);
});

test("draws a tube point in a color of its own", () => {
  const tube = pointColor(point("tube"));
  assert.equal(tube, 0x9a30c8);
  for (const other of [point("cyl", { gender: "M" }), point("cyl", { gender: "F" }), point("cyl")]) {
    assert.notEqual(tube, pointColor(other));
  }
});

test("says how many points a part has", () => {
  assert.equal(pointsNote([point("cyl"), point("cyl")]), "2 connection points.");
  assert.equal(pointsNote([]), "0 connection points.");
});

test("says how many of them are tube points, and their color", () => {
  assert.equal(
    pointsNote([point("cyl"), point("tube"), point("cyl")]),
    "3 connection points, 1 of them a tube point, drawn in purple.",
  );
  assert.equal(
    pointsNote([point("cyl"), point("tube"), point("tube")]),
    "3 connection points, 2 of them tube points, drawn in purple.",
  );
  assert.equal(pointsNote([point("tube")]), "1 connection points, 1 of them a tube point, drawn in purple.");
});
