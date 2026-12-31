---
# mitosis-rs-ew5o
title: 'Tests: from-ir roundtrip should assert stderr and source success'
status: in-progress
type: task
priority: low
created_at: 2026-12-31T19:54:59Z
updated_at: 2026-12-31T20:14:18Z
---

Review finding P3 from 9c05 from-ir-9c05: crates/cli/tests/from_ir.rs roundtrip compares only exit code+stdout; 11/1365 source-rejected cases pass solely on non-zero exit+empty stdout (stderr identical verified manually). Assert stderr equality and/or assert success when source succeeds.
