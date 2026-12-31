# Lane capi-4yte — `mitosis-rs-capi` C ABI crate (4yte)

## Why

Tools that hold a component tree should link instead of spawning a process and should not
have to string-build JSX. New crate `crates/capi` exposes a small C ABI over
`mitosis-rs-core`: compile Lite source or IR JSON to any target, list targets, version,
thread-local last error, free. Read the bean: `beans show mitosis-rs-4yte`. This is not a
port; core stays the single implementation.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test
summaries, ctx_delta for large diffs, codegraph_explore first for structural questions, raw
grep only bounded if ctx cannot answer; in opencode tools hang off execute; run codegraph
sync after edits. If no ctx tools exist, stop and report.

## Where the code is

- New crate `crates/capi/` (workspace member in root `Cargo.toml`), crate lib name
  `mitosis_rs_capi`; `crate-type = ["cdylib", "staticlib", "rlib"]` (rlib lets Rust unit
  tests link the same crate).
- Core API: `mitosis_rs_core::build`, `mitosis_rs_core::codegen::{generate, TARGETS, Options}`
  (`Options::MODERN`), `mitosis_rs_core::ir::Component` (Deserialize). Codegen returns
  `Result<String, String>`; CLI semantics: stdout output has exactly one trailing newline
  (`println!("{}", code.trim_end_matches('\n'))` for standard mode), or compare exact bytes
  expected by acceptance — decide and document; the C harness compares against CLI output,
  so match CLI's emitted bytes for the same invocation (CLI `-t <target> <source>` stdout
  bytes, including its trailing newline; note CLI writes `println!`). Use standard/modern
  mode, not compat.
- `cbindgen` 0.29.4 is installed at `~/.cargo/bin/cbindgen` (on PATH). Committed header
  `crates/capi/include/mitosis_rs.h` generated from Rust declarations; config
  `crates/capi/cbindgen.toml`.
- Gate: `scripts/check.sh`; add new script `scripts/check-capi.sh` for the C harness and
  wire it into `scripts/check.sh` as a step (renumber step labels consistently, e.g.
  `0/8`..`7/8`), before the final GREEN check. Gate must still run in a fresh checkout.
- Release workflow: `.github/workflows/release.yml` build job matrix and packaging step;
  archives currently contain `mitosis-rs`, `mitosis-rs-build`, LICENSE, README.md.
- Docs with crate counts/lists: `docs/content/ARCHITECTURE.md` (says six crates, crate map,
  diagram, pipeline), `docs/content/BUILD.md` (says six crates), `README.md` if it lists
  crates. Update them for the seventh crate and mention the C ABI.
- Companion bean 9c05 (parallel lane) adds `--from-ir` and a `version` field to standard
  `--emit-ir` output. Do not depend on its files; your `compile_ir` must deserialize
  `ir::Component` from both unversioned current IR and future versioned JSON (unknown
  `version` in `Component.extra` is tolerated by `serde(flatten)`; or strip/validate it).
  Do NOT edit `crates/cli`, `crates/core`, `crates/component`, `wit/`, or
  `docs/content/ADAPTERS.md` — another lane owns them.

## Rules

1. **Allowed files.** Touch only:
   - `Cargo.toml`, `Cargo.lock` (new workspace member/deps);
   - new `crates/capi/**` (Cargo.toml, build.rs only if needed, cbindgen.toml, src/**, tests/**,
     `include/mitosis_rs.h`);
   - new `scripts/check-capi.sh`, `scripts/check.sh` (only adding/wiring the capi step and
     renumbering);
   - `.github/workflows/release.yml` (build/package capi artifacts);
   - docs: `docs/content/ARCHITECTURE.md`, `docs/content/BUILD.md`, `README.md` (crate
     count/map/C ABI mention only; do not renumber docs pages or touch frontmatter orders).
   Do not touch `.beans/**`, `testdata/golden/**`, `testdata/components/**`, other crates,
   adapters, or the bundled Python wasm artifact.
2. **Exact C surface** (names and signatures from the bean):
   ```c
   char*       mitosis_rs_compile_lite(const char* source, const char* target);
   char*       mitosis_rs_compile_ir(const char* ir_json, const char* target);
   char*       mitosis_rs_targets(void);
   char*       mitosis_rs_last_error(void);
   void        mitosis_rs_free(char* p);
   const char* mitosis_rs_version(void);
   ```
   - All returned `char*` strings (from compile/targets/last_error) allocated by us, NUL
     terminated UTF-8, released by `mitosis_rs_free` except `mitosis_rs_version` returns a
     static pointer that must NOT be freed (header comment states this). `mitosis_rs_free`
     must accept NULL safely.
   - `catch_unwind(AssertUnwindSafe(...))` around every entry point; panic becomes error
     value/null + readable last_error, never unwinds across FFI. Set a panic hook or
     message capture that doesn't abort; avoid double panic. Null pointers in (`source`,
     `ir_json`, `target`, and any other input) produce error out, never null dereference.
   - `mitosis_rs_last_error` thread-local (`thread_local!` + RefCell/CString or Cell),
     cleared at start of each call; two threads must not read each other's failure. Returned
     pointer valid until next API call on same thread; document lifetime in header.
   - `mitosis_rs_targets` returns JSON array of the 21 core `codegen::TARGETS`; `version`
     returns crate version (`env!("CARGO_PKG_VERSION")`); compile unknown target returns
     null + error naming target; bad IR/bad source returns null + readable error (ideally
     naming offending field/path for IR); empty target/source handled.
   - `include/mitosis_rs.h` committed via cbindgen (no hand editing except generated
     output); header includes ownership/lifetime/null/panic contract comments.
3. **Acceptance / tests.**
   - `cargo test -p mitosis-rs-capi` covers: targets JSON length/entries, version,
     compile Lite and IR, null inputs, bad target, bad IR (missing field/invalid JSON),
     `last_error` thread isolation across two threads, `free(NULL)`, and catch_unwind
     panic path (a test can call an internal guarded helper that panics; prove no abort).
   - `crates/capi/tests/capi.c` C harness built with system `cc` via `scripts/check-capi.sh`
     (and run by `scripts/check.sh`): compiles at least two fixtures (e.g. golden counter
     and button components) to `react`, `vue`, `svelte` via `mitosis_rs_compile_lite` AND
     compares those output bytes against the CLI binary `target/debug/mitosis-rs -t <target>
     <fixture>` stdout **byte for byte** (same trailing newline). Also compile one fixture
     from IR JSON via `mitosis_rs_compile_ir` (IR obtained from `mitosis-rs --emit-ir`)
     and compare bytes to CLI output. Error path in C: bad target, bad IR, and a source
     that panics internally all return NULL with non-empty readable `last_error` and the
     process continues (exit 0). For the panic case, either use a real core-panicking
     input if one exists, or add a clearly test-only compiled hook/feature (not in the
     public header) that enters the same guard path and panics, and document it in
     `scripts/check-capi.sh`; the harness must not abort.
   - `scripts/check-capi.sh` is self-contained: builds capi via cargo (respect
     CARGO_TARGET_DIR if set, locate the produced lib), compiles and runs the C harness,
     exits non-zero on mismatch. Keep it fast (seconds; reuse cargo build if possible).
     Wire into `scripts/check.sh` so a fresh `./scripts/check.sh` runs it; report step count.
   - Release workflow: build `mitosis-rs-capi` in the build matrix for Linux and macOS
     targets (including cross/musl as appropriate; skip Windows if bundle isn't required,
     but do not break existing Windows job) and package the `libmitosis_rs_capi.so` /
     `libmitosis_rs_capi.dylib` and `libmitosis_rs_capi.a` (plus header) next to the
     binaries in the release archive. Update smoke test if appropriate so archive
     contains them; validate YAML syntax (e.g. python yaml parse if available) and keep
     existing release steps working. Do not push/publish.
   - Docs accurate: ARCHITECTURE/BUILD count seven crates with capi row/dependency arrow
     (capi -> core, serde_json), README mention if crate list exists.
4. **Gate:** `env -u CARGO_TARGET_DIR ./scripts/check.sh` green all steps (use
   `env -u CARGO_TARGET_DIR` because step 5 type checks need repo-local target/debug
   binaries; step 4 Python NOTE expected on branch). Also run
   `env -u CARGO_TARGET_DIR cargo test -p mitosis-rs-capi` and the C harness output
   summary. Goldens byte-identical; if a golden changes stop/report. Commit English
   conventional prefix (`feat(capi):`), bean id in body, no push. Run `git merge main`
   before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): crate/files added, exported
symbols/header generation, C harness fixture+target byte-comparison and panic/error
results, cargo test count, check.sh step results incl new capi step, release workflow
change and docs updates.
