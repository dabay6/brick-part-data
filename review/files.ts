/**
 * Reading the files the review page holds: each gzipped, in base64.
 */

/**
 * A part's solid grid, read from its file as `src/grids/fill.rs` writes it: 24 bytes of header, the
 * first cube's center and the size in cubes along x, y and z, each a little-endian 32-bit integer,
 * then one bit a cube, the cube at (x, y, z) at bit `x + size_x * (y + size_y * z)`, counted from the
 * lowest bit of the first byte.
 */
export interface Grid {
  /** The center of the first cube, in LDU in the part's coordinates. */
  origin: [number, number, number];
  /** The size in cubes along x, y and z. */
  size: [number, number, number];
  /** One bit a cube. */
  bits: Uint8Array;
}

/** The bytes of a grid file's header. */
const HEADER_BYTES = 24;

/**
 * Reads a grid's file.
 *
 * @param bytes - The file.
 * @returns The grid.
 * @throws When the file holds fewer bytes than its header's size needs.
 */
export function readGrid(bytes: Uint8Array): Grid {
  if (bytes.length < HEADER_BYTES) {
    throw new Error(`a grid file needs ${HEADER_BYTES} bytes of header, this one has ${bytes.length}`);
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const origin: [number, number, number] = [view.getInt32(0, true), view.getInt32(4, true), view.getInt32(8, true)];
  const size: [number, number, number] = [view.getUint32(12, true), view.getUint32(16, true), view.getUint32(20, true)];
  const needed = Math.ceil((size[0] * size[1] * size[2]) / 8);
  if (bytes.length - HEADER_BYTES < needed) {
    throw new Error(`a grid of ${size.join(" x ")} cubes needs ${needed} bytes of cubes`);
  }
  return { origin, size, bits: bytes.subarray(HEADER_BYTES, HEADER_BYTES + needed) };
}

/**
 * Whether the cube at (x, y, z), counted from the grid's first cube, is solid; a cube outside the
 * grid is not.
 *
 * @param grid - The grid.
 * @param x - The cube's place along x.
 * @param y - The cube's place along y.
 * @param z - The cube's place along z.
 * @returns Whether it is solid.
 */
function solid(grid: Grid, x: number, y: number, z: number): boolean {
  const [sx, sy, sz] = grid.size;
  if (x < 0 || y < 0 || z < 0 || x >= sx || y >= sy || z >= sz) {
    return false;
  }
  const index = x + sx * (y + sy * z);
  return (grid.bits[index >> 3] & (1 << (index & 7))) !== 0;
}

/** The six neighbors of a cube that share a face with it. */
const FACES = [
  [1, 0, 0],
  [-1, 0, 0],
  [0, 1, 0],
  [0, -1, 0],
  [0, 0, 1],
  [0, 0, -1],
];

/**
 * The centers, in LDU in the part's coordinates, of the solid cubes that share a face with a cube
 * that is not solid: the cubes that can be seen from outside the grid's solid. At most `most` are
 * given; the count says how many there are.
 *
 * @param grid - The grid.
 * @param most - How many centers to give at most.
 * @returns The centers, three numbers a cube, and how many such cubes the grid holds.
 */
export function outerCubes(grid: Grid, most: number): { centers: Int32Array; count: number } {
  const [sx, sy, sz] = grid.size;
  const found: number[] = [];
  let count = 0;
  for (let z = 0; z < sz; z++) {
    for (let y = 0; y < sy; y++) {
      for (let x = 0; x < sx; x++) {
        if (!solid(grid, x, y, z) || FACES.every(([dx, dy, dz]) => solid(grid, x + dx, y + dy, z + dz))) {
          continue;
        }
        count++;
        if (count <= most) {
          found.push(grid.origin[0] + x, grid.origin[1] + y, grid.origin[2] + z);
        }
      }
    }
  }
  return { centers: Int32Array.from(found), count };
}

/**
 * A file the page holds, gzipped, in base64.
 *
 * @param text - The file, gzipped, in base64.
 * @returns The file's bytes.
 * @throws When the text is not base64 or what it holds is not gzip.
 */
export async function unpack(text: string): Promise<Uint8Array> {
  const binary = atob(text);
  const packed = new Uint8Array(binary.length);
  for (let at = 0; at < binary.length; at++) {
    packed[at] = binary.charCodeAt(at);
  }
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
