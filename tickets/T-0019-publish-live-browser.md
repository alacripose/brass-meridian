---
id: T-0019
title: Publish the game and prove the live page in a browser
status: open
owner: buffy
created: 2026-12-09
evidence: artifacts/receipts/publish.json
---

# Publish the game and prove the live page in a browser

The game is its own landing page. CI publishes it. A browser proves it.

## Checks

- [x] README carries the true counts and the tile play loop.
- [x] `npm run check` runs the family secrets gate and the ledger verify.
- [x] CI runs the secrets gate, the ledger verify, the scan and the gate.
- [x] CI deploys only after every check passes.
- [ ] The live address serves the build with the tile world.
- [ ] A browser shows the game loading at desktop width.
- [ ] A browser shows the game loading at phone width.
- [ ] A tap lands on a tile.
- [ ] A refusal goes dark on the brass counter.
- [ ] The family contour is on the page.

## Exit

The live address serves a build a browser has driven at both widths.
