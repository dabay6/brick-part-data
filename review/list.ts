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
