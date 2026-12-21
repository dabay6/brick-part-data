import type { Joint } from "./joint.type.ts";
import type { Part } from "./part.type.ts";

/** One group of the page's list: a heading with the buttons under it, which opens and closes (PGE-6). */
export type ListGroup = {
  /** The heading's name: a category, or the joints' own. */
  name: string;
  /** The parts under the heading, by name: none in the joints' group. */
  parts: Part[];
  /** The joints under the heading: none in a category's group. */
  joints: Joint[];
  /** Whether the group is open when the page opens. */
  open: boolean;
};
