# Review sf31 use-ref-forward-sf31

- lane: feat/use-ref-forward-sf31 → not merged
- range: git diff main...feat/use-ref-forward-sf31 (HEAD a2c7036, feature 3c2d511, fix 512feb3, merge of main efe1b86 resolving builder/mod.rs conflict; files touched: 14)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T02:05Z

Files touched (+954/-38): `crates/core/src/ir.rs`, `crates/core/src/builder/mod.rs`,
`crates/core/src/codegen/{alpine,lit,mitosis,mod,preact,react,react_native,solid,svelte,vue}.rs`,
`testdata/challenges/{forward-ref,use-ref}.lite.tsx`.

Re-review after `fail` at 97cdaf7. Commits inspected: `512feb3` (Solid setter transform,
Lit compat `@query`, forwardRef export-const/anonymous naming) and `a2c7036` (merge of main
`efe1b86`). Merge integration verified: `crates/core/src/builder/mod.rs` has no conflict markers;
main's `useTarget` scanner/regex helpers and all main builder tests remain (no main function removed
other than `find_component_function`'s intentional signature change), and the lane's useRef/forwardRef
code and tests are present on top. `git diff main...HEAD` touches only the 14 files above; protected
paths `testdata/golden testdata/components docs .beans scripts` have an empty diff vs main;
`git status --short` was clean before and after the gate. No artifacts or secrets in the diff.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-ref-forward-sf31` via `./scripts/check.sh`
(printed `GREEN — mergeable.`).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 134 tests, 134 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

Additional check: `./scripts/validity.sh` ran 576 cases with **1 error**:
`testdata/challenges/media-query-dynamic.lite.tsx	svelte	Attributes need to be unique
https://svelte.dev/e/attribute_duplicate` — the pre-existing error, unchanged from main. The
previous lane-introduced `use-ref.lite.tsx solid Cannot assign to this expression` error is gone
(`36 components × 15 targets checked (576 cases, 1 errors; not checked, own syntax: marko)`).

## Acceptance (from the bean)

- [x] `useRef` in IR and codegen (missing -> supported) — IR `refs` carries `argument` and
  `typeParameter`; builder collects `useRef` and refuses destructured bindings; codegen emits
  React/RN/Preact/Taro/RSC `React.useRef`, Mitosis `useRef<HTMLInputElement>(null)`, Vue
  `ref(null)` + `setup()` return, Svelte `let inputRef;` + `bind:this={inputRef}`, Solid
  `createSignal()` + `ref={setInputRef}`, Alpine `x-ref`/`$refs`, Lit modern and `--compat` both
  declare `@query('[ref="inputRef"]') inputRef!: HTMLElement;` (verified both modes via CLI).
  Unit test `use_ref_emits_per_target_ref_idioms` in `codegen/mod.rs`.
- [x] `forwardRef` in IR and codegen (missing -> supported) — IR `forwardRef: true` (omitted when
  false); builder handles default `forwardRef(function ...)`, `const ... = forwardRef(...)` +
  default export, export-default arrow, **`export const ForwardBox = forwardRef(...)`**
  (`forward_ref_export_const_is_parsed`) and gives anonymous default `forwardRef((props, ref) => ...)`
  the stable name `ForwardedComponent` (`forward_ref_anonymous_gets_stable_name`); codegen emits
  React/RN `React.forwardRef(function ...)`, Preact `forwardRef`, Mitosis `forwardRef`, Vue
  `ref="ref"`, Svelte `export let ref;` + `bind:this={ref}`, Solid `props.ref`, Alpine `$refs.ref`.
- [x] Fixture binding a ref to an input and reading `.current` / `.value` compiles per target —
  `./scripts/validity.sh` reports only the pre-existing media-query-dynamic svelte error.
  `use-ref.lite.tsx` solid now emits
  `const [inputRef, setInputRef] = createSignal();`, `ref={setInputRef}`,
  `inputRef() ? inputRef().value : ""`, `onInput={(event) => (setLabel(event.target.value))}`
  (valid setter call, no `label() =`). React emits `React.useRef(null)`/`ref={inputRef}`/
  `inputRef.current`; Vue emits `ref="inputRef"` + setup return; Svelte emits `let inputRef;`/
  `bind:this={inputRef}`/`inputRef?.value`. `forward-ref.lite.tsx` generates parseable
  React/Vue/Svelte/Solid output (React `React.forwardRef(function ForwardInput(props, ref)`,
  Svelte `export let ref;`/`bind:this={ref}`, Solid `ref={props.ref}`).
- [x] `./scripts/check.sh` green — gate table above, run by the reviewer in the lane worktree;
  goldens byte-identical (36/36), protected files unchanged vs main.

Docs/beans note (coordinator-owned, not a lane failure): `docs/content/JSX-LITE.md` rows `useRef`
and `forwardRef` are still `missing` on the branch because the lane is forbidden to edit `docs/`;
the coordinator must update them (and qualify unsupported-target coverage) after merge. Bean
`mitosis-rs-sf31` and finding beans `w8ib`/`o05j`/`suhg` are still open for the coordinator; `1zzk`
remains a follow-up.

## Findings

- P1: none.
- P2: none. Previous P2 fixed in `512feb3`: `crates/core/src/codegen/solid.rs` transforms inline
  state assignment `state.label = value` into `setLabel(value)` (plus unit test
  `inline_state_assignment_emits_setter_call`), and the actual `use-ref.lite.tsx` solid output is
  syntactically valid with `scripts/validity.sh` showing only the pre-existing svelte error.
- P3: none blocking. Previous P3s resolved: Lit compat now emits `@query` and imports `query`
  (`o05j` fixed), forwardRef `export const` and anonymous naming handled (`suhg` fixed). Remaining
  known limitation: unsupported targets (`html`, `angular`, `qwik`, `stencil`, `marko`, `swift`,
  `webcomponent`, `template`, `liquid`) still leave dangling refs — unchanged from main and tracked
  as follow-up bean `1zzk` (todo); coordinator's docs update should not overstate target coverage.

## VERDICT: pass

The gate is green with 134/134 tests and 36/36 goldens identical, the merge preserved main's
`useTarget` scanner work, and the previous P2/P3 findings are fixed so `use-ref.lite.tsx` compiles
on every checked target with only the pre-existing svelte error; docs rows and closing beans remain
coordinator actions after merge.
