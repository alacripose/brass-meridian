import { describe, expect, it } from "vitest";
import { FAR_CELL_M, farCellCount, farColour, farRuns, rungFor } from "../src/far";

describe("far field", () => {
  it("retires a cell under one pixel and doubles the cell per rung", () => {
    expect(rungFor(0.9)).toBe(-1);
    expect(rungFor(1)).toBe(0);
    expect(rungFor(2)).toBe(1);
    expect(rungFor(4)).toBe(2);
    expect(rungFor(9)).toBe(3);
  });

  it("merges a run of chunks into one rectangle", () => {
    const chunks = [0, 1, 2, 3].map((qx) => ({ face: 0, qx, qz: 0, lod: 0, height: 2, active: true }));
    const quads = farRuns(chunks, 0);
    expect(quads.length).toBe(1);
    expect(quads[0].w).toBe(4 * FAR_CELL_M);
    expect(farCellCount(quads)).toBe(4);
  });

  it("splits a gap and skips another face", () => {
    const chunks = [
      { face: 0, qx: 0, qz: 0, lod: 0, height: 2, active: true },
      { face: 0, qx: 2, qz: 0, lod: 0, height: 2, active: true },
      { face: 1, qx: 1, qz: 0, lod: 0, height: 2, active: true },
      { face: 0, qx: 3, qz: 0, lod: 0, height: 2, active: false },
    ];
    const quads = farRuns(chunks, 0);
    expect(quads.length).toBe(2);
    expect(farCellCount(quads)).toBe(2);
  });

  it("draws a whole four by four face as four rows, not one tile", () => {
    const chunks = [];
    for (let qz = 0; qz < 4; qz++) {
      for (let qx = 0; qx < 4; qx++) chunks.push({ face: 0, qx, qz, lod: 1, height: qx * 3, active: true });
    }
    const quads = farRuns(chunks, 0);
    expect(quads.length).toBe(16);
    expect(farCellCount(quads)).toBe(16);
  });

  it("lifts the far colour by the rung", () => {
    const a = farColour([0.3, 0.8, 0.7], 0);
    const b = farColour([0.3, 0.8, 0.7], 6);
    expect(b[2]).toBeGreaterThan(a[2]);
  });
});
