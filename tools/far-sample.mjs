import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Which columns of the family world have relief. The far field is drawn from
// `far_terrain::coarse_mesh`, so this asks that same module for the roof heights
// a column would show. Used to place the rings against ground that is not sea.

const bytes = readFileSync(resolve("public/far_core.wasm"));
const { instance } = await WebAssembly.instantiate(bytes, {});
const ex = instance.exports;

const SEED = 2468n;
const STEP = 0.25; // one subvoxel, the mesh's own unit

function relief(cx, cz, tier = 5) {
  const count = ex.far_chunk(SEED, cx, 0, cz, tier);
  if (count === 0) return null;
  const len = ex.far_buffer_len();
  const quads = new Float32Array(ex.memory.buffer, ex.far_buffer_ptr(), len).slice();
  let lo = Infinity;
  let hi = -Infinity;
  for (let i = 0; i < count; i++) {
    const o = i * 7;
    if (quads[o] !== 3) continue;
    const y = quads[o + 1] * STEP;
    lo = Math.min(lo, y);
    hi = Math.max(hi, y);
  }
  return hi > lo ? { lo, hi, span: hi - lo } : { lo, hi, span: 0 };
}

const rows = [];
for (let cz = -8; cz <= 8; cz += 2) {
  const line = [];
  for (let cx = -8; cx <= 8; cx += 2) {
    const r = relief(cx, cz);
    line.push(r ? r.span.toFixed(1).padStart(5) : "  -  ");
    rows.push({ cx, cz, ...r });
  }
  console.log(String(cz).padStart(4), line.join(" "));
}
rows.sort((a, b) => (b.span ?? 0) - (a.span ?? 0));
console.log("best", rows.slice(0, 6).map((r) => `${r.cx},${r.cz}=${r.span?.toFixed(1)}`).join(" "));
