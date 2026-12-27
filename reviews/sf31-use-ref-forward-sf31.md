# Review sf31 use-ref-forward-sf31

- lane: feat/use-ref-forward-sf31 → not merged
- range: git diff main...feat/use-ref-forward-sf31 (HEAD 97cdaf7, feature commit 3c2d511 on top of main ceee27c)      (files touched: 14)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T01:45Z

Files touched: `crates/core/src/ir.rs`, `crates/core/src/builder/mod.rs`,
`crates/core/src/codegen/{alpine,lit,mitosis,mod,preact,react,react_native,solid,svelte,vue}.rs`,
`testdata/challenges/{forward-ref,use-ref}.lite.tsx` (+815/-39).
`git diff main...HEAD -- testdata/golden testdata/components docs .beans scripts` is empty;
`git status --short` was clean before and after the gate. No artifacts or secrets in the diff.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-ref-forward-sf31` via `./scripts/check.sh`.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 120 tests, 120 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN — mergeable.` (6 IR + 6 components × 5 targets = 36/36
identical). Additional check: `./scripts/validity.sh` ran 576 cases with 2 errors, one of which is
introduced by this lane's fixture (see P2); the other is the pre-existing
`media-query-dynamic.lite.tsx` svelte duplicate-attribute error.

## Acceptance (from the bean)

- [x] `useRef` in IR and codegen (missing -> supported) — IR `refs` entry carries `argument` and
  optional `typeParameter` (`testdata/challenges/use-ref.lite.tsx` emits `refs.inputRef =
  {argument: "null", typeParameter: "HTMLInputElement"}`); builder collects `useRef` calls
  (`builder/mod.rs:1411`) and refuses destructured bindings; codegen emits React/RN/Preact/Taro/RSC
  `React.useRef`, Mitosis `useRef<HTMLInputElement>(null)`, Vue `ref(null)` + `setup()` return,
  Svelte `let inputRef;` + `bind:this={inputRef}`, Solid `createSignal()` + `ref={setInputRef}`,
  Alpine `x-ref`/`$refs`, and Lit modern `@query` (lit compat caveat in P3). Unit test
  `use_ref_emits_per_target_ref_idioms` in `codegen/mod.rs` asserts the five main targets.
- [x] `forwardRef` in IR and codegen (missing -> supported) — IR has `forwardRef: true`
  (`ir.rs:33`, omitted when false so goldens stay unchanged); builder parses
  `export default forwardRef(function ...)`, const `forwardRef((props, ref) => ...)` + default
  export, and export-default arrow (`builder/mod.rs:167-287`); React/React Native emit
  `React.forwardRef(function Name(props, ref) { ... })`, Preact imports `forwardRef` and swaps
  `React.forwardRef`, Mitosis emits `export default forwardRef(function (props, ref) ...)`; Svelte
  `export let ref;` + `bind:this={ref}`, Vue `ref="ref"` / `this.$refs.ref`, Solid
  `props.ref` / `const ref = () => props.ref`, Alpine `$refs.ref`. Unit tests cover named function,
  const arrow and React/Preact/Svelte/Vue/Solid emissions.
- [ ] Fixture binding a ref to an input and reading `.current` / `.value` compiles per target —
  ref emission is manually verified in react (`const inputRef = React.useRef(null);`,
  `ref={inputRef}`, `inputRef.current`), vue (`const inputRef = ref(null);`, `ref="inputRef"`,
  `this.inputRef ? this.inputRef.value : ""`), svelte (`let inputRef;`, `bind:this={inputRef}`,
  `inputRef?.value`) and solid (`const [inputRef, setInputRef] = createSignal();`,
  `ref={setInputRef}`, `inputRef()?.value`); forward-ref output parses in react/vue/svelte/solid.
  However the **solid** output of `use-ref.lite.tsx` contains
  `onInput={(event) => (label() = event.target.value)}` and fails `scripts/validity.sh` with
  `use-ref.lite.tsx solid Cannot assign to this expression` — the fixture does not compile for
  every target (P2).
- [ ] `docs/content/JSX-LITE.md` rows `useRef` and `forwardRef` say supported — still `missing`
  on the branch (`JSX-LITE.md:535`, `:559`), as expected because the lane is forbidden to edit
  docs. **Coordinator action after merge:** update both rows to supported and update the counts;
  also qualify the targets that still drop/leave dangling refs (P3).
- [x] `./scripts/check.sh` green — gate table above, run by the reviewer in the lane worktree;
  existing goldens byte-identical (36/36), protected files unchanged vs main.

## Findings

- P2: `testdata/challenges/use-ref.lite.tsx` solid output is syntactically invalid:
  line `onChange={(event) => (state.label = event.target.value)}` is transformed by
  `crates/core/src/codegen/solid.rs` into `onInput={(event) => (label() = event.target.value)}`
  (`Cannot assign to this expression`, reported by `./scripts/validity.sh` for
  `testdata/challenges/use-ref.lite.tsx solid`). This fails the acceptance criterion that the
  fixture compiles per target. The root cause is the pre-existing Solid inline state-assignment
  codegen gap, but the new fixture can avoid it (e.g. route the change through a state method /
  `useState` setter rather than a raw `state.label = ...` in the JSX handler) or the lazy
  transform should handle assignment expressions; the fixture currently adds a new validity error.
- P3: `crates/core/src/codegen/lit.rs:16-33` strips `.current` to bare `inputRef` in all modes, but
  the legacy/`--compat` Lit generator does not emit a `@query` field, so
  `--compat -t lit testdata/challenges/use-ref.lite.tsx` emits an undeclared `inputRef` in
  getter/method and `ref="inputRef"` as a plain attribute (no declaration). Default modern Lit
  works (`@query('[ref="inputRef"]') inputRef!: HTMLElement;`). Either restrict the rewrite to
  modern or emit the query field in compat too.
- P3: Unsupported targets are left with dangling refs (unchanged from main, but now exercised by
  the new fixture): html (`data-ref="undefined-inputRef"` and raw `inputRef.current`), angular,
  qwik, stencil, marko, swift, webcomponent, template and liquid. They are not reported/listed
  anywhere in code or docs; add a note or follow-up bean, and let the coordinator's docs update
  avoid overstating target coverage.
- P3: Parser forms/edges not covered: `export const Foo = forwardRef(...)` fails with
  `component: no component function found` (only default export or `const ...; export default`
  is handled), and an anonymous `export default forwardRef((props, ref) => ...)` gets component
  name `Context` when compiled through the CLI fallback (`builder/mod.rs:292`). Unit tests cover
  the three common forms but not these two; acceptable as follow-up.

## VERDICT: fail

The gate is green with 120/120 tests and 36/36 goldens identical and the IR/codegen implementation
works for React, Vue, Svelte and Solid refs, but the new `use-ref.lite.tsx` fixture emits invalid
Solid syntax (`label() = ...`) and fails `scripts/validity.sh`, so the fixture acceptance
criterion "compiles per target" is not met (P2 above; docs remain a coordinator action after
merge).
