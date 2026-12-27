# Lane fragment-target-d4eh fix — React Native keyed Fragment (d4eh)

## Why

The fresh re-review of feat/fragment-target-d4eh (`reviews/d4eh-fragment-target-d4eh.md`)
passed all 21-target literal-Fragment checks and the gate, but failed acceptance on one
remaining P2: `react_native.rs` still loses the key on keyed Fragments even though it
preserves keys on normal mapped elements. Fix this in the same lane worktree/branch.
Bean: `mitosis-rs-d4eh`; finding bean in progress.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test summary, ctx_delta for large diffs, codegraph_explore first for structural questions, raw grep only if ctx cannot answer and bounded. In opencode tools hang off execute (tools["lean-ctx"].ctx_*). Codegraph sync after edits. If no ctx tools, stop and report.

## Where the code is

- `crates/core/src/codegen/react_native.rs` — Fragment/key branch (reproduced fixture
  output: `{props.items?.map((option) => (<> <View><Text>{option}</Text></View> </>))}`
  with no key; a directly keyed element emits `<View key={`key-${option}`}>`).
- Fixture `testdata/challenges/fragment-keyed.lite.tsx`; unit tests in react_native.rs.

## Rules

1. **Allowed files.** Only `crates/core/src/codegen/react_native.rs` (Fragment/key
   rendering + unit tests). Do not touch other targets, builder/ir, docs, .beans,
   scripts/check.sh, goldens, components; do NOT touch or refresh adapters/python
   artifact (main side only; gate step 4 prints expected NOTE on branch).
2. **Acceptance.** Keyed Fragment in React Native preserves the key where target has a
   concept: transfer the key to the rendered child (or emit a keyed React.Fragment /
   equivalent valid runtime construct) so `fragment-keyed` mapped output has the key on
   the mapped element/fragment and no duplicate/invalid key; add a unit test asserting
   the key; non-keyed Fragment behavior unchanged; existing goldens byte-identical (if
   golden changes, stop and report instead of regenerating).
3. **Gate:** `./scripts/check.sh` green all 6 steps (step 4 expected NOTE on feature
   branch). Use fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-d4eh` if
   shared target cache has stale paths. Paste results.
4. **Commit** English conventional prefix (`fix(core):`), mention `mitosis-rs-d4eh`,
   do not push. Run `git merge main` before reporting; if conflicts, stop and report
   artifact conflicts resolved main side by coordinator.

## Report

Call horch done with one short paragraph, no backticks/$(): exact React Native before/after
output for fragment-keyed, tests, gate numbers.
