# Lane blood-package-xg2s — `mitosis-blood` Blood package over the C ABI (xg2s)

## Why

An idiomatic Blood package on top of `mitosis-rs-capi` so a Blood program can compile a component
without spawning a process and without touching a C ABI. Read the bean: `beans show
mitosis-rs-xg2s`. The C ABI crate `crates/capi` (bean 4yte) is merged into main before this lane
starts: public header `crates/capi/include/mitosis_rs.h`, library `mitosis-rs-capi` building
`libmitosis_rs_capi.so`/`.a` in `target/debug` (or `$CARGO_TARGET_DIR/debug`). C ABI contract:
`mitosis_rs_compile_lite`, `mitosis_rs_compile_ir`, `mitosis_rs_targets` (newly allocated string,
release every non-NULL result with `mitosis_rs_free`), `mitosis_rs_last_error` (newly allocated
per-thread message, release with `mitosis_rs_free`, NULL when no error), `mitosis_rs_free(NULL)`
safe, `mitosis_rs_version` static pointer never freed. Output bytes match standard CLI stdout
(exactly one trailing newline).

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test
summaries, ctx_delta for large diffs, codegraph_explore first for structural questions, raw grep
only bounded if ctx cannot answer; in opencode tools hang off execute; run codegraph sync after
edits. If no ctx tools exist, stop and report.

## Blood skill — mandatory before any .blood edit

Read the installed skill `/home/agents/.config/opencode/skills/blood/SKILL.md` (or via the opencode
`blood` skill) before writing Blood. Rules apply: `blood pkg search` / `blood map --sig` before
hand-rolling helpers, `pub`/`priv`, no `let mut`, no `match (try f())`, `blood test` inner loop,
finish with `blood check` + `blood lint`. For C FFI read `blood guide ffi` and
`blood guide packages`: `extern service C { @c_symbol("...") fn ...; }`, `Ffi { symbols: [...] }`,
`Ffi.Link` (`libs`, `lib_dirs`, `ld_flags`), `std.ffi.CStr` / `from_str` (arena), `stdlib` hooks.
Toolchain verified on this host: `blood 0.0.28` at `~/.local/bin/blood`, Clang 16+, `cc`. If
`blood` is missing stop and report instead of substituting.

## Where the code is

- C ABI header/source: `crates/capi/include/mitosis_rs.h`, `crates/capi/src/lib.rs`,
  `crates/capi/Cargo.toml`; CLI reference `target/debug/mitosis-rs`; fixture
  `testdata/typed/card.lite.tsx` (compiles to `vue` and `svelte`).
- New Blood package directory: `blood/mitosis/` (package name `mitosis` per bean scope; package
  manifest `package.blood` with `Package { name: "mitosis" }` plus ffi link config as Blood
  requires; module/source layout whatever Blood 0.0.28 needs; README/scripts in same directory).
- Sibling spike `blood/vue-emitter/` exists from another bean; do NOT touch it.

## Rules

1. **Allowed files.** Create/touch only new files under `blood/mitosis/**` (package manifest,
   Blood sources, tests, README, any helper build/test script, internal `.gitignore`). Do NOT
   modify Rust code, `crates/capi/**`, `scripts/*`, `docs/**`, `testdata/**`, `.beans/**`,
   `.github/**`, `blood/vue-emitter/**`, or adapters. If a path outside `blood/mitosis/` seems
   necessary, ask the coordinator instead of widening scope.
2. **Public API** (names/scope from the bean; adapt exact Blood namespace syntax from the
   skill/toolchain, keeping the callable surface equivalent):
   ```
   Package { name: "mitosis" }

   pub fn mitosis.compile(lite: str, target: str) -> Result<str, mitosis.Error>
   pub fn mitosis.compile_ir(ir_json: str, target: str) -> Result<str, mitosis.Error>
   pub fn mitosis.targets() -> Result<Vec<str>, mitosis.Error>
   pub fn mitosis.version() -> str
   ```
   - Wrap the raw C pointers once in one low-level module; nothing above it sees a `CPtr`.
     Every allocation freed exactly once, including on the error path: copy C string to Blood
     `str`, call `mitosis_rs_free` for compile/targets/last_error results (never free the static
     `mitosis_rs_version` pointer; `mitosis_rs_free(NULL)` is safe). Do not leak on errors;
     free the returned output pointer before returning Err if needed.
   - Error carries the message from `mitosis_rs_last_error` (copied before freeing it, never a
     generic string); when last_error is NULL use a clear fallback naming the operation. Bad
     target must produce an error naming the target (e.g. `unknown target: bogus`).
   - `compile` converts Blood str to NUL-terminated C string safely (handle interior NUL as
     error, no silent truncation); `compile_ir` same; `targets()` parses the JSON array from
     `mitosis_rs_targets` into `Vec<str>` (e.g. std.json or a robust parser; do not count
     commas in names — 21 targets, no commas expected, but still parse correctly and report
     malformed JSON as error). `version()` returns the C ABI version string as Blood str.
   - Explicitly document unported/refused cases rather than silently returning empty/default.
3. **Acceptance / tests.**
   - A Blood program/test in `blood/mitosis/` compiles `testdata/typed/card.lite.tsx` to `vue`
     and `svelte` and compares both outputs byte-for-byte against the CLI's output
     (`target/debug/mitosis-rs -t vue|svelte testdata/typed/card.lite.tsx`) for the same input,
     compared in the test (not by eye). Invoke CLI in the test or compare live against CLI
     output/fixtures produced by a test script, not stale hardcoded copies that can drift
     silently; document how `blood test` gets the fixture/library paths (relative to package
     cwd; Blood 0.0.28 discovers packages from cwd).
   - A test asserts a bad target (e.g. `"not-a-target"`) returns an error whose message names
     the target, and that the process does not abort (test continues and passes).
   - Also test `compile_ir` with IR JSON from `mitosis-rs --emit-ir testdata/typed/card.lite.tsx`
     producing byte-identical output to CLI `-t vue`/`-t svelte` if IR input works via same
     wrapper, `targets()` returns the 21 core target names, `version()` matches capi version.
   - `blood check` (from package cwd), `blood lint` clean (0 findings), `blood test` passes.
     Provide a small documented script in `blood/mitosis/` (e.g. `test.sh`) that builds
     `mitosis-rs-capi` with cargo (honoring CARGO_TARGET_DIR if set) and runs the Blood
     check/lint/test commands, so the reviewer and future users can reproduce from a clean
     checkout; the library path/linking config in `package.blood` works without machine-local
     absolute paths. If Blood's linker/runtime needs `LD_LIBRARY_PATH`/rpath for the cdylib,
     make the script handle it and document it; staticlib linking is fine too if it works
     reliably. Report exact commands and outputs.
   - README/package docs: which Blood version built against (0.0.28), how to build the C ABI
     library, how to link/run, API list, error behavior, any refused cases; "refuses nothing
     silently" means every failure path returns an explicit Err.
   - `env -u CARGO_TARGET_DIR ./scripts/check.sh` remains green (existing gate; record numbers
     and note if you had to leave CARGO_TARGET_DIR/DYLD/LD env clean). Goldens byte-identical;
     never regenerate them.
4. **Commit** English conventional prefix (`feat(blood):` / `docs(blood):`), bean id in body, do
   not push. Run `git merge main` before reporting; conflicts stop/report.

## Report

Call horch done with one short paragraph, no backticks/$(): package path/files, public API
implemented, pointer/free/error handling summary, test commands and results (blood check/lint,
blood test pass counts, byte comparison card->vue/svelte vs CLI, bad target error), README
Blood version note, gate numbers.
