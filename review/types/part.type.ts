import type { Point } from "./point.type.ts";

/** A sampled part, as the page holds it. */
export type Part = {
  name: string;
  description: string;
  category: string;
  why: string[];
  missing: Record<string, string>;
  shape: string | null;
  points: Point[] | null;
  grid: string | null;
};
