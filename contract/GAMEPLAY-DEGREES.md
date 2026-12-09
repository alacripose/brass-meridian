# Gameplay degrees — the design ladder this build can actually witness

**Source lineage:** [`persistent_city_builder_tower_defense_design_analysis.md`](persistent_city_builder_tower_defense_design_analysis.md),
[`v2`](persistent_city_builder_tower_defense_design_analysis_v2.md),
[`v4`](persistent_city_builder_tower_defense_design_analysis_v4.md),
[`v5`](persistent_city_builder_tower_defense_design_analysis_v5.md), and
[`v9`](persistent_city_builder_tower_defense_design_analysis_v9.md).

This file records the meaning of the report produced by
`python tools/gameplay_degrees.py` and by the Gradle task `compileGameplayDegrees`. The report is
also written to `build/reports/gameplay-degrees.txt` on every build.

## What “degree” means here

The design documents stage implementation in **Phase 0 through Phase 8**. Phase 0 is the
evidence/world boundary; **Phases 1–8 are the gameplay degrees**. This is the documents' own
ladder, not a new score or a percentage.

`v9` adds Phase 0 and strengthens several Phase 1–8 bullets. The base, v2, v4 and v5 documents all
retain Phases 1–8. The report checks that the later document does not drop or rename a phase from
the earlier one; a dropped or renamed phase is a report error, not a silent re-mapping.

A **source witness** is a file plus a marker found in that file at build time. It answers only
“does this worktree carry the named artifact?” It is weaker than a live bot run. The report never
turns a source witness into a claim that a resident performed the gameplay.

## Current compile-time reading (2026-11-02)

Requirement counts are read from the phase bullets in v9. `held` means the named source witness
exists; `partial` means only part of the requirement is represented; the remainder are gaps.

| Degree | Phase | Requirements | Source-held | Source-partial |
|---:|---|---:|---:|---:|
| 0 | Establish the project and release evidence boundary | 5 | 1 | 2 |
| 1 | Prove the defense loop | 7 | 1 | 0 |
| 2 | Add maze maps and connected map graph | 5 | 0 | 0 |
| 3 | Add city production | 6 | 0 | 2 |
| 4 | Add modular homebase and buildcraft | 5 | 0 | 0 |
| 5 | Add expeditions, roguelite rewards, and exploration | 5 | 0 | 0 |
| 6 | Add ecology and storyteller | 5 | 0 | 0 |
| 7 | Add automation and advanced logistics | 6 | 0 | 0 |
| 8 | Endless scale and community maps | 5 | 0 | 0 |

**Summary:** 0 of 8 gameplay phases are complete; 2 of 8 have any source witness. The Phase 0
boundary reads 1 held and 2 partial of 5. These are deliberately uncomfortable numbers: a
homebase record and item routines are not a defense loop or a city-production chain.

## Ingest → training → dynamic verbs (live stores, fixture drift)

The report reads the live stores under `run/world/ensouled` and `run/stream/ledger.jsonl` through
the same readers the body uses. The committed `tools/proofs/ingest` is only a drift reference; it
can never make a live cell green. Missing live stores produce `LIVE_UNAVAILABLE` and fail the build.

```text
state   PASS
source  live tools/proofs/ingest
counts  training=2119; client=1533; frames=450; verbs=1337;
        sources=client=2043,chat=37,speech=36,wish=3; clients=Ash=2043;
        taught=wander:wander=1470,harvest_tree:harvest=63
fixture tools/proofs/ingest state=PASS
drift   DRIFT
        training_rows=1678->2119; client_rows=1097->1533; frames=445->450;
        packages_found=1->1532;
        sources=["client=1607","speech=36","chat=34","wish=1"]->["client=2043","chat=37","speech=36","wish=3"];
        clients=["Ash=1607"]->["Ash=2043"];
        skills_taught=["wander:wander=1034","harvest_tree:harvest=63"]->["wander:wander=1470","harvest_tree:harvest=63"]
        client decision=decision:Ash:2ce12455e3a7ca5c command=motor:2c24c459-3606-4ebe-b4af-752ffddab490 row_still_exists=True
        chat frame_id=frame:1338928:3 verb=wander row_still_exists=True
        wish ticket_id=ticket:2cc7a510-8995-432a-acde-41483742222e verb=harvest row_still_exists=True
client  Ash motor:2c24c459-3606-4ebe-b4af-752ffddab490 ->
        decision:Ash:2ce12455e3a7ca5c harvest_tree:harvest (client:57, stands=True);
        result=SUCCESS; library=harvest
        training run/world/ensouled/training.jsonl:703 verb_basis=client:57 accepted=True
chat    frame:1338928:3 "I will wander." -> wander (frame=wander, basis=lexicon:361,
        library_count=52)
wish    ticket:2cc7a510-8995-432a-acde-41483742222e OPEN wish=wish:ee071387:1 ->
        harvest_tree:harvest (basis=client:63, kind=client-training, expected=client:63);
        frame frame:1415720:1 wish=wish:ee071387:1 "bring me 41 oak logs" verb=bring
        (operator's request, keyed by wish id); identity=True; plan_now=wander
        decision decision:Ash:b2b9b58090705e9f method=wander:wander (client:1470) cell=0
        authorised=False; action="harvest tree" library=harvest; identity=True;
        completion=OPEN (window [1415721..1421721] is ABSENT; 1/41 cells; 1 decision(s)
        spent (first method wander:wander, cell 0), no delivery observed; plan now wander
        (replanned: nothing of that kind in sight for 600 ticks))
```

All nine path checks are `PASS`: `FileMotor` calls `TrainingLedger.clientResult`; the training
builder carries `clientResult`, `skillVerbs`, `liveVerb`, `spokenVerb` and the corpus fallback;
`FrameLedger` calls `TrainingLedger.frame`; `FrameParser` uses `ProseLogic` and `Lexicon.corpus`;
`DecisionPackage` uses `TrainingLedger.phrase` / `spokenVerb`; `WorkLedger` uses
`TrainingLedger.spokenVerb` / `basis`; `FrameLedger.recordWish` writes the `wish_id` both the frame
and the training row carry; `main.mjs` gates speech with `verbs.unattestedWords`; and `verbs.mjs`
reads `prose_verbs.tsv`. The client row and its standing package agree on
`harvest_tree:harvest` with `verb_basis=client:57`, the Node result is `SUCCESS`, and the package
`stands=True`. The chat line is attested (`unattested=[]`) and maps to `wander`.

The live wish ticket was opened by the real `/ensouled wish Ash bring me 41 oak logs` command (RCON
operator path) on the running dev server, not by a one-shot harness. The command recorded
`wish:ee071387:1` on the frame and training row; `WorkLedger.offer` put the same id on the ticket's
purpose, so the reader selects the ticket first and resolves only rows carrying that id. It is
`OPEN` (not completed; the proof does **not** claim completion), records verb `harvest`, and its
basis is `client:63`, which matches the live client-taught count. `VerbLibrary` resolves the same
action as `harvest tree`. Its one spent decision is `decision:Ash:b2b9b58090705e9f` for the
**replanned method** `wander` (`client:1470`), not the ticket's `harvest` action; the card says
`authorised=False` rather than presenting it as the action. `WorkLedger.cell` now refuses exactly
that mismatch for future tickets. The remaining gap is the open completion window with no delivery
observed (`window [1415721..1421721] is ABSENT`, `1/41` cells), not an unrecorded basis or a frame
borrowed from another wish.

The three source observations behind the nonzero counts are:

- Phase 0: `CONTEXT.md` names the persistent vocabulary; `V9_FINDINGS.md` keeps the design /
  Minecraft boundary but calls the proposal exploratory/non-final, and `WorldIdentity`/`WorldState`
  carry a save schema without explicit world-generation migration rules. Those are partial.
- Phase 1: `Homebase`, `WorldState.claimHomebase`, and `AgentManager.claimHome` give one durable
  homebase per bound agent. The fixed track, towers, enemies, wave director, base health, and
  deterministic combat tests are absent.
- Phase 3: `HarvestTreeRoutine` / `CraftRoutine` provide item gathering and crafting, and
  `PlaceBlockRoutine` / `WorkLedger.recordPlacement` provide one-block placement. Typed power and
  fluid carriers, a production graph, machine faults, repair, reserved supply, buildings, and crew
  assignment are absent.

## Precursors are not phase credit

The current bots do express lower-level gameplay. The report lists these separately:

| Precursor | What is witnessed | Why it is not a degree |
|---|---|---|
| survival | `eat_if_hungry`, `rest` | self-maintenance; no settlement defense or production |
| resource | `harvest_tree`, `make` | gathering and crafting; no factory, power, or transport chain |
| social | request/give food and storage-backed supplies | exchange between residents; no trade, faction, or city service |
| settlement | homebase record, wishes/tickets, one-block placement | not a built settlement or a production chain |
| node client | mineflayer body reading exact AXIS packages | a transport client, not a gameplay phase |

These precursors are the evidence that the residents can act at all. They do not satisfy Phases
1–8, and the report does not count them toward those phases.

## Openlock AXIS and parity

The report reads Openlock from `OPENLOCK_ROOT`, `--openlock`, or the local checkout at
`<home>\Documents\openlock`. It runs the read-only command:

```text
python tools/axis_witness.py verify --json
```

The current local store answers **`PASS`** for run `f9d5073779874de9` at commit `cb73b7b`: 14
verified cells, 0 refusals, 0 mismatches. This is a recorded AXIS run in the Openlock store, read
back by `verify`; it is still about the Openlock worktree and store, not a validation of
`dev.ensouled.axis`, the Node body, or these residents.

`tools/parity_check.py` needs an installed shell and writes its own run to the Openlock store, so
the build does **not** invoke it by default. Supplying an install path adds the optional cell:

```bash
./gradlew compileGameplayDegrees -PopenlockInstall="<home>\path\to\installed\tree"
```

Without that property the report prints `NOT_RUN` and names the missing input rather than implying
that parity passed.

## Commands

```bash
# the report alone (also written to build/reports/gameplay-degrees.txt)
./gradlew compileGameplayDegrees --no-daemon --console=plain

# the ordinary build path; compileJava depends on the report
./gradlew build --no-daemon --console=plain

# optional Openlock parity cell
./gradlew compileGameplayDegrees -PopenlockInstall="<home>\path\to\installed\tree"
```

A missing design document or Openlock checkout is reported as `ABSENT`; it does not fabricate a
phase count. The ingest cell is stricter: an empty client/chat/wish trace is `EMPTY` or `FAIL` and
fails the build rather than becoming a green cell. A malformed phase section or a witness needle
that no longer matches a requirement is an internal contract error and exits 2. Gaps in the ladder
are named but do not fail the build: the purpose of this report is to make the gap visible at
compile time, not to pretend it away.
