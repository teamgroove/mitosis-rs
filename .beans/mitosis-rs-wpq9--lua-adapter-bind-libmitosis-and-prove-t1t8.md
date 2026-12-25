---
# mitosis-rs-wpq9
title: 'lua adapter: bind libmitosis and prove t1..t8'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-lua
created_at: 2026-12-25T12:07:20Z
updated_at: 2026-12-25T12:07:20Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-lua`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python (wasmtime-py), javascript (jco) and c (wasmtime C API). You build the
**Lua** adapter: it drives the same component through the C library and proves the same eight cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree:
`cd adapters/c && ./build.sh` → `libmitosis.a`, `mitosis.h`, `vendor/wasmtime/` (headers + lib).

**Lua 5.4 has no FFI** (that is LuaJIT) — this adapter is a small C module. `lua5.4` and
`liblua5.4-dev` are installed; use `pkg-config --cflags --libs lua5.4`.

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_new()` / `mitosis_free_ctx(ctx)`
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`

YOUR FILES (only these): everything under `adapters/lua/`.

TASK
1. `adapters/lua/src/mitosis_lua.c` — module `mitosis` with `mitosis.new()` returning a full userdata
   context (`__gc` frees it) and methods `:targets()`, `:compile(source, target[, path])`,
   `:compile_project(files_table, entry, target)`, `:emit_ir(source)`. Errors are raised with
   `luaL_error` carrying the component message; return strings with `lua_pushlstring` plus the
   explicit length, never `lua_pushstring` on a buffer that may contain NULs.
   Buffer: start at 256 KiB, grow once on rc=1.
2. `adapters/lua/Makefile` — builds `build/mitosis.so` from `src/mitosis_lua.c`, linking
   `../c/libmitosis.a` and wasmtime (`-L../c/vendor/wasmtime/lib -lwasmtime -Wl,-rpath,...`
   or static `../c/vendor/wasmtime/lib/libwasmtime.a` if it exists — prefer static, it avoids
   runtime path problems). Use `pkg-config` for the Lua flags.
3. `adapters/lua/test/adapter_test.lua` — plain Lua script; sets `package.cpath` relative to the
   script (`debug.getinfo`/`arg[0]`), `require("mitosis")`. Eight cases with ids; print `t1 ok` /
   `t4 FAIL <reason>`, final `adapter lua: n/8`, `os.exit(1)` unless 8/8. Assertions as the matrix.
4. `adapters/lua/README.md` — prerequisites (lua5.4, liblua5.4-dev, gcc), build and test commands.
5. `adapters/lua/.gitignore` — build output only (`build/`, `*.so`, `*.o`).
6. Verify: `cd adapters/lua && make && lua5.4 test/adapter_test.lua` → 8/8.
7. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/lua/` and no changes to `adapters/c`.
- No LuaRocks dependencies — the module is self-contained C.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: lua
cases: <n>/8
command: cd adapters/lua && make && lua5.4 test/adapter_test.lua
exit: <0|1>
head: <git rev-parse --short HEAD>
