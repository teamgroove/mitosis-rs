---
# mitosis-rs-l1l8
title: 'distribution: package-manager doors missing vs docs'
status: completed
type: task
priority: normal
created_at: 2026-12-27T02:22:45Z
updated_at: 2026-12-27T02:39:08Z
parent: mitosis-rs-jg4c
---

Epic jg4c drift 3: npm/crates.io/PyPI publication doors do not exist while docs advertise some of them. Audit README/docs content against packaging/README.md status; either add the missing publication/config wiring that can be done in-repo without credentials (crates metadata/version, npm package prep, docs status notes) or correct docs to stop advertising unavailable doors; report external publication blockers.

## Summary of Changes

Closed in lane doors-l1l8 (merged into main as 1415933; verdict pass in reviews/l1l8-doors-l1l8.md; gate green, goldens identical). Docs corrected (README, packaging/README door matrix, docs/content/BUILD.md) to stop advertising unavailable doors and remove stale 0.0.2; all six workspace crates got 0.0.3 metadata and versioned core path deps (core publish dry-run locally packages); npm template synced 0.0.3 unpublished; external blockers remain homebrew tap TAP_TOKEN, npm account/scope, crates.io token/core-first order, PyPI account/Trusted Publisher, WASMER_TOKEN.
