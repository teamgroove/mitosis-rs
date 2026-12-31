# Review 4yte capi-4yte

- lane: feat/capi-4yte → not merged
- range: git diff main...feat/capi-4yte      (files touched: 14)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-31T21:05Z

## Gate, run by the reviewer itself

All commands run in `/home/agents/workspace/projects/mitosis-rs-wt/capi-4yte` at tip `c64f040` (branch `feat/capi-4yte`, merged main).

| step | command | result |
|---|---|---|
| 0/8 build | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | ok |
| 1/8 test | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (`cargo test --workspace`) | 280 passed, 0 failed (28 test binaries) |
| 2/8 clippy | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (`./scripts/clippy.sh`) | ok, 0 warnings with -D warnings |
| 3/8 goldens | `env -u CARGO_TARGET_DIR ./scripts/check.sh` (`python3 scripts/compare.py`) | 36/36 identical (IR/react/svelte/vue/html/solid, 6 fixtures each) |
| 4/8 bundled Python | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | expected NOTE off main (artifact refreshed on main) |
| 5/8 type declarations | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | ok (tsc 5.9.3, vue-tsc 5.9.3, svelte-check 4.8.2, react/solid/vue/svelte/angular) |
| 6/8 local paths | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | ok, 62 published files clean |
| 7/8 C ABI harness | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | ok: Lite 6/6 byte-equal, IR 3/3 byte-equal, error paths NULL + readable, process exit 0 |
| gate overall | `env -u CARGO_TARGET_DIR ./scripts/check.sh` | GREEN — mergeable (exit 0) |
| crate tests | `env -u CARGO_TARGET_DIR cargo test -p mitosis-rs-capi` | 13 passed, 0 failed (2 unit + 11 integration) |
| C harness direct | `env -u CARGO_TARGET_DIR ./scripts/check-capi.sh` | exit 0: version 0.0.6, targets 21, Lite 6/6, IR 3/3, bad target/bad IR/null/panic OK |
| header freshness | `cbindgen --config crates/capi/cbindgen.toml --crate mitosis-rs-capi --output /tmp/mitosis_rs_check.h` + `diff` | diff exit 0 (committed header identical to cbindgen 0.29.4 output) |
| docs build | `cd docs && npm run build` | exit 0, 15 page(s) built (node_modules symlinked from main checkout because the lane worktree has none; symlink removed afterwards) |
| workflow YAML | `python3 -c 'yaml.safe_load(open(".github/workflows/release.yml"))'` | parses; 7 jobs present |
| goldens/components | `git diff --quiet main...feat/capi-4yte -- testdata/golden testdata/components` | unchanged vs main (exit 0) |
| independent probe | Python ctypes against `target/debug/libmitosis_rs_capi.so` | version 0.0.6; NULL target → NULL + `target pointer is null`; `{}` IR → NULL + `invalid IR: missing field \`@type\``; two threads each saw only their own bad-target error |

## Acceptance (from the bean)

- [x] Exact C surface (`compile_lite`, `compile_ir`, `targets`, `last_error`, `free`, `version`) exported as cdylib+staticlib+rlib; Rust declarations and committed `crates/capi/include/mitosis_rs.h` match; cbindgen.toml owns output; cbindgen 0.29.4 re-run is byte-identical; header documents ownership, NULL/free, thread-local lifetime, panic and trailing-newline contract.
- [x] Every entry point guarded by `catch_unwind(AssertUnwindSafe(...))`; panic becomes NULL + readable `last_error` (test hook enters same guard, absent from public header and release feature set); NULL inputs/empty input bad target/bad IR return NULL with readable messages; thread-local error isolation verified by Rust test and independent ctypes two-thread probe; `free(NULL)` safe; version is static non-freed pointer.
- [x] `targets` returns JSON array of the 21 core `TARGETS`; version is crate version 0.0.6; `compile_lite` and `compile_ir` output matches CLI stdout bytes exactly including single trailing newline (C harness 6/6 Lite + 3/3 IR against real CLI stdout).
- [x] `cargo test -p mitosis-rs-capi` covers targets, version, Lite/IR compilation, IR version tolerance, null inputs, empty inputs, bad target, bad IR, thread isolation, free(NULL), panic guard (13 tests pass).
- [x] C harness `crates/capi/tests/capi.c` built via `scripts/check-capi.sh` with system `cc -std=c11 -Wall -Wextra -Werror`; compares two fixtures (counter, button) × react/vue/svelte byte-for-byte against CLI stdout, plus IR-derived compile_ir; error paths bad target, bad IR, null, panic all return NULL with readable last_error and process continues exit 0; `fatal()` exits 1 on mismatch; script honors absolute/relative `CARGO_TARGET_DIR` and verifies .so/.dylib, .a, CLI presence.
- [x] `scripts/check.sh` wires capi as step 7/8 and labels consistently 0/8..7/8; no stale /7 labels; gate green in fresh-worktree style run (`env -u CARGO_TARGET_DIR`).
- [x] Release workflow builds `mitosis-rs-capi` for Linux (gnu x86_64/aarch64, musl x86_64) and macOS (aarch64/x86_64 via cargo-zigbuild) and packages `libmitosis_rs_capi.a` + `.so`/`.dylib` + `mitosis_rs.h` next to binaries; Windows job unchanged (no capi package/artifact); musl static-only drop of cdylib documented and independently confirmed by rustc probe ("dropping unsupported crate type `cdylib` for target `x86_64-unknown-linux-musl`"); smoke test checks presence/non-empty of header, .a, .so/.dylib on non-Windows and non-musl and keeps zig format check; YAML parses and existing jobs intact.
- [x] Docs updated accurately: ARCHITECTURE.md seven crates, capi row, dependency arrow capi → core, pipeline/update-table entries; BUILD.md seven crates + capi row and C ABI paragraph; README.md mentions capi and header; docs build exits 0 with 15 pages.
- [x] Scope clean: exactly the 14 allowed files changed; no `.beans`, testdata/golden/components, other crates, adapters, bundled wasm, other docs, tracked build outputs or secrets; worktree `git status` clean before and after review runs.
- [x] Goldens byte-identical and testdata/components unchanged vs main.

## Findings

No P1, P2 or P3 findings. (Non-blocking observation: the first guarded call installs a process-global panic hook via `Once` and does not chain a previously installed host hook; this is explicitly permitted by the spec and does not affect correctness of the C ABI contract.)

## VERDICT: pass

All acceptance criteria are met, the committed header matches cbindgen 0.29.4, the gate and C harness pass with measured numbers, independent error/thread probes agree, docs build 15 pages, scope is clean, and no blocking findings exist.
