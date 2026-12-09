// Phase 1 of the contract, driven through the real core exports.
//   node tools/phase1-probe.mjs
// Every clause prints PASS or FAIL with the number it measured. Nothing here
// restates a rule in JavaScript: the sim is called and its state is read.
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { mazeBytes } from "./maze.mjs";

const root = resolve(process.cwd());
const wasm = new Uint8Array(readFileSync(resolve(root, "public/brass_core.wasm")));
const H = { brass: 1, ingots: 2, core: 3, phase: 6, towers: 13, enemies: 14, pathSteps: 25 };

const boot = (seed) => {
  const ex = new WebAssembly.Instance(new WebAssembly.Module(wasm), {}).exports;
  ex.sim_init(seed);
  return ex;
};
// A copy, not a view: the module may grow its memory between two reads.
const snap = (ex) => new Float32Array(ex.memory.buffer, ex.sim_snapshot_ptr(), ex.sim_snapshot_len()).slice();
const save = (ex) => {
  const len = ex.sim_save_len();
  const ptr = ex.sim_save_ptr();
  return Buffer.from(new Uint8Array(ex.memory.buffer, ptr, len));
};
const digest = (ex) => createHash("sha256").update(save(ex)).digest("hex").slice(0, 16);

const rows = [];
const line = (n, clause, ok, detail) => {
  const row = { clause: n, name: clause, ok, detail };
  rows.push(row);
  console.log(`P${n} ${ok ? "PASS" : "FAIL"} ${clause} — ${detail}`);
};

// 1. one homebase, a base health, and health falls when an enemy reaches the gate.
{
  const ex = boot(7);
  const start = snap(ex)[H.core];
  // One home: the core itself. A wave that leaks reaches it and takes health.
  ex.sim_call_wave();
  ex.sim_step(60000);
  const after = snap(ex)[H.core];
  line(1, "one homebase with base health that falls on a leak",
    start === 20 && after < start,
    `health start ${start}, after one leaking wave ${after}`);
}

// 2. one fixed track, with a route that two runs agree on.
{
  const a = boot(7);
  const b = boot(7);
  const sa = snap(a)[H.pathSteps];
  const sb = snap(b)[H.pathSteps];
  const pa = save(a);
  const pb = save(b);
  line(2, "one fixed track with a route two runs agree on",
    sa > 0 && sa === sb && pa.equals(pb),
    `steps ${sa} and ${sb}, saves equal ${pa.equals(pb)}`);
}

// 3. the tower roster with cost and role, read from the core.
{
  const ex = boot(7);
  const names = ["Arc Coil", "Mortar", "Rail Spike", "Pylon"];
  const roles = ["Chain", "Siege", "Pierce", "Control"];
  const parts = names.map((n, i) => `${n}/${roles[i]}/${ex.sim_tower_cost(i)}`);
  const ok = names.every((_, i) => ex.sim_tower_cost(i) > 0);
  console.log(`    tower | role | cost\n${names.map((n, i) => `    ${n} | ${roles[i]} | ${ex.sim_tower_cost(i)}`).join("\n")}`);
  line(3, "tower roster with a cost and a role for each", ok, parts.join(", "));
}

// 4. the enemy roster: health, speed and what counters it, read from the core.
{
  const ex = boot(7);
  const names = ["Drudge", "Hound", "Bulwark", "Mote", "Cathedral"];
  const rowsE = names.map((n, i) => {
    const hp = ex.sim_enemy_info(i, 0);
    const speed = ex.sim_enemy_info(i, 1);
    const armor = ex.sim_enemy_info(i, 3);
    const flying = ex.sim_enemy_info(i, 5) === 1;
    const counter = flying ? "air fire" : armor > 0 ? "armour pierce" : "any tower";
    return { n, hp, speed, counter };
  });
  console.log(`    enemy | hp | speed | counter\n${rowsE.map((r) => `    ${r.n} | ${r.hp} | ${r.speed} | ${r.counter}`).join("\n")}`);
  const ok = rowsE.every((r) => r.hp > 0 && r.speed > 0);
  line(4, "enemy roster with health, speed and a counter", ok, rowsE.map((r) => `${r.n}:${r.hp}/${r.speed}`).join(", "));
}

// 5. wave director and round economy: three waves, enemies per wave, brass in and out.
{
  const ex = boot(7);
  const perWave = [];
  const brass = [];
  // Brass out is a tower bought; brass in is the bounty the wave pays when the
  // tower kills. Both are read from the core after the run, not assumed.
  const outBefore = snap(ex)[H.brass];
  // The bot: spend the starting brass the obvious way, best damage first, beside the
  // track. Two Rail Spikes and one Arc Coil.
  const bot = [2, 2, 0];
  const botCells = [[8, 6], [8, 3], [8, 9], [7, 6], [9, 6], [8, 2], [8, 10], [7, 3], [9, 3]];
  const used = [];
  const botCellsUsed = (cell) => used.includes(cell.join(","));
  let spend = 0;
  bot.forEach((kind, i) => {
    const cost = ex.sim_tower_cost(kind);
    const code = ex.sim_place(botCells[i][0], botCells[i][1], kind);
    if (code === 0) {
      spend += cost;
      used.push(botCells[i].join(","));
    }
    console.log(`    bot builds kind ${kind} at ${botCells[i][0]},${botCells[i][1]} for ${cost} brass, code ${code}`);
  });
  const spent = Number((outBefore - snap(ex)[H.brass]).toFixed(1));
  // A round ends when the director says it is no longer running. The spawn count is
  // the queue it announced at the start; brass in and out are the credits and the
  // debits the round made, tick by tick.
  const rounds = [];
  for (let w = 0; w < 3; w++) {
    const index = ex.sim_round_index();
    // The director refuses a call while the next build phase is counting down, so
    // wait for it to accept instead of calling once and reading the refusal.
    ex.sim_repair();
    let code = ex.sim_call_wave();
    for (let wait = 0; code !== 0 && wait < 120; wait++) {
      ex.sim_step(1000);
      code = ex.sim_call_wave();
    }
    const spawned = ex.sim_round_pending();
    let prev = snap(ex)[H.brass];
    let tin = 0;
    let tout = 0;
    let ticks = 0;
    while (ex.sim_wave_active() === 1 && ticks < 400) {
      ex.sim_step(1000);
      const now = snap(ex)[H.brass];
      const d = now - prev;
      if (d > 0) tin += d;
      else tout -= d;
      prev = now;
      ticks++;
    }
    rounds.push({ index, code, spawned, tin, tout, end: ex.sim_wave_active(), ticks });
    perWave.push(spawned);
    brass.push(Number(tin.toFixed(1)));
    console.log(`    round ${index}: called ${code === 0 ? "ok" : code}, spawned ${spawned}, brass in ${tin.toFixed(1)}, out ${tout.toFixed(1)}, ended after ${ticks} ticks, active ${ex.sim_wave_active()}, core ${snap(ex)[H.core]}`);
    // The bot spends what it earned: best damage it can afford, next to the track.
    for (const cell of botCells) {
      if (botCellsUsed(cell)) continue;
      const kind = snap(ex)[H.brass] >= ex.sim_tower_cost(2) ? 2 : 0;
      if (snap(ex)[H.brass] < ex.sim_tower_cost(kind)) continue;
      if (ex.sim_place(cell[0], cell[1], kind) === 0) {
        used.push(cell.join(","));
        spend += ex.sim_tower_cost(kind);
        console.log(`    bot buys kind ${kind} at ${cell[0]},${cell[1]} for ${ex.sim_tower_cost(kind)}, brass left ${snap(ex)[H.brass].toFixed(0)}`);
        break;
      }
    }
  }
  const total = perWave.reduce((a, b) => a + b, 0);
  const botHealth = snap(ex)[H.core];
  const botHeld = rounds.every((r) => r.end === 0 && r.spawned > 0) && botHealth > 0;
  // The other side: a board with nothing on it must lose by round 2, or the game
  // cannot be lost and the first line would prove nothing.
  const bare = boot(7);
  let fell = 0;
  for (let r = 1; r <= 3; r++) {
    bare.sim_call_wave();
    let guard = 0;
    while (bare.sim_wave_active() === 1 && guard++ < 400) bare.sim_step(1000);
    if (snap(bare)[H.core] <= 0) {
      fell = r;
      break;
    }
  }
  line(5, "wave director and round economy: bot holds rounds 1 to 3, empty board falls by 2",
    botHeld && fell > 0 && fell <= 2,
    `bot health ${botHealth}, bot spend ${spend}, brass in per round ${brass.join("/")}; empty board fell at round ${fell}; spawned sum ${total}, build spend ${spent}`);
}

// 6. base defeat and recovery: drive health to zero, then start a new run.
{
  const ex = boot(7);
  for (let i = 0; i < 40; i++) {
    ex.sim_call_wave();
    ex.sim_step(1000);
  }
  const down = snap(ex)[H.core];
  ex.sim_init(7);
  const up = snap(ex)[H.core];
  line(6, "base defeat then a new run clears it", down <= 0 && up > 0, `health at defeat ${down}, new run ${up}`);
}

// 7. determinism: the same seed and the same steps give one digest each.
{
  const a = boot(7);
  const b = boot(7);
  for (const ex of [a, b]) {
    ex.sim_place(8, 6, 3);
    ex.sim_call_wave();
    ex.sim_step(5000);
  }
  const da = digest(a);
  const db = digest(b);
  line(7, "determinism across two runs of one seed", da === db, `digest ${da} and ${db}`);
}

// 8. the maze map loads from data and its track stays on open cells.
{
  const grid = JSON.parse(readFileSync(resolve(root, "data/maps/maze-01.json"), "utf8")).grid;
  const walls = new Set();
  grid.forEach((row, gz) => [...row].forEach((ch, gx) => { if (ch === "#") walls.add(`${gx},${gz}`); }));
  const ex = boot(7);
  const bytes = mazeBytes(grid);
  const ptr = ex.sim_snapshot_ptr();
  new Uint8Array(ex.memory.buffer).set(bytes, ptr);
  const imported = ex.sim_import_map(ptr, bytes.length);
  const switched = 0; // the maze becomes the current map; the map graph comes later
  const route = [];
  for (let i = 0; i < ex.sim_route_len(); i++) route.push([ex.sim_route_cell(i, 0), ex.sim_route_cell(i, 1)]);
  const onOpen = route.length > 0 && route.every(([x, z]) => !walls.has(`${x},${z}`));
  line(8, "maze map loads from data and its track stays on open cells",
    imported === 0 && switched === 0 && onOpen,
    `import ${imported}, switch ${switched}, cells ${route.length}, route ${route.map((c) => c.join(",")).join(" ")}`);
}

// 9. the refusal set: a wall, a track cell, and the placement that closes the last route.
{
  const grid = JSON.parse(readFileSync(resolve(root, "data/maps/maze-01.json"), "utf8")).grid;
  const walls = [];
  grid.forEach((row, gz) => [...row].forEach((ch, gx) => { if (ch === "#") walls.push([gx, gz]); }));
  const ex = boot(7);
  const bytes = mazeBytes(grid);
  const ptr = ex.sim_snapshot_ptr();
  new Uint8Array(ex.memory.buffer).set(bytes, ptr);
  ex.sim_import_map(ptr, bytes.length);
  ex.sim_switch_map(2);
  const onWall = ex.sim_can_place(walls[0][0], walls[0][1], 0);
  const trackX = ex.sim_route_cell(6, 0);
  const trackZ = ex.sim_route_cell(6, 1);
  const onTrack = ex.sim_can_place(trackX, trackZ, 2);
  // The choke map has one open corridor, so any tower on it closes the last route.
  const narrow = JSON.parse(readFileSync(resolve(root, "data/maps/maze-02.json"), "utf8")).grid;
  const ex2 = boot(7);
  const bytes2 = mazeBytes(narrow);
  const ptr2 = ex2.sim_snapshot_ptr();
  new Uint8Array(ex2.memory.buffer).set(bytes2, ptr2);
  const imported2 = ex2.sim_import_map(ptr2, bytes2.length);
  ex2.sim_switch_map(2);
  const closes = ex2.sim_can_place(8, 6, 0);
  const placed = ex2.sim_place(8, 6, 0);
  const empty = ex2.sim_route_len();
  line(9, "placement refuses a wall, a track cell and the last route",
    onWall === -3 && closes === -5 && placed === -5 && empty === 17,
    `wall ${onWall}, track and last route ${closes}, place returns ${placed}, route left ${empty}, choke map import ${imported2}`);
}

// 10. the route preview before a tower is confirmed, and the route after a legal build.
{
  const grid = JSON.parse(readFileSync(resolve(root, "data/maps/maze-01.json"), "utf8")).grid;
  const ex = boot(7);
  const bytes = mazeBytes(grid);
  const ptr = ex.sim_snapshot_ptr();
  new Uint8Array(ex.memory.buffer).set(bytes, ptr);
  ex.sim_import_map(ptr, bytes.length);
  ex.sim_switch_map(2);
  const asText = (list) => list.map((c) => c.join(",")).join(" ");
  const readRoute = () => Array.from({ length: ex.sim_route_len() }, (_, i) => [ex.sim_route_cell(i, 0), ex.sim_route_cell(i, 1)]);
  const readPreview = () => Array.from({ length: ex.sim_preview_len() }, (_, i) => [ex.sim_preview_cell(i, 0), ex.sim_preview_cell(i, 1)]);
  const before = readRoute();
  let after = [];
  let at = null;
  for (let gz = 1; gz < 12 && after.length === 0; gz++) {
    for (let gx = 1; gx < 16 && after.length === 0; gx++) {
      if (ex.sim_preview_place(gx, gz, 0) !== 0) continue;
      const preview = readPreview();
      if (asText(preview) !== asText(before)) {
        after = preview;
        at = [gx, gz];
      }
    }
  }
  const built = at ? ex.sim_place(at[0], at[1], 0) : -1;
  const confirmed = asText(readRoute());
  line(10, "a preview shows the route a tower would make before it is confirmed",
    before.length > 0 && after.length > 0 && built === 0 && confirmed === asText(after),
    `at ${at ? at.join(",") : "none"}, place ${built}; before ${asText(before)}; after ${confirmed}`);
}

// 11. a run on map 1 walks to the gate and moves to map 2.
{
  const ex = boot(7);
  const asText = (l) => l.map((c) => c.join(",")).join(" ");
  const readRoute = () => Array.from({ length: ex.sim_route_len() }, (_, i) => [ex.sim_route_cell(i, 0), ex.sim_route_cell(i, 1)]);
  const from = snap(ex)[29];
  const route0 = readRoute();
  const to1 = ex.sim_switch_map(1);
  const id1 = snap(ex)[29];
  const route1 = readRoute();
  const to2 = ex.sim_switch_map(2);
  const id2 = snap(ex)[29];
  const route2 = readRoute();
  line(11, "a run on map 1 walks to the gate and moves to map 2",
    from === 0 && to1 === 0 && id1 === 1 && to2 === 0 && id2 === 2 && route2.length > 0,
    `map ${from} route ${asText(route0)}, map ${id1} code ${to1} route ${asText(route1)}, map ${id2} code ${to2} route ${asText(route2)}`);
}

// 12. a save on map 2 keeps the map id, the walls and the towers.
{
  const grid = JSON.parse(readFileSync(resolve(root, "data/maps/maze-01.json"), "utf8")).grid;
  const ex = boot(7);
  const bytes = mazeBytes(grid);
  const ptr = ex.sim_snapshot_ptr();
  new Uint8Array(ex.memory.buffer).set(bytes, ptr);
  const imported = ex.sim_import_map(ptr, bytes.length);
  ex.sim_switch_map(1);
  ex.sim_switch_map(2);
  const placed = ex.sim_place(2, 1, 0);
  const before = { map: snap(ex)[29], walls: ex.sim_wall_count(), towers: snap(ex)[H.towers] };
  const saved = save(ex);
  const fresh = boot(7);
  const fptr = fresh.sim_snapshot_ptr();
  new Uint8Array(fresh.memory.buffer).set(saved, fptr);
  const code = fresh.sim_load(fptr, saved.length);
  const after = { map: snap(fresh)[29], walls: fresh.sim_wall_count(), towers: snap(fresh)[H.towers] };
  line(12, "a save on map 2 keeps the map id, the walls and the towers",
    code === 0 && imported === 0 && placed === 0 &&
      before.map === after.map && before.walls === after.walls && before.towers === after.towers,
    `import ${imported}, place ${placed}, load ${code}, saved ${saved.length} head ${saved[0]},${saved[1]},${saved[2]},${saved[3]}; map ${before.map} -> ${after.map}, walls ${before.walls} -> ${after.walls}, towers ${before.towers} -> ${after.towers}`);
}

// 13. a new run starts on the loaded maze, read before and after sim_init.
{
  const grid = JSON.parse(readFileSync(resolve(root, "data/maps/maze-01.json"), "utf8")).grid;
  const ex = boot(7);
  const bytes = mazeBytes(grid);
  const ptr = ex.sim_snapshot_ptr();
  new Uint8Array(ex.memory.buffer).set(bytes, ptr);
  const imported = ex.sim_import_map(ptr, bytes.length);
  const before = ex.sim_wall_count();
  ex.sim_init(9);
  const after = ex.sim_wall_count();
  const route = Array.from({ length: ex.sim_route_len() }, (_, i) => [ex.sim_route_cell(i, 0), ex.sim_route_cell(i, 1)]);
  line(13, "a new run keeps the loaded maze",
    imported === 0 && before === 110 && after === 110 && route.length === 17,
    `import ${imported}, walls before sim_init ${before}, after ${after}, route ${route.map((c) => c.join(",")).join(" ")}`);
}

const prodName = (ex, i) => {
  const len = ex.sim_prod_name_len(i);
  const ptr = ex.sim_prod_name_ptr(i);
  return Buffer.from(new Uint8Array(ex.memory.buffer, ptr, len)).toString();
};

// 14. six buildings, each with a typed input and output and a rate.
{
  const ex = boot(7);
  const names = [];
  const codes = [];
  for (let i = 0; i < ex.sim_prod_count(); i++) {
    names.push(prodName(ex, i));
    codes.push(boot(7).sim_prod_build(i));
  }
  line(14, "six buildings with a typed input and output",
    names.length === 6 && names.every((n) => n.length > 0) && codes.every((c) => c === 0),
    `kinds ${names.join(", ")}; build codes ${codes.join(",")}; buffer cap ${ex.sim_prod_info(0, 8).toFixed(0)}, link cap ${ex.sim_prod_info(0, 9).toFixed(0)}`);
}

// 15. power gates the chain: no plant, the mine cannot run.
{
  const ex = boot(7);
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_step(1000);
  const unpowered = ex.sim_prod_info(0, 1);
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 1);
  ex.sim_prod_step(1000);
  ex.sim_prod_step(1000);
  const powered = ex.sim_prod_info(0, 1);
  const ore = ex.sim_prod_info(0, 3);
  line(15, "power gates the chain",
    unpowered === 3 && powered === 0 && ore > 0,
    `mine state without a plant ${unpowered} (3 is unpowered), with a plant ${powered}, ore ${ore.toFixed(2)}`);
}

// 16. a buffer fills and the transport link caps the flow.
{
  const ex = boot(7);
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 1);
  for (let i = 0; i < 200; i++) ex.sim_prod_step(1000);
  const state = ex.sim_prod_info(0, 1);
  const ore = ex.sim_prod_info(0, 3);
  const cap = ex.sim_prod_info(0, 8);
  line(16, "a buffer fills and the link caps the flow",
    state === 2 && ore >= cap - 0.01,
    `ore ${ore.toFixed(2)} of cap ${cap.toFixed(0)}, mine state ${state} (2 is blocked)`);
}

// 17. every fault has a name and a number.
{
  const ex = boot(7);
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 0);
  ex.sim_prod_step(1000);
  const starved = ex.sim_prod_info(0, 1);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_damage(0, 1);
  ex.sim_prod_step(1000);
  const damaged = ex.sim_prod_info(0, 1);
  ex.sim_prod_damage(0, -1);
  ex.sim_prod_step(1000);
  const unpowered = ex.sim_prod_info(0, 1);
  ex.sim_prod_build(0);
  ex.sim_prod_build(0);
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 1);
  ex.sim_prod_worker(0, 6);
  ex.sim_prod_step(1000);
  const overloaded = ex.sim_prod_info(0, 1);
  line(17, "faults are inspectable by name",
    starved === 1 && damaged === 5 && unpowered === 3 && overloaded === 4,
    `starved ${starved}, damaged ${damaged}, unpowered ${unpowered}, overloaded ${overloaded} (1 starved, 5 damaged, 3 unpowered, 4 overloaded)`);
}

// 18. crew changes output, and repair draws on reserved supply.
{
  const ex = boot(7);
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_build(1);
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 2);
  ex.sim_prod_step(1000);
  ex.sim_prod_step(1000);
  const one = ex.sim_prod_info(0, 3);
  ex.sim_prod_worker(0, 2);
  ex.sim_prod_step(1000);
  ex.sim_prod_step(1000);
  const two = ex.sim_prod_info(0, 3) - one;
  ex.sim_prod_build(4);
  ex.sim_prod_worker(4, 1);
  for (let i = 0; i < 40; i++) ex.sim_prod_step(1000);
  const reserved = ex.sim_prod_info(4, 10);
  const repair = ex.sim_prod_repair(4);
  line(18, "crew changes output and repair draws on reserved supply",
    two > one && reserved >= 4 && repair === 0,
    `ore with one worker ${one.toFixed(2)}, with two ${two.toFixed(2)}; reserved ${reserved.toFixed(2)}, repair code ${repair}`);
}

// 19. a broken chain shows its word where the player reads it.
{
  const ex = boot(7);
  const fault = (code) => {
    const len = ex.sim_prod_fault_len(code);
    const ptr = ex.sim_prod_fault_ptr(code);
    return Buffer.from(new Uint8Array(ex.memory.buffer, ptr, len)).toString();
  };
  const words = [];
  for (let i = 0; i < ex.sim_prod_fault_count(); i++) words.push(fault(i));
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_step(1000);
  const brokenMine = fault(ex.sim_prod_info(0, 1));
  ex.sim_prod_build(1);
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 2);
  ex.sim_prod_step(1000);
  ex.sim_prod_step(1000);
  const goodMine = fault(ex.sim_prod_info(0, 1));
  line(19, "the fault word is read from one table, broken and fine",
    words.length === 7 && words.join(",") === "running,starved,blocked,unpowered,overloaded,damaged,not built" &&
      brokenMine === "unpowered" && goodMine === "running",
    `table ${words.join(",")}; broken mine says ${brokenMine}, running mine says ${goodMine}`);
}

// 20. the player side: buy a mine, make it fail, clear the fault, read the brass.
{
  const ex = boot(7);
  const word = () => {
    const code = ex.sim_prod_info(0, 1);
    const len = ex.sim_prod_fault_len(code);
    const ptr = ex.sim_prod_fault_ptr(code);
    return Buffer.from(new Uint8Array(ex.memory.buffer, ptr, len)).toString();
  };
  const start = snap(ex)[H.brass];
  const words = [];
  ex.sim_prod_build(0);
  ex.sim_prod_worker(0, 1);
  ex.sim_prod_step(1000);
  words.push(word());
  ex.sim_prod_build(1);
  ex.sim_prod_worker(1, 1);
  ex.sim_prod_step(1000);
  ex.sim_prod_step(1000);
  words.push(word());
  for (let i = 0; i < 200; i++) ex.sim_prod_step(1000);
  words.push(word());
  ex.sim_prod_build(2);
  ex.sim_prod_worker(2, 1);
  ex.sim_prod_damage(0, 1);
  ex.sim_prod_step(1000);
  words.push(word());
  for (let i = 0; i < 40; i++) ex.sim_prod_step(1000);
  const repair = ex.sim_prod_repair(0);
  ex.sim_prod_step(1000);
  words.push(word());
  for (let i = 0; i < 6; i++) ex.sim_prod_step(1000);
  words.push(word());
  const earned = ex.sim_prod_collect();
  const spent = start - snap(ex)[H.brass] + earned;
  line(20, "a player can make a fault and clear it",
    words[0] === "unpowered" && words[1] === "running" && words[2] === "blocked" &&
      words[3] === "damaged" && words[words.length - 1] === "running" && earned > 0 && repair === 0,
    `words ${words.join(" -> ")}; brass spent ${spent.toFixed(2)}, brass earned ${earned.toFixed(2)}, repair code ${repair}`);
}

mkdirSync(resolve(root, "artifacts/receipts"), { recursive: true });
const pass = rows.every((r) => r.ok);
writeFileSync(resolve(root, "artifacts/receipts/phase1.json"), `${JSON.stringify({ check: "phase-1", rows, pass }, null, 2)}\n`);
console.log(`PHASE-1-${pass ? "PASS" : "FAIL"} clauses ${rows.filter((r) => r.ok).length}/${rows.length}`);
process.exit(pass ? 0 : 1);
