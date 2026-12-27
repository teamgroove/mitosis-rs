---
# mitosis-rs-i52p
title: 'distribution: Homebrew formula points at 0.0.2 instead of v0.0.3'
status: completed
type: task
priority: high
created_at: 2026-12-27T02:22:45Z
updated_at: 2026-12-27T02:29:59Z
parent: mitosis-rs-jg4c
---

Epic jg4c drift 1: packaging/homebrew/mitosis-rs.rb (tap formula template) still says version 0.0.2 while v0.0.3 is released and docs advertise brew install teamgroove/tap/mitosis-rs. Ensure the repo formula template and documented generation flow point at the current release v0.0.3 (placeholder hashes stay until tag assets exist) and that scripts/brew-formula.mjs generates the right version/SHA entries; add/verify a local check and update packaging/README.md examples if needed. Cannot push external tap from this repo; report what remains external.

## Summary of Changes

Closed in lane brew-formula-i52p (merged into main as f595b9f; verdict pass in reviews/i52p-brew-formula-i52p.md; gate 162 tests pass, clippy 0 warnings, 36/36 goldens identical). packaging/homebrew/mitosis-rs.rb version 0.0.3 with placeholder hashes retained; packaging/README.md examples/notes updated to v0.0.3; scripts/brew-formula-test.sh added and verified template syntax, generation with explicit/inferred v0.0.3, SHA replacement, failure on incomplete sums. External remaining action: teamgroove/homebrew-tap Formula/mitosis-rs.rb must be updated to 0.0.3 with real v0.0.3 SHA256 values via release workflow homebrew-tap job/TAP_TOKEN or manual brew-formula run.
