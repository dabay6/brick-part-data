/** What a build found in its libraries that its rules for tubes do not cover, as the page holds it (TUB-5). */
export type TubeFinds = {
  /** The files of `p/` described as a stud tube that are on neither list of the converter's, by name. */
  new_files: string[];
  /** The tube files the Shadow Library gives a point of its own, by name. */
  with_shadow_points: string[];
  /** The parts that reach a tube file's coarser or finer copy, each with the copies it reaches. */
  coarse: Record<string, string[]>;
};
