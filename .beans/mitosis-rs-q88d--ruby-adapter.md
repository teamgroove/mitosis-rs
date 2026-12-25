---
# mitosis-rs-q88d
title: Ruby adapter
status: completed
type: task
priority: normal
created_at: 2026-12-25T12:07:36Z
updated_at: 2026-12-25T12:08:40Z
---

Build Ruby adapter binding adapters/c libmitosis.so via Fiddle, eight-case test suite, README, commit and push.

## Summary of Changes
- Added `adapters/ruby/lib/mitosis_rs.rb`: Fiddle binding to `../c/libmitosis.so` with `MitosisRs::Context` (`targets`, `compile`, `compile_project`, `emit_ir`, `close`/`free`), `MitosisRs::Error`, 256 KiB buffer with one doubling retry.
- Added `adapters/ruby/test/adapter_test.rb`: plain Ruby t1..t8 matrix, passes 8/8.
- Added `adapters/ruby/README.md` with requirements, usage, and test command.
