# Contract

The contract of record is two documents.

One is the persistent city builder tower defence design analysis, from `ala_civ_bots_prototype`.

The other is `OPENLOCK-CONFLUENT-DREAMS-INTERLINE-REV06.md`, revision 06, from `popit_base/references`. It covers OpenLock, Confluent Dreams, the Meridian and the Interline in one file.

This repo holds a copy of each under `contract/`.

`contract/MANIFEST.json` names every source file, its revision and its digest. The copy is the contract. A game change that the contract does not allow is a defect in the game.

## Why a copy

The sibling project moves. A path pin would let the contract change under this repo. The copy is fixed by digest, so a difference is visible.

## The clause set

The document states its own build order in Phase 0 to Phase 8. Those phases are the clause set. The normative sections are checked with them.

Sections 17 to 49 and Part V compare other games and describe the secure shell. They are reference, not duties for this build.

| Clause | Source | State | What is missing |
| --- | --- | --- | --- |
| I1 One control plane per owner | REV06 | Partly | The Build, Map and Intel sheets own world features. |
| I2 Popit is contextual | REV06 | Partly | The sheet opens from a dock button, not from a selected subject. |
| I3 The score is a world object | REV06 | Partly | Score sits in the top bar. |
| I4 Legible state | REV06 | Met | The reason line, the dark counter and the red plot. |
| P0 Evidence boundary | §12 Phase 0 | Partly | A save format is declared. No reference matrix of claims to artifacts. |
| P1 Defence loop | §12 Phase 1 | Met | Nothing. One core, one track, four towers, five enemies, waves, repair and route tests. |
| P2 Maze and map graph | §12 Phase 2 | Partly | Placement check and route preview exist. No strategic zoom and no tactical zoom. |
| P3 City production | §12 Phase 3 | Partly | Four works, brass and ingots, one buffer, named faults. No power, no fluids, no crew, no research lab. |
| P4 Homebase and buildcraft | §12 Phase 4 | Partly | Upgrades, armour, air counters and relics exist. No modules, blueprints or active abilities. |
| P5 Expeditions | §12 Phase 5 | Partly | Contracts, relics, a marsh and survey maps exist. No extraction and no persistent discovery log. |
| P6 Ecology and director | §12 Phase 6 | Partly | Six marsh species, soil and water, escalating waves. No creature agents, tiers or factions. |
| P7 Automation and logistics | §12 Phase 7 | Partly | Line auto toggles, one convoy and offline catch-up. No pipes, vehicles or scripting. |
| P8 Endless and community | §12 Phase 8 | Partly | Survey import is validated. No seeded regions, no editor, no long-run budget test. |
| §1 Principles | §1 | Partly | One zoom scale, and no inspectable automation rule. |
| §3.4 Threat corridor | §3.4 | Partly | Waves hold one track. Enemy roles do not pick targets. |
| §7 Architecture | §7 | Partly | Domains, a fixed tick and a save exist. No typed energy or fluid conservation. |
| §8 Taxonomies | §8 | Partly | Four towers and five enemies. No loot classes and no upgrade branches. |
| §9 Economy | §9 | Partly | Three resources and a throughput cost. No prestige and no market. |
| §10 Director | §10 | Partly | Waves escalate and continue. No pressure phases or event budget. |
| §11 Interface | §11 | Partly | Route preview and a named fault line exist. No strategic overview and no factory drill-down. |
| A7 Lifetimes and commands | ADR 0001 | Not met | The save is one image. There are no four lifetimes and no idempotency key. |

## How a clause closes

A probe or a test must show the behaviour. A ledger row must name that evidence. A clause does not close on prose.

`docs/SCOPE.md` counts the same ground in 42 areas. It is the measured inventory, not the contract.

## Fixes this pass

- The refused act names its reason in one line, under the wave bar. The short counter still goes dark and the plot still turns red.
- The reason strings are in `src/copy.ts`. They are twelve words or fewer.

## The far field

The far field is the family's own mesher, compiled to WebAssembly. There is no copy of it in this repository.

`shploingus-clean` at `52ed003` holds the crate `crates/voxel-far-wasm`. That crate includes `crates/voxel-client/src/lod.rs` and `crates/voxel-client/src/far_terrain.rs` by path. Both files are unchanged from `88f33a3`.

So the census, the tier ladder and the coarse mesh are the Rust files. `crates/voxel-far-wasm` adds only a flat `f32` quad buffer and a `wasm32` build.

`tools/build-far-wasm.mjs` builds that crate and copies it to `public/far_core.wasm`. It pins both revisions. It also refuses to build when either source file moves from `88f33a3`.

A machine without the family checkout skips the build and keeps the committed module. CI has no family tree, so it uses the module in the repository.

**State of the field, 2026-12-09.** The far field draws the heights the family
mesher reports. It uses eight tone bands from 8 m to 32 m.

The step face does not
read as a wall at 1280 wide. The field reads by tone, not by wall.

No frame measures the smallest step that shows at any zoom. A 6 m median neighbour step
would draw about 86 px of face at zoom 1.00. No such face is seen.

**Phase 1, closed 2026-12-09.** The defence loop is replayable. The bot holds rounds one to three with health left. An empty board falls by round two.

The determinism reference for seed 7 is now 95caf2e7415f97de. The old digest no longer applies because the balance changed.

## What crosses the boundary

- The quad stream crosses. Each quad is seven floats: face, slice, `u`, `v`, extent `u`, extent `v` and material.
- The thread does not cross. `FarTerrain` runs a worker on the desktop client. The browser asks for one chunk at a time and the caller schedules.
- The light band does not cross. `horizon` measures light, not geometry, and this module draws geometry.

The caller is `src/farWasm.ts`. It loads the module, calls one chunk and copies the quad buffer. `src/view.ts` turns those quads into triangles and adds the chunk.

The caller draws the roofs only. This camera looks down, so the walls and undersides of the far cuboids are never seen.

The canvas reports the chunk count in `data-far`, the chunks built in `data-chunks` and the rungs in `data-rungs`.

## The name

The project keeps its own name. The repo, the package, the module, the page title, the workflow and the deploy path stay Brass Meridian.

The document governs the world, so its words are read inside the game. The title a player reads on the start card is Confluent Dreams. `contract/MANIFEST.json` records that reading under `name_reading`.

## The interface sweep

The sweep moved the world features out of chrome and into the world. Each control plane now has one owner.

Before:

- A dock held Build, Map and Intel. Three buttons owned three planes.
- The Build sheet listed four tower cards with a price and a place button.
- The Intel sheet held the incoming list, the wave report, the score, repair, save and reset.
- The Map sheet held the expeditions, the survey boards and the survey textarea.
- The score sat in the top bar as a number.

After:

- The yard stands on the west edge. Four tower marks show the silhouette and the lamp of each tower. A tap starts a placement.
- The mend post stands south of the yard. A tap repairs the core, or names why not.
- The survey post stands north of the yard. A tap opens the one sheet that remains: the survey and the expeditions for the post.
- The score is a plate in the world, on the north trim. It reads the number and it changes as the run scores.
- The dock is gone. The top bar keeps the counters, the core bar and the system controls.

The tower sheet stays. It is Popit: tools for the subject under the tap, and it says so at its head.

**Balance, 2026-12-09.** The bot ends round three on health 4. A player weaker than the bot has little room, so the margin is thin and noted here.

**Phase 2, maze map, 2026-12-09.** A map is data: one grid in `data/maps/`, read by `tools/maze.mjs`. Placement refuses a wall with -3, and refuses a cell that leaves no route with -5. A preview call gives the route a tower would make before it is bought.

The map graph and the zoom are not built yet.
