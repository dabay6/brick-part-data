import type { Pose } from "./pose.type.ts";

/**
 * A sampled joint, as the page holds it: its two parts, the first half's first, and it at each stop; or a
 * tire on its wheel or glass in its frame, put together, the second half see-through (PAG-1).
 */
export type Joint = {
  parts: [string, string];
  about: string;
  why: string;
  poses: Pose[];
  see_through?: boolean;
};
