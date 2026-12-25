---
# mitosis-rs-dap5
title: Java adapter for the eight-case matrix
status: completed
type: task
priority: normal
created_at: 2026-12-25T12:10:50Z
updated_at: 2026-12-25T12:12:18Z
---

Build adapters/java FFM binding + test runner, verify 8/8, commit and push.

## Summary of Changes

- Added FFM binding in adapters/java/src/mitosisrs/MitosisContext.java with targets, compile, compileProject, emitIr, close and growing 256 KiB buffer.
- Added eight-case runner in adapters/java/src/Main.java, run.sh, README.md and .gitignore.
- Verified cd adapters/java && ./run.sh passes 8/8 with exit 0.
