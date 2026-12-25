---
# mitosis-rs-bah1
title: 'javascript adapter: build the eight-case suite'
status: in-progress
type: task
priority: high
tags:
    - adapters
    - adapter-js
created_at: 2026-12-25T11:40:33Z
updated_at: 2026-12-25T11:40:33Z
parent: mitosis-rs-c8ct
---

Repo: a mitosis-rs worktree (branch `feature/adapter-tests-js`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets through a WebAssembly
component (WIT `mitosis:compiler/compile`: `compile`, `compile-project`, `emit-ir`, `targets`).
The JS adapter binds it with `jco` transpilation (Node, no bundler).

READ FIRST, it is authoritative: `docs/ADAPTER-TESTS.md` — one matrix of eight cases (t1..t8)
that every language integration must prove. Do not change that file, `scripts/`, `crates/`,
`testdata/`, or any other adapter.

There is no JS test suite today — only `adapters/js/demo.mjs`, a demo that prints one compile
result and asserts nothing. That is the gap.

YOUR FILES (only these):
- `adapters/js/test/**` (new)
- `adapters/js/README.md` (new)
- `adapters/js/demo.mjs` (you may import from it, do not delete it)

`package.json` already has `"test": "node --test test/"` — do not touch it, and do not touch
`package-lock.json`, `crates/`, or the other adapters.

SETUP (inside this worktree; `node_modules` and `out/` are gitignored, so a fresh clone has none)
1. `cargo build --release --target wasm32-wasip2 -p mitosis-rs-component`
   The artifact lands in `"${CARGO_TARGET_DIR:-$PWD/target}"/wasm32-wasip2/release/mitosis_rs_component.wasm`
   (`CARGO_TARGET_DIR` is exported by `.lane-run.sh` to a shared cache — respect it).
2. `npm install --prefix adapters/js --no-audit --no-fund`
3. `npx --yes @bytecodealliance/jco transpile "$COMP" -o adapters/js/out`
   where `COMP` is the path from step 1.

TASK
1. Write `adapters/js/test/adapter.test.mjs` using Node's built-in `node:test` + `node:assert/strict`.
   Eight tests, one per matrix case, each named with its id (`test('t1 targets', …)`).
   Read `adapters/js/out/mitosis_rs_component.d.ts` for the exported names — do not guess them
   (`compile`, `compileProject`/`compile-project`, `emitIr`, `targets`; the dash-to-camel case is
   decided by jco, the `.d.ts` is the truth). Import from `../out/mitosis_rs_component.js`.
2. Assertions are the matrix table, verbatim: t1 21 targets incl. react/svelte/webcomponent;
   t2 `function Counter` + `useState`; t3 `<script>` + `{#if count > 0}`; t4 error containing
   `unbekanntes Ziel: gibtsnicht`; t5 non-empty error for `export default function (`; t6 JSON with
   `@type` and `name`; t7 two files → `App.jsx`/`Header.jsx` with `function Counter`/`function Header`;
   t8 error containing `unbekanntes Ziel`.
   The component returns `result<ok, err>` — when jco throws on the error variant, assert on the
   thrown message; when it returns a value, assert on that. Do not invent a wrapper API.
3. `adapters/js/README.md`: what this adapter is, the setup commands above, `npm test`, and a note
   that the suite is the eight-case matrix from `docs/ADAPTER-TESTS.md`.
4. Run `cd adapters/js && node --test test/` — all eight pass.
5. Commit (message in English) and `git push -u github HEAD`.

RULES
- Do not merge into `main`. Leave the branch; the orchestrator merges.
- No edits outside `adapters/js/`. No new npm dependencies (Node's own test runner is enough).
- If a case cannot pass against the real binding, report it with the concrete error instead of
  weakening the assertion or skipping it.

ANSWER ONLY WITH (no prose):
adapter: javascript
cases: <n>/8
command: cd adapters/js && node --test test/
exit: <0|1>
head: <git rev-parse --short HEAD>
