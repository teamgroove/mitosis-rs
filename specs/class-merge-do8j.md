# Lane class-merge-do8j — class and className must merge (do8j)

## Why

Bean `mitosis-rs-do8j`: `className` is normalised to `class`, but when an element
carries both, the later one replaces the earlier instead of joining them, so a
component with a static class plus a computed `className` loses one of the two in every
target. Read the bean body with `beans show mitosis-rs-do8j`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "build_element class className merge", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/class-merge-do8j" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/builder/mod.rs` — `build_element` (~2162, class/className handling
  around ~2214) and element attribute helpers/unit tests.
- Targets consume `properties.class`/`bindings.class` in
  `crates/core/src/codegen/*.rs` (only touch a target if the merged value exposes a
  target-specific bug; report any such file).
- Fixtures/tests: new `testdata/challenges/class-and-classname.lite.tsx`, unit tests in
  allowed files.

## Rules

1. **Allowed files.** Touch only `crates/core/src/builder/mod.rs` (only `build_element`
   class/className merging and its direct helpers/tests), new fixture
   `testdata/challenges/class-and-classname.lite.tsx`, unit tests inside allowed files,
   and the bundled `adapters/python/mitosis_rs/mitosis_rs_component.wasm` plus
   `mitosis_rs_component.source` refreshed via `scripts/check-python-component.sh
   --refresh` (required because check.sh step 4/6 fingerprints crates/core sources). If a
   target file needs a small fix for merged class emission, report it and keep it minimal.
   Do not touch docs/content/JSX-LITE.md (coordinator updates row/counts after merge),
   docs/src/**, .beans/**, scripts/check.sh, testdata/golden/**, testdata/components/**,
   or other feature code paths.
2. **Acceptance.** Read both `class` and `className` attributes and join their values
   in source order with whitespace semantics preserved (static + static, static +
   dynamic expression, dynamic + static, dynamic + dynamic), instead of letting the
   later overwrite the earlier. Both values must appear in the emitted class attribute
   in React, Vue, Svelte and the CSS targets (verify actual CLI output), with no
   duplicate class attributes introduced. Fixture `class-and-classname` added; existing
   outputs/goldens stay byte-identical. If a golden changes, stop and report instead of
   regenerating it.
3. **Gate:** `./scripts/check.sh` must be green (all 6 steps: build, tests, clippy
   `-D warnings`, goldens, bundled Python wasm fingerprint, no machine-local paths).
   Refresh the bundled wasm+source in this lane for the fingerprint step and report
   size/hash. If shared CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun
   with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-do8j`. Paste step
   results in your report.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-do8j`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.
5. Docs row `class` / `className` moves partial -> supported; coordinator updates docs
   and counts after merge; give recommended wording.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): merge semantics, emitted outputs verified in React/Vue/Svelte/CSS
targets, wasm refresh hash/size, limitations, recommended docs wording, and check.sh
numbers.
