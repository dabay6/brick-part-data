// TUB-5: the review page says, above its list, what the build found that its rules for tubes do not cover.

import assert from "node:assert/strict";
import { test } from "node:test";

import { findLines } from "./finds.ts";

test("says nothing of a build that found nothing", () => {
  assert.deepEqual(findLines({ new_files: [], with_shadow_points: [], coarse: {} }), []);
});

test("says each find in a line of its own, by kind", () => {
  const lines = findLines({
    new_files: ["stud30", "stud4f6n"],
    with_shadow_points: ["stud4"],
    coarse: { "3003": ["48/stud4", "8/stud4a"], "3005": ["8/stud4"] },
  });
  const fresh = "a file of p/ described as a stud tube that is on neither list of the converter's.";
  assert.deepEqual(lines, [
    `stud30: ${fresh} No part gets a tube point from it.`,
    `stud4f6n: ${fresh} No part gets a tube point from it.`,
    "stud4: the Shadow Library has come to give this tube file a point of its own. " +
      "A part that uses it gets that point and the tube point.",
    "3003: reaches 48/stud4, 8/stud4a, a tube file drawn coarser or finer, which gives no tube point.",
    "3005: reaches 8/stud4, a tube file drawn coarser or finer, which gives no tube point.",
  ]);
});

test("lists the parts that reach a coarser copy by name as text, as the build does", () => {
  const lines = findLines({
    new_files: [],
    with_shadow_points: [],
    coarse: { "30565": ["8/stud4"], "3062b": ["8/stud4"], "3070": ["8/stud4"], u9132: ["8/stud4"] },
  });
  assert.deepEqual(
    lines.map((line) => line.slice(0, line.indexOf(":"))),
    ["30565", "3062b", "3070", "u9132"],
  );
});
