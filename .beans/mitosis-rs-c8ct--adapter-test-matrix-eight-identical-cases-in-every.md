---
# mitosis-rs-c8ct
title: 'Adapter test matrix: eight identical cases in every language integration'
status: completed
type: epic
priority: high
tags:
    - adapters
    - tests
created_at: 2026-12-25T11:40:29Z
updated_at: 2026-12-25T11:45:03Z
---

docs/ADAPTER-TESTS.md defines one matrix of eight cases (t1..t8) that every adapter in adapters/ must prove: targets, compile react, compile svelte, unknown target, invalid source, emit-ir, compile-project, compile-project error.

State before this round: python 8/8 (no case ids), c 4/8 (no compile-project in the C API), javascript 0/8 (demo only, no assertions).

Child beans carry one lane each: adapters/python, adapters/js, adapters/c. File sets are disjoint; scripts/adapters-test.sh and docs/ADAPTER-TESTS.md are orchestrator-owned and land on main before the fan-out.

Acceptance: scripts/adapters-test.sh green for all three languages, each suite naming t1..t8.



## Resolution (25.12.2026)
All three adapters prove t1..t8: python 8/8, javascript 8/8, c 8/8 (scripts/adapters-test.sh, exit 0).
Two findings from the round:
- The matrix pinned a German error phrase (`unbekanntes Ziel`); the core emits English. t4/t8 now assert the offending target name and a non-empty message. Asserting copy is not a contract.
- adapters/python shipped a component built two days before the current core and therefore hid that drift. Refreshed; a bundled wasm is an artifact and must be dated against the code it claims to test.
- The C adapter gained `compile-project` (mitosis.h/.c) and honors CARGO_TARGET_DIR in build.sh.
