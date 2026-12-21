# Group the review page's list by category and let its drawing area shrink: implementation plan

**Goal:** The review page lists its sampled parts under a heading for each LDraw category, and draws the same picture of a part or a joint every time it is opened.

**Architecture:** The order of the list moves out of `review/viewer.ts`, which draws as it loads and so cannot be tested, into a new file, `review/list.ts`, that a test loads without a page. The viewer writes a heading before each category's buttons and one before the joints. The page's layout, `STYLE` in `src/checks/review.rs`, styles those headings and lets the drawing area shrink. The page's data keeps its form, so nothing in the build's Rust changes but that style.

**Spec:** docs/specs/2026-12-21-tube-points-under-parts-design.md

**Implements:** PGE-3, PGE-4, PGE-5

This is the first of the spec's two plans. The second, the tube points, is stacked on this one and written after it.

## Global constraints

- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm run spell`, `npm run viewer:types`, `npm run viewer:test` (CONTRIBUTING.md).
- Every text from the sources goes into the page as text, never as HTML (CHK-9): a category's heading is made with the viewer's `text`, as a part's name is.
- The page stays one file that loads nothing, under the content policy it has.
- The page's data keeps its form: no field of its JSON is added, removed or renamed.
- No dependency is added or moved.
- Nothing a release's archive holds changes with this plan: it touches the review page alone.
- The grouping is kept to a heading for each category (PGE-3): no folding, no counts, no search.

## Decisions

Each is the session's call.

- **PGE-5 is shared with the second plan.** This plan does its parts on PGE-3 and PGE-4: the viewer's tests hold the order and the headings, and Task 3 is the proof of PGE-4. The test of a tube point's color comes with PGE-1 in the second plan, which names PGE-5 again.
- **One function, `byCategory`, in `review/list.ts`.** It gives the categories in order, each with its parts in order. It sorts the parts itself, though the build already hands them over by name, so that the viewer's tests hold the whole order of PGE-3 and not half of it.
- **Text order is by UTF-16 code unit,** for categories and for part names. It is the same in every browser and language setting, and for the plain letters and digits LDraw's names are made of it is the order the build's own list has today. One category of release 2.0.1 starts with an underscore; it comes after the others.
- **The joints get a heading too, "Joints".** Without it they would read as parts of the last category. A page with no joints has no such heading.
- **A heading is an `h3`, and not a button.** The page's title in the list is the `h2` above them.
- **The part shown first** is the first of the first category, since it is the first button in the list.
- **PGE-4 is the two declarations the spec's trial used,** `min-height: 0` and `overflow: hidden` on `#view`, and nothing more.
- **Task 2's Test line is a search of the style for those two declarations.** The spec keeps no test of PGE-4, since one would only repeat them; the search is there so the task is seen to fail before its change and pass after, and Task 3 is where the fix is shown.
- **The full build of Task 3 is release 2.0.2,** from the sources `sources/pins.json` names, with release 2.0.1 as the one before. It is a scratch build: nothing is published from it.

## Review focus

- **The same picture every time (PGE-4).** No test can hold it: it needs a browser that draws. Task 3 opens a built page twice and compares every picture.
- **A header taller than the window.** A joint with very many stops could still push the page past the window, since only the drawing area was made able to shrink. Task 3 measures the page's height for every part and joint of the real sample; one that is taller is a defect to fix before validation.
- **A category that does not start with a capital letter.** It sorts after every category that does. `review/list.test.ts` pins that, in Task 1.
- **The order the build hands the parts over in.** The list must not depend on it, and must not change it for the rest of the viewer. `review/list.test.ts` pins both, in Task 1.
- **The headings in the page itself.** The viewer's own file cannot be loaded by a test, so that it writes a heading before each group is seen in Task 3, on the built page.

### Task 1: List the sampled parts under their categories

**Implements:** PGE-3, PGE-5

**Test:** `npm run viewer:test`

**Files:**
- Create: `review/list.ts`, `review/types/category-group.type.ts`
- Modify: `review/viewer.ts`, `src/checks/review.rs`
- Test: `review/list.test.ts`

**Interfaces:**
- Consumes: `Part` (`review/types/part.type.ts`), whose `category` and `name` the build writes from the index; the viewer's `text`, `show` and `showJoint`.
- Produces: `byCategory(parts: Part[]): CategoryGroup[]` in `review/list.ts`; `CategoryGroup` in `review/types/category-group.type.ts`; an `h3` before each category's buttons and before the joints in the page's list, styled by `nav h3` in `STYLE`.

- [ ] **Step 1: Write the failing tests: the headings' order, the parts' order under each, and the list left as it was given**

```ts path=review/list.test.ts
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
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `npm run viewer:test`
Expected: FAIL: `review/list.test.ts` cannot find the module `./list.ts`. The tests of `review/files.test.ts` pass.

- [ ] **Step 3: Group the parts by category, and write a heading before each group and before the joints**

```ts path=review/types/category-group.type.ts
import type { Part } from "./part.type.ts";

/** The sampled parts of one LDraw category, as the page's list shows them under one heading. */
export type CategoryGroup = {
  /** The category, which is the heading's text. */
  category: string;
  /** The category's parts, by name. */
  parts: Part[];
};
```

```ts path=review/list.ts
/**
 * The order of the review page's list (PGE-3): the sampled parts under a heading for each LDraw category.
 * Nothing here touches the page, so a test can load it, which the viewer's own file does not allow.
 */

import type { CategoryGroup } from "./types/category-group.type.ts";
import type { Part } from "./types/part.type.ts";

/**
 * Orders two texts by their UTF-16 code units, which is the same in every browser and language setting.
 *
 * @param first - One text.
 * @param second - The other.
 * @returns Less than 0 when `first` comes first, more when `second` does, and 0 when they are the same.
 */
function byText(first: string, second: string): number {
  if (first === second) {
    return 0;
  }
  return first < second ? -1 : 1;
}

/**
 * Groups the sampled parts for the list: the categories in alphabetical order, and each category's parts
 * by name, both compared as text, so a category that starts with no capital letter comes after those that
 * do. The parts given are left in the order they had.
 *
 * @param parts - The sampled parts, in any order.
 * @returns The groups, from the top of the list down.
 */
export function byCategory(parts: Part[]): CategoryGroup[] {
  const found = new Map<string, Part[]>();
  for (const part of parts) {
    const group = found.get(part.category);
    if (group) {
      group.push(part);
    } else {
      found.set(part.category, [part]);
    }
  }
  return [...found]
    .map(([category, group]) => ({
      category,
      parts: group.sort((first, second) => byText(first.name, second.name)),
    }))
    .sort((first, second) => byText(first.category, second.category));
}
```

```ts edit path=review/viewer.ts
<<<<<<< find
 * The review page's viewer (CHK-9): lists the sampled parts, and draws the chosen one with three.js,
 * its shape from its GLB, its connection points as markers, and, when asked, its solid grid. It lists the
 * sampled joints after them, and draws the chosen one turned to each of its stops (VER-4). Every text
 * from the sources goes into the page as text, never as HTML. `npm run viewer` bundles this file and
 * three.js into the one script the `build` command puts in the page.
=======
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), and
 * draws the chosen one with three.js, its shape from its GLB, its connection points as markers, and, when
 * asked, its solid grid. It lists the sampled joints after them, and draws the chosen one turned to each
 * of its stops (VER-4). Every text from the sources goes into the page as text, never as HTML.
 * `npm run viewer` bundles this file and three.js into the one script the `build` command puts in the page.
>>>>>>> replace
<<<<<<< find
import { outerCubes, readGrid, unpack } from "./files.ts";
=======
import { outerCubes, readGrid, unpack } from "./files.ts";
import { byCategory } from "./list.ts";
>>>>>>> replace
<<<<<<< find
 * Lists the files the draft release must hold, then the parts and the joints, each a button that shows it,
 * and shows the first.
=======
 * Lists the files the draft release must hold, then the parts under a heading for each category and the
 * joints under one of their own, each a button that shows it, and shows the first.
>>>>>>> replace
<<<<<<< find
  const buttons: HTMLButtonElement[] = [];
  /**
=======
  const buttons: HTMLButtonElement[] = [];
  /** The list from its top down: each heading, and the buttons under it. */
  const entries: HTMLElement[] = [];
  /**
>>>>>>> replace
<<<<<<< find
    buttons.push(button);
  };
  for (const part of data.parts) {
    add(part.name, [part.description, part.why.join("; ")], () => show(part));
  }
  for (const joint of data.joints) {
    add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint));
  }
  nav.replaceChildren(text("h2", document.title), assetList(), ...buttons);
=======
    buttons.push(button);
    entries.push(button);
  };
  for (const group of byCategory(data.parts)) {
    entries.push(text("h3", group.category));
    for (const part of group.parts) {
      add(part.name, [part.description, part.why.join("; ")], () => show(part));
    }
  }
  if (data.joints.length > 0) {
    entries.push(text("h3", "Joints"));
  }
  for (const joint of data.joints) {
    add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint));
  }
  nav.replaceChildren(text("h2", document.title), assetList(), ...entries);
>>>>>>> replace
```

```rust edit path=src/checks/review.rs
<<<<<<< find
nav li { overflow-wrap: anywhere; }
=======
nav li { overflow-wrap: anywhere; }
nav h3 { margin: 0; padding: 0.3rem 0.6rem; border-bottom: 1px solid #ccc; background: #eee; font-size: 0.85rem; }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass, then the viewer's types, its bundle and the page's tests**

Run: `npm run viewer:test`
Expected: PASS, the five tests of `review/list.test.ts` among them.

Run: `npm run viewer:types`
Expected: no error.

Run: `npm run viewer`
Expected: `target/review/viewer.js` is written, with no error.

Run: `cargo test --locked --test review`
Expected: PASS.

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add review/list.ts review/list.test.ts review/types/category-group.type.ts review/viewer.ts src/checks/review.rs
git commit -m "feat(checks): group the review page's list by category"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 2: Let the drawing area shrink

**Implements:** PGE-4

**Test:** `grep -q "#view { flex: 1; position: relative; min-height: 0; overflow: hidden; }" src/checks/review.rs`

**Files:**
- Modify: `src/checks/review.rs`

**Interfaces:**
- Consumes: `STYLE` in `src/checks/review.rs`, as Task 1 left it.
- Produces: a drawing area, `#view`, that takes the room the text above it leaves and cuts off what overflows it. The viewer's `resize` then sizes the picture to that room, as it does today.

- [ ] **Step 1: Run the search to see it fail**

Run: `grep -q "#view { flex: 1; position: relative; min-height: 0; overflow: hidden; }" src/checks/review.rs`
Expected: exit code 1: the style gives `#view` neither declaration.

- [ ] **Step 2: Let `#view` get smaller than its picture, and cut off what overflows it**

A flex item is by default no smaller than what it holds. `#view` holds the picture, which the viewer sizes to `#view`, so the area could only grow. With `min-height: 0` it gets the room that is left, and `overflow: hidden` keeps a picture not yet sized down from pushing the page past the window.

```rust edit path=src/checks/review.rs
<<<<<<< find
/// The page's layout: the list of parts on the left, the part on the right.
=======
/// The page's layout: the list of parts on the left, the part on the right. The drawing area may get
/// smaller than its picture and cuts off what overflows it, so it takes the room the text above it
/// leaves, and the page does not grow past the window (PGE-4).
>>>>>>> replace
<<<<<<< find
#view { flex: 1; position: relative; }
=======
#view { flex: 1; position: relative; min-height: 0; overflow: hidden; }
>>>>>>> replace
```

- [ ] **Step 3: Run the search to see it pass, then the whole suite**

Run: `grep -q "#view { flex: 1; position: relative; min-height: 0; overflow: hidden; }" src/checks/review.rs`
Expected: exit code 0.

Run: `cargo test --locked`
Expected: PASS.

- [ ] **Step 4: Format, check and commit**

```sh
yak stack format && yak stack check
npm run spell
git add src/checks/review.rs
git commit -m "fix(checks): let the review page's drawing area shrink"
```
Expected: the format, check and spelling report nothing to fix; the commit is made.

### Task 3: A built page lists its parts under their categories and draws each picture the same twice

**Implements:** PGE-3, PGE-4, PGE-5

**Check:** Build release 2.0.2 from the kept sources that `sources/pins.json` names, with release 2.0.1 as the one before, into a scratch folder under `target/`; the build passes and writes `review.html`. A throwaway script then drives a headless browser that draws the page's pictures. It opens the page in a window of a fixed size, presses the button of every part and every joint in turn, waits each time until the drawing is done, and saves the drawing area as an image; then it opens the page a second time in a window of the same size and does the same. The two images of every part and of every joint are the same, pixel for pixel, where release 2.0.1's page differed in 72 of its 166 pictures of joints. At no part or joint is the page taller than its window. Read from the same page, the list's headings are in alphabetical order, the buttons under each heading are that category's parts in order of their names as text, every part of the sample stands under one heading, and the heading "Joints" comes after the last part and before the first joint. The owner then opens that `review.html`: the list shows a heading for each category (Brick, Plate, Slope and the rest) with its parts under it and the joints under "Joints", pressing a joint with many stops leaves the picture inside the window with no scroll bar on the page, and making the window smaller makes the picture smaller with it.

**Interfaces:**
- Consumes: the `build` command and `npm run viewer` (Tasks 1 and 2) on the pinned sources, and release 2.0.1's files.
- Produces: nothing; the owner's check.
