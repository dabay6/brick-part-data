import type { InstancedMesh } from "three";

/** A solid grid's outer cubes, ready to draw, and how many of them are drawn of how many. */
export type GridCubes = {
  cubes: InstancedMesh;
  note: string;
};
