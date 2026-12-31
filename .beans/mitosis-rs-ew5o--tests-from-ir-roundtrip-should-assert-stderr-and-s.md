---
# mitosis-rs-ew5o
title: 'Tests: from-ir roundtrip should assert stderr and source success'
status: completed
type: task
priority: low
created_at: 2026-12-31T19:54:59Z
updated_at: 2026-12-31T20:23:07Z
---

Review finding P3 from 9c05 from-ir-9c05: crates/cli/tests/from_ir.rs roundtrip compares only exit code+stdout; 11/1365 source-rejected cases pass solely on non-zero exit+empty stdout (stderr identical verified manually). Assert stderr equality and/or assert success when source succeeds.

## Summary of Changes

Closed in lane from-ir-followups-ev4b (merged into main as c50f60b; verdict pass in reviews/ev4b-from-ir-followups-ev4b.md; gate 8/8 green, 281 tests). from-ir rejects option-token/empty values with usage errors exit 2 standard/exit 1 compat while --from-ir=file supports dash-prefixed paths; roundtrip test asserts stderr bytes and explicit success/failure intent across 1365 fixture-target cases; parser edge tests added.
