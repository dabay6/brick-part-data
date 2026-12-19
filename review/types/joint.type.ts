import type { Pose } from "./pose.type.ts";

/** A sampled joint, as the page holds it: its two parts, the first half's first, and it at each stop. */
export type Joint = {
  parts: [string, string];
  about: string;
  why: string;
  poses: Pose[];
  shapes: [string, string];
};
