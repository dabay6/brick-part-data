/**
 * How the review page shows a part's connection points (PGE-1): the color each is drawn in, and what the
 * page says of them. Nothing here touches the page, so a test can load it, which the viewer's own file does
 * not allow.
 */

import type { Point } from "./types/point.type.ts";

/** The color of a connection point by its gender. */
const GENDERS: Record<string, number> = { M: 0xd01012, F: 0x1060d0 };
/** The color of a connection point with no gender. */
const NO_GENDER = 0x10a040;
/** The type of a tube point, this project's own. */
const TUBE = "tube";
/** The color a tube point is drawn in, apart from the three a point has by its gender. */
const TUBE_COLOR = 0x9a30c8;
/** What the page calls that color. */
const TUBE_COLOR_NAME = "purple";

/**
 * The color a connection point's marker is drawn in: a tube point's own, or that of the point's gender.
 *
 * @returns The color, as three.js takes it.
 */
export function pointColor(point: Point): number {
  if (point.type === TUBE) {
    return TUBE_COLOR;
  }
  return GENDERS[point.values.gender ?? ""] ?? NO_GENDER;
}

/**
 * What the page says of a part's connection points: how many it has, and, when some are tube points, how
 * many of them and which color they are drawn in.
 *
 * @param points - The part's points.
 * @returns The sentence.
 */
export function pointsNote(points: Point[]): string {
  const tubes = points.filter((point) => point.type === TUBE).length;
  if (tubes === 0) {
    return `${points.length} connection points.`;
  }
  const them = tubes === 1 ? "1 of them a tube point" : `${tubes} of them tube points`;
  return `${points.length} connection points, ${them}, drawn in ${TUBE_COLOR_NAME}.`;
}
