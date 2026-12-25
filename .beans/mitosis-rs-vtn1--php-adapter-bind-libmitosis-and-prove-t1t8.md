---
# mitosis-rs-vtn1
title: 'php adapter: bind libmitosis and prove t1..t8'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-php
created_at: 2026-12-25T12:07:20Z
updated_at: 2026-12-25T12:07:20Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-php`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python (wasmtime-py), javascript (jco) and c (wasmtime C API). You build the
**PHP** adapter: it drives the same component through the C library and proves the same eight cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree to get the artefacts:
`cd adapters/c && ./build.sh` → `libmitosis.so`, `libmitosis.a`, `mitosis.h`, `vendor/wasmtime/`.
The shared object is what PHP FFI loads; its `DT_RUNPATH` already points at `vendor/wasmtime/lib`,
so no `LD_LIBRARY_PATH` is needed. This path is **proven** — it was called from PHP before this
prompt was written:

```php
$lib = FFI::cdef("
typedef struct mitosis_ctx mitosis_ctx;
mitosis_ctx *mitosis_new(void);
void mitosis_free_ctx(mitosis_ctx *ctx);
int mitosis_targets(mitosis_ctx *ctx, char *out, size_t out_len);
int mitosis_compile(mitosis_ctx *ctx, const char *source, const char *target, const char *path, char *out, size_t out_len);
const char *mitosis_last_error(mitosis_ctx *ctx);
", "/abs/path/adapters/c/libmitosis.so");
```
Resolve that path from `__DIR__`, never hardcode an absolute path.

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`
FFI cannot preprocess a header: inline only the declarations you need in the `cdef` string.

YOUR FILES (only these): everything under `adapters/php/`.

TASK
1. `adapters/php/src/MitosisRs.php` — a small class (constructor instantiates the context,
   `targets()`, `compile($source, $target, $path = null)`, `compileProject(array $files, $entry, $target)`,
   `emitIr($source)`, destructor frees). Errors become a `MitosisRsException` carrying the component
   message. Buffer sizes: compile output reaches ~64 KiB in the project case — start at 256 KiB and
   grow once on rc=1 instead of failing.
2. `adapters/php/test/adapter_test.php` — plain PHP script, no composer, no phpunit (no network
   dependency allowed). Eight cases named with their ids; print `t1 ok` … / `t4 FAIL <reason>`,
   a final `adapter php: n/8`, exit 0 only at 8/8. Assertions are exactly the matrix table.
3. `adapters/php/README.md` — requirements (php >= 8.1 with FFI), the `./build.sh` prerequisite,
   usage example, and the test command.
4. `adapters/php/.gitignore` — you decide what is build output; never commit a `.so`.
5. Verify: `cd adapters/php && php -d ffi.enable=1 test/adapter_test.php` → 8/8.
6. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/php/` and no changes to `adapters/c`.
- No PHP extensions beyond FFI, no composer packages.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: php
cases: <n>/8
command: cd adapters/php && php -d ffi.enable=1 test/adapter_test.php
exit: <0|1>
head: <git rev-parse --short HEAD>
