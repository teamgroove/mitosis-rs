# Lane provider-portable-t4q7 — Context.Provider in every target (t4q7)

## Why

Bean `mitosis-rs-t4q7` under epic `mitosis-rs-lnon`: `<X.Provider value={...}>` reaches
the builder as an ordinary element whose tag is a member expression. Five of the
twenty-two codegens recognise it (`react`, `react_native`, `qwik`, `solid`, `swift`);
the other seventeen emit it as a literal `<X.Provider>` tag that means nothing in Vue,
Svelte, Angular, Lit, Stencil, Alpine, Marko or the template targets, and nothing says
so. Read the bean body with `beans show mitosis-rs-t4q7`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "context provider member tag Provider", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/provider-portable-t4q7" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- Provider handling currently in `crates/core/src/codegen/react.rs` (~219-248, 380-405),
  react_native/qwik/solid/swift helpers; all 22 target generators live in
  `crates/core/src/codegen/*.rs`, dispatch in `codegen/mod.rs` (`TARGETS`).
- Builder element/member tag handling: `crates/core/src/builder/mod.rs` (`build_element`
  ~2162) and `crates/core/src/ir.rs` only if a small provider IR field is genuinely
  needed (serde-skip when absent so existing IR goldens stay unchanged).
- Fixture: new `testdata/challenges/context-provider-basic.lite.tsx` with provider and
  consumer; unit tests inside allowed files.

## Rules

1. **Allowed files.** Touch only:
   - `crates/core/src/codegen/*.rs` — Context.Provider / context provider handling per
     target (all 22 targets), shared helpers in `codegen/mod.rs` if needed; do not touch
     css/style, hooks, useStyle, useTarget, ref or Fragment code paths.
   - `crates/core/src/builder/mod.rs` and `crates/core/src/ir.rs` — only if provider
     handling requires a small IR field/parse change; keep changes minimal and
     serde-skip new fields when absent; do not touch other features.
   - `testdata/challenges/context-provider-basic.lite.tsx`; unit tests in allowed files.
   Do **not** touch `docs/content/JSX-LITE.md` (coordinator updates compatibility section
   after merge), docs/src/**, `.beans/**`, `scripts/check.sh`, `testdata/golden/**`,
   `testdata/components/**`, or adapters/python artifact (gate step 4 prints expected
   NOTE on feature branches; never refresh/merge the artifact).
2. **Acceptance.** For every target in the 22-target matrix, one of three explicit
   outcomes and never silence/unusable HTML:
   (1) a working equivalent where target has a context concept (e.g. Vue
   `provide`/`inject` wrapper script block, Svelte `setContext` wrapper component,
   Angular `providers` wrapper, Lit `@provide`/`@consume` if supported),
   (2) a clear compile error naming the target (e.g. `context provider is not portable
   to alpine; setContext is`), or
   (3) a supported passthrough where target consumes same JSX (React, React Native,
   Qwik, Solid, Swift already do).
   Fixture `context-provider-basic` with a provider and a consumer compiles for every
   target claiming support and fails loudly with target named for every target that
   does not; add a 22-target unit test that asserts for each target either Ok output
   with no literal `<X.Provider>`/`<Context.Provider>` tag (and real provide/inject/
   setContext/etc construct) or Err containing the target name. Existing goldens
   byte-identical; if a golden changes, stop and report instead of regenerating it.
   Report the exact category per target for the docs compatibility section.
3. **Gate:** `./scripts/check.sh` must be green all 6 steps (build, tests, clippy
   `-D warnings`, goldens, Python wasm source NOTE on branch, no machine-local paths).
   If shared CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-t4q7`. Paste step results.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-t4q7`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): category per target (equivalent / clear error / passthrough), fixture
and test evidence, docs compatibility wording, and check.sh numbers.
