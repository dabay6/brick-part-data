// PGE-3: the review page's list puts the sampled parts under a heading for each LDraw category, the
// categories in alphabetical order and each category's parts by name, compared as text. PGE-6, PGE-7 and
// PGE-9: the list is one run of groups, the categories and then the joints, each heading saying how many
// buttons its group holds, and only the first group starts open.

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Joint } from "./types/joint.type.ts";
import type { Part } from "./types/part.type.ts";

import { byCategory, headingOf, listGroups } from "./list.ts";

/** A sampled part with only what the list reads. */
function sampled(name: string, category: string): Part {
  return { name, description: "", category, why: [], missing: {}, shape: null, points: null, grid: null };
}

/** Each group's category with its parts' names, in the order given. */
function names(parts: Part[]): [string, string[]][] {
  return byCategory(parts).map((group) => [group.category, group.parts.map((part) => part.name)]);
}

test("gives the categories in alphabetical order, each with its own parts", () => {
  const parts = [
    sampled("3020", "Plate"),
    sampled("3001", "Brick"),
    sampled("3040", "Slope"),
    sampled("3003", "Brick"),
  ];
  assert.deepEqual(names(parts), [
    ["Brick", ["3001", "3003"]],
    ["Plate", ["3020"]],
    ["Slope", ["3040"]],
  ]);
});

test("orders a category's parts by name as text, whatever order they come in", () => {
  const parts = [sampled("9", "Plate"), sampled("3001p01", "Plate"), sampled("10", "Plate"), sampled("3001", "Plate")];
  assert.deepEqual(names(parts), [["Plate", ["10", "3001", "3001p01", "9"]]]);
});

test("puts a category that starts with no capital letter after those that do", () => {
  const parts = [sampled("1", "_Other"), sampled("2", "Wheel"), sampled("3", "arch")];
  assert.deepEqual(
    names(parts).map(([category]) => category),
    ["Wheel", "_Other", "arch"],
  );
});

test("leaves the parts it was given in the order they had", () => {
  const parts = [sampled("3020", "Plate"), sampled("3001", "Brick"), sampled("3003", "Plate")];
  byCategory(parts);
  assert.deepEqual(
    parts.map((part) => part.name),
    ["3020", "3001", "3003"],
  );
});

test("gives no group for no parts", () => {
  assert.deepEqual(byCategory([]), []);
});

/** A sampled joint with only what the list reads. */
function jointOf(first: string, second: string): Joint {
  return { parts: [first, second], about: "", why: "", poses: [], shapes: ["", ""] };
}

/** Each group's heading, whether it starts open, and what its buttons name, in the order given. */
function groups(parts: Part[], joints: Joint[]): [string, boolean, string[]][] {
  return listGroups(parts, joints).map((group) => [
    headingOf(group),
    group.open,
    [...group.parts.map((part) => part.name), ...group.joints.map((joint) => joint.parts.join(" with "))],
  ]);
}

test("gives the categories in their order, then the joints, each saying how many buttons it holds", () => {
  const parts = [sampled("3020", "Plate"), sampled("3001", "Brick"), sampled("3003", "Brick")];
  const joints = [jointOf("3937", "3938"), jointOf("2429", "2430")];
  assert.deepEqual(groups(parts, joints), [
    ["Brick (2)", true, ["3001", "3003"]],
    ["Plate (1)", false, ["3020"]],
    ["Joints (2)", false, ["3937 with 3938", "2429 with 2430"]],
  ]);
});

test("starts with only the first category open, which holds the first part", () => {
  const parts = [sampled("3020", "Plate"), sampled("3040", "Slope"), sampled("73200", "Animal")];
  const open = listGroups(parts, [jointOf("3937", "3938")]).filter((group) => group.open);
  assert.deepEqual(
    open.map((group) => group.parts.map((part) => part.name)),
    [["73200"]],
  );
});

test("starts with the joints open when the sample has no parts", () => {
  assert.deepEqual(groups([], [jointOf("3937", "3938")]), [["Joints (1)", true, ["3937 with 3938"]]]);
});

test("gives no group for the joints of a sample that has none", () => {
  assert.deepEqual(groups([sampled("3020", "Plate")], []), [["Plate (1)", true, ["3020"]]]);
});

test("gives no group for a sample with neither parts nor joints", () => {
  assert.deepEqual(listGroups([], []), []);
});
