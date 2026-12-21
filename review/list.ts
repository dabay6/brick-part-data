/**
 * The order of the review page's list (PGE-3): the sampled parts under a heading for each LDraw category.
 * And its groups (PGE-6, PGE-7): those categories and then the joints, each a heading that says how many
 * buttons it holds, the first one open. Nothing here touches the page, so a test can load it, which the
 * viewer's own file does not allow.
 */

import type { CategoryGroup } from "./types/category-group.type.ts";
import type { Joint } from "./types/joint.type.ts";
import type { ListGroup } from "./types/list-group.type.ts";
import type { Part } from "./types/part.type.ts";

/** The name of the group that holds the joints. */
const JOINTS = "Joints";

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

/**
 * The groups of the list, from its top down: a group for each category of the sampled parts, in the order
 * `byCategory` gives them, then one for the joints when the sample has any. Only the first group starts
 * open: it holds the first button of the list, which names what the page shows first.
 *
 * @param parts - The sampled parts, in any order.
 * @param joints - The sampled joints, in the order the list shows them.
 * @returns The groups, none for a sample with neither parts nor joints.
 */
export function listGroups(parts: Part[], joints: Joint[]): ListGroup[] {
  const groups: ListGroup[] = byCategory(parts).map((group) => ({
    name: group.category,
    parts: group.parts,
    joints: [],
    open: false,
  }));
  if (joints.length > 0) {
    groups.push({ name: JOINTS, parts: [], joints, open: false });
  }
  return groups.map((group, at) => ({ ...group, open: at === 0 }));
}

/**
 * A group's heading: its name, then how many buttons it holds, so a closed group still says how much is in
 * it (PGE-7).
 *
 * @returns The heading's text.
 */
export function headingOf(group: ListGroup): string {
  return `${group.name} (${group.parts.length + group.joints.length})`;
}
