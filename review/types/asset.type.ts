/** A file the draft release must hold, with its SHA-256 when `SHA256SUMS` lists it. */
export type Asset = {
  name: string;
  sha256: string | null;
};
