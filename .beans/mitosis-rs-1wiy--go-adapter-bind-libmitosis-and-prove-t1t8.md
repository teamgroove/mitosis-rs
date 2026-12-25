---
# mitosis-rs-1wiy
title: 'go adapter: bind libmitosis and prove t1..t8'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-go
created_at: 2026-12-25T12:07:20Z
updated_at: 2026-12-25T12:07:20Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-go`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python (wasmtime-py), javascript (jco) and c (wasmtime C API). You build the
**Go** adapter: it drives the same component through the C library (cgo) and proves the same eight
cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree:
`cd adapters/c && ./build.sh` → `libmitosis.a`, `mitosis.h`, `vendor/wasmtime/` (`include/`, `lib/`).

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_new()` / `mitosis_free_ctx(ctx)`
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`

Go 1.22 and gcc are installed. **Link statically**: `../c/libmitosis.a` plus
`../c/vendor/wasmtime/lib/libwasmtime.a` (plus `-lpthread -ldl -lm`). A static link avoids
`LD_LIBRARY_PATH` in `go test`, which is the usual reason this class of adapter "works" in a shell
and fails under the test runner. If the `.a` is genuinely absent, fall back to the shared library
and document the required `LD_LIBRARY_PATH` in the README.

YOUR FILES (only these): everything under `adapters/go/`.

TASK
1. `adapters/go/go.mod` (module path `github.com/teamgroove/mitosis-rs/adapters/go`) and
   `adapters/go/mitosis.go` — package `mitosisrs` with:
   `New() (*Ctx, error)`, `(*Ctx).Close()`, `Targets() ([]string, error)`,
   `Compile(source, target, path string) (string, error)`,
   `CompileProject(files map[string]string, entry, target string) (map[string]string, error)`,
   `EmitIR(source string) (string, error)`. Buffer: start at 256 KiB, grow once on rc=1.
   Use a `runtime.SetFinalizer` or an explicit `Close`; do not leak the context in the tests.
2. `adapters/go/mitosis_test.go` — eight subtests named with their ids
   (`t.Run("t1 targets", …)`), assertions exactly as the matrix table. Add a `TestMain` that runs
   `m.Run()` and prints `adapter go: n/8` from the pass count (count `PASS:`/subtest results or track
   with a counter in a helper), exiting non-zero unless 8/8.
3. `adapters/go/README.md` — prerequisites, `./build.sh` in `adapters/c`, build/test command, and
   the linking choice (static vs. `LD_LIBRARY_PATH`).
4. Verify: `cd adapters/go && go test ./...` → all eight subtests pass.
5. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/go/` and no changes to `adapters/c`.
- No third-party Go modules — standard library only, cgo for the C side.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: go
cases: <n>/8
command: cd adapters/go && go test ./...
exit: <0|1>
head: <git rev-parse --short HEAD>
