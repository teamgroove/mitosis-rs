---
# mitosis-rs-ev4b
title: 'CLI: --from-ir consumes --emit-ir as filename instead of usage error'
status: in-progress
type: task
priority: low
created_at: 2026-12-31T19:54:59Z
updated_at: 2026-12-31T20:14:18Z
---

Review finding P3 from 9c05 from-ir-9c05: --from-ir --emit-ir -t react consumes --emit-ir as value and reports cannot read --emit-ir exit 1 instead of usage error exit 2 for missing option value/conflicting flag. Tighten parse_args.
