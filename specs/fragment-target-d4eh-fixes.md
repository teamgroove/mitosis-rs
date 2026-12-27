# Lane fragment-target-d4eh fixes — all targets Fragment translation/keys (d4eh)

## Why

The fresh review of feat/fragment-target-d4eh failed: `reviews/d4eh-fragment-target-d4eh.md`.
Angular/Vue fixes and gate are green, but acceptance "No target emits a literal `<Fragment>`"
still fails for qwik, stencil, alpine, liquid, marko, mitosis and template, and React/Preact
drop the key on keyed Fragments. Fix in the same lane worktree/branch. Bean:
`mitosis-rs-d4eh`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "Fragment rendering fragment key", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/fragment-target-d4eh" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P1/P2 remaining targets emit literal `<Fragment>` tags.**
   Running the CLI on `testdata/challenges/fragment-keyed.lite.tsx` still emits literal
   `<Fragment>` for qwik (`<Fragment key=...>`), stencil (`<Fragment key=...>`), alpine
   (`<Fragment x-bind:key=...>`), liquid (`<Fragment>...`), marko (`<Fragment ...>`),
   mitosis (`<Fragment key=...`) and template (`<Fragment ...>`). Widen the lane to
   those target files and translate Fragment children in place / into a valid target
   construct with no literal `<Fragment>` tag anywhere in the 21-target matrix. Keyed
   fragments keep their key where the target has a key concept (keyed each/loop trackBy/
   child key/etc). Also check Lit: it currently emits a `<my-fragment>` wrapper rather
   than bare children (not literal `<Fragment>`, but translate in place if straightforward).
2. **P2 React/Preact keyed Fragment loses key.**
   Fixture output for React is `{props.items?.map((option) => (<> <span>...</span> </>))}`
   and Preact `<Fragment>` without a key: `with_loop_key` in react.rs refuses `Fragment`,
   and preact inherits the React output. Make keyed Fragments emit their key where the
   target has a concept (e.g. `<Fragment key={...}>` or a keyed child/wrapper) so keyed
   fragments stay keyed in React/Preact; add tests.
3. **P3 docs wording (coordinator updates after merge).**
   Update Fragment row to supported once no target emits literal `<Fragment>` and keys are
   portable; coordinator handles docs after merge.

## Allowed files and rules

1. **Allowed files.** Expand to Fragment/key rendering only in:
   `crates/core/src/codegen/*.rs` — specifically angular.rs/vue.rs (already fixed; keep),
   react.rs/preact.rs (keyed Fragment), qwik.rs, stencil.rs, alpine.rs, liquid.rs,
   marko.rs, mitosis.rs, template.rs, lit.rs if translating in place; do not touch
   css/style, hooks, useStyle, useTarget, context or ref code paths. New/extended
   `testdata/challenges/fragment-keyed.lite.tsx`; unit tests inside allowed files.
   Do not touch builder/mod.rs, ir.rs, docs/content/JSX-LITE.md, `.beans/**`,
   `scripts/check.sh`, `testdata/golden/**`, `testdata/components/**`.
   For gate step 4/6 only, you may refresh `adapters/python/mitosis_rs/mitosis_rs_component.{wasm,source}`
   locally/in your branch to satisfy the fingerprint check; the coordinator never merges
   the lane artifact and takes the main side, then refreshes main.
2. **Acceptance.** No target in the 21-target matrix emits a literal `<Fragment>` tag;
   Angular/Vue fixes stay; keyed Fragments keep their key where target has concept
   (verify React/Solid/Svelte/Preact/Vue/Angular explicitly); fixture `fragment-keyed`
   tests assert this; existing goldens byte-identical; if a golden changes, stop and
   report instead of regenerating it.
3. **Gate:** `./scripts/check.sh` must be green (all 6 steps, build, tests, clippy
   `-D warnings`, goldens, wasm fingerprint, no machine-local paths). If shared
   CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-d4eh`. Paste step results.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-d4eh`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work (coordinator resolves artifact conflicts by taking main side).

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): per-target Fragment/key behavior before/after, all-21 verification,
fixture/unit tests, limitations, and check.sh numbers.
