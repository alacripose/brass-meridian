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
