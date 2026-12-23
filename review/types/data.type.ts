import type { Asset } from "./asset.type.ts";
import type { Joint } from "./joint.type.ts";
import type { Part } from "./part.type.ts";
import type { TubeFinds } from "./tube-finds.type.ts";

/** An LDraw color, as the color table holds it. */
type Color = {
  code: number;
  value: string;
  edge: string;
  alpha: number;
};

/** What the page holds. */
export type Data = {
  version: string;
  assets: Asset[];
  colors: Color[];
  parts: Part[];
  joints: Joint[];
  /** The shape of each part a joint draws, by name: each once. */
  joint_shapes: Record<string, string>;
  tube_finds: TubeFinds;
};
