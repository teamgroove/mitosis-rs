---
# mitosis-rs-62zj
title: 'java adapter: bind libmitosis and prove t1..t8'
status: completed
type: task
priority: high
tags:
    - adapters
    - adapter-java
created_at: 2026-12-25T12:10:34Z
updated_at: 2026-12-25T12:13:11Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-java`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python, javascript, c, php, ruby, lua and go. You build the **Java** adapter: it
drives the same component through the C library and proves the same eight cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree:
`cd adapters/c && ./build.sh` → `libmitosis.so`, `mitosis.h`, `vendor/wasmtime/`.
The shared object carries a `DT_RUNPATH` to `vendor/wasmtime/lib`, so `System.load`/FFM needs no
`LD_LIBRARY_PATH` as long as you load it by absolute path computed from the repository root.

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_new()` / `mitosis_free_ctx(ctx)`
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`

**JDK 21 is installed; there is no Maven, no Gradle and no network for artifacts.** Use the
Foreign Function & Memory API (`java.lang.foreign`), which is a preview API in 21 — run with
`--enable-preview --source 21`. JNI (`javac -h` plus a small C shim) is the fallback if FFM proves
unworkable; do not download JNA or any jar. Plain `javac`/`java` only.

YOUR FILES (only these): everything under `adapters/java/`.

TASK
1. `adapters/java/src/mitosisrs/MitosisContext.java` — class with `targets()`,
   `compile(source, target, path)`, `compileProject(Map<String,String> files, entry, target)`,
   `emitIr(source)`, `close()`. Errors raise `MitosisException` with the component message.
   Buffer: start at 256 KiB, grow once on rc=1. Strings cross as UTF-8; read results back from
   the segment with the right length, not by assuming NUL termination works for you.
2. `adapters/java/src/Main.java` (default package) — the test runner, eight cases with their ids,
   printing `t1 ok` / `t4 FAIL <reason>`, final `adapter java: n/8`, exit 0 only at 8/8.
   Assertions exactly as the matrix table.
   Locate `adapters/c/libmitosis.so` and `testdata/components/counter.lite.tsx` by walking up from
   the working directory to the repo root — no absolute paths.
3. `adapters/java/run.sh` — compiles with `javac --enable-preview --source 21 -d build src/**.java`
   and runs with `java --enable-preview --enable-native-access=ALL-UNNAMED -cp build Main`.
   Keep it one readable script; the matrix runner calls exactly this.
4. `adapters/java/README.md` — prerequisites (JDK 21, adapters/c built), the two flags
   (`--enable-preview` for FFM, `--enable-native-access` for the loader warning), run command.
5. `adapters/java/.gitignore` — `build/`, `*.class`.
6. Verify: `cd adapters/java && ./run.sh` → 8/8, exit 0.
7. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/java/` and no changes to `adapters/c`.
- No build tool, no jars, no downloaded dependencies.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: java
cases: <n>/8
command: cd adapters/java && ./run.sh
exit: <0|1>
head: <git rev-parse --short HEAD>
