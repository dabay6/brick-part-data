/** A connection point, as its file holds it. */
export type Point = {
  type: string;
  position: [number, number, number];
  orientation: number[];
  values: Record<string, string>;
};
