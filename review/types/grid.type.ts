/**
 * A part's solid grid, read from its file as `src/grids/fill.rs` writes it: 24 bytes of header, the
 * first cube's center and the size in cubes along x, y and z, each a little-endian 32-bit integer,
 * then one bit a cube, the cube at (x, y, z) at bit `x + size_x * (y + size_y * z)`, counted from the
 * lowest bit of the first byte.
 */
export type Grid = {
  /** The center of the first cube, in LDU in the part's coordinates. */
  origin: [number, number, number];
  /** The size in cubes along x, y and z. */
  size: [number, number, number];
  /** One bit a cube. */
  bits: Uint8Array;
};
