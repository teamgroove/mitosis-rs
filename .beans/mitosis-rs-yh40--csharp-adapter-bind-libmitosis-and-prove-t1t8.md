---
# mitosis-rs-yh40
title: 'csharp adapter: bind libmitosis and prove t1..t8'
status: completed
type: task
priority: high
tags:
    - adapters
    - adapter-csharp
created_at: 2026-12-25T12:10:34Z
updated_at: 2026-12-25T12:13:11Z
parent: mitosis-rs-ttiw
---

Repo: a mitosis-rs worktree (branch `feature/adapter-csharp`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly component.
Adapters exist for python, javascript, c, php, ruby, lua and go. You build the **C#** adapter: it
drives the same component through the C library and proves the same eight cases.

READ FIRST:
- `docs/ADAPTER-TESTS.md` — the eight-case matrix t1..t8. Authoritative, do not edit it.
- `adapters/c/README.md` and `adapters/c/mitosis.h` — the C API you bind.

`adapters/c` is READ-ONLY for you. Build it once in your worktree:
`cd adapters/c && ./build.sh` → `libmitosis.so`, `mitosis.h`, `vendor/wasmtime/`.
The shared object carries a `DT_RUNPATH` to `vendor/wasmtime/lib`, so P/Invoke needs no
`LD_LIBRARY_PATH` as long as the library path is resolved relative to the repository.

C API (rc 0 = ok, 1 = buffer too small, 2 = component error, 3 = wasmtime, 4 = invalid arg;
on rc != 0 read `mitosis_last_error`):
- `mitosis_new()` / `mitosis_free_ctx(ctx)`
- `mitosis_targets(ctx, out, len)` → comma-separated targets
- `mitosis_compile(ctx, source, target, path, out, len)` → generated code
- `mitosis_emit_ir(ctx, source, out, len)` → IR as JSON
- `mitosis_compile_project(ctx, const char **paths, const char **sources, size_t count, entry, target, out, len)`
  → JSON object `{"App.jsx": "code", ...}`

.NET SDK 8.0 is installed. **No NuGet packages** — a plain console project with `DllImport` only,
because a test framework (xunit/nunit) would need a network restore this box does not owe you.
`dotnet restore` of a project without `PackageReference` resolves from the local SDK.

YOUR FILES (only these): everything under `adapters/csharp/`.

TASK
1. `adapters/csharp/MitosisRs.csproj` (net8.0, nullable enabled) and `adapters/csharp/MitosisRs.cs`:
   a `sealed class MitosisContext : IDisposable` with `Targets()`, `Compile(source, target, path)`,
   `CompileProject(IReadOnlyDictionary<string,string> files, entry, target)`,
   `EmitIr(source)`; errors raise `MitosisException` with the component message. Buffer: start at
   256 KiB, grow once on rc=1. Marshal strings as UTF-8 (`DllImport(..., CharSet = CharSet.Ansi)`
   is not enough — use `[MarshalAs(UnmanagedType.LPUTF8Str)]` or byte arrays, and be explicit).
2. `adapters/csharp/Program.cs` — the test runner, eight cases with their ids, printing `t1 ok` /
   `t4 FAIL <reason>`, final `adapter csharp: n/8`, exit 0 only at 8/8. Assertions exactly as the
   matrix table: t1 21 targets incl. react/svelte/webcomponent; t2 `function Counter` + `useState`;
   t3 `<script>` + `{#if count > 0}`; t4 error naming `gibtsnicht`; t5 non-empty error;
   t6 JSON `@type`/`name`; t7 `App.jsx`/`Header.jsx` with `function Counter`/`function Header`;
   t8 error naming `gibtsnicht`.
   Locate `libmitosis.so` and `testdata/components/counter.lite.tsx` relative to the executable
   (`AppContext.BaseDirectory`) walking up to the repo root — no absolute paths, and it must work
   when run as `dotnet run` from `adapters/csharp`.
3. `adapters/csharp/README.md` — prerequisites (.NET 8 SDK, adapters/c built), build/run command,
   and a note that `DllImport` resolves `libmitosis.so` from `$LD_LIBRARY_PATH` or an explicit path.
4. `adapters/csharp/.gitignore` — `bin/`, `obj/`.
5. Verify: `cd adapters/csharp && dotnet run --project MitosisRs.csproj` → 8/8, exit 0.
6. Commit (English message) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/csharp/` and no changes to `adapters/c`.
- No NuGet packages, no test framework.
- If a case cannot pass, report the concrete error instead of weakening the assertion.

ANSWER ONLY WITH (no prose):
adapter: csharp
cases: <n>/8
command: cd adapters/csharp && dotnet run --project MitosisRs.csproj
exit: <0|1>
head: <git rev-parse --short HEAD>
