import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Every roof cell of one chunk, at its own height, straight from the mesher.
// This is how the pale quad was found: one cell of 30 m in chunk (-1, 1) at tier 5.

const { instance } = await WebAssembly.instantiate(readFileSync(resolve("public/far_core.wasm")), {});
const ex = instance.exports;
const SEED = 2468n;
const STEP = 0.25;
const ORIGIN = { cx: 6, cz: 2 };

function cells(cx, cz, tier) {
  const n = ex.far_chunk(SEED, cx, 0, cz, tier);
  if (n === 0) return [];
  const q = new Float32Array(ex.memory.buffer, ex.far_buffer_ptr(), ex.far_buffer_len()).slice();
  const out = [];
  for (let i = 0; i < n; i++) {
    const o = i * 7;
    if (q[o] !== 3) continue;
    out.push({ h: +(q[o + 1] * STEP).toFixed(2), u: +(q[o + 2] * STEP).toFixed(1), v: +(q[o + 3] * STEP).toFixed(1), w: +(q[o + 4] * STEP).toFixed(1) });
  }
  return out;
}

const args = process.argv.slice(2).map(Number);
const [dx, dz, tier] = args.length === 3 ? args : [0, 1, 5];
const list = cells(ORIGIN.cx + dx, ORIGIN.cz + dz, tier);
const hs = list.map((c) => c.h).sort((a, b) => a - b);
console.log(
  `chunk ${dx},${dz} tier ${tier}: cells ${list.length}, height ${hs[0]}..${hs[hs.length - 1]} m, distinct ${new Set(hs).size}`,
);
for (const c of list.slice(0, 40)) {
  console.log(`  h ${c.h} m  u ${c.u} v ${c.v} w ${c.w}`);
}

// The step a reader can see is the height difference between two cells that touch.
// This prints that difference, so a claim about a wall carries a number.
const at = new Map(list.map((c) => [`${c.u},${c.v}`, c.h]));
const cell = list[0] ? list[0].w : 0;
const steps = [];
for (const c of list) {
  for (const [du, dv] of [[cell, 0], [0, cell]]) {
    const other = at.get(`${+(c.u + du).toFixed(1)},${+(c.v + dv).toFixed(1)}`);
    if (other !== undefined) steps.push(Math.abs(other - c.h));
  }
}
steps.sort((a, b) => a - b);
const median = steps.length ? steps[Math.floor(steps.length / 2)] : 0;
const share = steps.length ? steps.filter((s) => s >= 1).length / steps.length : 0;
console.log(`neighbour steps: pairs ${steps.length}, median ${median.toFixed(2)} m, share >= 1 m ${(share * 100).toFixed(0)}%`);
