import type { Part } from "./part.type.ts";

/** The sampled parts of one LDraw category, as the page's list shows them under one heading. */
export type CategoryGroup = {
  /** The category, which is the heading's text. */
  category: string;
  /** The category's parts, by name. */
  parts: Part[];
};
