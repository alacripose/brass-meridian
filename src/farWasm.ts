// The far field is the family's mesher, compiled to WebAssembly.
//
// This file is a caller and nothing else. The census, the tier ladder and the
// coarse mesh live in `shploingus-clean` at `52ed003`, which includes
// `crates/voxel-client/src/far_terrain.rs` and `crates/voxel-client/src/lod.rs`
// (both unchanged from `88f33a3`) by path. `tools/build-far-wasm.mjs` builds
// `crates/voxel-far-wasm` and refuses to build when those files move.
//
// One quad is seven floats: face, slice, u, v, extent u, extent v, material.
// Units are the family's: subvoxels of 0.25 m, so a tier 5 cell is 32 subvoxels.

export const QUAD_FLOATS = 7;
export const SUBVOXEL_M = 0.25;

export type FarChunkMesh = {
  /** Quads, seven floats each, in `far_terrain::coarse_mesh` order. */
  quads: Float32Array;
  /** The quad count the call returned. */
  count: number;
};

export type FarCore = {
  cellM(tier: number): number;
  cellsPerChunk(tier: number): number;
  chunk(seed: bigint, cx: number, cy: number, cz: number, tier: number): FarChunkMesh;
};

type Exports = {
  memory: WebAssembly.Memory;
  far_cell_m(tier: number): number;
  far_cells_per_chunk(tier: number): number;
  far_chunk(seed: bigint, cx: number, cy: number, cz: number, tier: number): number;
  far_buffer_ptr(): number;
  far_buffer_len(): number;
  far_refusal(): number;
};

function wrap(exports: Exports): FarCore {
  return {
    cellM: (tier) => exports.far_cell_m(tier),
    cellsPerChunk: (tier) => exports.far_cells_per_chunk(tier),
    chunk: (seed, cx, cy, cz, tier) => {
      const count = exports.far_chunk(seed, cx, cy, cz, tier);
      const len = exports.far_buffer_len();
      const ptr = exports.far_buffer_ptr();
      // The buffer lives in the module's own memory, so it is copied out here.
      const quads = new Float32Array(count * QUAD_FLOATS);
      quads.set(new Float32Array(exports.memory.buffer, ptr, Math.min(len, quads.length)));
      return { quads, count };
    },
  };
}

let cache: Promise<FarCore> | null = null;

/** Where the deployed page serves the module: the page is not always at the site root. */
export function farCoreUrl(base: string = import.meta.env.BASE_URL ?? "/"): string {
  return `${base.endsWith("/") ? base : `${base}/`}far_core.wasm`;
}

/** Load the far-field module once. */
export function loadFarCore(url = farCoreUrl()): Promise<FarCore> {
  if (cache) return cache;
  cache = (async () => {
    const res = await fetch(url);
    if (!res.ok) throw new Error(`far core ${res.status}`);
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    return wrap(instance.exports as unknown as Exports);
  })();
  return cache;
}

/** A module from bytes, for a test that has no server. */
export async function farCoreFromBytes(bytes: BufferSource): Promise<FarCore> {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return wrap(instance.exports as unknown as Exports);
}
