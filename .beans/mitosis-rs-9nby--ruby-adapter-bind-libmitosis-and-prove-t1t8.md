---
# mitosis-rs-9nby
title: 'ruby adapter: bind libmitosis and prove t1..t8'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-ruby
created_at: 2026-12-25T12:07:20Z
updated_at: 2026-12-25T12:07:20Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-ruby`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python (wasmtime-py), javascript (jco) and c (wasmtime C API). You build the
**Ruby** adapter: it drives the same component through the C library and proves the same eight cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree:
`cd adapters/c && ./build.sh` → `libmitosis.so`, `mitosis.h`, `vendor/wasmtime/`.
The shared object carries a `DT_RUNPATH` to `vendor/wasmtime/lib`, so Fiddle can `dlopen` it
without `LD_LIBRARY_PATH`. Load it relative to `__dir__`, never with an absolute path.

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_new()` / `mitosis_free_ctx(ctx)`
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`

Use `Fiddle` from the standard library (`Fiddle::Function`, `Fiddle::Pointer`) — no gems, no
native extension build. Strings cross as C pointers; `Fiddle::Pointer.malloc(size)` for buffers,
`ptr.to_s` / `ptr[0, len]` to read back, and force UTF-8 on the result.

YOUR FILES (only these): everything under `adapters/ruby/`.

TASK
1. `adapters/ruby/lib/mitosis_rs.rb` — module `MitosisRs` with a `Context` class
   (`targets`, `compile(source, target, path = nil)`, `compile_project(files, entry, target)`,
   `emit_ir(source)`, plus resource release). Raise `MitosisRs::Error` with the component message.
   Buffer: start at 256 KiB, grow once on rc=1.
2. `adapters/ruby/test/adapter_test.rb` — plain Ruby script, **no minitest/rspec gem** (they may be
   absent and must not be a prerequisite). Eight cases named with their ids; print `t1 ok` /
   `t4 FAIL <reason>`, a final `adapter ruby: n/8`, exit 0 only at 8/8. Assertions exactly as the
   matrix table.
3. `adapters/ruby/README.md` — requirements (ruby >= 3.0, stdlib only), `./build.sh` prerequisite,
   usage example, test command.
4. Verify: `cd adapters/ruby && ruby test/adapter_test.rb` → 8/8.
5. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/ruby/` and no changes to `adapters/c`.
- No gems. If `fiddle` is genuinely missing, report it instead of installing anything.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: ruby
cases: <n>/8
command: cd adapters/ruby && ruby test/adapter_test.rb
exit: <0|1>
head: <git rev-parse --short HEAD>
