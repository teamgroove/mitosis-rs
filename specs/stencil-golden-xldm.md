# Lane stencil-golden-xldm — Stencil closing backtick indentation vs golden (xldm)

## Why

Bean `mitosis-rs-xldm` (P2 from pywasm-lyqb review): after refreshing the Python
bundled wasm from current core, Python adapter `test_t9_all_targets_parity` fails for
Stencil: `testdata/golden/targets/counter/stencil.txt` line 11 expects the closing
backtick of the Stencil `styles` template literal at column 0 (no leading spaces), while
current core emits eight leading spaces before the closing backtick. Read the bean body
with `beans show mitosis-rs-xldm`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "styles:", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/stencil-golden-xldm" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `crates/core/src/codegen/stencil.rs` — Stencil `styles: \`...\`` emission around
  lines ~1000-1045 (CSS collection ~849-880); unit tests at bottom.
- Golden reference (read-only): `testdata/golden/targets/counter/stencil.txt` line 11.
- Python adapter parity check: `adapters/python/tests` `test_t9_all_targets_parity`
  (run against refreshed bundled wasm; do not edit tests/goldens).
- Existing Stencil goldens in `testdata/golden/*.stencil` if any; core goldens under
  `testdata/golden` must stay byte-identical (except the target golden mismatch is the
  bug to reconcile by fixing emitter output to match golden, NOT by editing the golden).

## Rules

1. **Allowed files.** Only touch `crates/core/src/codegen/stencil.rs` (Stencil styles
   template-literal emission/helpers and unit tests). Do **not** modify
   `testdata/golden/**`, `testdata/components/**`, `adapters/python/**` tests,
   `scripts/check.sh`, `docs/**`, `.beans/**`, or other targets/sources.
2. **Acceptance.** Stencil output for `testdata/components/counter.lite.tsx` (and other
   components with css/useStyle styles) must match the recorded target golden byte-for-
   byte on the closing backtick line (no extra 8-space indentation). Keep existing
   codegen/stencil behavior otherwise; add a unit test asserting the exact closing line.
   Verify with the CLI:
   `cargo build --workspace --locked --bins` then compare
   `./target/debug/mitosis-rs -t stencil testdata/components/counter.lite.tsx` against
   `testdata/golden/targets/counter/stencil.txt`; also verify Python adapter
   `test_t9_all_targets_parity` with the bundled refreshed wasm passes (run pytest if
   wasmtime/pytest available; report exact result; do not refresh wasm unless needed and
   do not edit goldens).
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Note: the shared CARGO_TARGET_DIR cache can hold
   binaries with baked CARGO_MANIFEST_DIR from deleted worktrees; if core tests fail with
   missing testdata paths, rerun with a fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-stencil`.
   Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):`) and mention
   `mitosis-rs-xldm`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): exact Stencil output change, stencil golden comparison, Python adapter
pytest result, and gate numbers.
