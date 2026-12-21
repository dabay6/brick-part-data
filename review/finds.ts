/**
 * What the review page says of what the build found that its rules for tubes do not cover (TUB-5), which
 * the owner decides on before publishing. Nothing here touches the page, so a test can load it, which the
 * viewer's own file does not allow.
 */

import type { TubeFinds } from "./types/tube-finds.type.ts";

/**
 * A line for each find: the new files, then the tube files the Shadow Library gives a point, then the
 * parts that reach a coarser or finer copy, each in the order the build gives them. The build gives those
 * parts by name as text, which is not the order of an object's entries: a name that is a whole number
 * comes first there, by its number, so they are put in order again.
 *
 * @param finds - What the build found.
 * @returns The lines, none when it found nothing.
 */
export function findLines(finds: TubeFinds): string[] {
  return [
    ...finds.new_files.map(
      (name) =>
        `${name}: a file of p/ described as a stud tube that is on neither list of the converter's. ` +
        "No part gets a tube point from it.",
    ),
    ...finds.with_shadow_points.map(
      (name) =>
        `${name}: the Shadow Library has come to give this tube file a point of its own. ` +
        "A part that uses it gets that point and the tube point.",
    ),
    ...Object.entries(finds.coarse)
      .sort(([first], [second]) => (first < second ? -1 : 1))
      .map(
        ([part, copies]) =>
          `${part}: reaches ${copies.join(", ")}, a tube file drawn coarser or finer, which gives no tube point.`,
      ),
  ];
}
