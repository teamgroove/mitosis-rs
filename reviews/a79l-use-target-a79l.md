# Review mitosis-rs-a79l use-target-a79l

> **Nachtrag / retrospective artifact.** This review was written on **2026-12-27T01:20Z (UTC)**,
> after the lane had already been merged, because the review-artifact rule was introduced later
> in the repository history. It is not a pre-merge approval; it records a retroactive verification
> of the merged commit range on main.

- lane: feat/use-target-a79l → merged into main as 77e783e
- range: git diff 77e783e^1 77e783e (feature commit 34fb7cc)      (files touched: 4)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T01:20Z

Files touched: `crates/core/src/builder/mod.rs`, `crates/core/src/codegen/mod.rs`,
`crates/core/src/ir.rs`, `testdata/challenges/use-target.lite.tsx` (+615/-11).

## Gate, run by the reviewer itself

Run in the main checkout at `/home/agents/workspace/projects/mitosis-rs` (HEAD `e8d0c34`) via
`./scripts/check.sh`. Main has unrelated pre-existing uncommitted docs/scripts changes; they were
left untouched.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 110 tests, 110 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN — mergeable.` (also step 4/4: no machine-local paths in 121
published files).

## Acceptance (from the bean)

- [x] Fixture with three `useTarget` branches compiles to the right branch in each target —
  `testdata/challenges/use-target.lite.tsx` has `react` / `vue` / `default` branches. Checked with
  `target/debug/mitosis-rs --compat -t <target>` on all 21 targets: `react` emits `React branch`,
  `vue` emits `Vue branch`, every other target resolves to `Default branch` and none emits a wrong
  branch (liquid emits no branch literal because its store getter is not inlined — pre-existing
  target limitation). Unit tests in `crates/core/src/codegen/mod.rs` cover react/vue branch
  selection, default fallback for solid/svelte/html, function-body branches, top-level binding, and
  the missing-default error.
- [x] `resolve_target_blocks` picks the emitting target's branch or `default`, before any target
  generator runs — `crates/core/src/codegen/mod.rs:133-215`; IR carries `targetBlocks` from
  `builder/mod.rs` (`scan_use_targets`) into `ir.rs`.
- [x] `docs/content/JSX-LITE.md` row `useTarget` says supported and counts are consistent — row
  `useTarget` now says `supported` (`docs/content/JSX-LITE.md:542`). The row was updated after the
  merge by the coordinator in commit `29f191f` on main; current main counts are 11 supported,
  6 partial, 3 missing (20 features), reflecting later lanes as well.
- [x] `scripts/check.sh` green — gate table above, run by the reviewer on main.

## Findings

No P1/P2 findings. The three P3s found in the earlier fresh review were turned into follow-up
beans on the board (todo, low priority):

- P3: Nested `useTarget` calls inside a selected branch stay unresolved (`scan_use_targets` advances
  past the outer call), so the chosen branch can emit an unimported `useTarget(...)` —
  `crates/core/src/builder/mod.rs:436`; tracked as `mitosis-rs-g49n`.
- P3: `find_matching_paren` does not understand regex literals, so a `)` inside a regex literal in a
  branch can terminate the call scan early — `crates/core/src/builder/mod.rs:198`; tracked as
  `mitosis-rs-hqlr`.
- P3: A standalone top-level `useTarget({...})` expression statement in a component body is not
  collected or emitted — `crates/core/src/builder/mod.rs:793`; tracked as `mitosis-rs-lnlo`.

## VERDICT: pass

The merged lane resolves `useTarget` per target with `default` fallback across the generators,
updates the fixture and docs, and passes the full main gate with all 110 tests and 36/36 goldens
identical; the only findings are the three P3 limitations already tracked as beans.
