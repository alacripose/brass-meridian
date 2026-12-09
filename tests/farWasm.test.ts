import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { QUAD_FLOATS, farCoreFromBytes, farCoreUrl } from "../src/farWasm";

// The far field is the family's mesher, so these tests read the module the build
// produced rather than a rule restated in TypeScript.
const bytes = readFileSync("public/far_core.wasm");

describe("far field module path", () => {
  it("carries the page base, so a sub-path deploy can fetch it", () => {
    // The live page is served under /brass-meridian/, not at the site root.
    expect(farCoreUrl("/brass-meridian/")).toBe("/brass-meridian/far_core.wasm");
    expect(farCoreUrl("/brass-meridian")).toBe("/brass-meridian/far_core.wasm");
    expect(farCoreUrl("/")).toBe("/far_core.wasm");
  });
});

describe("far field wasm boundary", () => {
  it("answers the family's ladder", async () => {
    const core = await farCoreFromBytes(bytes);
    expect(core.cellM(5)).toBe(8);
    expect(core.cellsPerChunk(5)).toBe(4);
    expect(core.cellsPerChunk(6)).toBe(2);
    expect(core.cellsPerChunk(7)).toBe(1);
  });

  it("meshes one chunk into seven-float quads", async () => {
    const core = await farCoreFromBytes(bytes);
    const { quads, count } = core.chunk(2468n, 0, 0, 0, 5);
    expect(count).toBeGreaterThan(0);
    expect(quads.length).toBe(count * QUAD_FLOATS);
    const faces = new Set<number>();
    for (let i = 0; i < count; i++) faces.add(quads[i * QUAD_FLOATS]);
    expect(faces.has(3)).toBe(true);
  });

  it("cuts a coarser rung into fewer, larger quads", async () => {
    const core = await farCoreFromBytes(bytes);
    const fine = core.chunk(2468n, 0, 0, 0, 5);
    const coarse = core.chunk(2468n, 0, 0, 0, 7);
    expect(coarse.count).toBeGreaterThan(0);
    expect(coarse.count).toBeLessThanOrEqual(fine.count);
  });
});
