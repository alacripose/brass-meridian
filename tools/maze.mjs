// The map loader. A map is data: one grid of characters, read into the core map
// format. A second map is a new file here, not a code change.
//   node tools/maze.mjs data/maps/maze-01.json
// The file system is used only by the command line; the page imports mazeBytes.

/** BMMP: magic, version 1, kind 1, wall count, then one byte pair per wall cell. */
export function mazeBytes(rows) {
  const cells = [];
  rows.forEach((row, gz) => {
    [...row].forEach((ch, gx) => {
      if (ch === "#") cells.push([gx, gz]);
    });
  });
  const bytes = new Uint8Array(7 + cells.length * 2);
  bytes.set([0x42, 0x4d, 0x4d, 0x50, 1, 1, cells.length]);
  cells.forEach(([gx, gz], i) => {
    bytes[7 + i * 2] = gx;
    bytes[8 + i * 2] = gz;
  });
  return bytes;
}

export function loadMaze(json) {
  return mazeBytes(json.grid);
}

if (typeof process !== "undefined" && process.argv[1] && process.argv[1].endsWith("maze.mjs")) {
  const { readFileSync } = await import("node:fs");
  const path = process.argv[2] ?? "data/maps/maze-01.json";
  const bytes = loadMaze(JSON.parse(readFileSync(path, "utf8")));
  console.log(`MAZE bytes=${bytes.length} walls=${bytes[6]}`);
}
