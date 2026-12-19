/** A joint with its second half turned to an angle: where that half is in the first half's coordinates. */
export type Pose = {
  label: string;
  position: [number, number, number];
  rotation: number[];
};
