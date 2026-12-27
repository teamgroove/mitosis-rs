# Lane ref-unsupported-1zzk — unsupported targets leave dangling refs (1zzk)

## Why

Bean `mitosis-rs-1zzk` (P3 from the useRef/forwardRef review): `useRef` and `forwardRef`
are supported in react/reactNative/rsc/taro/preact/svelte/vue/solid/lit/alpine/mitosis,
but html, angular, qwik, stencil, marko, swift, webcomponent, template and liquid still
emit dangling `ref`/`inputRef` identifiers and `.current` references (unchanged from
main, now exercised by `testdata/challenges/use-ref.lite.tsx`). Read the bean body with
`beans show mitosis-rs-1zzk`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "inputRef", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/ref-unsupported-1zzk" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Target generators for the nine unsupported targets:
  `crates/core/src/codegen/{html,angular,qwik,stencil,marko,swift,webcomponent,template,liquid}.rs`.
- Shared ref helpers: `crates/core/src/codegen/mod.rs` (`refs_of`, `is_forward_ref`,
  ~225-252; do not edit mod.rs unless you first ask the coordinator, other lanes depend
  on it).
- Existing ref fixtures/tests: `testdata/challenges/use-ref.lite.tsx`,
  `forward-ref.lite.tsx`; unit tests inside target files.

## Rules

1. **Allowed files (exact functions).** Only touch:
   - `crates/core/src/codegen/{html,angular,qwik,stencil,marko,swift,webcomponent,template,liquid}.rs`
     — only ref/forwardRef handling for these targets. Do not touch style/css emission,
     useStyle, createContext, useTarget, hooks, Show or For paths.
   - unit tests inside those files.
   - a new `testdata/challenges/*.lite.tsx` fixture only if needed; existing
     `testdata/challenges/use-ref.lite.tsx` and `forward-ref.lite.tsx` stay unchanged.
   Do **not** touch `crates/core/src/ir.rs`, `crates/core/src/builder/mod.rs`,
   `crates/core/src/codegen/mod.rs`, other codegen target files,
   `docs/content/JSX-LITE.md` (coordinator updates docs after merge), `docs/src/**`,
   `.beans/**`, `scripts/check.sh`, `testdata/golden/**`, `testdata/components/**`.
2. **Acceptance.** Remove the silent dangling refs for the nine targets: either emit a
   valid target-appropriate no-op/safe fallback for `useRef`/`forwardRef` and `.current`
   access, or return an explicit, clear unsupported-target error for components using
   refs; whichever is chosen must be consistent and never emit unresolved identifiers or
   invalid attributes (e.g. `data-ref="undefined-inputRef"`). Add unit tests covering
   useRef and forwardRef on these targets (and verify emitted output is valid where
   applicable). Report exact behavior per target for the docs row.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report. Also run
   `./scripts/validity.sh` and report that your changes add no validity error.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):`) and mention
   `mitosis-rs-1zzk`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): behavior per target, tests added, any caveat/limitation and recommended
docs wording, plus check.sh and validity numbers.
