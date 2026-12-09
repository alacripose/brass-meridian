import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// The height spread inside one far ring, from the same quads the mesher returns.
// If the spread is small, the world at that column is flat and any visible step is
// an exaggeration that has to be declared, not a property of the world.

const bytes = readFileSync(resolve("public/far_core.wasm"));
const { instance } = await WebAssembly.instantiate(bytes, {});
const ex = instance.exports;

const SEED = 2468n;
const STEP = 0.25;
const ORIGIN = { cx: 6, cz: 2 };

function surfaces(cx, cz, tier) {
  const count = ex.far_chunk(SEED, cx, 0, cz, tier);
  if (count === 0) return [];
  const len = ex.far_buffer_len();
  const quads = new Float32Array(ex.memory.buffer, ex.far_buffer_ptr(), len).slice();
  const heights = [];
  for (let i = 0; i < count; i++) {
    const o = i * 7;
    if (quads[o] !== 3) continue;
    heights.push(Math.round(quads[o + 1] * STEP * 10) / 10);
  }
  return heights;
}

function ring(tier, from, to) {
  const heights = [];
  let cells = 0;
  for (let dz = -to; dz <= to; dz++) {
    for (let dx = -to; dx <= to; dx++) {
      if (Math.max(Math.abs(dx), Math.abs(dz)) < from) continue;
      if (dx >= -1 && dx <= 0 && dz >= -1 && dz <= 0) continue;
      const h = surfaces(ORIGIN.cx + dx, ORIGIN.cz + dz, tier);
      heights.push(...h);
      cells += h.length;
    }
  }
  heights.sort((a, b) => a - b);
  const distinct = [...new Set(heights)].sort((a, b) => a - b);
  const min = distinct[0] ?? 0;
  const max = distinct[distinct.length - 1] ?? 0;
  return { tier, from, to, cells, distinct: distinct.length, min, max, spread: max - min, list: distinct };
}

for (const r of [ring(6, 3, 4), ring(7, 5, 6)]) {
  console.log(
    `tier ${r.tier} ring ${r.from}..${r.to}: cells ${r.cells}, distinct heights ${r.distinct}, min ${r.min} m, max ${r.max} m, spread ${r.spread.toFixed(1)} m`,
  );
  console.log(`  heights: ${r.list.slice(0, 12).join(", ")}${r.list.length > 12 ? " ..." : ""}`);
}
