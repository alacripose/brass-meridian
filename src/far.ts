// The far field, taken from the family renderer in `shploingus-clean` at revision 88f33a3.
//
// Three things come from that tree, and nothing is invented here:
//   - the rung law: `docs/lod-ladder.md`. One doubling of the cell is one rung. A rung is full
//     where its cell is four pixels across, and it retires where its cell is one pixel across.
//   - the census and merge rule: `crates/voxel-client/src/far_terrain.rs`. A run of cells that
//     hold the same answer becomes one rectangle, so the far field is bands of cells, not one
//     quad per cell and not one quad for the world.
//   - the fragment treatment: `display-packages/horizon-lod/src/LOD-0001.wgsl`. The far colour
//     mixes 35 percent toward the rung colour, and the geometry lifts by the rung index.
//
// The Rust mesher cannot be lifted as it stands. It needs a voxel octree, a 32 cubed chunk, a
// WGSL pipeline and a WebGPU frame. This game runs three.js on WebGL, so the rules above are
// carried across and the mesh is built in the game's own units, one cell per chunk.

export const FAR_CELL_M = 8;
export const FULL_PX = 4;
export const RETIRE_PX = 1;
export const RUNG_MIX = 0.35;
export const RUNG_LIFT = 0.0009;
export const RUNG_MAX = 6;

export type FarChunk = {
  face: number;
  qx: number;
  qz: number;
  lod: number;
  height: number;
  active: boolean;
};

export type FarQuad = {
  x: number;
  z: number;
  w: number;
  d: number;
  rung: number;
  lod: number;
  h: number;
};

/** One doubling of the cell is one rung. A retired cell is -1 and is not drawn. */
export function rungFor(cellPx: number): number {
  if (!(cellPx >= RETIRE_PX)) return -1;
  const rung = Math.floor(Math.log2(cellPx));
  return Math.max(0, Math.min(RUNG_MAX, rung));
}

/** How full a rung is: one pixel is empty, four pixels is full. */
export function rungFill(cellPx: number): number {
  return Math.max(0, Math.min(1, (cellPx - RETIRE_PX) / (FULL_PX - RETIRE_PX)));
}

/** The colour a far face is drawn with: the base, mixed toward the rung colour and lifted. */
export function farColour(base: [number, number, number], rung: number): [number, number, number] {
  const mix = RUNG_MIX;
  const brass = [0.85, 0.66, 0.37];
  const lift = 1 + Math.max(0, rung) * RUNG_LIFT;
  return [
    Math.min(1, (base[0] + (brass[0] - base[0]) * mix) * lift),
    Math.min(1, (base[1] + (brass[1] - base[1]) * mix) * lift),
    Math.min(1, (base[2] + (brass[2] - base[2]) * mix) * lift),
  ].map((v) => Math.round(v * 1e6) / 1e6) as [number, number, number];
}

/** Two neighbouring cells merge only when they hold the same answer: same tier, close height. */
function sameAnswer(a: FarChunk, b: FarChunk): boolean {
  return a.lod === b.lod && Math.abs(a.height - b.height) < 0.75;
}

/**
 * Merge the active chunks of one face into rows of cells.
 *
 * A run of cells with the same answer becomes one rectangle. A change of tier or of height
 * starts a new rectangle, so the far field shows where the world changes rather than one slab.
 */
export function farRuns(chunks: FarChunk[], face: number): FarQuad[] {
  const rows = new Map<number, FarChunk[]>();
  for (const chunk of chunks) {
    if (chunk.face !== face || !chunk.active) continue;
    const row = rows.get(chunk.qz) ?? [];
    row.push(chunk);
    rows.set(chunk.qz, row);
  }
  const out: FarQuad[] = [];
  for (const [qz, list] of rows) {
    list.sort((a, b) => a.qx - b.qx);
    let start = 0;
    for (let i = 1; i <= list.length; i++) {
      const last = list[i - 1];
      const next = list[i];
      const breaks = !next || next.qx !== last.qx + 1 || !sameAnswer(last, next);
      if (!breaks) continue;
      const count = last.qx - list[start].qx + 1;
      out.push({
        x: (list[start].qx + count / 2) * FAR_CELL_M - 16,
        z: qz * FAR_CELL_M + FAR_CELL_M / 2 - 16,
        w: count * FAR_CELL_M,
        d: FAR_CELL_M,
        rung: rungFor(FULL_PX),
        lod: list[start].lod,
        h: list[start].height,
      });
      start = i;
    }
  }
  return out;
}

/** The number of far cells a run set draws. More than one means the world reads at distance. */
export function farCellCount(quads: FarQuad[]): number {
  return quads.reduce((sum, q) => sum + (q.w / FAR_CELL_M) * (q.d / FAR_CELL_M), 0);
}
