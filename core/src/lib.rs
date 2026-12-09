//! Brass Meridian simulation core.
//!
//! The core owns the battlefield. The renderer only reads a snapshot and sends
//! commands. Determinism matters: the same seed and the same command order must
//! produce the same wave, so a save is a byte image rather than a replay guess.

use std::cell::RefCell;

pub const GW: usize = 17;
pub const GH: usize = 13;
const NCELL: usize = GW * GH;
const CELL: f32 = 2.0;
const CORE_X: usize = 0;
const CORE_Z: usize = 6;
const ENTRY_X: usize = 16;
const ENTRY_Z: usize = 6;
const MAX_PATH: i32 = 40;
const MAX_TOWERS: usize = 96;
const MAX_ENEMIES: usize = 320;
const MAX_PROJ: usize = 192;
const MAX_FX: usize = 128;
const MAX_PATH_PTS: usize = 64;
const FACE_COUNT: usize = 6;
const MAP_COUNT: usize = FACE_COUNT;
const FACE_SIDE: u32 = 32;
const REGION_SIDE: u32 = 4;
const REGIONS_PER_AXIS: u32 = FACE_SIDE / REGION_SIDE;
const STREAM_MAX: usize = 16;
const CHUNK_CELLS: u32 = 8;
const CHUNK_TILES: u32 = 32;
const CHUNKS_PER_AXIS: usize = (FACE_SIDE / CHUNK_CELLS) as usize;
const CHUNKS_PER_FACE: usize = CHUNKS_PER_AXIS * CHUNKS_PER_AXIS;
const CHUNK_MAX: usize = 32;
const LOD_COUNT: u8 = 3;
const EXP_LEGS: u8 = 3;
const TRACK_COST: [[i32; MAP_COUNT]; MAP_COUNT] = [
    [0, 14, -1, 18, 20, -1],
    [14, 0, 22, -1, -1, 18],
    [-1, 22, 0, 16, -1, 20],
    [18, -1, 16, 0, 22, -1],
    [20, -1, -1, 22, 0, 14],
    [-1, 18, 20, -1, 14, 0],
];
const TRACK_TIME: [[f32; MAP_COUNT]; MAP_COUNT] = [
    [0.0, 1.5, 0.0, 2.0, 2.2, 0.0],
    [1.5, 0.0, 2.5, 0.0, 0.0, 2.0],
    [0.0, 2.5, 0.0, 1.8, 0.0, 2.2],
    [2.0, 0.0, 1.8, 0.0, 2.4, 0.0],
    [2.2, 0.0, 0.0, 2.4, 0.0, 1.5],
    [0.0, 2.0, 2.2, 0.0, 1.5, 0.0],
];

// Snapshot layout. Shared with src/sim.ts; a version bump means both change.
const H_VERSION: usize = 0;
const H_BRASS: usize = 1;
const H_INGOTS: usize = 2;
const H_CORE: usize = 3;
const H_CORE_MAX: usize = 4;
const H_WAVE: usize = 5;
const H_PHASE: usize = 6;
const H_ENEMIES_ALIVE: usize = 7;
const H_SPAWN_LEFT: usize = 8;
const H_COUNTDOWN: usize = 9;
const H_SIM_MS: usize = 10;
const H_SCORE: usize = 11;
const H_KILLS: usize = 12;
const H_TOWERS: usize = 13;
const H_ENEMIES: usize = 14;
const H_PROJECTILES: usize = 15;
const H_FX: usize = 16;
const H_FOUNDRY: usize = 17;
const H_KILN: usize = 18;
const H_WORKSHOP: usize = 19;
const H_DEPOT: usize = 20;
const H_BRASS_RATE: usize = 21;
const H_INGOT_RATE: usize = 22;
const H_WAVE_TOTAL: usize = 23;
const H_BOSS: usize = 24;
const H_PATH_STEPS: usize = 25;
const H_CAN_CALL: usize = 26;
const H_REPAIR_COST: usize = 27;
const H_CITY_MAX: usize = 28;
const H_MAP: usize = 29;
const H_RAID: usize = 30;
const H_PATH_COUNT: usize = 31;
const H_WORLD_FACE: usize = 32;
const H_WORLD_X: usize = 33;
const H_WORLD_Z: usize = 34;
const H_WORLD_REGION: usize = 35;
const H_WORLD_REGIONS: usize = 36;
const H_SEASON: usize = 37;
const H_SEASON_PROGRESS: usize = 38;
const H_WORLD_KM: usize = 39;
const H_STREAM_EPOCH: usize = 40;
const H_LOD: usize = 41;
const H_CHUNKS: usize = 42;
const H_CHUNK: usize = 43;
const H_CHUNK_ACTIVE: usize = 44;
const H_CHUNK_EPOCH: usize = 45;

const TOWER_BASE: usize = 46;
const TOWER_STRIDE: usize = 16;
const ENEMY_BASE: usize = TOWER_BASE + MAX_TOWERS * TOWER_STRIDE;
const ENEMY_STRIDE: usize = 12;
const PROJ_BASE: usize = ENEMY_BASE + MAX_ENEMIES * ENEMY_STRIDE;
const PROJ_STRIDE: usize = 10;
const FX_BASE: usize = PROJ_BASE + MAX_PROJ * PROJ_STRIDE;
const FX_STRIDE: usize = 8;
const PATH_BASE: usize = FX_BASE + MAX_FX * FX_STRIDE;
const SNAP_LEN: usize = PATH_BASE + MAX_PATH_PTS * 2;

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[inline]
fn idx(gx: usize, gz: usize) -> usize {
    gz * GW + gx
}

#[inline]
fn wx(gx: usize) -> f32 {
    (gx as f32 - (GW as f32 - 1.0) * 0.5) * CELL
}

#[inline]
fn wz(gz: usize) -> f32 {
    (gz as f32 - (GH as f32 - 1.0) * 0.5) * CELL
}

#[inline]
fn cell_of(x: f32, z: f32) -> (usize, usize) {
    let gx = (x / CELL + (GW as f32 - 1.0) * 0.5)
        .round()
        .clamp(0.0, (GW - 1) as f32) as usize;
    let gz = (z / CELL + (GH as f32 - 1.0) * 0.5)
        .round()
        .clamp(0.0, (GH - 1) as f32) as usize;
    (gx, gz)
}

fn base_terrain(map: u8, gx: usize, gz: usize) -> bool {
    match map {
        0 => matches!(
            (gx, gz),
            (4, 2) | (4, 3) | (5, 2) | (12, 10) | (13, 10) | (12, 9)
        ),
        1 => matches!(
            (gx, gz),
            (7, 3) | (7, 4) | (8, 3) | (8, 9) | (9, 9) | (9, 8)
        ),
        2 => matches!(
            (gx, gz),
            (3, 8) | (4, 8) | (3, 9) | (11, 2) | (12, 2) | (11, 3)
        ),
        3 => matches!(
            (gx, gz),
            (4, 4) | (5, 4) | (4, 5) | (12, 3) | (12, 4) | (12, 5)
        ),
        4 => matches!(
            (gx, gz),
            (3, 3) | (3, 4) | (4, 3) | (13, 9) | (13, 8) | (12, 9)
        ),
        _ => matches!(
            (gx, gz),
            (6, 2) | (6, 3) | (7, 2) | (10, 10) | (10, 9) | (9, 10)
        ),
    }
}

fn threat_for(wave: u32, seed: u64) -> u8 {
    ((wave as usize + (seed as usize % MAP_COUNT)) % MAP_COUNT) as u8
}

const SUB_SEED_NAMES: [&str; 6] = [
    "terrain",
    "sites",
    "waves",
    "ecology",
    "expeditions",
    "surveys",
];
const TERRAIN_SUB_SEED: usize = 0;
const WAVES_SUB_SEED: usize = 2;
const ECOLOGY_SUB_SEED: usize = 3;
const WORLD_MS_PER_REAL_MS: f64 = 8.0;
const WORLD_DAY_MS: f64 = 86_400_000.0;

fn fnv1a(name: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in name.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}

fn mix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

fn named_sub_seed(master: u64, name: &str) -> u64 {
    mix64(master ^ fnv1a(name))
}

const WORLD_KM_REAL: f64 = 40_075.0;
const WORLD_KM_ENGINE: f64 = WORLD_KM_REAL / 8.0;
const FACE_KM: f64 = WORLD_KM_ENGINE / 4.0;
const FACE_CELL_KM: f64 = FACE_KM / FACE_SIDE as f64;
const SEASON_COUNT: u8 = 4;
const SEASON_MS: f64 = WORLD_DAY_MS / SEASON_COUNT as f64;
const FACE_NAMES: [&str; FACE_COUNT] = [
    "Switchyard",
    "Coldwater",
    "Ashfall",
    "Verdant",
    "Aurora",
    "Umbral",
];

#[derive(Clone, Copy)]
struct WorldPos {
    face: u8,
    x: u8,
    z: u8,
}

impl WorldPos {
    const fn center(face: u8) -> Self {
        WorldPos {
            face,
            x: (FACE_SIDE / 2) as u8,
            z: (FACE_SIDE / 2) as u8,
        }
    }
}

#[derive(Clone, Copy)]
struct Chunk {
    face: u8,
    qx: u8,
    qz: u8,
    lod: u8,
    ring: u8,
    height: f32,
    id_lo: u32,
    id_hi: u32,
    active: bool,
    skirt: u8,
}

impl Chunk {
    const fn zero() -> Self {
        Chunk {
            face: 0,
            qx: 0,
            qz: 0,
            lod: 0,
            ring: 0,
            height: 0.0,
            id_lo: 0,
            id_hi: 0,
            active: false,
            skirt: 0,
        }
    }
}

fn region_of(x: u8, z: u8) -> u8 {
    (z as u32 / REGION_SIDE) as u8 * REGIONS_PER_AXIS as u8
        + (x as u32 / REGION_SIDE) as u8
}

/// A point on or near one cube face, without clamping. Cell coordinates
/// outside 0..32 sit just across a seam.
fn raw_point(face: u8, x: i32, z: i32) -> [f64; 3] {
    let u = ((x as f64 + 0.5) / FACE_SIDE as f64) * 2.0 - 1.0;
    let v = ((z as f64 + 0.5) / FACE_SIDE as f64) * 2.0 - 1.0;
    match face.min(5) {
        0 => [1.0, v, u],
        1 => [-1.0, v, -u],
        2 => [u, 1.0, -v],
        3 => [u, -1.0, v],
        4 => [u, v, 1.0],
        _ => [-u, v, -1.0],
    }
}

fn project_world(p: [f64; 3]) -> Option<WorldPos> {
    let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if !len.is_finite() || len < 0.0001 {
        return None;
    }
    let q = [p[0] / len, p[1] / len, p[2] / len];
    let ax = q[0].abs();
    let ay = q[1].abs();
    let az = q[2].abs();
    let (face, a, u, v) = if ax >= ay && ax >= az {
        if q[0] >= 0.0 {
            (0, ax, q[2], q[1])
        } else {
            (1, ax, -q[2], q[1])
        }
    } else if ay >= az {
        if q[1] >= 0.0 {
            (2, ay, q[0], -q[2])
        } else {
            (3, ay, q[0], q[2])
        }
    } else if q[2] >= 0.0 {
        (4, az, q[0], q[1])
    } else {
        (5, az, -q[0], q[1])
    };
    let x = (((u / a + 1.0) * 0.5 * FACE_SIDE as f64).floor() as i32)
        .clamp(0, FACE_SIDE as i32 - 1) as u8;
    let z = (((v / a + 1.0) * 0.5 * FACE_SIDE as f64).floor() as i32)
        .clamp(0, FACE_SIDE as i32 - 1) as u8;
    Some(WorldPos { face, x, z })
}

/// Map a region on one face edge to the region across the shared edge.
/// Edges are west 0, east 1, north 2, south 3. The projection is the seam.
fn seam_region(face: u8, edge: u8, lane: u8) -> (u8, u8, u8) {
    let cell = lane.min(REGIONS_PER_AXIS as u8 - 1) as i32 * 4 + 2;
    let (x, z) = match edge {
        0 => (-1, cell),
        1 => (FACE_SIDE as i32, cell),
        2 => (cell, -1),
        _ => (cell, FACE_SIDE as i32),
    };
    match project_world(raw_point(face, x, z)) {
        Some(pos) => (
            pos.face,
            (pos.x as u32 / REGION_SIDE) as u8,
            (pos.z as u32 / REGION_SIDE) as u8,
        ),
        None => (face, 0, 0),
    }
}

/// One cell's point on the unit cube-sphere. The six faces are the cube
/// faces; normalising the cube point places it on the sphere.
fn world_point(face: u8, x: u8, z: u8) -> [f64; 3] {
    let p = raw_point(
        face,
        x.min((FACE_SIDE - 1) as u8) as i32,
        z.min((FACE_SIDE - 1) as u8) as i32,
    );
    let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt().max(1.0);
    [p[0] / len, p[1] / len, p[2] / len]
}

fn season_for(world_ms: f64) -> u8 {
    ((world_ms.max(0.0) / SEASON_MS).floor() as u64 % SEASON_COUNT as u64) as u8
}

fn season_fraction(world_ms: f64) -> f32 {
    ((world_ms.max(0.0) % SEASON_MS) / SEASON_MS) as f32
}

/// Seasonal ecology drift per real second: soil, water, cover, prey, predator.
fn season_eco(season: u8) -> (f32, f32, f32, f32, f32) {
    match season.min(3) {
        0 => (0.0, 0.0, 0.0, 0.0, 0.0),
        1 => (-0.006, -0.018, 0.004, 0.004, -0.004),
        2 => (0.004, -0.006, -0.012, 0.002, 0.002),
        _ => (-0.002, 0.008, -0.018, -0.012, 0.008),
    }
}

fn tower_stats(kind: u8, level: u8) -> (f32, f32, f32, f32) {
    let l = level as f32;
    match kind {
        0 => (
            9.0 * (1.0 + 0.65 * l),
            2.9 + 0.35 * l,
            0.75 * (1.0 - 0.10 * l),
            0.0,
        ),
        1 => (
            26.0 * (1.0 + 0.70 * l),
            5.0 + 0.40 * l,
            2.4 * (1.0 - 0.08 * l),
            0.40,
        ),
        2 => (
            60.0 * (1.0 + 0.75 * l),
            6.5 + 0.40 * l,
            1.9 * (1.0 - 0.08 * l),
            0.0,
        ),
        _ => (0.0, 3.2 + 0.40 * l, 0.0, 0.45 + 0.05 * l),
    }
}

fn tower_cost(kind: u8) -> f32 {
    match kind {
        0 => 45.0,
        1 => 70.0,
        2 => 90.0,
        3 => 35.0,
        _ => 0.0,
    }
}

fn upgrade_brass(level: u8) -> f32 {
    match level {
        0 => 70.0,
        1 => 140.0,
        _ => 0.0,
    }
}

fn upgrade_ingots(level: u8) -> f32 {
    if level == 1 {
        8.0
    } else {
        0.0
    }
}

fn repair_cost() -> f32 {
    45.0
}

fn city_brass(kind: u8, level: usize) -> f32 {
    match (kind, level) {
        (0, 0) => 80.0,
        (0, 1) => 140.0,
        (0, 2) => 220.0,
        (1, 0) => 60.0,
        (1, 1) => 110.0,
        (1, 2) => 180.0,
        (2, 0) => 90.0,
        (2, 1) => 160.0,
        (2, 2) => 250.0,
        (3, 0) => 80.0,
        (3, 1) => 140.0,
        (3, 2) => 220.0,
        _ => 0.0,
    }
}

fn city_ingots(kind: u8, level: usize) -> f32 {
    match (kind, level) {
        (0, 1) => 4.0,
        (0, 2) => 8.0,
        (2, 1) => 8.0,
        (2, 2) => 16.0,
        (3, 1) => 6.0,
        (3, 2) => 12.0,
        _ => 0.0,
    }
}

/// hp, speed (cells/s), bounty, armor, leak damage, flying
fn enemy_base(kind: u8) -> (f32, f32, f32, f32, u8, bool) {
    match kind {
        0 => (42.0, 1.55, 6.0, 0.0, 1, false),      // Drudge
        1 => (26.0, 2.90, 5.0, 0.0, 1, false),      // Hound
        2 => (170.0, 0.95, 16.0, 6.0, 2, false),    // Bulwark
        3 => (48.0, 2.10, 8.0, 0.0, 1, true),       // Mote
        _ => (1100.0, 0.65, 140.0, 12.0, 6, false), // Cathedral
    }
}

/// A contract run is three short waves on the same district. The far contract
/// carries the boss on its last leg.
fn expedition_comp(contract: u8, leg: u8, wave: u32) -> Vec<u8> {
    let mut v = Vec::new();
    let l = leg as usize;
    match contract 
    {
        0 => {
            v.extend(std::iter::repeat(1u8).take(6 + l * 2));
            v.extend(std::iter::repeat(2u8).take(2 + l));
        }
        1 => {
            v.extend(std::iter::repeat(3u8).take(5 + l * 2));
            v.extend(std::iter::repeat(0u8).take(4 + l));
        }
        _ => {
            v.extend(std::iter::repeat(2u8).take(5 + l * 2));
            v.extend(std::iter::repeat(1u8).take(5 + l));
            if leg == 2 {
                v.push(4);
            }
        }
    }
    // The wave number still scales health and bounty, so early contracts stay
    // readable and late ones keep pace with the city.
    let _ = wave;
    v
}

fn composition(wave: u32) -> Vec<u8> {
    let mut v = Vec::new();
    match wave {
        1 => v.extend([0u8; 8]),
        2 => {
            v.extend([0u8; 6]);
            v.extend([1u8; 6]);
        }
        3 => {
            v.extend([1u8; 8]);
            v.extend([0u8; 4]);
        }
        4 => {
            v.extend([2u8; 6]);
            v.extend([0u8; 6]);
        }
        5 => {
            v.extend([3u8; 4]);
            v.extend([1u8; 10]);
        }
        6 => {
            v.extend([2u8; 8]);
            v.extend([1u8; 8]);
        }
        7 => {
            v.extend([3u8; 10]);
            v.extend([2u8; 6]);
        }
        8 => {
            v.extend([0u8; 12]);
            v.extend([1u8; 8]);
            v.extend([2u8; 6]);
        }
        9 => {
            v.extend([3u8; 6]);
            v.extend([2u8; 6]);
            v.extend([1u8; 10]);
        }
        10 => {
            v.push(4);
            v.extend([1u8; 10]);
            v.extend([0u8; 8]);
        }
        _ => {
            let n = 12 + (wave as usize) * 2;
            for i in 0..n {
                let k = match (i as u32 + wave) % 7 {
                    0 | 3 => 1,
                    1 => 0,
                    2 => 2,
                    4 => 3,
                    _ => 0,
                };
                v.push(k);
            }
            if wave % 5 == 0 {
                v.push(4);
            }
        }
    }
    v
}

#[derive(Clone)]
struct Tower {
    kind: u8,
    level: u8,
    gx: usize,
    gz: usize,
    cd: f32,
    spent: f32,
    angle: f32,
    id: u32,
}

#[derive(Clone)]
struct Enemy {
    kind: u8,
    hp: f32,
    max_hp: f32,
    x: f32,
    z: f32,
    speed: f32,
    slow: f32,
    slow_t: f32,
    flying: bool,
    leaked: bool,
    bounty: f32,
    armor: f32,
    leak: u8,
    id: u32,
    angle: f32,
    progress: f32,
}

#[derive(Clone)]
struct Projectile {
    kind: u8,
    x: f32,
    z: f32,
    sx: f32,
    sz: f32,
    tx: f32,
    tz: f32,
    ttl: f32,
    total: f32,
    dmg: f32,
    slow: f32,
}

#[derive(Clone)]
struct Fx {
    kind: u8,
    x1: f32,
    z1: f32,
    x2: f32,
    z2: f32,
    ttl: f32,
    total: f32,
    width: f32,
}

#[derive(Clone, Copy)]
struct Eco {
    soil: f32,
    water: f32,
    veg: f32,
    prey: [f32; 3],
    pred: [f32; 2],
    scav: f32,
    acc: f32,
    cause: u8,
    cause_t: f32,
    harvests: u32,
}

#[derive(Clone, Copy)]
struct Auto {
    enabled: bool,
    state: u8,
    buffer: f32,
    progress: f32,
    convoy: u8,
    convoy_t: f32,
    convoy_load: f32,
    rule: bool,
    log: u8,
    log_t: f32,
    produced: u32,
}

struct Sim {
    seed: u64,
    sub_seeds: [u64; SUB_SEED_NAMES.len()],
    world_ms: f64,
    world: WorldPos,
    stream: [u16; STREAM_MAX],
    stream_count: usize,
    stream_sig: u64,
    stream_epoch: u32,
    chunks: [Chunk; CHUNK_MAX],
    chunk_count: usize,
    chunk_index: u8,
    chunk_sig: u64,
    chunk_epoch: u32,
    rng: u32,
    brass: f32,
    ingots: f32,
    shells: f32,
    core: f32,
    core_max: f32,
    wave: u32,
    phase: u8,
    countdown: f32,
    sim_ms: f64,
    score: u32,
    kills: u32,
    city: [u8; 4],
    prod_level: [u8; 6],
    prod_workers: [u8; 6],
    prod_damage: [f32; 6],
    prod_state: [u8; 6],
    prod_ore: f32,
    prod_energy: f32,
    prod_goods: f32,
    prod_research: f32,
    prod_reserved: f32,
    prod_link_used: f32,
    map: u8,
    threat: u8,
    wave_bonus: f32,
    exp_active: bool,
    exp_contract: u8,
    exp_leg: u8,
    exp_relics: [u8; 3],
    discoveries: u8,
    exp_result: u8,
    eco: Eco,
    auto: Auto,
    custom_ready: bool,
    custom_cells: [bool; NCELL],
    towers: Vec<Tower>,
    stored: [Vec<Tower>; MAP_COUNT],
    enemies: Vec<Enemy>,
    projectiles: Vec<Projectile>,
    fx: Vec<Fx>,
    dist: [i32; NCELL],
    flow: [u8; NCELL],
    path_len: i32,
    path_pts: Vec<(f32, f32)>,
    path_cells: Vec<(u8, u8)>,
    preview_cells: Vec<(u8, u8)>,
    spawn_queue: Vec<u8>,
    spawn_index: usize,
    spawn_timer: f32,
    spawn_interval: f32,
    boss_wave: bool,
    next_id: u32,
    snap: Vec<f32>,
    save_buf: Vec<u8>,
}

impl Sim {
    fn new(seed: u64) -> Self {
        let sub_seeds = std::array::from_fn(|i| named_sub_seed(seed, SUB_SEED_NAMES[i]));
        let wave_seed = sub_seeds[WAVES_SUB_SEED];
        let ecology_seed = sub_seeds[ECOLOGY_SUB_SEED];
        let mut sim = Sim {
            seed,
            sub_seeds,
            world_ms: 0.0,
            world: WorldPos::center(0),
            stream: [0; STREAM_MAX],
            stream_count: 0,
            stream_sig: 0,
            stream_epoch: 0,
            chunks: [Chunk::zero(); CHUNK_MAX],
            chunk_count: 0,
            chunk_index: 0,
            chunk_sig: 0,
            chunk_epoch: 0,
            rng: if wave_seed as u32 == 0 { 0x9E37_79B9 } else { wave_seed as u32 },
            // 240 buys two Rail Spikes and one Arc Coil, the first defence that holds
            // three rounds; a board with nothing on it still falls by round 2.
            brass: 240.0,
            ingots: 0.0,
            shells: 0.0,
            core: 20.0,
            core_max: 20.0,
            wave: 1,
            phase: 0,
            countdown: 15.0,
            sim_ms: 0.0,
            score: 0,
            kills: 0,
            city: [0; 4],
            prod_level: [0; 6],
            prod_workers: [0; 6],
            prod_damage: [0.0; 6],
            prod_state: [0; 6],
            prod_ore: 0.0,
            prod_energy: 0.0,
            prod_goods: 0.0,
            prod_research: 0.0,
            prod_reserved: 0.0,
            prod_link_used: 0.0,
            map: 0,
            threat: threat_for(1, wave_seed),
            wave_bonus: 1.0,
            exp_active: false,
            exp_contract: 0,
            exp_leg: 0,
            exp_relics: [0; 3],
            discoveries: 0,
            exp_result: 0,
            eco: Eco {
                soil: 58.0 + (ecology_seed % 9) as f32,
                water: 54.0 + ((ecology_seed >> 8) % 9) as f32,
                veg: 50.0 + ((ecology_seed >> 16) % 9) as f32,
                prey: [38.0, 30.0, 24.0],
                pred: [11.0, 8.0],
                scav: 9.0,
                acc: 0.0,
                cause: 0,
                cause_t: 0.0,
                harvests: 0,
            },
            auto: Auto {
                enabled: false,
                state: 0,
                buffer: 0.0,
                progress: 0.0,
                convoy: 0,
                convoy_t: 0.0,
                convoy_load: 0.0,
                rule: false,
                log: 0,
                log_t: 0.0,
                produced: 0,
            },
            custom_ready: false,
            custom_cells: [false; NCELL],
            towers: Vec::new(),
            stored: std::array::from_fn(|_| Vec::new()),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            fx: Vec::new(),
            dist: [i32::MAX; NCELL],
            flow: [255; NCELL],
            path_len: -1,
            path_pts: Vec::new(),
            path_cells: Vec::new(),
            preview_cells: Vec::new(),
            spawn_queue: Vec::new(),
            spawn_index: 0,
            spawn_timer: 0.0,
            spawn_interval: 0.62,
            boss_wave: false,
            next_id: 1,
            snap: vec![0.0; SNAP_LEN],
            save_buf: Vec::new(),
        };
        sim.recompute();
        sim.recompute_stream();
        sim.fill_snapshot();
        sim
    }

    fn recompute_stream(&mut self) {
        let rx = (self.world.x as u32 / REGION_SIDE) as i32;
        let rz = (self.world.z as u32 / REGION_SIDE) as i32;
        let mut ids = [0u16; STREAM_MAX];
        let mut n = 0usize;
        let push = |face: u8, x: i32, z: i32, ids: &mut [u16; STREAM_MAX], n: &mut usize| {
            let x = x.clamp(0, REGIONS_PER_AXIS as i32 - 1) as u8;
            let z = z.clamp(0, REGIONS_PER_AXIS as i32 - 1) as u8;
            let id = face.min(5) as u16 * 64 + (z as u16 * REGIONS_PER_AXIS as u16 + x as u16);
            if !ids[..*n].contains(&id) && *n < STREAM_MAX {
                ids[*n] = id;
                *n += 1;
            }
        };
        for dz in -1..=1 {
            for dx in -1..=1 {
                push(self.world.face, rx + dx, rz + dz, &mut ids, &mut n);
            }
        }
        if rx == 0 {
            let (face, x, z) = seam_region(self.world.face, 0, rz as u8);
            push(face, x as i32, z as i32, &mut ids, &mut n);
        }
        if rx == REGIONS_PER_AXIS as i32 - 1 {
            let (face, x, z) = seam_region(self.world.face, 1, rz as u8);
            push(face, x as i32, z as i32, &mut ids, &mut n);
        }
        if rz == 0 {
            let (face, x, z) = seam_region(self.world.face, 2, rx as u8);
            push(face, x as i32, z as i32, &mut ids, &mut n);
        }
        if rz == REGIONS_PER_AXIS as i32 - 1 {
            let (face, x, z) = seam_region(self.world.face, 3, rx as u8);
            push(face, x as i32, z as i32, &mut ids, &mut n);
        }
        ids[..n].sort_unstable();
        self.stream = ids;
        self.stream_count = n;
        let mut sig = 0xcbf2_9ce4_8422_2325u64;
        for id in &self.stream[..n] {
            sig ^= *id as u64;
            sig = sig.wrapping_mul(0x100_0000_01b3);
        }
        sig ^= self.recompute_chunks();
        if sig != self.stream_sig {
            self.stream_epoch = self.stream_epoch.wrapping_add(1);
            self.stream_sig = sig;
        }
    }

    fn season(&self) -> u8 {
        season_for(self.world_ms)
    }

    fn season_unit(&self) -> u8 {
        [1, 3, 2, 0][self.season() as usize]
    }

    fn season_extra(&self, wave: u32) -> u8 {
        let pools: [[u8; 3]; 4] = [[1, 0, 3], [3, 0, 1], [2, 1, 0], [2, 3, 0]];
        let pool = pools[self.season() as usize];
        let roll = mix64(
            self.sub_seeds[ECOLOGY_SUB_SEED]
                ^ (self.season() as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ wave as u64,
        );
        pool[(roll % 3) as usize]
    }

    fn seasonal_composition(&self, wave: u32) -> Vec<u8> {
        let mut v = composition(wave);
        if wave >= 2 {
            v.push(self.season_unit());
        }
        if wave >= 4 {
            v.push(self.season_extra(wave));
        }
        v
    }

    fn season_stats(&self, kind: u8) -> (f32, f32, f32) {
        let (hp, speed, bounty) = match self.season() {
            0 => (1.0, 1.0, 1.0),
            1 => (1.06, 0.97, 1.08),
            2 => (0.94, 1.06, 1.12),
            _ => (1.12, 0.92, 0.96),
        };
        let armor = if kind == 2 && self.season() == 3 { 1.15 } else { 1.0 };
        (hp * armor, speed, bounty)
    }

    fn chunk_hash(&self, face: u8, qx: u8, qz: u8) -> u64 {
        mix64(
            self.sub_seeds[TERRAIN_SUB_SEED]
                ^ (face as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (qz as u64 + 1).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ (qx as u64 + 1).wrapping_mul(0x1656_67B1_9E37_79F9)
                ^ 0x4348_554E_4B53_0001,
        )
    }

    fn corner_height(&self, face: u8, x: u32, z: u32) -> f32 {
        let h = mix64(
            self.sub_seeds[TERRAIN_SUB_SEED]
                ^ (face as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (z as u64 + 1).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ (x as u64 + 1).wrapping_mul(0x1656_67B1_9E37_79F9)
                ^ 0x434F_524E_4552_0001,
        );
        (h % 1024) as f32 / 1024.0 * 0.8
    }

    fn chunk_height(&self, face: u8, qx: u8, qz: u8) -> f32 {
        let x = qx as u32 * CHUNK_CELLS;
        let z = qz as u32 * CHUNK_CELLS;
        let a = self.corner_height(face, x, z);
        let b = self.corner_height(face, x + CHUNK_CELLS, z);
        let c = self.corner_height(face, x, z + CHUNK_CELLS);
        let d = self.corner_height(face, x + CHUNK_CELLS, z + CHUNK_CELLS);
        (a + b + c + d) * 0.25
    }

    fn chunk_lod_at(&self, face: u8, qx: u8, qz: u8) -> u8 {
        let sx = (self.world.x as u32 / CHUNK_CELLS) as i32;
        let sz = (self.world.z as u32 / CHUNK_CELLS) as i32;
        let ring = (qx as i32 - sx)
            .abs()
            .max((qz as i32 - sz).abs());
        if self.world.face == face {
            ring.min(LOD_COUNT as i32 - 1) as u8
        } else {
            1
        }
    }

    fn chunk_streams_region(&self, face: u8, qx: u8, qz: u8) -> bool {
        let x0 = qx as u32 * CHUNK_CELLS;
        let z0 = qz as u32 * CHUNK_CELLS;
        self.stream[..self.stream_count].iter().any(|id| {
            if (*id / 64) as u8 != face {
                return false;
            }
            let region = (*id % 64) as u32;
            let rx = (region % REGIONS_PER_AXIS) * REGION_SIDE;
            let rz = (region / REGIONS_PER_AXIS) * REGION_SIDE;
            rx < x0 + CHUNK_CELLS && rx + REGION_SIDE > x0 && rz < z0 + CHUNK_CELLS && rz + REGION_SIDE > z0
        })
    }

    fn recompute_chunks(&mut self) -> u64 {
        let mut list = [Chunk::zero(); CHUNK_MAX];
        let mut n = 0usize;
        for qz in 0..CHUNKS_PER_AXIS as u8 {
            for qx in 0..CHUNKS_PER_AXIS as u8 {
                let id = self.chunk_hash(self.world.face, qx, qz);
                let sx = (self.world.x as u32 / CHUNK_CELLS) as i32;
                let sz = (self.world.z as u32 / CHUNK_CELLS) as i32;
                list[n] = Chunk {
                    face: self.world.face,
                    qx,
                    qz,
                    lod: self.chunk_lod_at(self.world.face, qx, qz),
                    ring: (qx as i32 - sx).abs().max((qz as i32 - sz).abs()) as u8,
                    height: self.chunk_height(self.world.face, qx, qz),
                    id_lo: id as u32,
                    id_hi: (id >> 32) as u32,
                    active: self.chunk_streams_region(self.world.face, qx, qz),
                    skirt: 0b1111,
                };
                n += 1;
            }
        }
        for id in self.stream[..self.stream_count].iter().copied() {
            let face = (id / 64) as u8;
            if face == self.world.face {
                continue;
            }
            let region = (id % 64) as u32;
            let qx = (region % REGIONS_PER_AXIS) as u8 / 2;
            let qz = (region / REGIONS_PER_AXIS) as u8 / 2;
            if list[..n].iter().any(|c| c.face == face && c.qx == qx && c.qz == qz) {
                continue;
            }
            if n >= CHUNK_MAX {
                break;
            }
            let hash = self.chunk_hash(face, qx, qz);
            list[n] = Chunk {
                face,
                qx,
                qz,
                lod: 1,
                ring: 1,
                height: self.chunk_height(face, qx, qz),
                id_lo: hash as u32,
                id_hi: (hash >> 32) as u32,
                active: true,
                skirt: 0b1111,
            };
            n += 1;
        }
        list[..n].sort_by_key(|c| (c.face, c.qz, c.qx));
        self.chunks = list;
        self.chunk_count = n;
        self.chunk_index = 0;
        for (i, chunk) in self.chunks[..n].iter().enumerate() {
            if chunk.face == self.world.face
                && chunk.qx == (self.world.x as u32 / CHUNK_CELLS) as u8
                && chunk.qz == (self.world.z as u32 / CHUNK_CELLS) as u8
            {
                self.chunk_index = i as u8;
            }
        }
        let mut sig = 0xcbf2_9ce4_8422_2325u64;
        for chunk in &self.chunks[..n] {
            for value in [
                chunk.face as u64,
                chunk.qx as u64,
                chunk.qz as u64,
                chunk.lod as u64,
                chunk.ring as u64,
                chunk.id_lo as u64,
                chunk.id_hi as u64,
                chunk.active as u64,
            ] {
                sig ^= value;
                sig = sig.wrapping_mul(0x100_0000_01b3);
            }
            sig ^= (chunk.height * 1000.0) as u64;
            sig = sig.wrapping_mul(0x100_0000_01b3);
        }
        if sig != self.chunk_sig {
            self.chunk_epoch = self.chunk_epoch.wrapping_add(1);
            self.chunk_sig = sig;
        }
        sig
    }

    fn world_step(&mut self, dx: i32, dz: i32) -> i32 {
        let x = self.world.x as i32 + dx.clamp(-1, 1);
        let z = self.world.z as i32 + dz.clamp(-1, 1);
        if x >= 0 && z >= 0 && x < FACE_SIDE as i32 && z < FACE_SIDE as i32 {
            self.world.x = x as u8;
            self.world.z = z as u8;
            self.recompute_stream();
            self.fill_snapshot();
            return 0;
        }
        if self.phase != 0 || !self.enemies.is_empty() {
            return -2;
        }
        let Some(pos) = project_world(raw_point(self.world.face, x, z)) else {
            return -2;
        };
        self.enter_face(pos.face);
        self.world = pos;
        self.recompute_stream();
        self.fill_snapshot();
        0
    }

    fn enter_face(&mut self, map: u8) {
        if map == self.map || map as usize >= MAP_COUNT {
            return;
        }
        let from = self.map as usize;
        let to = map as usize;
        let active = std::mem::replace(&mut self.towers, Vec::new());
        self.stored[from] = active;
        self.towers = std::mem::replace(&mut self.stored[to], Vec::new());
        self.map = map;
        self.projectiles.clear();
        self.fx.clear();
        self.spawn_queue.clear();
        self.spawn_index = 0;
        self.recompute();
    }

    fn world_field(&self, field: u32) -> f32 {
        match field {
            0 => self.world.face as f32,
            1 => self.world.x as f32,
            2 => self.world.z as f32,
            3 => region_of(self.world.x, self.world.z) as f32,
            4 => self.stream_count as f32,
            5 => self.stream_epoch as f32,
            6 => self.stream_sig as f32,
            7 => self.season() as f32,
            8 => season_fraction(self.world_ms),
            9 => WORLD_KM_ENGINE as f32,
            10 => FACE_CELL_KM as f32,
            _ => 0.0,
        }
    }

    fn terrain_at(&self, map: u8, gx: usize, gz: usize) -> bool {
        if self.custom_ready && (map == 2 || map == self.map) {
            return self.custom_cells[idx(gx, gz)];
        }
        base_terrain(map, gx, gz)
    }

    fn blocked(&self, gx: usize, gz: usize) -> bool {
        self.terrain_at(self.map, gx, gz) || self.towers.iter().any(|t| t.gx == gx && t.gz == gz)
    }

    fn tower_index(&self, gx: usize, gz: usize) -> Option<usize> {
        self.towers.iter().position(|t| t.gx == gx && t.gz == gz)
    }

    fn recompute(&mut self) {
        let start = idx(CORE_X, CORE_Z);
        let mut dist = [i32::MAX; NCELL];
        let mut done = [false; NCELL];
        dist[start] = 0;
        for _ in 0..NCELL {
            let mut best = usize::MAX;
            let mut bd = i32::MAX;
            for i in 0..NCELL {
                if !done[i] && dist[i] < bd {
                    bd = dist[i];
                    best = i;
                }
            }
            if best == usize::MAX {
                break;
            }
            done[best] = true;
            let gx = best % GW;
            let gz = best / GW;
            for (dx, dz) in DIRS {
                let nx = gx as i32 + dx;
                let nz = gz as i32 + dz;
                if nx < 0 || nz < 0 || nx >= GW as i32 || nz >= GH as i32 {
                    continue;
                }
                let (nx, nz) = (nx as usize, nz as usize);
                let ni = idx(nx, nz);
                if !done[ni] && !self.blocked(nx, nz) && dist[ni] > bd + 1 {
                    dist[ni] = bd + 1;
                }
            }
        }
        self.dist = dist;
        self.flow = [255; NCELL];
        for gz in 0..GH {
            for gx in 0..GW {
                let i = idx(gx, gz);
                if i == start || self.dist[i] == i32::MAX {
                    continue;
                }
                let mut best = 255u8;
                let mut bd = self.dist[i];
                for (d, (dx, dz)) in DIRS.iter().enumerate() {
                    let nx = gx as i32 + dx;
                    let nz = gz as i32 + dz;
                    if nx < 0 || nz < 0 || nx >= GW as i32 || nz >= GH as i32 {
                        continue;
                    }
                    let ni = idx(nx as usize, nz as usize);
                    if self.dist[ni] < bd {
                        bd = self.dist[ni];
                        best = d as u8;
                    }
                }
                self.flow[i] = best;
            }
        }
        self.path_len = -1;
        self.path_pts.clear();
        self.path_cells.clear();
        let entry = idx(ENTRY_X, ENTRY_Z);
        if self.dist[entry] != i32::MAX {
            self.path_len = self.dist[entry];
            let mut gx = ENTRY_X;
            let mut gz = ENTRY_Z;
            for _ in 0..MAX_PATH_PTS {
                self.path_pts.push((wx(gx), wz(gz)));
                self.path_cells.push((gx as u8, gz as u8));
                if gx == CORE_X && gz == CORE_Z {
                    break;
                }
                let d = self.flow[idx(gx, gz)];
                if d == 255 {
                    break;
                }
                let (dx, dz) = DIRS[d as usize];
                let nx = gx as i32 + dx;
                let nz = gz as i32 + dz;
                if nx < 0 || nz < 0 || nx >= GW as i32 || nz >= GH as i32 {
                    break;
                }
                gx = nx as usize;
                gz = nz as usize;
            }
        }
    }

    fn rng_next(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = if x == 0 { 1 } else { x };
        self.rng
    }

    fn place(&mut self, gx: usize, gz: usize, kind: u8) -> i32 {
        if kind > 3 {
            return -9;
        }
        if gx >= GW || gz >= GH {
            return -1;
        }
        if (gx == ENTRY_X && gz == ENTRY_Z) || (gx == CORE_X && gz == CORE_Z) {
            return -4;
        }
        if self.terrain_at(self.map, gx, gz) {
            return -3;
        }
        if self.tower_index(gx, gz).is_some() {
            return -2;
        }
        if self.towers.len() >= MAX_TOWERS {
            return -8;
        }
        let cost = tower_cost(kind);
        if self.brass < cost {
            return -7;
        }
        self.towers.push(Tower {
            kind,
            level: 0,
            gx,
            gz,
            cd: 0.0,
            spent: cost,
            angle: 0.0,
            id: 0,
        });
        self.recompute();
        let reachable = self.path_len >= 0;
        let within = self.path_len <= MAX_PATH;
        self.towers.pop();
        self.recompute();
        if !reachable {
            return -5;
        }
        if !within {
            return -6;
        }
        self.brass -= cost;
        let id = self.next_id;
        self.next_id += 1;
        self.towers.push(Tower {
            kind,
            level: 0,
            gx,
            gz,
            cd: 0.0,
            spent: cost,
            angle: 0.0,
            id,
        });
        self.recompute();
        self.fill_snapshot();
        0
    }

    fn can_place(&mut self, gx: usize, gz: usize, kind: u8) -> i32 {
        if kind > 3 {
            return -9;
        }
        if gx >= GW || gz >= GH {
            return -1;
        }
        if (gx == ENTRY_X && gz == ENTRY_Z) || (gx == CORE_X && gz == CORE_Z) {
            return -4;
        }
        if self.terrain_at(self.map, gx, gz) {
            return -3;
        }
        if self.tower_index(gx, gz).is_some() {
            return -2;
        }
        if self.towers.len() >= MAX_TOWERS {
            return -8;
        }
        if self.brass < tower_cost(kind) {
            return -7;
        }
        self.towers.push(Tower {
            kind,
            level: 0,
            gx,
            gz,
            cd: 0.0,
            spent: 0.0,
            angle: 0.0,
            id: 0,
        });
        self.recompute();
        let code = if self.path_len < 0 {
            -5
        } else if self.path_len > MAX_PATH {
            -6
        } else {
            0
        };
        self.towers.pop();
        self.recompute();
        code
    }

    fn preview_place(&mut self, gx: usize, gz: usize, kind: u8) -> i32 {
        self.preview_cells.clear();
        let code = self.can_place(gx, gz, kind);
        if code != 0 {
            return code;
        }
        self.towers.push(Tower {
            kind,
            level: 0,
            gx,
            gz,
            cd: 0.0,
            spent: 0.0,
            angle: 0.0,
            id: 0,
        });
        self.recompute();
        self.preview_cells = self.path_cells.clone();
        self.towers.pop();
        self.recompute();
        0
    }

    fn upgrade(&mut self, index: usize) -> i32 {
        if index >= self.towers.len() {
            return -1;
        }
        let level = self.towers[index].level;
        if level >= 2 {
            return -2;
        }
        let brass = upgrade_brass(level);
        let ingots = upgrade_ingots(level);
        if self.brass < brass || self.ingots < ingots {
            return -3;
        }
        self.brass -= brass;
        self.ingots -= ingots;
        self.towers[index].level += 1;
        self.towers[index].spent += brass;
        self.fill_snapshot();
        0
    }

    fn sell(&mut self, index: usize) -> i32 {
        if index >= self.towers.len() {
            return -1;
        }
        let refund = (self.towers[index].spent * 0.6).round() as i32;
        self.brass += refund as f32;
        self.towers.swap_remove(index);
        self.recompute();
        self.fill_snapshot();
        refund
    }

    fn switch_map(&mut self, map: u8) -> i32 {
        if map as usize >= MAP_COUNT {
            return -1;
        }
        if map == self.map {
            return 0;
        }
        if self.phase != 0 || !self.enemies.is_empty() {
            return -2;
        }
        let from = self.map as usize;
        let to = map as usize;
        let cost = TRACK_COST[from][to];
        if cost < 0 {
            return -3;
        }
        if self.brass < cost as f32 {
            return -4;
        }
        self.brass -= cost as f32;
        self.countdown = (self.countdown - TRACK_TIME[from][to]).max(0.2);
        self.enter_face(map);
        self.world = WorldPos::center(map);
        self.recompute_stream();
        self.fill_snapshot();
        0
    }

    fn city_cost(&self, kind: u8, level: usize) -> (f32, f32) {
        (city_brass(kind, level), city_ingots(kind, level))
    }

    fn build_city(&mut self, kind: u8) -> i32 {
        if kind > 3 {
            return -1;
        }
        let level = self.city[kind as usize] as usize;
        if level >= 3 {
            return -2;
        }
        let (brass, ingots) = self.city_cost(kind, level);
        if self.brass < brass || self.ingots < ingots {
            return -3;
        }
        self.brass -= brass;
        self.ingots -= ingots;
        self.city[kind as usize] += 1;
        if kind == 3 {
            self.core_max = 20.0 + self.city[3] as f32 * 4.0 + self.exp_relics[2] as f32;
            self.core = (self.core + 4.0).min(self.core_max);
        }
        self.fill_snapshot();
        0
    }

    fn repair(&mut self) -> i32 {
        if self.core >= self.core_max {
            return -2;
        }
        if self.brass < repair_cost() {
            return -3;
        }
        self.brass -= repair_cost();
        self.core = (self.core + 4.0).min(self.core_max);
        self.fill_snapshot();
        0
    }

    // --- expeditions -----------------------------------------------------

    fn exp_fee(contract: u8) -> f32 {
        [30.0, 45.0, 60.0][contract.min(2) as usize]
    }

    fn start_expedition(&mut self, contract: u8) -> i32 {
        if contract > 2 {
            return -2;
        }
        if self.exp_active || self.phase != 0 {
            return -1;
        }
        let fee = Self::exp_fee(contract);
        if self.brass < fee {
            return -4;
        }
        self.brass -= fee;
        self.exp_active = true;
        self.exp_contract = contract;
        self.exp_leg = 0;
        self.exp_result = 0;
        self.expedition_leg();
        0
    }

    fn expedition_leg(&mut self) {
        self.phase = 1;
        self.spawn_queue = expedition_comp(
            self.exp_contract,
            self.exp_leg,
            self.wave + self.exp_leg as u32 * 3,
        );
        if self.wave >= 2 {
            self.spawn_queue.push(self.season_unit());
        }
        self.spawn_index = 0;
        self.spawn_interval = 0.55;
        self.spawn_timer = 0.1;
        self.boss_wave = self.spawn_queue.contains(&4);
        self.countdown = 0.0;
        self.wave_bonus = 1.0;
        self.fill_snapshot();
    }

    fn finish_expedition(&mut self) {
        let c = self.exp_contract;
        if self.exp_relics[c as usize] < 3 {
            self.exp_relics[c as usize] += 1;
            if c == 2 {
                self.core_max += 1.0;
                self.core = (self.core + 1.0).min(self.core_max);
            }
        }
        self.discoveries |= 1 << c;
        self.brass += [55.0, 75.0, 110.0][c as usize];
        self.ingots += [3.0, 5.0, 8.0][c as usize];
        self.score += 150 * (c as u32 + 1);
        self.exp_active = false;
        self.exp_result = 1;
        self.exp_leg = 0;
        self.phase = 0;
        self.countdown = 10.0;
        self.spawn_queue.clear();
        self.spawn_index = 0;
        self.boss_wave = false;
    }

    fn expedition_field(&self, field: u32) -> f32 {
        match field {
            0 => self.exp_active as u8 as f32,
            1 => self.exp_contract as f32,
            2 => self.exp_leg as f32,
            3 => self.exp_result as f32,
            4 => self.exp_relics[0] as f32,
            5 => self.exp_relics[1] as f32,
            6 => self.exp_relics[2] as f32,
            7 => self.discoveries as f32,
            8 => self.spawn_queue.len().saturating_sub(self.spawn_index) as f32,
            _ => 0.0,
        }
    }

    // --- ecology ---------------------------------------------------------

    fn eco_tick(&mut self, dt: f32) {
        let scale = if self.map == 1 { 1.0 } else { 0.25 };
        let d = dt * scale;
        if d <= 0.0 {
            return;
        }
        let (soil_season, water_season, cover_season, prey_season, pred_season) =
            season_eco(self.season());
        let e = &mut self.eco;
        e.cause_t += d;
        let water = (e.water / 100.0).clamp(0.0, 1.2);
        let soil = (e.soil / 100.0).clamp(0.0, 1.2);
        let prey_sum: f32 = e.prey.iter().sum();
        let pred_sum: f32 = e.pred.iter().sum();
        let capacity = (35.0 + e.veg * 0.9).max(20.0);
        e.veg += 0.055 * e.veg * (1.0 - e.veg / capacity).max(-0.4) * (0.4 + water * soil);
        e.veg = e.veg.clamp(4.0, 100.0);
        e.water += (0.55 - e.veg * 0.004 + water_season) * d;
        e.water = e.water.clamp(2.0, 100.0);
        e.soil += (0.05 - e.veg * 0.0007 + soil_season) * d;
        e.soil = e.soil.clamp(2.0, 100.0);
        e.veg = (e.veg + cover_season * d * 10.0).clamp(4.0, 100.0);
        for p in e.prey.iter_mut() {
            let growth = 0.055 * *p * (1.0 - prey_sum / capacity) - pred_sum * 0.0022 * *p;
            *p = (*p + growth * d + prey_season * d).clamp(2.0, 120.0);
        }
        for q in e.pred.iter_mut() {
            let growth = 0.035 * *q * (prey_sum / 110.0) - 0.012 * *q;
            *q = (*q + growth * d + pred_season * d).clamp(1.0, 60.0);
        }
        e.scav += (0.016 * pred_sum - 0.018 * e.scav) * d;
        e.scav = e.scav.clamp(1.0, 40.0);
        if e.water < 18.0 {
            e.cause = 1;
        } else if e.veg < 18.0 {
            e.cause = 2;
        } else if pred_sum > prey_sum * 0.65 {
            e.cause = 3;
        } else if e.cause <= 3 {
            e.cause = 0;
        }
    }

    fn eco_action(&mut self, kind: u8) -> i32 {
        match kind {
            0 => {
                if self.brass < 10.0 {
                    return -4;
                }
                self.brass -= 10.0;
                self.eco.water = (self.eco.water + 18.0).min(100.0);
                self.eco.soil = (self.eco.soil - 5.0).max(2.0);
                self.eco.cause = 5;
                self.eco.cause_t = 0.0;
                0
            }
            1 => {
                if self.brass < 12.0 {
                    return -4;
                }
                self.brass -= 12.0;
                self.eco.veg = (self.eco.veg + 14.0).min(100.0);
                self.eco.water = (self.eco.water - 8.0).max(2.0);
                self.eco.cause = 6;
                self.eco.cause_t = 0.0;
                0
            }
            2 => {
                if self.eco.veg < 25.0 {
                    return -5;
                }
                let pay = 8.0 + self.eco.veg * 0.14;
                self.brass += pay;
                self.eco.veg = (self.eco.veg - 10.0).max(4.0);
                self.eco.harvests += 1;
                self.eco.cause = 4;
                self.eco.cause_t = 0.0;
                pay as i32
            }
            _ => -1,
        }
    }

    fn eco_field(&self, field: u32) -> f32 {
        let e = &self.eco;
        match field {
            0 => e.soil,
            1 => e.water,
            2 => e.veg,
            3 => e.prey[0],
            4 => e.prey[1],
            5 => e.prey[2],
            6 => e.pred[0],
            7 => e.pred[1],
            8 => e.scav,
            9 => e.cause as f32,
            10 => e.cause_t,
            11 => e.harvests as f32,
            12 => self.season() as f32,
            13 => season_fraction(self.world_ms),
            _ => 0.0,
        }
    }

    // --- automation ------------------------------------------------------

    fn auto_tick(&mut self, dt: f32) {
        self.auto.log_t += dt;
        if self.auto.convoy == 1 {
            self.auto.convoy_t -= dt;
            if self.auto.convoy_t <= 0.0 {
                self.shells = (self.shells + self.auto.convoy_load).min(80.0);
                self.auto.convoy = 0;
                self.auto.convoy_load = 0.0;
                self.auto.log = 5;
                self.auto.log_t = 0.0;
            }
        }
        if !self.auto.enabled {
            self.auto.state = 0;
            return;
        }
        if self.auto.buffer >= 6.0 || self.auto.convoy == 1 {
            self.auto.state = 3;
            if self.auto.buffer > 0.0 && self.auto.convoy == 0 && self.auto.rule {
                let _ = self.auto_dispatch();
            }
            return;
        }
        if self.ingots < 1.0 {
            self.auto.state = 2;
            return;
        }
        self.auto.progress += dt;
        self.auto.state = 1;
        if self.auto.progress >= 3.0 {
            self.auto.progress = 0.0;
            self.ingots -= 1.0;
            self.auto.buffer = (self.auto.buffer + 4.0).min(6.0);
            self.auto.produced += 4;
            self.auto.log = 1;
            self.auto.log_t = 0.0;
        }
    }

    fn auto_dispatch(&mut self) -> i32 {
        if self.auto.convoy == 1 {
            return -3;
        }
        if self.auto.buffer < 1.0 {
            return -2;
        }
        self.auto.convoy = 1;
        self.auto.convoy_load = self.auto.buffer;
        self.auto.buffer = 0.0;
        self.auto.convoy_t = 3.0;
        self.auto.log = 7;
        self.auto.log_t = 0.0;
        0
    }

    fn auto_toggle(&mut self, kind: u8) -> i32 {
        match kind {
            0 => {
                self.auto.enabled = !self.auto.enabled;
                if !self.auto.enabled {
                    self.auto.state = 0;
                }
                0
            }
            1 => {
                self.auto.rule = !self.auto.rule;
                self.auto.log = 8;
                self.auto.log_t = 0.0;
                0
            }
            _ => -1,
        }
    }

    fn auto_repair_rule(&mut self) {
        if !self.auto.rule || self.core >= self.core_max || self.core >= 8.0 {
            return;
        }
        let cost = repair_cost();
        if self.brass >= cost + 100.0 {
            self.brass -= cost;
            self.core = (self.core + 4.0).min(self.core_max);
            self.auto.log = 4;
            self.auto.log_t = 0.0;
        }
    }

    fn offline(&mut self, seconds: u32) -> u32 {
        if !self.auto.enabled {
            return 0;
        }
        let cycles = ((seconds as f32 / 3.0).floor() as u32).min(1200);
        let room = ((80.0 - self.shells) / 4.0).floor().max(0.0) as u32;
        let have = self.ingots.floor().max(0.0) as u32;
        let n = cycles.min(room).min(have);
        if n == 0 {
            return 0;
        }
        self.ingots -= n as f32;
        self.shells += n as f32 * 4.0;
        self.auto.produced += n * 4;
        self.auto.log = 6;
        self.auto.log_t = 0.0;
        n * 4
    }

    fn auto_field(&self, field: u32) -> f32 {
        let a = &self.auto;
        match field {
            0 => a.state as f32,
            1 => a.buffer,
            2 => self.shells,
            3 => a.convoy as f32,
            4 => a.convoy_t,
            5 => a.enabled as u8 as f32,
            6 => a.rule as u8 as f32,
            7 => a.log as f32,
            8 => a.log_t,
            9 => a.produced as f32,
            _ => 0.0,
        }
    }

    // --- community survey map -------------------------------------------

    fn import_map(&mut self, bytes: &[u8]) -> i32 {
        if bytes.len() < 8 || &bytes[0..4] != b"BMMP" || bytes[4] != 1 || bytes[5] != 1 {
            return -1;
        }
        let count = bytes[6] as usize;
        if !(4..=221).contains(&count) {
            return -2;
        }
        if bytes.len() < 7 + count * 2 {
            return -1;
        }
        if !self.stored[2].is_empty() || (!self.towers.is_empty() && self.map == 2) {
            return -4;
        }
        let mut cells = [false; NCELL];
        for i in 0..count {
            let gx = bytes[7 + i * 2] as usize;
            let gz = bytes[8 + i * 2] as usize;
            if gx >= GW || gz >= GH {
                return -2;
            }
            if (gx == ENTRY_X && gz == ENTRY_Z) || (gx == CORE_X && gz == CORE_Z) {
                return -2;
            }
            cells[idx(gx, gz)] = true;
        }
        // Connectivity is checked without towers. A valid layout must keep a
        // route from the gate to the core before the player builds anything.
        let mut seen = [false; NCELL];
        let mut queue = vec![idx(ENTRY_X, ENTRY_Z)];
        seen[idx(ENTRY_X, ENTRY_Z)] = true;
        let mut head = 0;
        while head < queue.len() {
            let at = queue[head];
            head += 1;
            let gx = at % GW;
            let gz = at / GW;
            for (dx, dz) in DIRS {
                let nx = gx as i32 + dx;
                let nz = gz as i32 + dz;
                if nx < 0 || nz < 0 || nx >= GW as i32 || nz >= GH as i32 {
                    continue;
                }
                let ni = idx(nx as usize, nz as usize);
                if !seen[ni] && !cells[ni] {
                    seen[ni] = true;
                    queue.push(ni);
                }
            }
        }
        if !seen[idx(CORE_X, CORE_Z)] {
            return -5;
        }
        self.custom_cells = cells;
        self.custom_ready = true;
        self.recompute();
        self.fill_snapshot();
        0
    }

    fn clear_map(&mut self) -> i32 {
        if !self.custom_ready {
            return -2;
        }
        self.custom_ready = false;
        self.recompute();
        self.fill_snapshot();
        0
    }

    fn custom_field(&self, field: u32) -> f32 {
        match field {
            0 => self.custom_ready as u8 as f32,
            1 => self.custom_cells.iter().filter(|c| **c).count() as f32,
            _ => 0.0,
        }
    }

    fn wave_curve(&self, wave: u32, field: u32) -> f32 {
        let w = wave.max(1);
        match field {
            0 => 1.0 + 0.12 * (w - 1) as f32,
            1 => (1.0 + 0.015 * (w - 1) as f32).min(1.3),
            2 => composition(w).len() as f32,
            3 => composition(w).contains(&4) as u8 as f32,
            _ => 0.0,
        }
    }

    fn start_wave(&mut self) -> i32 {
        if self.phase != 0 {
            return -1;
        }
        if self.exp_active {
            self.expedition_leg();
            return 0;
        }
        let bonus = (self.countdown.max(0.0) * 2.0).round();
        self.brass += bonus;
        let defended = self.map == self.threat;
        self.wave_bonus = if defended { 1.5 } else { 1.0 };
        if !defended {
            self.core -= (2.0 + self.wave as f32 * 0.5).min(10.0);
            if self.core <= 0.0 {
                self.core = 0.0;
                self.phase = 2;
                self.spawn_queue.clear();
                self.spawn_index = 0;
                self.enemies.clear();
                self.projectiles.clear();
                self.fill_snapshot();
                return 0;
            }
        }
        self.phase = 1;
        self.spawn_queue = self.seasonal_composition(self.wave);
        self.spawn_index = 0;
        self.spawn_interval = (0.62 - self.wave as f32 * 0.012).max(0.20);
        self.spawn_timer = 0.15;
        self.boss_wave = self.spawn_queue.contains(&4);
        self.countdown = 0.0;
        self.fill_snapshot();
        0
    }

    fn spawn_next(&mut self) {
        if self.spawn_index >= self.spawn_queue.len() {
            return;
        }
        let kind = self.spawn_queue[self.spawn_index];
        self.spawn_index += 1;
        let (hp, speed, bounty, armor, leak, flying) = enemy_base(kind);
        let scale = 1.0 + 0.12 * self.wave.saturating_sub(1) as f32;
        let (season_hp, season_speed, season_bounty) = self.season_stats(kind);
        let jitter = (self.rng_next() % 1000) as f32 / 1000.0 - 0.5;
        let id = self.next_id;
        self.next_id += 1;
        let speed_scale = (1.0 + 0.015 * self.wave.saturating_sub(1) as f32).min(1.3);
        self.enemies.push(Enemy {
            kind,
            hp: hp * scale * season_hp,
            max_hp: hp * scale * season_hp,
            x: wx(ENTRY_X) + 0.5,
            z: wz(ENTRY_Z) + jitter * 0.9,
            speed: speed * speed_scale * season_speed,
            slow: 0.0,
            slow_t: 0.0,
            flying,
            leaked: false,
            bounty: (bounty + (self.wave / 2) as f32) * season_bounty,
            armor,
            leak,
            id,
            angle: std::f32::consts::PI,
            progress: 0.0,
        });
        if self.enemies.len() > MAX_ENEMIES {
            self.enemies.remove(0);
        }
    }

    fn pick_target(&self, x: f32, z: f32, range: f32, air: bool) -> Option<usize> {
        let core_x = wx(CORE_X);
        let core_z = wz(CORE_Z);
        let mut best: Option<(f32, usize)> = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if e.hp <= 0.0 || e.leaked || (e.flying && !air) {
                continue;
            }
            let dx = e.x - x;
            let dz = e.z - z;
            if dx * dx + dz * dz > range * range {
                continue;
            }
            let dxc = e.x - core_x;
            let dzc = e.z - core_z;
            let score = dxc * dxc + dzc * dzc;
            if best.map(|(s, _)| score < s).unwrap_or(true) {
                best = Some((score, i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn nearest_to(&self, x: f32, z: f32, range: f32, exclude: &[u32]) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if e.hp <= 0.0 || e.leaked || exclude.contains(&e.id) {
                continue;
            }
            let dx = e.x - x;
            let dz = e.z - z;
            let d2 = dx * dx + dz * dz;
            if d2 <= range * range && best.map(|(b, _)| d2 < b).unwrap_or(true) {
                best = Some((d2, i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn hit(&mut self, index: usize, raw: f32, pierce: f32) {
        if index >= self.enemies.len() {
            return;
        }
        let armor = self.enemies[index].armor;
        let dealt = (raw - (armor - pierce).max(0.0)).max(1.0);
        self.enemies[index].hp -= dealt;
    }

    fn apply_slow(&mut self, index: usize, slow: f32) {
        if index >= self.enemies.len() {
            return;
        }
        if slow > self.enemies[index].slow {
            self.enemies[index].slow = slow;
        }
        self.enemies[index].slow_t = self.enemies[index].slow_t.max(0.35);
    }

    fn beam(&mut self, x1: f32, z1: f32, x2: f32, z2: f32, kind: u8, width: f32) {
        if self.fx.len() >= MAX_FX {
            self.fx.remove(0);
        }
        self.fx.push(Fx {
            kind,
            x1,
            z1,
            x2,
            z2,
            ttl: 0.16,
            total: 0.16,
            width,
        });
    }

    fn tick_towers(&mut self, dt: f32) {
        let workshop = 1.0
            + self.city[2] as f32 * 0.07
            + self.exp_relics[0] as f32 * 0.06
            + self.shells.min(40.0) * 0.01;
        for i in 0..self.towers.len() {
            let kind = self.towers[i].kind;
            let level = self.towers[i].level;
            let gx = self.towers[i].gx;
            let gz = self.towers[i].gz;
            let (dmg, range, rate, slow) = tower_stats(kind, level);
            let tx = wx(gx);
            let tz = wz(gz);
            if kind == 3 {
                for j in 0..self.enemies.len() {
                    let dx = self.enemies[j].x - tx;
                    let dz = self.enemies[j].z - tz;
                    if dx * dx + dz * dz <= range * range {
                        self.apply_slow(j, slow);
                    }
                }
                continue;
            }
            self.towers[i].cd -= dt;
            if self.towers[i].cd > 0.0 {
                continue;
            }
            let air = kind == 0 || kind == 2;
            if let Some(target) = self.pick_target(tx, tz, range, air) {
                let ex = self.enemies[target].x;
                let ez = self.enemies[target].z;
                self.towers[i].angle = (ez - tz).atan2(ex - tx);
                self.towers[i].cd = rate;
                let power = dmg * workshop;
                match kind {
                    0 => {
                        let mut last = target;
                        let mut hit_ids = vec![self.enemies[target].id];
                        let mut here = power;
                        for hop in 0..3 {
                            let lx = self.enemies[last].x;
                            let lz = self.enemies[last].z;
                            self.hit(last, here, 0.0);
                            self.beam(tx, tz, lx, lz, 0, 0.45);
                            if hop == 2 {
                                break;
                            }
                            let next = self.nearest_to(lx, lz, 2.8, &hit_ids);
                            if let Some(n) = next {
                                last = n;
                                hit_ids.push(self.enemies[n].id);
                                here *= 0.65;
                            } else {
                                break;
                            }
                        }
                    }
                    1 => {
                        let dist = ((ex - tx).powi(2) + (ez - tz).powi(2)).sqrt();
                        let travel = (dist / 12.0).clamp(0.35, 1.2);
                        if self.projectiles.len() < MAX_PROJ {
                            self.projectiles.push(Projectile {
                                kind: 1,
                                x: tx,
                                z: tz,
                                sx: tx,
                                sz: tz,
                                tx: ex,
                                tz: ez,
                                ttl: travel,
                                total: travel,
                                dmg: power,
                                slow,
                            });
                        }
                    }
                    2 => {
                        self.hit(target, power, 8.0);
                        self.beam(tx, tz, ex, ez, 1, 0.32);
                    }
                    _ => {}
                }
            }
        }
    }

    fn tick_projectiles(&mut self, dt: f32) {
        for i in (0..self.projectiles.len()).rev() {
            self.projectiles[i].ttl -= dt;
            if self.projectiles[i].ttl > 0.0 {
                continue;
            }
            let p = self.projectiles[i].clone();
            for j in 0..self.enemies.len() {
                if self.enemies[j].flying || self.enemies[j].hp <= 0.0 {
                    continue;
                }
                let dx = self.enemies[j].x - p.tx;
                let dz = self.enemies[j].z - p.tz;
                if dx * dx + dz * dz <= 1.7 * 1.7 {
                    self.hit(j, p.dmg, 0.0);
                    self.apply_slow(j, p.slow);
                }
            }
            if self.fx.len() >= MAX_FX {
                self.fx.remove(0);
            }
            self.fx.push(Fx {
                kind: 2,
                x1: p.tx,
                z1: p.tz,
                x2: p.tx,
                z2: p.tz,
                ttl: 0.35,
                total: 0.35,
                width: 1.6,
            });
            self.projectiles.swap_remove(i);
        }
    }

    fn move_enemies(&mut self, dt: f32) {
        let core_x = wx(CORE_X);
        let core_z = wz(CORE_Z);
        for i in 0..self.enemies.len() {
            let flying = self.enemies[i].flying;
            let slow = if self.enemies[i].slow_t > 0.0 {
                self.enemies[i].slow
            } else {
                0.0
            };
            let speed = self.enemies[i].speed * (1.0 - slow).max(0.15);
            let mut x = self.enemies[i].x;
            let mut z = self.enemies[i].z;
            let mut angle = self.enemies[i].angle;
            let mut leak = false;
            if flying {
                let dx = core_x - x;
                let dz = core_z - z;
                let d = (dx * dx + dz * dz).sqrt();
                if d < 0.9 {
                    leak = true;
                } else {
                    x += dx / d * speed * dt * CELL;
                    z += dz / d * speed * dt * CELL;
                    angle = dz.atan2(dx);
                }
            } else {
                let (gx, gz) = cell_of(x, z);
                if gx == CORE_X && gz == CORE_Z {
                    leak = true;
                } else {
                    let d = self.flow[idx(gx, gz)];
                    let (nx, nz) = if d == 255 {
                        (CORE_X, CORE_Z)
                    } else {
                        let (dx, dz) = DIRS[d as usize];
                        (
                            (gx as i32 + dx).clamp(0, GW as i32 - 1) as usize,
                            (gz as i32 + dz).clamp(0, GH as i32 - 1) as usize,
                        )
                    };
                    let target_x = wx(nx);
                    let target_z = wz(nz);
                    let dx = target_x - x;
                    let dz = target_z - z;
                    let dist = (dx * dx + dz * dz).sqrt();
                    let step = speed * dt * CELL;
                    if dist <= step {
                        x = target_x;
                        z = target_z;
                    } else if dist > 0.0001 {
                        x += dx / dist * step;
                        z += dz / dist * step;
                    }
                    angle = dz.atan2(dx);
                }
            }
            if self.enemies[i].slow_t > 0.0 {
                self.enemies[i].slow_t -= dt;
                if self.enemies[i].slow_t <= 0.0 {
                    self.enemies[i].slow = 0.0;
                }
            }
            self.enemies[i].x = x;
            self.enemies[i].z = z;
            self.enemies[i].angle = angle;
            self.enemies[i].leaked = leak;
            if leak {
                self.enemies[i].progress = 1.0;
            } else if flying {
                let dx = x - core_x;
                let dz = z - core_z;
                self.enemies[i].progress =
                    (1.0 - (dx * dx + dz * dz).sqrt() / 40.0).clamp(0.0, 1.0);
            } else {
                let (gx, gz) = cell_of(x, z);
                let d = self.dist[idx(gx, gz)];
                if d == i32::MAX {
                    self.enemies[i].progress = 0.0;
                } else {
                    self.enemies[i].progress = (1.0 - d as f32 / 42.0).clamp(0.0, 1.0);
                }
            }
        }
    }

    fn tick_fx(&mut self, dt: f32) {
        for fx in self.fx.iter_mut() {
            fx.ttl -= dt;
        }
        self.fx.retain(|f| f.ttl > 0.0);
    }

    fn cleanup(&mut self) {
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].leaked {
                self.core -= self.enemies[i].leak as f32;
                self.enemies.swap_remove(i);
            } else if self.enemies[i].hp <= 0.0 {
                let bounty = self.enemies[i].bounty * (1.0 + self.exp_relics[1] as f32 * 0.08);
                self.brass += bounty;
                self.kills += 1;
                self.score += bounty.max(0.0) as u32;
                self.enemies.swap_remove(i);
            } else {
                i += 1;
            }
        }
        if self.core <= 0.0 {
            self.core = 0.0;
            self.phase = 2;
            if self.exp_active {
                self.exp_active = false;
                self.exp_result = 2;
                self.exp_leg = 0;
            }
            self.spawn_queue.clear();
            self.spawn_index = 0;
            self.enemies.clear();
            self.projectiles.clear();
        }
    }

    fn advance_clock(&mut self, real_ms: f64) {
        if self.phase == 2 || !real_ms.is_finite() || real_ms <= 0.0 {
            return;
        }
        self.world_ms += real_ms * WORLD_MS_PER_REAL_MS;
    }

    fn clock_field(&self, field: u32) -> f64 {
        match field {
            0 => self.world_ms,
            1 => (self.world_ms / WORLD_DAY_MS).floor() + 1.0,
            2 => ((self.world_ms % WORLD_DAY_MS) / 3_600_000.0).floor(),
            3 => ((self.world_ms % 3_600_000.0) / 60_000.0).floor(),
            4 => self.season() as f64,
            5 => season_fraction(self.world_ms) as f64,
            _ => 0.0,
        }
    }

    fn prod_cap(&self) -> f32 {
        20.0 + self.city[3] as f32 * 20.0
    }

    fn prod_link_cap(&self) -> f32 {
        4.0 + self.city[3] as f32 * 2.0
    }

    fn prod_build(&mut self, kind: usize) -> i32 {
        if kind >= 6 {
            return -1;
        }
        if self.prod_level[kind] >= 3 {
            return -2;
        }
        let cost = 40.0 + kind as f32 * 10.0;
        if self.brass < cost {
            return -3;
        }
        self.brass -= cost;
        self.prod_level[kind] += 1;
        0
    }

    fn prod_step(&mut self, dt: f32) {
        let cap = self.prod_cap();
        let link = self.prod_link_cap();
        self.prod_link_used = 0.0;
        for i in 0..6usize {
            if self.prod_level[i] == 0 {
                self.prod_state[i] = 6;
                continue;
            }
            if self.prod_damage[i] > 0.0 {
                self.prod_state[i] = 5;
                continue;
            }
            let workers = self.prod_workers[i] as f32;
            if workers > self.prod_level[i] as f32 * 2.0 {
                self.prod_state[i] = 4;
                continue;
            }
            if workers <= 0.0 {
                self.prod_state[i] = 1;
                continue;
            }
            let amount = self.prod_level[i] as f32 * workers * 0.4 * dt;
            match i {
                0 => {
                    if self.prod_link_used + amount > link {
                        self.prod_state[i] = 4;
                        continue;
                    }
                    if self.prod_energy < amount {
                        self.prod_state[i] = 3;
                        continue;
                    }
                    if self.prod_ore >= cap {
                        self.prod_state[i] = 2;
                        continue;
                    }
                    self.prod_energy -= amount;
                    self.prod_ore = (self.prod_ore + amount).min(cap);
                    self.prod_link_used += amount;
                    self.prod_state[i] = 0;
                }
                1 => {
                    let fuel = amount * 0.4;
                    if self.brass < fuel {
                        self.prod_state[i] = 1;
                        continue;
                    }
                    if self.prod_energy >= cap {
                        self.prod_state[i] = 2;
                        continue;
                    }
                    self.brass -= fuel;
                    self.prod_energy = (self.prod_energy + amount * 1.2).min(cap);
                    self.prod_state[i] = 0;
                }
                2 => {
                    if self.prod_ore < amount || self.prod_energy < amount * 0.5 {
                        self.prod_state[i] = 1;
                        continue;
                    }
                    if self.prod_goods >= cap {
                        self.prod_state[i] = 2;
                        continue;
                    }
                    self.prod_ore -= amount;
                    self.prod_energy -= amount * 0.5;
                    self.prod_goods = (self.prod_goods + amount).min(cap);
                    self.prod_state[i] = 0;
                }
                3 => {
                    self.prod_state[i] = 0;
                }
                4 => {
                    if self.prod_ore < amount {
                        self.prod_state[i] = 1;
                        continue;
                    }
                    self.prod_ore -= amount;
                    self.prod_reserved = (self.prod_reserved + amount * 0.5).min(cap);
                    if self.core < self.core_max {
                        let heal = (amount * 0.5).min(self.core_max - self.core);
                        self.core += heal;
                        self.prod_reserved = (self.prod_reserved - heal).max(0.0);
                    }
                    self.prod_state[i] = 0;
                }
                _ => {
                    if self.prod_energy < amount {
                        self.prod_state[i] = 3;
                        continue;
                    }
                    self.prod_energy -= amount;
                    self.prod_research += amount;
                    self.prod_state[i] = 0;
                }
            }
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.phase == 2 {
            return;
        }
        self.sim_ms += (dt * 1000.0) as f64;
        self.brass += self.city[1] as f32 * 0.60 * dt;
        self.ingots += self.city[0] as f32 * 0.30 * dt;
        self.prod_step(dt);

        if self.phase == 0 {
            self.countdown -= dt;
            if self.countdown <= 0.0 {
                self.start_wave();
            }
        }
        if self.phase == 1 {
            if self.spawn_index < self.spawn_queue.len() {
                self.spawn_timer -= dt;
                if self.spawn_timer <= 0.0 {
                    self.spawn_next();
                    self.spawn_timer = self.spawn_interval;
                }
            }
        }
        self.eco_tick(dt);
        self.auto_tick(dt);
        self.auto_repair_rule();
        self.tick_towers(dt);
        self.tick_projectiles(dt);
        self.move_enemies(dt);
        self.tick_fx(dt);
        self.cleanup();

        if self.phase == 1 && self.spawn_index >= self.spawn_queue.len() && self.enemies.is_empty()
        {
            if self.exp_active {
                if self.exp_leg >= EXP_LEGS - 1 {
                    self.finish_expedition();
                } else {
                    self.exp_leg += 1;
                    self.phase = 0;
                    self.countdown = 6.0;
                    self.spawn_queue.clear();
                    self.spawn_index = 0;
                    self.boss_wave = false;
                }
            } else {
                let pay = (18.0 + self.wave as f32 * 5.0) * self.wave_bonus;
                self.brass += pay;
                self.ingots += 2.0 + (self.wave / 3) as f32;
                self.score += (100.0 * self.wave as f32 * self.wave_bonus) as u32;
                self.shells = (self.shells - (8.0 + self.wave as f32 * 0.5)).max(0.0);
                self.wave += 1;
                self.phase = 0;
                self.countdown = 12.0;
                self.spawn_queue.clear();
                self.spawn_index = 0;
                self.boss_wave = false;
                self.wave_bonus = 1.0;
                self.threat = threat_for(self.wave, self.sub_seeds[WAVES_SUB_SEED]);
            }
        }
        self.fill_snapshot();
    }

    fn fill_snapshot(&mut self) {
        for f in self.snap.iter_mut() {
            *f = 0.0;
        }
        let season = self.season();
        let season_progress = season_fraction(self.world_ms);
        let region = region_of(self.world.x, self.world.z);
        let chunk = self.chunks[self.chunk_index as usize];
        let chunk_active = self.chunks[..self.chunk_count].iter().filter(|c| c.active).count();
        let s = &mut self.snap;
        s[H_VERSION] = 1.0;
        s[H_BRASS] = self.brass;
        s[H_INGOTS] = self.ingots;
        s[H_CORE] = self.core;
        s[H_CORE_MAX] = self.core_max;
        s[H_WAVE] = self.wave as f32;
        s[H_PHASE] = self.phase as f32;
        s[H_ENEMIES_ALIVE] = self.enemies.len() as f32;
        s[H_SPAWN_LEFT] = self.spawn_queue.len().saturating_sub(self.spawn_index) as f32;
        s[H_COUNTDOWN] = self.countdown;
        s[H_SIM_MS] = self.sim_ms as f32;
        s[H_SCORE] = self.score as f32;
        s[H_KILLS] = self.kills as f32;
        s[H_TOWERS] = self.towers.len() as f32;
        s[H_ENEMIES] = self.enemies.len() as f32;
        s[H_PROJECTILES] = self.projectiles.len() as f32;
        s[H_FX] = self.fx.len() as f32;
        s[H_FOUNDRY] = self.city[0] as f32;
        s[H_KILN] = self.city[1] as f32;
        s[H_WORKSHOP] = self.city[2] as f32;
        s[H_DEPOT] = self.city[3] as f32;
        s[H_BRASS_RATE] = self.city[1] as f32 * 36.0; // per minute
        s[H_INGOT_RATE] = self.city[0] as f32 * 18.0; // per minute
        s[H_WAVE_TOTAL] = self.spawn_queue.len() as f32;
        s[H_BOSS] = if self.boss_wave { 1.0 } else { 0.0 };
        s[H_PATH_STEPS] = self.path_len as f32;
        s[H_CAN_CALL] = if self.phase == 0 { 1.0 } else { 0.0 };
        s[H_REPAIR_COST] = repair_cost();
        s[H_CITY_MAX] = 3.0;
        s[H_MAP] = self.map as f32;
        s[H_RAID] = self.threat as f32;
        s[H_PATH_COUNT] = self.path_pts.len() as f32;
        s[H_WORLD_FACE] = self.world.face as f32;
        s[H_WORLD_X] = self.world.x as f32;
        s[H_WORLD_Z] = self.world.z as f32;
        s[H_WORLD_REGION] = region as f32;
        s[H_WORLD_REGIONS] = self.stream_count as f32;
        s[H_SEASON] = season as f32;
        s[H_SEASON_PROGRESS] = season_progress;
        s[H_WORLD_KM] = WORLD_KM_ENGINE as f32;
        s[H_STREAM_EPOCH] = self.stream_epoch as f32;
        s[H_LOD] = chunk.lod as f32;
        s[H_CHUNKS] = self.chunk_count as f32;
        s[H_CHUNK] = self.chunk_index as f32;
        s[H_CHUNK_ACTIVE] = chunk_active as f32;
        s[H_CHUNK_EPOCH] = self.chunk_epoch as f32;

        for (i, t) in self.towers.iter().take(MAX_TOWERS).enumerate() {
            let b = TOWER_BASE + i * TOWER_STRIDE;
            let (dmg, range, rate, _) = tower_stats(t.kind, t.level);
            let dmg = dmg
                * (1.0
                    + self.city[2] as f32 * 0.07
                    + self.exp_relics[0] as f32 * 0.06
                    + self.shells.min(40.0) * 0.01);
            s[b] = wx(t.gx);
            s[b + 1] = wz(t.gz);
            s[b + 2] = t.kind as f32;
            s[b + 3] = t.level as f32;
            s[b + 4] = t.cd;
            s[b + 5] = range;
            s[b + 6] = dmg;
            s[b + 7] = rate;
            s[b + 8] = t.angle;
            s[b + 9] = t.id as f32;
            s[b + 10] = t.spent;
            s[b + 11] = t.gx as f32;
            s[b + 12] = t.gz as f32;
        }
        for (i, e) in self.enemies.iter().take(MAX_ENEMIES).enumerate() {
            let b = ENEMY_BASE + i * ENEMY_STRIDE;
            s[b] = e.x;
            s[b + 1] = e.z;
            s[b + 2] = e.hp.max(0.0);
            s[b + 3] = e.max_hp;
            s[b + 4] = e.kind as f32;
            s[b + 5] = (e.flying as u8 as f32) + if e.kind == 4 { 2.0 } else { 0.0 };
            s[b + 6] = e.slow;
            s[b + 7] = e.progress;
            s[b + 8] = e.angle;
            s[b + 9] = e.id as f32;
        }
        for (i, p) in self.projectiles.iter().take(MAX_PROJ).enumerate() {
            let b = PROJ_BASE + i * PROJ_STRIDE;
            s[b] = p.x;
            s[b + 1] = p.z;
            s[b + 2] = p.sx;
            s[b + 3] = p.sz;
            s[b + 4] = p.tx;
            s[b + 5] = p.tz;
            s[b + 6] = p.ttl;
            s[b + 7] = p.total;
            s[b + 8] = p.kind as f32;
        }
        for (i, f) in self.fx.iter().take(MAX_FX).enumerate() {
            let b = FX_BASE + i * FX_STRIDE;
            s[b] = f.x1;
            s[b + 1] = f.z1;
            s[b + 2] = f.x2;
            s[b + 3] = f.z2;
            s[b + 4] = f.ttl;
            s[b + 5] = f.total;
            s[b + 6] = f.kind as f32;
            s[b + 7] = f.width;
        }
        for (i, (x, z)) in self.path_pts.iter().take(MAX_PATH_PTS).enumerate() {
            s[PATH_BASE + i * 2] = *x;
            s[PATH_BASE + i * 2 + 1] = *z;
        }
    }

    fn save_bytes(&mut self) -> &[u8] {
        let mut w = Vec::with_capacity(4608);
        w.extend_from_slice(b"BMG1");
        w.push(9); // save format
        w.push(self.map);
        w.push(self.threat);
        w.extend_from_slice(&self.wave_bonus.to_le_bytes());
        w.extend_from_slice(&self.seed.to_le_bytes());
        w.extend_from_slice(&self.rng.to_le_bytes());
        for v in [self.brass, self.ingots, self.core, self.core_max] {
            w.extend_from_slice(&v.to_le_bytes());
        }
        w.extend_from_slice(&self.wave.to_le_bytes());
        w.push(self.phase);
        w.extend_from_slice(&self.countdown.to_le_bytes());
        w.extend_from_slice(&self.sim_ms.to_le_bytes());
        w.extend_from_slice(&self.score.to_le_bytes());
        w.extend_from_slice(&self.kills.to_le_bytes());
        w.extend_from_slice(&self.city);
        w.extend_from_slice(&self.next_id.to_le_bytes());
        w.extend_from_slice(&self.spawn_interval.to_le_bytes());
        w.extend_from_slice(&self.spawn_timer.to_le_bytes());
        w.extend_from_slice(&(self.spawn_index as u32).to_le_bytes());
        w.push(self.boss_wave as u8);
        w.extend_from_slice(&(self.spawn_queue.len() as u16).to_le_bytes());
        for k in &self.spawn_queue {
            w.push(*k);
        }
        for map in 0..MAP_COUNT {
            let list = if map == self.map as usize {
                &self.towers
            } else {
                &self.stored[map]
            };
            w.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for t in list {
                push_tower(&mut w, t);
            }
        }
        w.extend_from_slice(&(self.enemies.len() as u16).to_le_bytes());
        for e in &self.enemies {
            w.push(e.kind);
            w.push((e.flying as u8) | ((e.leaked as u8) << 1));
            for v in [
                e.hp, e.max_hp, e.x, e.z, e.speed, e.slow, e.slow_t, e.bounty, e.armor, e.angle,
                e.progress,
            ] {
                w.extend_from_slice(&v.to_le_bytes());
            }
            w.push(e.leak);
            w.extend_from_slice(&e.id.to_le_bytes());
        }
        w.extend_from_slice(&(self.projectiles.len() as u16).to_le_bytes());
        for p in &self.projectiles {
            w.push(p.kind);
            for v in [
                p.x, p.z, p.sx, p.sz, p.tx, p.tz, p.ttl, p.total, p.dmg, p.slow,
            ] {
                w.extend_from_slice(&v.to_le_bytes());
            }
        }
        w.extend_from_slice(&(self.fx.len() as u16).to_le_bytes());
        for f in &self.fx {
            w.push(f.kind);
            for v in [f.x1, f.z1, f.x2, f.z2, f.ttl, f.total, f.width] {
                w.extend_from_slice(&v.to_le_bytes());
            }
        }
        // Format 5 block. Everything above is byte-for-byte format 4, so an
        // older reader can still open the economy and battle state.
        w.extend_from_slice(&self.shells.to_le_bytes());
        w.push(self.exp_active as u8);
        w.push(self.exp_contract);
        w.push(self.exp_leg);
        w.push(self.exp_relics[0]);
        w.push(self.exp_relics[1]);
        w.push(self.exp_relics[2]);
        w.push(self.discoveries);
        w.push(self.exp_result);
        for v in [
            self.eco.soil,
            self.eco.water,
            self.eco.veg,
            self.eco.prey[0],
            self.eco.prey[1],
            self.eco.prey[2],
            self.eco.pred[0],
            self.eco.pred[1],
            self.eco.scav,
            self.eco.acc,
            self.eco.cause_t,
        ] {
            w.extend_from_slice(&v.to_le_bytes());
        }
        w.push(self.eco.cause);
        w.extend_from_slice(&self.eco.harvests.to_le_bytes());
        w.push(self.auto.enabled as u8);
        w.push(self.auto.state);
        w.extend_from_slice(&self.auto.buffer.to_le_bytes());
        w.extend_from_slice(&self.auto.progress.to_le_bytes());
        w.push(self.auto.convoy);
        w.extend_from_slice(&self.auto.convoy_t.to_le_bytes());
        w.extend_from_slice(&self.auto.convoy_load.to_le_bytes());
        w.push(self.auto.rule as u8);
        w.push(self.auto.log);
        w.extend_from_slice(&self.auto.log_t.to_le_bytes());
        w.extend_from_slice(&self.auto.produced.to_le_bytes());
        w.push(self.custom_ready as u8);
        for word in 0..4 {
            let mut bits = 0u64;
            for bit in 0..64 {
                let at = word * 64 + bit;
                if at < NCELL && self.custom_cells[at] {
                    bits |= 1u64 << bit;
                }
            }
            w.extend_from_slice(&bits.to_le_bytes());
        }
        w.extend_from_slice(&self.world_ms.to_le_bytes());
        w.push(self.world.face);
        w.push(self.world.x);
        w.push(self.world.z);
        w.extend_from_slice(&self.stream_epoch.to_le_bytes());
        w.extend_from_slice(&self.chunk_epoch.to_le_bytes());
        self.save_buf.clear();
        self.save_buf.extend_from_slice(&w);
        &self.save_buf
    }

    fn load_bytes(&mut self, bytes: &[u8]) -> i32 {
        if bytes.len() < 6
            || &bytes[0..4] != b"BMG1"
            || !(2..=9).contains(&bytes[4])
        {
            return -1;
        }
        let format = bytes[4];
        let mut start = 5usize;
        let map = if format >= 3 {
            let value = bytes[start];
            start += 1;
            value
        } else {
            0
        };
        if map as usize >= MAP_COUNT {
            return -2;
        }
        if format == 3 && map > 1 {
            return -2;
        }
        let threat = if format >= 4 {
            let value = bytes.get(start).copied().unwrap_or(0);
            let bonus = bytes
                .get(start + 1..start + 5)
                .and_then(|b| b.try_into().ok())
                .map(f32::from_le_bytes)
                .unwrap_or(1.0);
            start += 5;
            (value, bonus)
        } else {
            (0, 1.0)
        };
        struct R<'a> {
            b: &'a [u8],
            p: usize,
            ok: bool,
        }
        impl<'a> R<'a> {
            fn take(&mut self, n: usize) -> &'a [u8] {
                if self.p + n > self.b.len() {
                    self.ok = false;
                    return &[];
                }
                let out = &self.b[self.p..self.p + n];
                self.p += n;
                out
            }
            fn u8(&mut self) -> u8 {
                self.take(1).first().copied().unwrap_or(0)
            }
            fn u16(&mut self) -> u16 {
                let b = self.take(2);
                if b.len() == 2 {
                    u16::from_le_bytes([b[0], b[1]])
                } else {
                    0
                }
            }
            fn u32(&mut self) -> u32 {
                let b = self.take(4);
                if b.len() == 4 {
                    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
                } else {
                    0
                }
            }
            fn f32(&mut self) -> f32 {
                f32::from_bits(self.u32())
            }
            fn f64(&mut self) -> f64 {
                let lo = self.u32() as u64;
                let hi = self.u32() as u64;
                f64::from_bits((hi << 32) | lo)
            }
            fn u64(&mut self) -> u64 {
                let lo = self.u32() as u64;
                let hi = self.u32() as u64;
                (hi << 32) | lo
            }
        }
        let mut r = R {
            b: bytes,
            p: start,
            ok: true,
        };
        let seed = if format >= 6 { r.u64() } else { r.u32() as u64 };
        let mut fresh = Sim::new(seed);
        fresh.map = map;
        fresh.world = WorldPos::center(map);
        fresh.threat = if format >= 4 {
            threat.0.min((MAP_COUNT - 1) as u8)
        } else {
            0
        };
        fresh.wave_bonus = threat.1.max(1.0).min(2.0);
        fresh.rng = r.u32();
        fresh.brass = r.f32();
        fresh.ingots = r.f32();
        fresh.core = r.f32();
        fresh.core_max = r.f32();
        fresh.wave = r.u32().max(1);
        if format < 4 {
            fresh.threat = threat_for(fresh.wave, fresh.sub_seeds[WAVES_SUB_SEED]);
        }
        fresh.phase = r.u8().min(2);
        fresh.countdown = r.f32();
        fresh.sim_ms = r.f64();
        fresh.score = r.u32();
        fresh.kills = r.u32();
        for i in 0..4 {
            fresh.city[i] = r.u8().min(3);
        }
        fresh.next_id = r.u32().max(1);
        fresh.spawn_interval = r.f32();
        fresh.spawn_timer = r.f32();
        let spawn_index = r.u32() as usize;
        fresh.boss_wave = r.u8() != 0;

        let queue_len = r.u16() as usize;
        if queue_len > 128 {
            return -2;
        }
        for _ in 0..queue_len {
            fresh.spawn_queue.push(r.u8());
        }
        fresh.spawn_index = spawn_index.min(fresh.spawn_queue.len());

        let read_towers = |r: &mut R, count: usize| -> Option<Vec<Tower>> {
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                let kind = r.u8();
                let level = r.u8().min(2);
                let gx = r.u8() as usize;
                let gz = r.u8() as usize;
                let cd = r.f32();
                let spent = r.f32();
                let angle = r.f32();
                let id = r.u32();
                if gx >= GW || gz >= GH {
                    return None;
                }
                out.push(Tower {
                    kind,
                    level,
                    gx,
                    gz,
                    cd,
                    spent,
                    angle,
                    id,
                });
            }
            Some(out)
        };
        let set_count = if format >= 8 {
            MAP_COUNT
        } else if format >= 4 {
            3
        } else if format == 3 {
            2
        } else {
            1
        };
        let mut sets: [Vec<Tower>; MAP_COUNT] = std::array::from_fn(|_| Vec::new());
        for slot in 0..set_count {
            let count = r.u16() as usize;
            if count > MAX_TOWERS {
                return -2;
            }
            let key = if format == 3 {
                if slot == 0 {
                    map as usize
                } else {
                    1 - map as usize
                }
            } else if format == 2 {
                0
            } else {
                slot
            };
            match read_towers(&mut r, count) {
                Some(list) => sets[key] = list,
                None => return -2,
            }
        }
        fresh.towers = std::mem::replace(&mut sets[map as usize], Vec::new());
        for i in 0..MAP_COUNT {
            if i != map as usize {
                fresh.stored[i] = std::mem::replace(&mut sets[i], Vec::new());
            }
        }
        let enemy_count = r.u16() as usize;
        if enemy_count > MAX_ENEMIES {
            return -2;
        }
        for _ in 0..enemy_count {
            let kind = r.u8();
            let flags = r.u8();
            let hp = r.f32();
            let max_hp = r.f32();
            let x = r.f32();
            let z = r.f32();
            let speed = r.f32();
            let slow = r.f32();
            let slow_t = r.f32();
            let bounty = r.f32();
            let armor = r.f32();
            let angle = r.f32();
            let progress = r.f32();
            let leak = r.u8();
            let id = r.u32();
            fresh.enemies.push(Enemy {
                kind,
                hp,
                max_hp,
                x,
                z,
                speed,
                slow,
                slow_t,
                flying: flags & 1 != 0,
                leaked: flags & 2 != 0,
                bounty,
                armor,
                leak,
                id,
                angle,
                progress,
            });
        }
        let proj_count = r.u16() as usize;
        if proj_count > MAX_PROJ {
            return -2;
        }
        for _ in 0..proj_count {
            let kind = r.u8();
            let x = r.f32();
            let z = r.f32();
            let sx = r.f32();
            let sz = r.f32();
            let tx = r.f32();
            let tz = r.f32();
            let ttl = r.f32();
            let total = r.f32();
            let dmg = r.f32();
            let slow = r.f32();
            fresh.projectiles.push(Projectile {
                kind,
                x,
                z,
                sx,
                sz,
                tx,
                tz,
                ttl,
                total,
                dmg,
                slow,
            });
        }
        let fx_count = r.u16() as usize;
        if fx_count > MAX_FX {
            return -2;
        }
        for _ in 0..fx_count {
            let kind = r.u8();
            let x1 = r.f32();
            let z1 = r.f32();
            let x2 = r.f32();
            let z2 = r.f32();
            let ttl = r.f32();
            let total = r.f32();
            let width = r.f32();
            fresh.fx.push(Fx {
                kind,
                x1,
                z1,
                x2,
                z2,
                ttl,
                total,
                width,
            });
        }
        let mut saved_epoch: Option<u32> = None;
        let mut saved_chunk_epoch: Option<u32> = None;
        if format >= 5 {
            fresh.shells = r.f32();
            fresh.exp_active = r.u8() != 0;
            fresh.exp_contract = r.u8().min(2);
            fresh.exp_leg = r.u8().min(EXP_LEGS);
            fresh.exp_relics[0] = r.u8().min(3);
            fresh.exp_relics[1] = r.u8().min(3);
            fresh.exp_relics[2] = r.u8().min(3);
            fresh.discoveries = r.u8();
            fresh.exp_result = r.u8().min(2);
            fresh.eco.soil = r.f32();
            fresh.eco.water = r.f32();
            fresh.eco.veg = r.f32();
            fresh.eco.prey[0] = r.f32();
            fresh.eco.prey[1] = r.f32();
            fresh.eco.prey[2] = r.f32();
            fresh.eco.pred[0] = r.f32();
            fresh.eco.pred[1] = r.f32();
            fresh.eco.scav = r.f32();
            fresh.eco.acc = r.f32();
            fresh.eco.cause_t = r.f32();
            fresh.eco.cause = r.u8().min(6);
            fresh.eco.harvests = r.u32();
            fresh.auto.enabled = r.u8() != 0;
            fresh.auto.state = r.u8().min(3);
            fresh.auto.buffer = r.f32();
            fresh.auto.progress = r.f32();
            fresh.auto.convoy = r.u8().min(1);
            fresh.auto.convoy_t = r.f32();
            fresh.auto.convoy_load = r.f32();
            fresh.auto.rule = r.u8() != 0;
            fresh.auto.log = r.u8().min(8);
            fresh.auto.log_t = r.f32();
            fresh.auto.produced = r.u32();
            fresh.custom_ready = r.u8() != 0;
            for word in 0..4 {
                let bits = r.u32() as u64 | (r.u32() as u64) << 32;
                for bit in 0..64 {
                    let at = word * 64 + bit;
                    if at < NCELL {
                        fresh.custom_cells[at] = bits & (1u64 << bit) != 0;
                    }
                }
            }
            if format >= 7 {
                fresh.world_ms = r.f64().max(0.0);
            }
            if format >= 8 {
                fresh.world.face = r.u8().min((FACE_COUNT - 1) as u8);
                fresh.world.x = r.u8().min((FACE_SIDE - 1) as u8);
                fresh.world.z = r.u8().min((FACE_SIDE - 1) as u8);
                saved_epoch = Some(r.u32());
                fresh.map = fresh.world.face;
            }
            if format >= 9 {
                saved_chunk_epoch = Some(r.u32());
            }
            if fresh.core_max > 0.0 {
                fresh.core_max = 20.0
                    + fresh.city[3] as f32 * 4.0
                    + fresh.exp_relics[2] as f32;
                fresh.core = fresh.core.min(fresh.core_max).max(0.0);
            }
        }
        if !r.ok {
            return -2;
        }
        fresh.recompute();
        fresh.recompute_stream();
        if let Some(epoch) = saved_epoch {
            fresh.stream_epoch = epoch;
        }
        if let Some(epoch) = saved_chunk_epoch {
            fresh.chunk_epoch = epoch;
        }
        fresh.fill_snapshot();
        *self = fresh;
        0
    }

    fn preview_count(&self, kind: u8) -> u32 {
        self.seasonal_composition(self.wave)
            .iter()
            .filter(|k| **k == kind)
            .count() as u32
    }
}

fn push_tower(w: &mut Vec<u8>, t: &Tower) {
    w.push(t.kind);
    w.push(t.level);
    w.push(t.gx as u8);
    w.push(t.gz as u8);
    for v in [t.cd, t.spent, t.angle] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(&t.id.to_le_bytes());
}

thread_local! {
    static SIM: RefCell<Sim> = RefCell::new(Sim::new(0x5EED_1234));
}

fn with_sim<T>(f: impl FnOnce(&mut Sim) -> T) -> T {
    SIM.with(|cell| {
        let mut sim = cell.borrow_mut();
        f(&mut sim)
    })
}

#[no_mangle]
pub extern "C" fn sim_version() -> u32 {
    1
}

#[no_mangle]
pub extern "C" fn sim_init(seed: u32) {
    with_sim(|s| {
        let cells = s.custom_cells;
        let ready = s.custom_ready;
        *s = Sim::new(seed as u64);
        s.custom_cells = cells;
        s.custom_ready = ready;
    });
}

#[no_mangle]
pub extern "C" fn sim_init64(lo: u32, hi: u32) {
    with_sim(|s| {
        let cells = s.custom_cells;
        let ready = s.custom_ready;
        *s = Sim::new(((hi as u64) << 32) | lo as u64);
        s.custom_cells = cells;
        s.custom_ready = ready;
    });
}

#[no_mangle]
pub extern "C" fn sim_seed_lo() -> u32 {
    with_sim(|s| s.seed as u32)
}

#[no_mangle]
pub extern "C" fn sim_seed_hi() -> u32 {
    with_sim(|s| (s.seed >> 32) as u32)
}

#[no_mangle]
pub extern "C" fn sim_sub_seed_lo(index: u32) -> u32 {
    with_sim(|s| s.sub_seeds.get(index as usize).copied().unwrap_or(0) as u32)
}

#[no_mangle]
pub extern "C" fn sim_sub_seed_hi(index: u32) -> u32 {
    with_sim(|s| {
        (s.sub_seeds.get(index as usize).copied().unwrap_or(0) >> 32) as u32
    })
}

#[no_mangle]
pub extern "C" fn sim_clock(field: u32) -> f64 {
    with_sim(|s| s.clock_field(field))
}

#[no_mangle]
pub extern "C" fn sim_world_travel(face: u32) -> i32 {
    with_sim(|s| s.switch_map(face as u8))
}

#[no_mangle]
pub extern "C" fn sim_world_step(dx: i32, dz: i32) -> i32 {
    with_sim(|s| s.world_step(dx, dz))
}

#[no_mangle]
pub extern "C" fn sim_world_field(field: u32) -> f32 {
    with_sim(|s| s.world_field(field))
}

#[no_mangle]
pub extern "C" fn sim_world_region_count() -> u32 {
    with_sim(|s| s.stream_count as u32)
}

#[no_mangle]
pub extern "C" fn sim_world_region(index: u32, field: u32) -> f32 {
    with_sim(|s| {
        let Some(id) = s.stream.get(index as usize).copied() else {
            return 0.0;
        };
        let face = (id / 64) as u8;
        let region = (id % 64) as u8;
        match field {
            0 => face as f32,
            1 => region as f32,
            2 => (region as u32 % REGIONS_PER_AXIS) as f32,
            3 => (region as u32 / REGIONS_PER_AXIS) as f32,
            _ => 0.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_world_point(face: u32, x: u32, z: u32, axis: u32) -> f32 {
    with_sim(|_| {
        let p = world_point(face as u8, x as u8, z as u8);
        p[axis.min(2) as usize] as f32
    })
}

#[no_mangle]
pub extern "C" fn sim_world_km() -> f64 {
    WORLD_KM_ENGINE
}

#[no_mangle]
pub extern "C" fn sim_world_cell_km() -> f64 {
    FACE_CELL_KM
}

#[no_mangle]
pub extern "C" fn sim_season() -> u32 {
    with_sim(|s| s.season() as u32)
}

#[no_mangle]
pub extern "C" fn sim_step(ms: u32) {
    with_sim(|s| {
        s.advance_clock(ms.min(1000) as f64);
        let total = (ms.min(1000) as f32) / 1000.0;
        let mut left = total;
        while left > 0.0001 {
            let dt = left.min(0.033);
            s.tick(dt);
            left -= dt;
        }
    });
}

#[no_mangle]
pub extern "C" fn sim_place(gx: u32, gz: u32, kind: u32) -> i32 {
    with_sim(|s| s.place(gx as usize, gz as usize, kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_can_place(gx: u32, gz: u32, kind: u32) -> i32 {
    with_sim(|s| s.can_place(gx as usize, gz as usize, kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_upgrade(index: u32) -> i32 {
    with_sim(|s| s.upgrade(index as usize))
}

#[no_mangle]
pub extern "C" fn sim_sell(index: u32) -> i32 {
    with_sim(|s| s.sell(index as usize))
}

#[no_mangle]
pub extern "C" fn sim_city(kind: u32) -> i32 {
    with_sim(|s| s.build_city(kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_repair() -> i32 {
    with_sim(|s| s.repair())
}

#[no_mangle]
pub extern "C" fn sim_call_wave() -> i32 {
    with_sim(|s| s.start_wave())
}

#[no_mangle]
pub extern "C" fn sim_wave_active() -> i32 {
    with_sim(|s| i32::from(s.phase == 1))
}

/// The director round index, exactly the wave the composition was built from.
#[no_mangle]
pub extern "C" fn sim_round_index() -> i32 {
    with_sim(|s| s.wave as i32)
}

/// Spawns still queued for this round, from the director own queue and index.
#[no_mangle]
pub extern "C" fn sim_round_pending() -> i32 {
    with_sim(|s| s.spawn_queue.len().saturating_sub(s.spawn_index) as i32)
}

#[no_mangle]
pub extern "C" fn sim_snapshot_len() -> u32 {
    SNAP_LEN as u32
}

#[no_mangle]
pub extern "C" fn sim_snapshot_ptr() -> *const f32 {
    with_sim(|s| {
        s.fill_snapshot();
        s.snap.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_count() -> u32 {
    with_sim(|s| s.chunk_count as u32)
}

#[no_mangle]
pub extern "C" fn sim_chunk(index: u32, field: u32) -> f32 {
    with_sim(|s| {
        if index as usize >= s.chunk_count {
            return -1.0;
        }
        let c = s.chunks[index as usize];
        match field {
            0 => c.face as f32,
            1 => c.qx as f32,
            2 => c.qz as f32,
            3 => c.lod as f32,
            4 => c.ring as f32,
            5 => c.height,
            6 => c.qx as f32 * CHUNK_CELLS as f32,
            7 => c.qz as f32 * CHUNK_CELLS as f32,
            8 => if c.active { 1.0 } else { 0.0 },
            9 => c.skirt as f32,
            _ => -1.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_current(field: u32) -> f32 {
    with_sim(|s| {
        let c = s.chunks[s.chunk_index as usize];
        match field {
            0 => s.chunk_index as f32,
            1 => c.face as f32,
            2 => c.qx as f32,
            3 => c.qz as f32,
            4 => c.lod as f32,
            5 => c.height,
            _ => -1.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_lod(face: u32, qx: u32, qz: u32) -> u32 {
    with_sim(|s| {
        if face > 5 || qx >= CHUNKS_PER_AXIS as u32 || qz >= CHUNKS_PER_AXIS as u32 {
            return 255;
        }
        s.chunk_lod_at(face as u8, qx as u8, qz as u8) as u32
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_height(face: u32, qx: u32, qz: u32) -> f32 {
    with_sim(|s| {
        if face > 5 || qx >= CHUNKS_PER_AXIS as u32 || qz >= CHUNKS_PER_AXIS as u32 {
            return -1.0;
        }
        s.chunk_height(face as u8, qx as u8, qz as u8)
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_id_lo(face: u32, qx: u32, qz: u32) -> u32 {
    with_sim(|s| {
        if face > 5 || qx >= CHUNKS_PER_AXIS as u32 || qz >= CHUNKS_PER_AXIS as u32 {
            return 0;
        }
        s.chunk_hash(face as u8, qx as u8, qz as u8) as u32
    })
}

#[no_mangle]
pub extern "C" fn sim_chunk_id_hi(face: u32, qx: u32, qz: u32) -> u32 {
    with_sim(|s| {
        if face > 5 || qx >= CHUNKS_PER_AXIS as u32 || qz >= CHUNKS_PER_AXIS as u32 {
            return 0;
        }
        (s.chunk_hash(face as u8, qx as u8, qz as u8) >> 32) as u32
    })
}

#[no_mangle]
pub extern "C" fn sim_cell_state(gx: u32, gz: u32) -> i32 {
    with_sim(|s| {
        let (gx, gz) = (gx as usize, gz as usize);
        if gx >= GW || gz >= GH {
            return 5;
        }
        if gx == ENTRY_X && gz == ENTRY_Z {
            return 2;
        }
        if gx == CORE_X && gz == CORE_Z {
            return 3;
        }
        if s.terrain_at(s.map, gx, gz) {
            return 1;
        }
        if s.tower_index(gx, gz).is_some() {
            return 4;
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn sim_tower_at(gx: u32, gz: u32) -> i32 {
    with_sim(|s| match s.tower_index(gx as usize, gz as usize) {
        Some(i) => i as i32,
        None => -1,
    })
}

#[no_mangle]
pub extern "C" fn sim_tower_cost(kind: u32) -> f32 {
    tower_cost(kind as u8)
}

#[no_mangle]
pub extern "C" fn sim_tower_info(index: u32, field: u32) -> f32 {
    with_sim(|s| {
        let i = index as usize;
        if i >= s.towers.len() {
            return -1.0;
        }
        let t = &s.towers[i];
        let (dmg, range, rate, slow) = tower_stats(t.kind, t.level);
        match field {
            0 => dmg,
            1 => range,
            2 => rate,
            3 => slow,
            4 => t.spent,
            5 => upgrade_brass(t.level),
            6 => upgrade_ingots(t.level),
            7 => t.level as f32,
            8 => t.kind as f32,
            9 => t.cd,
            _ => -1.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_sell_value(index: u32) -> f32 {
    with_sim(|s| {
        let i = index as usize;
        if i >= s.towers.len() {
            return 0.0;
        }
        (s.towers[i].spent * 0.6).round()
    })
}

#[no_mangle]
pub extern "C" fn sim_city_cost(kind: u32, level: u32, ingots: u32) -> f32 {
    with_sim(|s| {
        let (b, i) = s.city_cost(kind as u8, level as usize);
        if ingots == 1 {
            i
        } else {
            b
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_repair_cost_value() -> f32 {
    repair_cost()
}

#[no_mangle]
pub extern "C" fn sim_enemy_info(kind: u32, field: u32) -> f32 {
    let (hp, speed, bounty, armor, leak, flying) = enemy_base(kind as u8);
    match field {
        0 => hp,
        1 => speed,
        2 => bounty,
        3 => armor,
        4 => leak as f32,
        5 => flying as u8 as f32,
        _ => 0.0,
    }
}

#[no_mangle]
pub extern "C" fn sim_preview_count(kind: u32) -> u32 {
    with_sim(|s| s.preview_count(kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_save_len() -> u32 {
    with_sim(|s| s.save_bytes().len() as u32)
}
#[no_mangle]
pub extern "C" fn sim_switch_map(map: u32) -> i32 {
    with_sim(|s| s.switch_map(map as u8))
}

#[no_mangle]
pub extern "C" fn sim_map_tower_count(map: u32) -> u32 {
    with_sim(|s| {
        let map = map as usize;
        if map >= MAP_COUNT {
            return 0;
        }
        if map == s.map as usize {
            s.towers.len() as u32
        } else {
            s.stored[map].len() as u32
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_track_cost(from: u32, to: u32) -> i32 {
    if from as usize >= MAP_COUNT || to as usize >= MAP_COUNT {
        return -1;
    }
    TRACK_COST[from as usize][to as usize]
}

#[no_mangle]
pub extern "C" fn sim_save_ptr() -> *const u8 {
    with_sim(|s| {
        s.save_bytes();
        s.save_buf.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_load(ptr: *const u8, len: u32) -> i32 {
    if ptr.is_null() || len == 0 || len > 1_000_000 {
        return -1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    with_sim(|s| s.load_bytes(bytes))
}

#[no_mangle]
pub extern "C" fn sim_preview_place(gx: u32, gz: u32, kind: u32) -> i32 {
    with_sim(|s| s.preview_place(gx as usize, gz as usize, kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_preview_len() -> i32 {
    with_sim(|s| s.preview_cells.len() as i32)
}

#[no_mangle]
pub extern "C" fn sim_preview_cell(index: u32, axis: u32) -> i32 {
    with_sim(|s| {
        let i = index as usize;
        if i >= s.preview_cells.len() {
            return -1;
        }
        let (x, z) = s.preview_cells[i];
        if axis == 1 { z as i32 } else { x as i32 }
    })
}

#[no_mangle]
static PROD_FAULTS: [&str; 7] = [
    "running",
    "starved",
    "blocked",
    "unpowered",
    "overloaded",
    "damaged",
    "not built",
];

#[no_mangle]
pub extern "C" fn sim_prod_fault_count() -> u32 {
    7
}

#[no_mangle]
pub extern "C" fn sim_prod_fault_len(code: u32) -> u32 {
    if code as usize >= PROD_FAULTS.len() {
        return 0;
    }
    PROD_FAULTS[code as usize].len() as u32
}

#[no_mangle]
pub extern "C" fn sim_prod_fault_ptr(code: u32) -> *const u8 {
    if code as usize >= PROD_FAULTS.len() {
        return std::ptr::null();
    }
    PROD_FAULTS[code as usize].as_ptr()
}

static PROD_NAMES: [&str; 6] = [
    "Mine",
    "Power Plant",
    "Factory",
    "Storage",
    "Repair Depot",
    "Research Lab",
];

#[no_mangle]
pub extern "C" fn sim_prod_count() -> u32 {
    6
}

#[no_mangle]
pub extern "C" fn sim_prod_name_len(i: u32) -> u32 {
    if i >= 6 {
        return 0;
    }
    PROD_NAMES[i as usize].len() as u32
}

#[no_mangle]
pub extern "C" fn sim_prod_name_ptr(i: u32) -> *const u8 {
    if i >= 6 {
        return std::ptr::null();
    }
    PROD_NAMES[i as usize].as_ptr()
}

#[no_mangle]
pub extern "C" fn sim_prod_info(i: u32, field: u32) -> f32 {
    with_sim(|s| {
        let i = i as usize;
        if i >= 6 {
            return -1.0;
        }
        match field {
            0 => s.prod_level[i] as f32,
            1 => s.prod_state[i] as f32,
            2 => s.prod_workers[i] as f32,
            3 => s.prod_ore,
            4 => s.prod_energy,
            5 => s.prod_goods,
            6 => s.prod_research,
            7 => s.prod_damage[i],
            8 => s.prod_cap(),
            9 => s.prod_link_cap(),
            10 => s.prod_reserved,
            _ => -1.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_prod_build(i: u32) -> i32 {
    with_sim(|s| s.prod_build(i as usize))
}

#[no_mangle]
pub extern "C" fn sim_prod_worker(i: u32, n: u32) -> i32 {
    with_sim(|s| {
        let i = i as usize;
        if i >= 6 {
            return -1;
        }
        if n > s.prod_level[i] as u32 * 2 {
            return -2;
        }
        s.prod_workers[i] = n as u8;
        0
    })
}

#[no_mangle]
pub extern "C" fn sim_prod_damage(i: u32, amount: f32) -> i32 {
    with_sim(|s| {
        let i = i as usize;
        if i >= 6 {
            return -1;
        }
        s.prod_damage[i] = (s.prod_damage[i] + amount).max(0.0);
        0
    })
}

#[no_mangle]
pub extern "C" fn sim_prod_repair(i: u32) -> i32 {
    with_sim(|s| {
        let i = i as usize;
        if i >= 6 {
            return -1;
        }
        if s.prod_reserved < 4.0 {
            // No depot yet: brass pays for the repair.
            if s.brass < 15.0 {
                return -2;
            }
            s.brass -= 15.0;
        } else {
            s.prod_reserved -= 4.0;
        }
        s.prod_damage[i] = 0.0;
        0
    })
}

#[no_mangle]
pub extern "C" fn sim_prod_collect() -> f32 {
    with_sim(|s| {
        let amount = s.prod_goods;
        s.prod_goods = 0.0;
        s.brass += amount;
        amount
    })
}

#[no_mangle]
pub extern "C" fn sim_prod_step(ms: u32) -> i32 {
    with_sim(|s| {
        s.prod_step(ms as f32 / 1000.0);
        0
    })
}

#[no_mangle]
pub extern "C" fn sim_wall_count() -> i32 {
    with_sim(|s| {
        if !s.custom_ready {
            return 0;
        }
        s.custom_cells.iter().filter(|c| **c).count() as i32
    })
}

#[no_mangle]
pub extern "C" fn sim_wall_cell(index: u32, axis: u32) -> i32 {
    with_sim(|s| {
        if !s.custom_ready {
            return -1;
        }
        let mut seen = 0u32;
        for at in 0..NCELL {
            if !s.custom_cells[at] {
                continue;
            }
            if seen == index {
                let gx = at % GW;
                let gz = at / GW;
                return if axis == 1 { gz as i32 } else { gx as i32 };
            }
            seen += 1;
        }
        -1
    })
}

#[no_mangle]
pub extern "C" fn sim_route_len() -> i32 {
    with_sim(|s| s.path_cells.len() as i32)
}

#[no_mangle]
pub extern "C" fn sim_route_cell(index: u32, axis: u32) -> i32 {
    with_sim(|s| {
        let i = index as usize;
        if i >= s.path_cells.len() {
            return -1;
        }
        let (x, z) = s.path_cells[i];
        if axis == 1 { z as i32 } else { x as i32 }
    })
}

#[no_mangle]
pub extern "C" fn sim_path_steps() -> i32 {
    with_sim(|s| s.path_len)
}

#[no_mangle]
pub extern "C" fn sim_expedition(field: u32) -> f32 {
    with_sim(|s| s.expedition_field(field))
}

#[no_mangle]
pub extern "C" fn sim_expedition_start(contract: u32) -> i32 {
    with_sim(|s| s.start_expedition(contract as u8))
}

#[no_mangle]
pub extern "C" fn sim_expedition_contract(contract: u32, field: u32) -> f32 {
    with_sim(|s| {
        let c = contract.min(2) as usize;
        match field {
            0 => [30.0, 45.0, 60.0][c],
            1 => [55.0, 75.0, 110.0][c],
            2 => [3.0, 5.0, 8.0][c],
            3 => s.exp_relics[c] as f32,
            4 => ((s.discoveries >> c) & 1) as f32,
            5 => expedition_comp(c as u8, 2, 1).len() as f32,
            _ => 0.0,
        }
    })
}

#[no_mangle]
pub extern "C" fn sim_eco(field: u32) -> f32 {
    with_sim(|s| s.eco_field(field))
}

#[no_mangle]
pub extern "C" fn sim_eco_action(kind: u32) -> i32 {
    with_sim(|s| s.eco_action(kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_automation(field: u32) -> f32 {
    with_sim(|s| s.auto_field(field))
}

#[no_mangle]
pub extern "C" fn sim_automation_toggle(kind: u32) -> i32 {
    with_sim(|s| s.auto_toggle(kind as u8))
}

#[no_mangle]
pub extern "C" fn sim_convoy() -> i32 {
    with_sim(|s| s.auto_dispatch())
}

/// Bounded catch-up for a line that was already running when the tab closed.
/// Four hours is the ceiling; stock limits the rest.
#[no_mangle]
pub extern "C" fn sim_offline(seconds: u32) -> u32 {
    with_sim(|s| s.offline(seconds))
}

#[no_mangle]
pub extern "C" fn sim_import_map(ptr: *const u8, len: u32) -> i32 {
    with_sim(|s| {
        if len > 1024 {
            return -1;
        }
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
        s.import_map(bytes)
    })
}

#[no_mangle]
pub extern "C" fn sim_clear_map() -> i32 {
    with_sim(|s| s.clear_map())
}

#[no_mangle]
pub extern "C" fn sim_custom(field: u32) -> f32 {
    with_sim(|s| s.custom_field(field))
}

#[no_mangle]
pub extern "C" fn sim_wave_curve(wave: u32, field: u32) -> f32 {
    with_sim(|s| s.wave_curve(wave, field))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Sim {
        Sim::new(7)
    }

    #[test]
    fn straight_path_is_sixteen_steps() {
        let s = fresh();
        assert_eq!(s.path_len, 16);
        assert!(s.path_pts.len() >= 17);
    }

    #[test]
    fn a_tower_detours_the_route() {
        let mut s = fresh();
        s.brass = 1000.0;
        assert_eq!(s.place(8, 6, 3), 0);
        assert!(s.path_len > 16, "path {}", s.path_len);
    }

    #[test]
    fn sealing_the_core_is_refused() {
        let mut s = fresh();
        s.brass = 99_999.0;
        let mut refusals = 0;
        for gz in 0..GH {
            let code = s.place(8, gz, 0);
            if code != 0 {
                refusals += 1;
            }
        }
        assert!(refusals > 0, "a full wall must be refused");
        assert!(s.path_len >= 0, "a route must remain");
    }

    #[test]
    fn accepted_walls_never_leave_an_over_budget_route() {
        let mut s = fresh();
        s.brass = 99_999.0;
        let mut refused = 0;
        for gz in 0..GH {
            for gx in 0..GW {
                if s.place(gx, gz, 3) != 0 {
                    refused += 1;
                }
            }
        }
        assert!(refused > 0, "a sealed field must refuse placements");
        assert!(
            s.path_len >= 0 && s.path_len <= MAX_PATH,
            "path {}",
            s.path_len
        );
    }

    #[test]
    fn wave_spawns_ground_and_air() {
        let mut s = fresh();
        assert_eq!(s.start_wave(), 0);
        for _ in 0..120 {
            s.tick(0.033);
        }
        assert!(!s.enemies.is_empty());
        s.wave = 5;
        s.phase = 0;
        s.countdown = 0.0;
        assert_eq!(s.start_wave(), 0);
        for _ in 0..120 {
            s.tick(0.033);
        }
        assert!(s.enemies.iter().any(|e| e.flying));
    }

    #[test]
    fn armor_reduces_a_hit_but_not_to_zero() {
        let mut s = fresh();
        s.enemies.push(Enemy {
            kind: 2,
            hp: 100.0,
            max_hp: 100.0,
            x: 0.0,
            z: 0.0,
            speed: 1.0,
            slow: 0.0,
            slow_t: 0.0,
            flying: false,
            leaked: false,
            bounty: 1.0,
            armor: 6.0,
            leak: 1,
            id: 1,
            angle: 0.0,
            progress: 0.0,
        });
        s.hit(0, 9.0, 0.0);
        assert!((s.enemies[0].hp - 97.0).abs() < 0.01);
        s.hit(0, 9.0, 8.0);
        assert!((s.enemies[0].hp - 88.0).abs() < 0.01);
    }

    #[test]
    fn city_production_feeds_the_wallet() {
        let mut s = fresh();
        s.city[1] = 1;
        s.city[0] = 1;
        let brass = s.brass;
        let ingots = s.ingots;
        s.tick(1.0);
        assert!(s.brass > brass + 0.5);
        assert!(s.ingots > ingots + 0.2);
    }

    #[test]
    fn save_round_trip_keeps_the_battle() {
        let mut a = fresh();
        a.brass = 500.0;
        assert_eq!(a.place(6, 4, 1), 0);
        assert_eq!(a.start_wave(), 0);
        for _ in 0..60 {
            a.tick(0.033);
        }
        let bytes = a.save_bytes().to_vec();
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(a.path_len, b.path_len);
        assert_eq!(a.towers.len(), b.towers.len());
        assert_eq!(a.wave, b.wave);
        assert_eq!(a.enemies.len(), b.enemies.len());
        assert!((a.brass - b.brass).abs() < 0.001);
    }

    #[test]
    fn maps_keep_separate_towers() {
        let mut s = fresh();
        s.brass = 500.0;
        assert_eq!(s.place(8, 6, 0), 0);
        assert_eq!(s.switch_map(1), 0);
        assert_eq!(s.map, 1);
        assert!(s.towers.is_empty());
        assert_eq!(s.place(8, 6, 1), 0);
        assert_eq!(s.switch_map(2), 0);
        assert!(s.towers.is_empty());
        assert_eq!(s.place(8, 6, 2), 0);
        assert_eq!(s.switch_map(1), 0);
        assert_eq!(s.towers[0].kind, 1);
        assert_eq!(s.stored[0][0].kind, 0);
        assert_eq!(s.stored[2][0].kind, 2);
        assert_eq!(s.switch_map(0), 0);
        assert_eq!(s.map, 0);
        assert_eq!(s.towers.len(), 1);
        assert_eq!(s.towers[0].kind, 0);
    }

    #[test]
    fn tracks_cost_brass_and_refuse_a_far_hop() {
        let mut s = fresh();
        s.brass = 500.0;
        assert_eq!(s.switch_map(2), -3);
        assert_eq!(s.brass, 500.0);
        assert_eq!(s.switch_map(1), 0);
        assert_eq!(s.brass, 486.0);
        assert_eq!(s.switch_map(2), 0);
        assert_eq!(s.brass, 464.0);
        assert_eq!(s.switch_map(0), -3);
    }

    #[test]
    fn a_raid_leaks_when_the_player_is_away() {
        let mut away = fresh();
        away.threat = 1;
        away.core = 20.0;
        assert_eq!(away.start_wave(), 0);
        assert!(away.core < 20.0);
        assert_eq!(away.wave_bonus, 1.0);

        let mut home = fresh();
        home.threat = 0;
        home.core = 20.0;
        assert_eq!(home.start_wave(), 0);
        assert_eq!(home.core, 20.0);
        assert_eq!(home.wave_bonus, 1.5);
    }

    #[test]
    fn a_live_wave_keeps_its_map() {
        let mut s = fresh();
        assert_eq!(s.start_wave(), 0);
        assert_eq!(s.switch_map(1), -2);
        assert_eq!(s.map, 0);
    }

    #[test]
    fn save_round_trip_keeps_both_maps() {
        let mut a = fresh();
        a.brass = 500.0;
        a.threat = 2;
        a.wave_bonus = 1.5;
        assert_eq!(a.place(8, 6, 0), 0);
        assert_eq!(a.switch_map(1), 0);
        assert_eq!(a.place(8, 5, 2), 0);
        assert_eq!(a.switch_map(2), 0);
        assert_eq!(a.place(8, 5, 1), 0);
        let bytes = a.save_bytes().to_vec();
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(b.map, 2);
        assert_eq!(b.threat, 2);
        assert_eq!(b.wave_bonus, 1.5);
        assert_eq!(b.towers.len(), 1);
        assert_eq!(b.towers[0].kind, 1);
        assert_eq!(b.stored[0].len(), 1);
        assert_eq!(b.stored[1].len(), 1);
        assert_eq!(b.switch_map(1), 0);
        assert_eq!(b.towers[0].kind, 2);
        assert_eq!(b.switch_map(0), 0);
        assert_eq!(b.towers[0].kind, 0);
    }

    #[test]
    fn repair_refuses_at_full_health() {
        let mut s = fresh();
        assert_eq!(s.repair(), -2);
        s.core = 10.0;
        s.brass = 100.0;
        assert_eq!(s.repair(), 0);
        assert!(s.core > 10.0);
    }

    #[test]
    fn endless_waves_have_a_boss_rhythm() {
        let w10 = composition(10);
        assert!(w10.contains(&4));
        let w15 = composition(15);
        assert!(w15.contains(&4));
        let w16 = composition(16);
        assert!(!w16.is_empty());
    }

    #[test]
    fn an_expedition_pays_a_relic_after_three_legs() {
        let mut s = fresh();
        s.brass = 200.0;
        assert_eq!(s.start_expedition(0), 0);
        assert!(s.exp_active);
        assert_eq!(s.brass, 170.0);
        for leg in 0..3 {
            s.spawn_index = s.spawn_queue.len();
            s.enemies.clear();
            s.tick(0.033);
            if leg < 2 {
                assert_eq!(s.phase, 0);
                assert_eq!(s.start_wave(), 0);
            }
        }
        assert!(!s.exp_active);
        assert_eq!(s.exp_result, 1);
        assert_eq!(s.exp_relics[0], 1);
        assert_eq!(s.discoveries & 1, 1);
        assert!(s.brass > 170.0);
    }

    #[test]
    fn an_expedition_keeps_the_normal_wave_count() {
        let mut s = fresh();
        s.brass = 200.0;
        let wave = s.wave;
        assert_eq!(s.start_expedition(1), 0);
        s.spawn_index = s.spawn_queue.len();
        s.enemies.clear();
        s.tick(0.033);
        assert_eq!(s.wave, wave);
        assert!(s.exp_active);
        assert_eq!(s.phase, 0);
    }

    #[test]
    fn ecology_moves_and_keeps_a_cause() {
        let mut s = fresh();
        s.map = 1;
        let veg = s.eco.veg;
        for _ in 0..300 {
            s.tick(0.1);
        }
        assert!(s.eco.veg > 0.0 && s.eco.veg <= 100.0);
        assert!(s.eco.prey.iter().all(|p| *p >= 2.0));
        assert!(s.eco.pred.iter().all(|p| *p >= 1.0));
        assert!(s.eco.veg != veg);
        let before = s.brass;
        let pay = (8.0 + s.eco.veg * 0.14) as i32;
        assert_eq!(s.eco_action(2), pay);
        assert!(s.brass > before);
        assert_eq!(s.eco.cause, 4);
    }

    #[test]
    fn the_line_runs_blocks_and_delivers() {
        let mut s = fresh();
        s.ingots = 20.0;
        s.auto.enabled = true;
        for _ in 0..300 {
            s.tick(0.033);
        }
        assert!((1..=3).contains(&s.auto.state));
        assert!(s.auto.produced >= 4);
        if s.auto.buffer >= 1.0 && s.auto.convoy == 0 {
            assert_eq!(s.auto_dispatch(), 0);
            for _ in 0..120 {
                s.tick(0.033);
            }
            assert!(s.shells >= 4.0);
        }
    }

    #[test]
    fn offline_production_is_capped_by_stock() {
        let mut s = fresh();
        s.ingots = 3.0;
        s.auto.enabled = true;
        assert_eq!(s.offline(3600), 12);
        assert!(s.shells >= 12.0);
        assert_eq!(s.offline(3600), 0);
    }

    #[test]
    fn a_community_map_is_checked_before_it_plays() {
        let mut s = fresh();
        let mut map = vec![b'B', b'M', b'M', b'P', 1, 1, 6];
        for (gx, gz) in [(4, 2), (4, 3), (5, 2), (12, 10), (13, 10), (12, 9)] {
            map.push(gx);
            map.push(gz);
        }
        assert_eq!(s.import_map(&map), 0);
        assert!(s.custom_ready);
        assert_eq!(s.terrain_at(2, 4, 2), true);
        assert_eq!(s.clear_map(), 0);
        assert!(!s.custom_ready);
        let mut bad = vec![b'B', b'M', b'M', b'P', 1, 1, 13];
        for gz in 0..13 {
            bad.push(8);
            bad.push(gz);
        }
        assert_eq!(s.import_map(&bad), -5);
        assert!(!s.custom_ready);
    }

    #[test]
    fn a_save_keeps_the_new_frontier_state() {
        let mut a = fresh();
        a.brass = 500.0;
        a.ingots = 20.0;
        a.eco.veg = 71.0;
        a.auto.enabled = true;
        a.auto.buffer = 4.0;
        a.exp_relics[1] = 2;
        a.discoveries = 0b101;
        let bytes = a.save_bytes().to_vec();
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert!((b.eco.veg - 71.0).abs() < 0.001);
        assert!(b.auto.enabled);
        assert_eq!(b.auto.buffer, 4.0);
        assert_eq!(b.exp_relics[1], 2);
        assert_eq!(b.discoveries, 0b101);
    }

    #[test]
    fn the_exact_64_bit_seed_survives_a_save() {
        let seed = 9_418_646_105_956_113_635u64;
        let mut a = Sim::new(seed);
        let bytes = a.save_bytes().to_vec();
        assert_eq!(bytes[4], 9);
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(b.seed, seed);
    }

    #[test]
    fn named_sub_seeds_are_stable_and_feed_the_wave_stream() {
        let s = Sim::new(7);
        assert_eq!(s.sub_seeds[0], 6_670_117_944_832_240_039);
        assert_eq!(s.sub_seeds[WAVES_SUB_SEED], 8_634_259_405_812_031_504);
        assert_ne!(s.sub_seeds[0], s.sub_seeds[1]);
        assert_eq!(s.rng, 3_993_002_000);
        assert_eq!(
            s.threat,
            threat_for(1, s.sub_seeds[WAVES_SUB_SEED])
        );
        assert_eq!(s.sub_seeds, Sim::new(7).sub_seeds);
        assert_ne!(s.sub_seeds, Sim::new(8).sub_seeds);
    }

    #[test]
    fn six_cube_faces_bound_the_world() {
        assert_eq!(FACE_NAMES[1], "Coldwater");
        assert!((WORLD_KM_REAL - 40_075.0).abs() < 0.001);
        assert!((WORLD_KM_ENGINE - 5_009.375).abs() < 0.001);
        let mut s = Sim::new(7);
        assert_eq!(s.world.face, 0);
        assert_eq!(s.world.x, (FACE_SIDE / 2) as u8);
        for face in 0..FACE_COUNT {
            let p = world_point(face as u8, 16, 16);
            let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            assert!((len - 1.0).abs() < 0.0001);
        }
        for _ in 0..100 {
            let _ = s.world_step(1, 0);
            assert!(s.world.x < FACE_SIDE as u8);
        }
        assert_eq!(s.world.x, FACE_SIDE as u8 - 1);
        let edge_face = s.world.face;
        assert_eq!(s.world_step(1, 0), 0);
        assert_ne!(s.world.face, edge_face);
        assert_eq!(s.world.x, FACE_SIDE as u8 - 1);
    }

    #[test]
    fn a_seam_step_crosses_and_returns() {
        let mut s = Sim::new(7);
        s.world = WorldPos {
            face: 0,
            x: FACE_SIDE as u8 - 1,
            z: 16,
        };
        s.recompute_stream();
        assert_eq!(s.world_step(1, 0), 0);
        assert_eq!(s.world.face, 4);
        assert_eq!(s.world.x, FACE_SIDE as u8 - 1);
        assert_eq!(s.world.z, 16);
        assert_eq!(s.map, 4);
        assert_eq!(s.world_step(1, 0), 0);
        assert_eq!(s.world.face, 0);
        assert_eq!(s.world.x, FACE_SIDE as u8 - 1);
        assert_eq!(s.map, 0);
    }

    #[test]
    fn stream_regions_are_unique_and_cross_a_face_seam() {
        let mut s = Sim::new(7);
        s.world = WorldPos {
            face: 0,
            x: FACE_SIDE as u8 - 1,
            z: 8,
        };
        s.recompute_stream();
        let ids = s.stream[..s.stream_count].to_vec();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), ids.len());
        assert!(ids.iter().any(|id| id / 64 != 0));
        let sig = s.stream_sig;
        assert_eq!(s.world_step(0, 1), 0);
        assert_eq!(s.world_step(0, -1), 0);
        assert_eq!(s.stream_sig, sig);
        let before = s.stream_epoch;
        s.world = WorldPos::center(1);
        s.recompute_stream();
        assert!(s.stream_epoch > before);
        assert!(s.stream[..s.stream_count].iter().all(|id| id / 64 == 1));
    }

    #[test]
    fn four_seasons_follow_the_world_clock() {
        let mut s = Sim::new(7);
        assert_eq!(s.season(), 0);
        assert_eq!(s.clock_field(4), 0.0);
        s.advance_clock(SEASON_MS / WORLD_MS_PER_REAL_MS);
        assert_eq!(s.season(), 1);
        s.advance_clock(SEASON_MS * 2.0 / WORLD_MS_PER_REAL_MS);
        assert_eq!(s.season(), 3);
        s.advance_clock(SEASON_MS / WORLD_MS_PER_REAL_MS);
        assert_eq!(s.season(), 0);
        assert!((0.0..1.0).contains(&s.clock_field(5)));
    }

    #[test]
    fn seasons_change_spawn_tables_and_ecology() {
        let mut s = Sim::new(7);
        let spring = s.seasonal_composition(5);
        let spring_hp = s.season_stats(0).0;
        s.advance_clock(SEASON_MS / WORLD_MS_PER_REAL_MS);
        let summer = s.seasonal_composition(5);
        assert_eq!(spring.len(), summer.len());
        assert_ne!(spring, summer);
        assert_ne!(spring_hp, s.season_stats(0).0);
        let water = s.eco.water;
        s.eco_tick(30.0);
        assert_ne!(s.eco.water, water);
    }

    #[test]
    fn a_save_keeps_world_and_season_state() {
        let mut a = Sim::new(41);
        a.world = WorldPos {
            face: 3,
            x: 7,
            z: 29,
        };
        a.map = 3;
        a.recompute_stream();
        a.advance_clock(SEASON_MS * 2.5 / WORLD_MS_PER_REAL_MS);
        let bytes = a.save_bytes().to_vec();
        assert_eq!(bytes[4], 9);
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(b.world.face, 3);
        assert_eq!(b.world.x, 7);
        assert_eq!(b.world.z, 29);
        assert_eq!(b.season(), a.season());
        assert_eq!(b.stream_count, a.stream_count);
        assert_eq!(b.chunk_count, a.chunk_count);
        assert_eq!(b.chunk_epoch, a.chunk_epoch);
        assert_eq!(b.stream_sig, a.stream_sig);
    }

    #[test]
    fn a_format_seven_save_still_loads() {
        let bytes = include_bytes!("../../tests/fixtures/save-v7.bin");
        let mut s = Sim::new(1);
        assert_eq!(s.load_bytes(bytes), 0);
        assert_eq!(s.world.face, 0);
        assert_eq!(s.world.x, (FACE_SIDE / 2) as u8);
        assert_eq!(s.clock_field(0), 8000.0);
        assert_eq!(s.season(), 0);
    }

    #[test]
    fn one_real_second_is_eight_world_seconds() {
        let mut s = Sim::new(7);
        s.advance_clock(1000.0);
        assert_eq!(s.clock_field(0), 8000.0);
        assert_eq!(s.clock_field(1), 1.0);
        assert_eq!(s.clock_field(2), 0.0);
        s.advance_clock(3.0 * 3600.0 * 1000.0);
        assert_eq!(s.clock_field(1), 2.0);
        assert_eq!(s.clock_field(2), 0.0);
        let stopped = s.clock_field(0);
        s.phase = 2;
        s.advance_clock(1000.0);
        assert_eq!(s.clock_field(0), stopped);
    }

    #[test]
    fn a_save_keeps_the_world_clock() {
        let mut a = Sim::new(41);
        a.advance_clock(12_345.0);
        let bytes = a.save_bytes().to_vec();
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(b.world_ms, a.world_ms);
        assert_eq!(b.world_ms, 98_760.0);
    }

    #[test]
    fn snapshot_damage_counts_each_bonus_once() {
        let mut s = fresh();
        assert_eq!(s.place(8, 6, 0), 0);
        s.city[2] = 1;
        s.exp_relics[0] = 1;
        s.shells = 10.0;
        s.fill_snapshot();
        let expected = 9.0 * (1.0 + 0.07 + 0.06 + 0.10);
        assert!((s.snap[TOWER_BASE + 6] - expected).abs() < 0.001);
    }

    #[test]
    fn the_pressure_curve_is_monotonic_and_a_bare_core_falls() {
        let s = fresh();
        let mut last = 0.0;
        let mut bosses = 0;
        for wave in 1..=30 {
            let hp = s.wave_curve(wave, 0);
            assert!(hp > last);
            last = hp;
            if s.wave_curve(wave, 3) > 0.5 {
                bosses += 1;
            }
        }
        assert!(bosses >= 4);
        let mut bare = fresh();
        while bare.phase != 2 && bare.wave <= 10 {
            bare.start_wave();
            for _ in 0..200 {
                bare.tick(0.033);
                if bare.phase == 2 {
                    break;
                }
            }
        }
        assert_eq!(bare.phase, 2);
        assert!(bare.wave <= 10);
    }

    fn at(face: u8, x: u8, z: u8) -> Sim {
        let mut s = Sim::new(7);
        s.world = WorldPos { face, x, z };
        s.recompute_stream();
        s
    }

    #[test]
    fn chunk_tree_is_a_stable_32_tile_partition() {
        assert_eq!(CHUNK_CELLS * 4, CHUNK_TILES);
        let a = at(2, 16, 16);
        assert_eq!(a.chunk_count, CHUNKS_PER_FACE);
        let mut count = [[0u8; FACE_SIDE as usize]; FACE_SIDE as usize];
        for chunk in &a.chunks[..a.chunk_count] {
            for z in 0..CHUNK_CELLS {
                for x in 0..CHUNK_CELLS {
                    count[(chunk.qz as u32 * CHUNK_CELLS + z) as usize]
                        [(chunk.qx as u32 * CHUNK_CELLS + x) as usize] += 1;
                }
            }
        }
        assert!(count.iter().all(|row| row.iter().all(|n| *n == 1)));
        let b = at(2, 16, 16);
        for i in 0..a.chunk_count {
            assert_eq!(a.chunks[i].id_lo, b.chunks[i].id_lo);
            assert_eq!(a.chunks[i].id_hi, b.chunks[i].id_hi);
            assert_eq!(a.chunks[i].height, b.chunks[i].height);
            assert_eq!(a.chunks[i].skirt, 0b1111);
        }
        let c = Sim::new(8);
        assert_ne!(a.chunks[0].id_lo, c.chunks[0].id_lo);
    }

    #[test]
    fn lod_ladder_has_named_rings_and_exact_boundaries() {
        let s = at(0, 16, 16);
        assert_eq!(s.chunk_lod_at(0, 2, 2), 0);
        assert_eq!(s.chunk_lod_at(0, 1, 2), 1);
        assert_eq!(s.chunk_lod_at(0, 3, 2), 1);
        assert_eq!(s.chunk_lod_at(0, 0, 2), 2);
        assert_eq!(s.chunk_lod_at(0, 0, 0), 2);
        assert_eq!(s.chunk_lod_at(1, 0, 0), 1);
        let edge = at(0, 0, 0);
        assert_eq!(edge.chunk_lod_at(0, 0, 0), 0);
        assert_eq!(edge.chunk_lod_at(0, 1, 0), 1);
        assert_eq!(edge.chunk_lod_at(0, 2, 0), 2);
        assert_eq!(edge.chunk_lod_at(0, 3, 3), 2);
    }

    #[test]
    fn neighbouring_chunks_share_corners_and_all_skirts() {
        let s = at(4, 12, 12);
        for qz in 0..CHUNKS_PER_AXIS as u32 {
            for qx in 0..CHUNKS_PER_AXIS as u32 {
                let chunk = s
                    .chunks
                    .iter()
                    .find(|c| c.qx == qx as u8 && c.qz == qz as u8)
                    .unwrap();
                assert_eq!(chunk.skirt, 0b1111);
                if qx + 1 < CHUNKS_PER_AXIS as u32 {
                    let right = s
                        .chunks
                        .iter()
                        .find(|c| c.qx == qx as u8 + 1 && c.qz == qz as u8)
                        .unwrap();
                    assert_eq!(
                        (chunk.qx as u32 + 1) * CHUNK_CELLS,
                        right.qx as u32 * CHUNK_CELLS
                    );
                    assert!(chunk.skirt & 0b0010 != 0);
                    assert!(right.skirt & 0b0001 != 0);
                }
                if qz + 1 < CHUNKS_PER_AXIS as u32 {
                    let below = s
                        .chunks
                        .iter()
                        .find(|c| c.qx == qx as u8 && c.qz == qz as u8 + 1)
                        .unwrap();
                    assert_eq!(
                        (chunk.qz as u32 + 1) * CHUNK_CELLS,
                        below.qz as u32 * CHUNK_CELLS
                    );
                    assert!(chunk.skirt & 0b1000 != 0);
                    assert!(below.skirt & 0b0100 != 0);
                }
            }
        }
        let a = s.chunks.iter().find(|c| c.qx == 1 && c.qz == 1).unwrap();
        let b = s.chunks.iter().find(|c| c.qx == 2 && c.qz == 1).unwrap();
        assert!(a.lod != b.lod && a.skirt != 0 && b.skirt != 0);
    }

    #[test]
    fn the_stream_chunk_set_is_equal_for_the_same_position() {
        let mut s = at(3, 9, 9);
        let first: Vec<(u8, u8, u8, u8, u32, u32)> = s.chunks[..s.chunk_count]
            .iter()
            .map(|c| (c.face, c.qx, c.qz, c.lod, c.id_lo, c.id_hi))
            .collect();
        let epoch = s.stream_epoch;
        s.recompute_stream();
        let again: Vec<(u8, u8, u8, u8, u32, u32)> = s.chunks[..s.chunk_count]
            .iter()
            .map(|c| (c.face, c.qx, c.qz, c.lod, c.id_lo, c.id_hi))
            .collect();
        assert_eq!(first, again);
        assert_eq!(epoch, s.stream_epoch);
    }

    #[test]
    fn format_eight_fixture_still_loads_and_nine_round_trips_chunks() {
        let v8 = include_bytes!("../../tests/fixtures/save-v8.bin");
        let mut old = Sim::new(1);
        assert_eq!(old.load_bytes(v8), 0);
        assert_eq!(old.world.face, 0);
        assert!(old.chunk_count >= CHUNKS_PER_FACE);
        let mut a = at(5, 20, 20);
        let bytes = a.save_bytes().to_vec();
        assert_eq!(bytes[4], 9);
        let mut b = Sim::new(1);
        assert_eq!(b.load_bytes(&bytes), 0);
        assert_eq!(b.world.face, 5);
        assert_eq!(b.world.x, 20);
        assert_eq!(b.world.z, 20);
        assert_eq!(b.chunk_count, a.chunk_count);
        assert_eq!(b.chunk_epoch, a.chunk_epoch);
        assert_eq!(b.chunks[..b.chunk_count][0].id_lo, a.chunks[..a.chunk_count][0].id_lo);
    }
}
