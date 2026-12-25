---
# mitosis-rs-qehx
title: 'php adapter: eight cases via C library'
status: completed
type: task
priority: normal
created_at: 2026-12-25T12:07:59Z
updated_at: 2026-12-25T12:08:41Z
---

Build adapters/php MitosisRs FFI wrapper and eight-case suite per docs/ADAPTER-TESTS.md.

## Summary of Changes

- Added adapters/php/src/MitosisRs.php: FFI wrapper around adapters/c/libmitosis.so with targets, compile, compileProject, emitIr, buffer growth on rc=1, and MitosisRsException.
- Added adapters/php/test/adapter_test.php covering all eight cases t1-t8.
- Added adapters/php/README.md and adapters/php/.gitignore.
- Verified 8/8 via php -d ffi.enable=1 test/adapter_test.php.
