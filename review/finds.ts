/**
 * What the review page says of what the build found that its rules for tubes do not cover (TUB-5), which
 * the owner decides on before publishing. Nothing here touches the page, so a test can load it, which the
 * viewer's own file does not allow.
 */

import type { TubeFinds } from "./types/tube-finds.type.ts";

/**
 * A line for each find: the new files, then the tube files the Shadow Library gives a point, then the
 * parts that reach a coarser or finer copy, each in the order the build gives them.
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
    ...Object.entries(finds.coarse).map(
      ([part, copies]) =>
        `${part}: reaches ${copies.join(", ")}, a tube file drawn coarser or finer, which gives no tube point.`,
    ),
  ];
}
