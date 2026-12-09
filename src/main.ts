import "./styles.css";
import { GameAudio } from "./audio";
import { COPY, DISTRICTS, TOWERS } from "./copy";
import { clearMapMeta, parseMap, saveMapMeta } from "./map";
import { hasSave, clearSave, loadGame, saveGame, secondsSinceSave } from "./save";
import { PLACE, Sim, type Snapshot } from "./sim";
import { Hud, type HudModel } from "./ui";
import { Battlefield, type Cell } from "./view";

const canvas = document.getElementById("scene") as HTMLCanvasElement;
const hudRoot = document.getElementById("hud") as HTMLElement;
const boot = document.getElementById("boot");

const state = {
  started: false,
  paused: false,
  speed: 1,
  selected: -1,
  buildKind: null as number | null,
  hover: null as Cell | null,
  hoverOk: true,
  lastSave: 0,
};

let sim: Sim;
let world: Battlefield;
let hud: Hud;
const audio = new GameAudio();

function newSeed(): bigint {
  const values = new Uint32Array(2);
  crypto.getRandomValues(values);
  const value = (BigInt(values[1]) << 32n) | BigInt(values[0]);
  return value || 1n;
}

const model: HudModel = {
  towerCost: (kind) => sim.towerCost(kind),
  towerField: (index, field) => sim.towerInfo(index, field),
  sellValue: (index) => sim.sellValue(index),
  cityCost: (kind, level, ingots) => sim.cityCost(kind, level, ingots),
  previewCount: (kind) => sim.previewCount(kind),
  repairCost: () => sim.repairCost(),
  expedition: (field) => sim.expedition(field),
  expeditionContract: (contract, field) => sim.expeditionContract(contract, field),
  custom: (field) => sim.custom(field),
  clock: () => sim.clock(),
};

function cancelBuild() {
  state.buildKind = null;
  hud.hidePlacement();
}

// A refused act keeps the short counter dark and names the reason in one line.
function refuse(reason: string, short?: "brass" | "ingots") {
  if (short) hud.markShort(short);
  hud.note(reason);
}

const PLACE_REASON: Record<number, string> = {
  [PLACE.brass]: COPY.reasonBrass,
  [PLACE.occupied]: COPY.reasonTaken,
  [PLACE.terrain]: COPY.reasonRubble,
  [PLACE.reserved]: COPY.reasonReserved,
  [PLACE.sealed]: COPY.reasonSealed,
  [PLACE.budget]: COPY.reasonBudget,
  [PLACE.limit]: COPY.reasonLimit,
};

function refusePlace(code: number) {
  const reason = PLACE_REASON[code];
  if (!reason) return;
  refuse(reason, code === PLACE.brass ? "brass" : undefined);
}

function startBuild(kind: number) {
  const cost = sim.towerCost(kind);
  if (sim.snapshot().brass < cost) {
    refuse(COPY.reasonBrass, "brass");
    return;
  }
  state.buildKind = kind;
  state.selected = -1;
  hud.closeSheet();
  hud.showPlacement(TOWERS[kind].name, sim.towerCost(kind));
  refreshHover();
}

function refreshHover() {
  if (state.hover && state.buildKind !== null) {
    state.hoverOk = sim.canPlace(state.hover.gx, state.hover.gz, state.buildKind) === 0;
  } else {
    state.hoverOk = true;
  }
}

function attemptPlace(cell: Cell) {
  if (state.buildKind === null) return;
  const kind = state.buildKind;
  const code = sim.place(cell.gx, cell.gz, kind);
  if (code === 0) {
    audio.build();
    hud.showToast(`${TOWERS[kind].name}: ${COPY.built.toLowerCase()}.`, "good");
    if (sim.snapshot().brass < sim.towerCost(kind)) cancelBuild();
  } else {
    refusePlace(code);
  }
  // The plot also turns red under the tap, so the field shows where it failed.
  refreshHover();
}

// The field is the middle of the face. Tapping a plot walks the seat there, so
// the player moves through the world by touching the world.
function walkSeat(cell: Cell) {
  const tx = Math.max(0, Math.min(31, 16 + (cell.gx - 8)));
  const tz = Math.max(0, Math.min(31, 16 + (cell.gz - 6)));
  for (let step = 0; step < 40; step++) {
    const dx = Math.sign(tx - Math.round(sim.worldField(1)));
    const dz = Math.sign(tz - Math.round(sim.worldField(2)));
    if (dx === 0 && dz === 0) break;
    if (sim.worldStep(dx, dz) !== 0) break;
  }
}

function onTap(cell: Cell) {
  if (!state.started) return;
  if (state.buildKind !== null) {
    attemptPlace(cell);
    return;
  }
  const index = sim.towerAt(cell.gx, cell.gz);
  if (index >= 0) {
    state.selected = index;
    hud.openTower(index);
    return;
  }
  state.selected = -1;
  if (sim.cellState(cell.gx, cell.gz) === 0) walkSeat(cell);
}

// A world tile is the mechanic. The tile shows success; a refusal is named.
function onTile(id: string) {
  if (!state.started) return;
  const [kind, raw] = id.split(":");
  const index = Number(raw);
  if (kind === "yard") {
    startBuild(index);
    return;
  }
  if (kind === "repair") {
    const code = sim.repair();
    if (code === 0) audio.upgrade();
    else if (code === -3) refuse(COPY.reasonBrass, "brass");
    else if (code === -4) refuse(COPY.reasonFull);
    return;
  }
  if (kind === "survey") {
    hud.openSheet("map");
    return;
  }
  if (kind === "city") {
    const code = sim.buildCity(index);
    if (code === 0) audio.upgrade();
    else if (code === -3) refuse(COPY.reasonBrass, "brass");
    else if (code === -4) refuse(COPY.reasonIngots, "ingots");
    return;
  }
  if (kind === "marsh") {
    const code = sim.ecoAction(index);
    if (code >= 0) {
      if (index === 2) hud.showToast(`${COPY.marshPay} +${code}`, "good");
    } else if (code === -4) {
      refuse(COPY.reasonBrass, "brass");
    }
    return;
  }
  if (kind === "line") {
    if (index === 0) {
      sim.autoToggle(0);
      return;
    }
    if (index === 1) {
      sim.autoToggle(1);
      return;
    }
    const code = sim.convoy();
    if (code === -2) refuse(COPY.reasonEmpty);
    else if (code === -3) refuse(COPY.reasonConvoy);
    return;
  }
  if (kind === "city" || kind === "repair" || kind === "survey") {
    hud.openSheet("city");
    return;
  }
  if (kind === "track") {
    const code = sim.switchMap(index);
    if (code === 0) {
      state.selected = -1;
      state.buildKind = null;
      state.hover = null;
      hud.hidePlacement();
      hud.closeSheet();
      refreshHover();
    } else if (code === -4) refuse(COPY.reasonBrass, "brass");
    // A live wave leaves the posts dark, and a district with no track has no post.
  }
}

function beginRun(label?: string) {
  state.started = true;
  state.paused = false;
  state.speed = 1;
  state.selected = -1;
  state.buildKind = null;
  hud.hideCurtain();
  hud.hidePlacement();
  hud.closeSheet();
  if (label) hud.showToast(label, "good");
}

function newRun() {
  sim.init(newSeed());
  clearSave();
  state.lastSave = 0;
  beginRun(COPY.fresh);
}

function buildHud(hasSaved: boolean) {
  hud = new Hud(hudRoot, model, {
    onBegin: () => beginRun(),
    onContinue: () => beginRun(COPY.loaded),
    onNewRun: newRun,
    onBuild: (kind) => startBuild(kind),
    onProdBuild: (i) => {
      const code = sim.prodBuild(i);
      if (code === -3) refuse(COPY.reasonBrass, "brass");
      else if (code === -2) refuse("That building is at its top level.", "brass");
      hud.openSheet("city");
    },
    onProdRepair: (i) => {
      const code = sim.prodRepair(i);
      if (code === -2) refuse("No reserved supply. Build a repair depot.", "brass");
      hud.openSheet("city");
    },
    onProdCrew: (i, delta) => {
      const next = Math.max(0, sim.prodInfo(i, 2) + delta);
      sim.prodWorker(i, next);
      hud.openSheet("city");
    },
    onUpgrade: () => {
      if (state.selected < 0) return;
      const code = sim.upgrade(state.selected);
      if (code === 0) {
        audio.upgrade();
        hud.showToast(COPY.upgraded, "good");
        hud.setSelected(state.selected);
      } else if (code === -3) {
        refuse(COPY.reasonBrass, "brass");
      }
    },
    onSell: () => {
      if (state.selected < 0) return;
      const refund = sim.sell(state.selected);
      if (refund >= 0) {
        audio.build();
        hud.showToast(`${COPY.sold} +${refund}`, "good");
        state.selected = -1;
        hud.closeSheet();
      }
    },
    onRepair: () => {
      const code = sim.repair();
      if (code === 0) {
        audio.upgrade();
        hud.showToast(COPY.repaired, "good");
      } else if (code === -3) {
        refuse(COPY.reasonBrass, "brass");
      }
    },
    onCall: () => {
      const snap = sim.snapshot();
      if (!snap.canCall) return;
      const bonus = Math.ceil(Math.max(0, snap.countdown) * 2);
      if (sim.callWave() === 0) {
        audio.wave();
        hud.showToast(`${COPY.waveSent} +${bonus}`, "good");
      }
    },
    onPause: () => {
      if (!state.started) return;
      state.paused = !state.paused;
      hud.showToast(state.paused ? COPY.pausedToast : COPY.resumedToast);
    },
    onSpeed: () => {
      state.speed = state.speed === 1 ? 2 : state.speed === 2 ? 3 : 1;
      hud.showToast(`${COPY.speedToast} ${state.speed}×`);
    },
    onSound: () => {
      const on = audio.toggle();
      hud.showToast(on ? COPY.soundOn : COPY.soundOff);
    },
    onSave: () => {
      const ok = saveGame(sim);
      hud.showToast(ok ? COPY.saved : COPY.saveFailed, ok ? "good" : "bad");
    },
    onReset: () => newRun(),
    onClose: () => {
      state.selected = -1;
    },
    onCancelBuild: cancelBuild,
    onStartExpedition: (contract) => {
      const code = sim.startExpedition(contract);
      if (code === 0) {
        audio.wave();
        hud.showToast(COPY.contractRun, "good");
        hud.openSheet("map");
      } else {
        hud.showToast(code === -4 ? COPY.contractNeed : COPY.contractBusy, "bad");
      }
    },
    onImportMap: (text) => {
      const check = parseMap(text);
      if (!check.ok || !check.binary || !check.map) {
        hud.showToast(`${COPY.surveyBad}: ${check.message}`, "bad");
        return;
      }
      const code = sim.importMap(check.binary);
      if (code === 0) {
        saveMapMeta(check.map);
        hud.showToast(check.message, "good");
        hud.openSheet("map");
      } else if (code === -4) {
        hud.showToast(COPY.surveyNeedEmpty, "bad");
      } else {
        hud.showToast(`${COPY.surveyBad}: ${code}`, "bad");
      }
    },
    onRestoreMap: () => {
      const code = sim.clearMap();
      if (code === 0) {
        clearMapMeta();
        hud.showToast(COPY.surveyRestored, "good");
      }
      hud.openSheet("map");
    },
  });
  hud.showStart(hasSaved);
}

function installWorld() {
  world = new Battlefield(canvas);
  world.onTap = onTap;
  world.onTile = onTile;
  world.onHover = (cell) => {
    state.hover = cell;
    refreshHover();
  };
}

// The family contour runtime is the published module, loaded from its own file.
// It clips every painted surface that carries data-contour.
type ContourModule = {
  loadContour: (url?: string) => Promise<unknown>;
  fillContours: (root: HTMLElement) => void;
};

async function loadContour() {
  try {
    const base = import.meta.env.BASE_URL;
    // The module is served byte for byte from public/, so the build never rewrites
    // it. A blob import keeps it out of the bundler and keeps its digest stable.
    const source = await (await fetch(`${base}contour.js`)).text();
    const blob = new Blob([source], { type: "text/javascript" });
    const mod = (await import(/* @vite-ignore */ URL.createObjectURL(blob))) as unknown as ContourModule;
    await mod.loadContour(new URL(`${base}contour.json`, window.location.href).href);
    mod.fillContours(hudRoot);
    window.setInterval(() => mod.fillContours(hudRoot), 400);
  } catch (error) {
    console.warn("contour runtime unavailable", error);
  }
}

const CITY_IO = ["energy → ore", "brass → energy", "ore + energy → brass", "buffer + link", "ore → reserved repair", "energy → research"];

function readCityNow(): number[] {
  const states: number[] = [];
  const list = [];
  for (let i = 0; i < sim.prodCount(); i++) {
    const code = sim.prodInfo(i, 1);
    const level = sim.prodInfo(i, 0);
    states.push(level === 0 ? 6 : code);
    list.push({
      name: sim.prodName(i),
      input: (CITY_IO[i].split("→")[0] ?? "").trim(),
      output: (CITY_IO[i].split("→")[1] ?? "").trim(),
      level,
      crew: sim.prodInfo(i, 2),
      buffer: sim.prodInfo(i, 5),
      cap: sim.prodInfo(i, 8),
      state: level === 0 ? "not built" : faultWord(code),
    });
  }
  setRows(list);
  canvas.dataset.city = states.map((c) => faultWord(c)).join(",");
  return states;
}

function frame(now: number) {
  const previous = lastSnapshot;
  const elapsed = lastTime ? Math.min(120, now - lastTime) : 16;
  lastTime = now;
  if (state.started && !state.paused && previous.phase !== 2) {
    sim.step(elapsed * state.speed);
  }
  const snap = sim.snapshot();
  lastSnapshot = snap;
  if (state.selected >= snap.towers.length) state.selected = -1;

  if (snap.core < previous.core - 0.001) audio.leak();
  if (previous.phase === 0 && snap.phase === 1) audio.wave();
  if (snap.phase === 1 && previous.phase !== 1 && snap.wave !== lastRaidWave) {
    lastRaidWave = snap.wave;
    if (snap.map === snap.threatDistrict) hud.showToast(COPY.raidHeld, "good");
    else hud.showToast(`${COPY.raidHit} ${DISTRICTS[snap.threatDistrict].name}.`, "bad");
  }
  if (previous.phase === 1 && snap.phase === 0) {
    audio.clear();
    hud.showToast(`${COPY.wave} ${previous.wave} held.`, "good");
  }
  const expeditionLive = sim.expedition(0) > 0.5;
  if (lastExpedition && !expeditionLive) {
    hud.showToast(sim.expedition(3) === 1 ? COPY.contractWon : COPY.contractLost, sim.expedition(3) === 1 ? "good" : "bad");
  }
  lastExpedition = expeditionLive;
  if (snap.phase === 2 && previous.phase !== 2) {
    audio.defeat();
    cancelBuild();
    state.selected = -1;
    hud.hidePlacement();
    hud.closeSheet();
    hud.showDefeat(snap.wave, snap.score);
  }
  if (state.started && snap.phase !== 2 && now - state.lastSave > 10_000) {
    state.lastSave = now;
    saveGame(sim);
  }

  canvas.dataset.map = String(snap.map);
  hud.update(snap, {
    started: state.started,
    sound: audio.on,
    speed: state.speed,
    paused: state.paused,
  });
  world.update({
    snapshot: snap,
    walls: sim.walls(),
    prod: readCityNow(),
    selectedTower: state.selected >= 0 ? state.selected : null,
    buildKind: state.buildKind,
    hover: state.hover,
    hoverOk: state.hoverOk,
    paused: state.paused,
    eco: { soil: sim.eco(0), water: sim.eco(1), cover: sim.eco(2) },
    line: {
      buffer: sim.automation(1),
      convoy: sim.automation(3) > 0.5,
      on: sim.automation(5) > 0.5,
      rule: sim.automation(6) > 0.5,
    },
  });
  requestAnimationFrame(frame);
}

let lastSnapshot: Snapshot;
let lastTime = 0;
let lastRaidWave = 0;
let lastExpedition = false;

// @ts-expect-error the node loader carries no types, and the page bundles it.
import { mazeBytes } from "../tools/maze.mjs";
import { faultWord, loadWords, setRows } from "./prod";
import maze01 from "../data/maps/maze-01.json";

// The maze is data. The page reads the same file the probe reads.
function loadMaze(game: Sim) {
  const bytes = (mazeBytes as (rows: string[]) => Uint8Array)(maze01.grid);
  let code = game.importMap(bytes);
  if (code === -4) {
    // A community map is stored. The shipped maze is the boot map, so it replaces it.
    game.clearMap();
    code = game.importMap(bytes);
  }
  canvas.dataset.maze = String(code);
  if (code !== 0) console.warn("maze import refused", code);
}

async function main() {
  try {
    sim = await Sim.load();
  } catch (error) {
    console.error(error);
    if (boot) {
      boot.innerHTML = `<div class="boot-mark" aria-hidden="true"></div><p class="boot-title">${COPY.brand}</p><p class="boot-line">${COPY.bootFail}</p>`;
    }
    return;
  }

  const offered = hasSave();
  const resumed = offered && loadGame(sim);
  let offlineGain = 0;
  if (resumed) offlineGain = sim.offline(secondsSinceSave());
  if (!resumed) {
    sim.init(newSeed());
    if (offered) clearSave();
  }
  loadMaze(sim);
  installWorld();
  loadWords(sim);
  const inOut = CITY_IO;
  const readCity = () => {
    const states: number[] = [];
    const list = [];
    for (let i = 0; i < sim.prodCount(); i++) {
      const code = sim.prodInfo(i, 1);
      const level = sim.prodInfo(i, 0);
      states.push(code);
      list.push({
        name: sim.prodName(i),
        input: (inOut[i].split("→")[0] ?? "").trim(),
        output: (inOut[i].split("→")[1] ?? "").trim(),
        level,
        crew: sim.prodInfo(i, 2),
        buffer: sim.prodInfo(i, 5),
        cap: sim.prodInfo(i, 8),
        state: level === 0 ? "not built" : faultWord(code),
      });
    }
    setRows(list);
    return states;
  };
  canvas.dataset.city = readCity().map((c) => faultWord(c)).join(",");
  // A readout for the harness: the wall cell count, the map id and the mesh count.
  (window as unknown as { bm: unknown }).bm = {
    walls: () => sim.walls().length,
    map: () => sim.snapshot().map,
    meshes: () => world.wallMeshCount(),
    step: () => frame(performance.now()),
    gate: (id: string) => {
      const before = sim.snapshot().map;
      onTile(id);
      const code = sim.switchMap(Number(id.split(":")[1]));
      frame(performance.now());
      const after = sim.snapshot().map;
      return `${before}->${after} code ${code}`;
    },
    zoom: (value: number) => {
      world.setZoom(value);
      frame(performance.now());
      return canvas.dataset.zoom;
    },
  };
  buildHud(offered && resumed);
  if (offlineGain > 0) hud.showToast(`${COPY.line}: +${Math.round(offlineGain)} shells.`, "good");
  lastSnapshot = sim.snapshot();
  hud.update(lastSnapshot, { started: false, sound: false, speed: 1, paused: false });
  void loadContour();

  if (boot) {
    boot.classList.add("gone");
    window.setTimeout(() => boot.remove(), 700);
  }

  window.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      if (state.buildKind !== null) cancelBuild();
      else hud.closeSheet();
    }
    // Two zoom states the player can reach: Z is strategic, X is tactical.
    if (event.key === "z" || event.key === "Z") world.setZoom(0.61);
    if (event.key === "x" || event.key === "X") world.setZoom(1.15);
    if (event.key === "p" || event.key === "P") {
      if (state.started) {
        state.paused = !state.paused;
        hud.showToast(state.paused ? COPY.pausedToast : COPY.resumedToast);
      }
    }
  });

  document.addEventListener("visibilitychange", () => {
    if (document.hidden && state.started && lastSnapshot.phase !== 2) saveGame(sim);
  });

  requestAnimationFrame(frame);
}

void main();
