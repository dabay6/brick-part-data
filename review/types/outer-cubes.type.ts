/** A grid's outer cubes: the centers of those given, and how many the grid holds. */
export type OuterCubes = {
  /** The centers, in LDU in the part's coordinates, three numbers a cube. */
  centers: Int32Array;
  /** How many outer cubes the grid holds, given or not. */
  count: number;
};
