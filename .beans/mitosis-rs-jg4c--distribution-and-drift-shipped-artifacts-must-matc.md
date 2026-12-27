---
# mitosis-rs-jg4c
title: 'Distribution and drift: shipped artifacts must match the repo'
status: completed
type: epic
priority: high
tags:
    - distribution
    - release
created_at: 2026-12-25T18:14:09Z
updated_at: 2026-12-27T02:45:38Z
---

Three silent drifts were found on 2026-12-25: the Homebrew formula still pointed at 0.0.2 while v0.0.3 was released, adapters/python shipped a component two days older than the core, and the npm/crates/PyPI doors do not exist at all while the docs advertise some of them.

This epic collects the fixes. Children carry one lane each. Parked on purpose: GitHub Pages for the docs site (René decides when) and npm (waiting on a conversation with the Builder.io people).

## Summary of Changes

Epic children completed and merged: i52p Homebrew formula template/docs v0.0.3 with brew-formula-test and generator verification (external teamgroove/homebrew-tap push still needs TAP_TOKEN), lyqb Python bundled wasm rebuilt from current core with scripts/check-python-component.sh stale check (stencil golden/core drift tracked as mitosis-rs-xldm; CI wiring tracked as mitosis-rs-zbh1), l1l8 docs/package door matrix corrected and crate metadata/versioned core deps/npm template prepared (external npm/crates/PyPI/tap/publication blockers remain).
