---
# mitosis-rs-4yte
title: 'mitosis-rs-capi: a small C ABI so tools can link instead of spawn'
status: completed
type: task
priority: high
created_at: 2026-12-31T19:45:07Z
updated_at: 2026-12-31T20:12:00Z
parent: mitosis-rs-w355
---

A tool that already holds a component tree should not have to string-build JSX for us to parse
again. Today the only input is `.lite.tsx`; `--from-ir` (bean 9c05) fixes that for processes, and
this bean fixes it for anything that links instead of spawning: design tools, agents, plugins,
Blood programs.

## Scope

New crate `crates/capi`, producing both `cdylib` and `staticlib`. The C surface, deliberately small:

```
char*       mitosis_rs_compile_lite(const char* source, const char* target);  // null on error
char*       mitosis_rs_compile_ir(const char* ir_json, const char* target);   // null on error
char*       mitosis_rs_targets(void);                                        // JSON array
char*       mitosis_rs_last_error(void);                                      // per-thread
void        mitosis_rs_free(char* p);
const char* mitosis_rs_version(void);
```

Rules that are not negotiable at a C boundary:

- `catch_unwind` around every entry point; a Rust panic must become an error value, never an
  unwind into a foreign stack.
- Every returned string is allocated by us and released by `mitosis_rs_free`; the header says so
  in the generated `.h`.
- `mitosis_rs_last_error` is thread-local, so two threads cannot read each other's failure.
- Null in, error out - never a null dereference.

## Acceptance

- `cargo test -p mitosis-rs-capi` plus a C harness (`tests/capi.c`, built with the system `cc` in a
  script that `check.sh` runs) that compiles two fixtures to react, vue and svelte and compares
  the bytes against the CLI's output for the same input. A difference fails.
- The harness also proves the error path: bad target, bad IR, and a source that panics internally
  all return null with a readable message, and nothing aborts the process.
- `include/mitosis_rs.h` is generated from the Rust declarations (cbindgen) and committed, so
  consumers see one header instead of reading Rust.
- Release workflow ships the `.so`/`.dylib` and `.a` next to the binaries for linux and macOS.

## Summary of Changes

Closed in lane capi-4yte (merged into main as 6aa9e57; verdict pass in reviews/4yte-capi-4yte.md; gate 8/8 green incl new C ABI step, 280 tests, docs build 15 pages). Added crates/capi (mitosis-rs-capi cdylib+staticlib+rlib) with exact C surface, catch_unwind/null/UTF-8 guards, thread-local last_error, cbindgen generated committed include/mitosis_rs.h, Rust tests 13 pass, C harness scripts/check-capi.sh wired step 7/8 comparing 6/6 Lite + 3/3 IR bytes vs CLI and error/panic paths; release workflow builds/packages capi libs+header for Linux/macOS; ARCHITECTURE/BUILD/README updated to seven crates. Coordinator refreshed bundled Python wasm fingerprint after merge.
