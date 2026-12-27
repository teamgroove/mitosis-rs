# Lane hook-onupdate-av5k — onUpdate without dependency array (av5k)

## Why

Bean `mitosis-rs-av5k`: `collect_hooks` parses a non-empty dependency array into
`{code, deps, depsArray}`, but the guard `!deps_array.is_empty()` drops both
`onUpdate(() => {...})` (no array) and `onUpdate(() => {...}, [])`, so the hook never
runs in any target. Read the bean body with `beans show mitosis-rs-av5k`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/hook-onupdate-av5k" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/builder/mod.rs` — `collect_hooks` ~1971 and related hook parsing.
- Hook emission in `crates/core/src/codegen/{react,vue,svelte,solid}.rs` (and any other
  target where onUpdate/deps emission needs the no-deps form).
- Fixtures/tests: `testdata/challenges/hook-onupdate*.lite.tsx`, unit tests in allowed
  files.

## Rules

1. **Allowed files.** Touch only:
   - `crates/core/src/builder/mod.rs` — only `collect_hooks` and hook-binding helpers;
     do not touch createContext/useTarget/useRef/useStyle/default props/class handling.
   - `crates/core/src/codegen/react.rs`, `vue.rs`, `svelte.rs`, `solid.rs` (and other
     target files only if strictly required for onUpdate emission) — onUpdate/hook
     emission only; do not touch Slot/Fragment/class/useStyle/css code paths.
   - `testdata/challenges/*.lite.tsx` — new fixture `hook-onupdate-all.lite.tsx`; keep
     existing fixtures unchanged.
   - unit tests inside allowed files.
   Do not touch `docs/content/JSX-LITE.md` (coordinator updates after merge),
   `docs/src/**`, `.beans/**`, `scripts/check.sh`, `testdata/golden/**`,
   `testdata/components/**`.
2. **Acceptance.** Distinguish absent dependency array (run on every update) from an
   empty `[]` (React semantics: also run on every update, no deps argument) instead of
   dropping both; non-empty deps behavior stays. Emit the hook in React (useEffect with
   no deps arg), Vue (`onUpdated`), Solid (`createEffect`) and Svelte (target idiom
   available, e.g. afterUpdate/$effect); fixture `hook-onupdate-all` compiles and the
   effect appears in React, Vue, Solid, Svelte output. Report exact per-target form and
   any target limitation. Existing goldens byte-identical; if a golden changes, stop and
   report instead of regenerating it.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). If the shared CARGO_TARGET_DIR contains stale
   paths from deleted worktrees, rerun with a fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-av5k`. Paste the step results in
   your report.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-av5k`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.
5. Docs row `onUpdate` moves partial -> supported; coordinator updates after merge; name
   the two forms in your report.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): fixture, per-target hook forms, limitations, recommended docs wording,
and check.sh numbers.
