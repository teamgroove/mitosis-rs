# Review g49n use-target-fixes-g49n

- lane: feat/use-target-fixes-g49n → not merged
- range: git diff main...feat/use-target-fixes-g49n      (files touched: 2)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T01:50Z

Files touched: `crates/core/src/builder/mod.rs` (+349/-25), `crates/core/src/codegen/mod.rs`
(+83/-0); 432 insertions, 25 deletions across commits `287df48` and `f7ab382` (plus merge
`main` in `122dcc8`). Both are in the allowed file set; `ir.rs`, other codegen files, docs,
`.beans`, scripts, goldens, `testdata/components` and `testdata/challenges` are untouched.
`git status --short` was empty before and after the gate; `git diff main...HEAD` over
`testdata/golden` and `testdata/components` is empty.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-target-fixes-g49n` (HEAD `122dcc8`)
via `./scripts/check.sh`, which invokes the four commands below.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 121 tests, 121 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN — mergeable.` (3-step wrapper `0/3`..`3/3`; the four
measured steps above all ran and passed). Goldens cover 6 components × 6 targets, all `ok`.
The worktree's committed `scripts/check.sh` is unchanged from main.

## Acceptance (from the beans / spec)

- [x] `mitosis-rs-g49n`: nested `useTarget` calls are rejected clearly and no longer leak from
  template-literal interpolation. `scan_use_targets_into` now recursively scans `${...}` spans
  (`crates/core/src/builder/mod.rs`), `nested_use_target_inside_template_literal_is_rejected_clearly`
  asserts the error, and a manual stdin probe of the previous fail repro exits 1 with
  `builder: <input>: useTarget: nested useTarget calls are not supported`. A nested template
  inside an interpolation is also rejected (`nested useTarget calls are not supported`).
- [x] `mitosis-rs-hqlr`: regex literals with escaped parens and character classes are handled,
  including after line comments. `slash_starts_regex` now calls `line_comment_start` to skip
  `//` comment lines in the backward scan; `find_matching_paren`/`find_matching_brace` skip
  regex literals and comments. Regression tests added:
  `use_target_branch_with_regex_parenthesis_resolves_per_target`,
  `use_target_branch_with_regex_character_class_resolves_per_target`, and
  `use_target_branch_with_regex_after_line_comment_resolves_per_target`. Manual probes of
  `/a\)b/` after `// leading comment`, `/[)]/`, after a block comment, and after two comment
  lines all exit 0 and select the React branch; Vue/html select their own/default branch.
- [x] `mitosis-rs-lnlo`: standalone top-level `useTarget({...})` expression statement is still
  rejected explicitly by `is_standalone_use_target_statement` with
  `standalone top-level useTarget expression statement is not supported; assign the result or call it inside a hook`,
  covered by `standalone_top_level_use_target_statement_is_rejected`; unchanged from prior review.
- [x] Scope: only the two allowed Rust files changed; tests are inside those files; no docs,
  beans, scripts, golden or component changes; worktree clean before/after; no artifacts.
- [x] Gate: build ok, 121/121 tests, clippy 0 warnings, 36/36 goldens identical.

## Findings

No P1/P2/P3 findings remain; all three findings from the previous fail review are verified fixed
with automated tests and manual repro checks.

Residual limitations (non-blocking): `slash_starts_regex` is a best-effort lexical heuristic,
so a regex literal immediately after an ambiguous token such as an `if (...)` condition's `)`
(e.g. `if (x) /a\)b/.test(s)`) is still classified as division and can truncate the scan; full
handling would require parser/statement context. Similarly, a regex containing `//` before a
newline is not parsed by `line_comment_start`'s line scan. These are pre-existing heuristic
edges outside the fixed g49n/hqlr findings.

## VERDICT: pass

All prior P2/P3 findings are fixed with regression tests and verified manual repros, scope and
goldens are unchanged, and the reviewer-run gate is green (121/121 tests, 0 clippy warnings,
36/36 goldens identical).
