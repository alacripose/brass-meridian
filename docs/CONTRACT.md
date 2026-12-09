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

The far field comes from `shploingus-clean` at revision `88f33a3`. Three rules are taken from that tree.

- The rung law is in `docs/lod-ladder.md`. One doubling of the cell is one rung. A rung is full at four pixels and retires at one.
- The census and merge rule is in `far_terrain.rs`. A run of cells with the same answer becomes one rectangle.
- The fragment treatment is in `LOD-0001.wgsl`. The colour mixes 35 percent toward the rung colour. The geometry lifts by the rung index.

The Rust mesher cannot be lifted as it stands. It needs a voxel octree and a 32 cubed chunk. It also needs a WGSL pipeline and a WebGPU frame.

This game runs three.js on WebGL. So the three rules are carried across, and `src/far.ts` builds the mesh in the game's own units.

The old renderer drew one tile per chunk. The far field now draws every cell of the face. Cells with the same answer merge, and the cell edges show.

The canvas reports the count in `data-far` and the cell count in `data-cells`.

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
