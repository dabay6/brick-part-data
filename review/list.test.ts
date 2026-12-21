// PGE-3: the review page's list puts the sampled parts under a heading for each LDraw category, the
// categories in alphabetical order and each category's parts by name, compared as text.

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Part } from "./types/part.type.ts";

import { byCategory } from "./list.ts";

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
