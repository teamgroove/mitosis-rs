---
# mitosis-rs-ev4b
title: 'CLI: --from-ir consumes --emit-ir as filename instead of usage error'
status: completed
type: task
priority: low
created_at: 2026-12-31T19:54:59Z
updated_at: 2026-12-31T20:23:07Z
---

Review finding P3 from 9c05 from-ir-9c05: --from-ir --emit-ir -t react consumes --emit-ir as value and reports cannot read --emit-ir exit 1 instead of usage error exit 2 for missing option value/conflicting flag. Tighten parse_args.

## Summary of Changes

Closed in lane from-ir-followups-ev4b (merged into main as c50f60b; verdict pass in reviews/ev4b-from-ir-followups-ev4b.md; gate 8/8 green, 281 tests). from-ir rejects option-token/empty values with usage errors exit 2 standard/exit 1 compat while --from-ir=file supports dash-prefixed paths; roundtrip test asserts stderr bytes and explicit success/failure intent across 1365 fixture-target cases; parser edge tests added.
