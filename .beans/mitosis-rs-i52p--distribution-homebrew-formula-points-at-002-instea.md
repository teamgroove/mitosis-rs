---
# mitosis-rs-i52p
title: 'distribution: Homebrew formula points at 0.0.2 instead of v0.0.3'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T02:22:45Z
updated_at: 2026-12-27T02:23:13Z
parent: mitosis-rs-jg4c
---

Epic jg4c drift 1: packaging/homebrew/mitosis-rs.rb (tap formula template) still says version 0.0.2 while v0.0.3 is released and docs advertise brew install teamgroove/tap/mitosis-rs. Ensure the repo formula template and documented generation flow point at the current release v0.0.3 (placeholder hashes stay until tag assets exist) and that scripts/brew-formula.mjs generates the right version/SHA entries; add/verify a local check and update packaging/README.md examples if needed. Cannot push external tap from this repo; report what remains external.
