# Review mitosis-rs-sc2w use-style-sc2w

- lane: feat/use-style-sc2w → not merged (tip e0abdef)
- range: git diff main...feat/use-style-sc2w      (files touched: 1)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T03:00Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-style-sc2w` with `./scripts/check.sh` (exit 0, GREEN).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 164 tests, 164 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical (6 components × 6 targets) |

`git status --porcelain` was empty before and after the gate. `testdata/golden` and
`testdata/components` are byte-identical to `main` (`git diff --quiet main...feat/use-style-sc2w -- testdata`).
Scope is one file only: `crates/core/src/builder/mod.rs` (+39/-1), changes limited to
`collect_style` and unit tests.

## Acceptance (from the bean)

- [x] Multiple `useStyle` calls no longer overwrite each other — `collect_style` now appends to
  `self.style` with a newline when `Some`, instead of replacing it with `Some(css)` (mod.rs:1749-1755).
- [x] Concatenation is deterministic in collected order (module-level first, then body calls in
  source order) — both call sites are in source order (program body loop then component body
  statements, mod.rs:81-98); new test `use_style_multiple_calls_are_concatenated_in_order`
  asserts exact IR string `"body { margin: 0; }\nh1 { color: red; }\nbutton { color: green; }"` for
  module+body and `"p { color: red; }\nspan { color: blue; }"` for two body calls.
- [x] Builder unit tests added — both cases in the new test; targeted run passes (1 passed, 0 failed).
- [x] Scope respected — only `crates/core/src/builder/mod.rs`; no ir.rs/docs/beans/scripts/goldens/
  components/other target changes. Existing goldens byte-identical.
- [x] Gate ./scripts/check.sh green — see table above (also runs no-local-paths check).

## Findings

- None. Note: user-facing docs are coordinator-owned post-merge; no docs change is expected in this lane.

## VERDICT: pass

Gate is green (164/164 tests, 0 clippy warnings, 36/36 goldens identical), scope is single-file, and the new tests verify ordered newline concatenation of multiple `useStyle` calls for module+body and body-only cases.
