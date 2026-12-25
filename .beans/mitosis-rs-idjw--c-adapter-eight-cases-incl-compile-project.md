---
# mitosis-rs-idjw
title: 'c adapter: eight cases incl. compile-project'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-c
created_at: 2026-12-25T11:40:33Z
updated_at: 2026-12-25T11:40:33Z
parent: mitosis-rs-c8ct
---

Repo: a mitosis-rs worktree (branch `feature/adapter-tests-c`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly
component (WIT `mitosis:compiler/compile`: `compile`, `compile-project`, `emit-ir`, `targets`).
The C adapter (`adapters/c`) embeds the component and drives it through the wasmtime C API; it is
also the base layer for PHP/Ruby/Lua/Go/cgo, so its API surface is the contract for those.

READ FIRST, it is authoritative: `docs/ADAPTER-TESTS.md` — one matrix of eight cases (t1..t8)
that every language integration must prove. Do not change that file, `scripts/`, `crates/`,
`testdata/`, or any other adapter.

TODAY: `adapters/c/test.c` checks four things inline in `main()` and aborts at the first failure —
no case ids, no count, no `compile-project` at all (`mitosis.h` exposes only `compile`, `targets`,
`emit_ir`).

YOUR FILES (only these): everything under `adapters/c/`.

TASK
1. Restructure `test.c` into eight independent cases with printed ids and a pass counter.
   Output per case `t1 ok` / `t3 FAIL <reason>`, a final `adapter c: n/8`, and exit 0 only at 8/8.
   Reuse the existing `read_file` helper; the fixture stays `../../testdata/components/counter.lite.tsx`
   (the test runs from `adapters/c`).
2. Cases t1..t6 use the existing API and the matrix assertions verbatim. Keep the buffers generous
   enough for the project case and fail loudly on `MITOSIS_ERR_BUFFER_TOO_SMALL` instead of
   truncating silently.
3. Cases t7/t8 need `compile-project`. Add it to `mitosis.h`/`mitosis.c` following the shape already
   used for the other exports (`wasmtime_component_get_export_index` → `wasmtime_component_get_func`
   → lower args / lift result). Signature suggestion:
   `int mitosis_compile_project(mitosis_ctx *ctx, const char **paths, const char **sources, size_t count, const char *entry, const char *target, char *out, size_t out_len);`
   returning a JSON object/array of `{path: code}` pairs is an acceptable serialisation for the C
   layer as long as t7 can assert both output filenames and both function bodies. Document the
   format in `mitosis.h`.
   If the wasmtime C API genuinely cannot lift `list<tuple<string,string>>` (record it: exact
   function, exact error), do NOT fake t7/t8 and do NOT delete them — leave them failing with the
   concrete blocker in the message, and report it. An honest 6/8 beats an invented 8/8.
4. `build.sh` assumes the component at `target/wasm32-wasip2/release/…`. `CARGO_TARGET_DIR` is
   exported by `.lane-run.sh` to a shared cache, so that path is wrong here. Derive it as
   `"${CARGO_TARGET_DIR:-$ROOT/target}"` (and keep plain `./build.sh` working for users without
   the variable).
5. `adapters/c/README.md`: update the acceptance section — eight cases, case ids, the new function.
6. Run: `cd adapters/c && ./build.sh && ./test` (build.sh fetches wasmtime 52.0.1 into
   `vendor/wasmtime` on first run; that download is expected and may take a few minutes).
7. Commit (message in English) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/c/`. No new third-party dependencies (only wasmtime's C API).
- Do not silence a failing case by lowering the assertion.

ANSWER ONLY WITH (no prose):
adapter: c
cases: <n>/8
command: cd adapters/c && ./build.sh && ./test
exit: <0|1>
blocker: <none | one sentence>
head: <git rev-parse --short HEAD>
