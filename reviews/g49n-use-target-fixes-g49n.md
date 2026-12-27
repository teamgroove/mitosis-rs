# Review g49n use-target-fixes-g49n

- lane: feat/use-target-fixes-g49n → not merged
- range: git diff main...feat/use-target-fixes-g49n      (files touched: 2)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T01:40Z

Files touched: `crates/core/src/builder/mod.rs`, `crates/core/src/codegen/mod.rs` (+216/-0,
commit `287df48`). Both are in the allowed file set; `ir.rs`, other codegen files, docs,
`.beans`, scripts, goldens, `testdata/components` and `testdata/challenges` are untouched.
`git status --short` was empty before and after the gate; `git diff main...HEAD` over
`testdata/golden` and `testdata/components` is empty.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-target-fixes-g49n` (HEAD `287df48`)
via `./scripts/check.sh`.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 117 tests, 117 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN — mergeable.` Note: the branch's committed `check.sh` is the
older 3-step chain (`0/3`..`3/3`) and has no `4/4 no machine-local paths` step; main currently has
that as an uncommitted working-tree change (`scripts/check.sh` modified,
`scripts/check-no-local-paths.py` untracked). The lane diff adds no docs or machine-local paths,
so step 4 is not exercised by this branch.

## Acceptance (from the beans / spec)

- [ ] `mitosis-rs-g49n`: nested `useTarget` calls are rejected clearly, tested, and do not silently
  leak — direct nested call (`crates/core/src/builder/mod.rs` recursive `scan_use_targets` check)
  errors with `builder: <input>: useTarget: nested useTarget calls are not supported`, and
  `nested_use_target_call_is_rejected_clearly` asserts it. **However**, a nested call inside a
  template-literal interpolation in a branch is still skipped by the scanner and leaks silently:
  `react: \`${useTarget({ react: 'inner', default: 'inner default' })}\`` exits 0 and emits the
  unresolved `useTarget(...)` expression in React output with no import. The acceptance criterion
  "does not silently leak" is therefore not met.
- [ ] `mitosis-rs-hqlr`: regex literals with escaped parens and character classes recognized so a
  `)` inside a regex does not terminate the scan — normal cases work: the codegen test
  `use_target_branch_with_regex_parenthesis_resolves_per_target` covers `/a\)b/`, and a manual
  check with `/[)]/` resolved to the react branch and emitted neither Vue nor default branch.
  **However**, a regex literal on the line after a `//` comment is still misclassified as division
  by `slash_starts_regex` (`crates/core/src/builder/mod.rs:506-538` skips the newline before the
  backward `//` check), so `/a\)b/` there terminates the scan at the `)` and fails with
  `builder: <input>: useTarget: invalid useTarget options: Unterminated regular expression`.
  Regex recognition is not yet robust for valid branch code.
- [x] `mitosis-rs-lnlo`: standalone top-level `useTarget({...})` expression statement is handled
  explicitly — `is_standalone_use_target_statement` rejects it in `build_with_file_mode` with
  `builder: <input>: useTarget: standalone top-level useTarget expression statement is not
  supported; assign the result or call it inside a hook`, and
  `standalone_top_level_use_target_statement_is_rejected` asserts it. Clear error, no silent drop.
- [x] Scope: only the two allowed Rust files changed; tests live inside those files; goldens and
  fixtures unchanged; worktree clean before/after; no artifacts committed.
- [x] Gate: `./scripts/check.sh` green, 117/117 tests, 0 clippy warnings, 36/36 goldens identical.

## Findings

- P2 (`mitosis-rs-g49n`): nested `useTarget` inside a template-literal interpolation in a branch
  is still skipped (`scan_use_targets` skips backticks wholesale, `builder/mod.rs:786-798`, so the
  new recursive check at `builder/mod.rs:844-850` sees no nested call) and the selected branch
  emits an unimported `useTarget(...)` with exit 0. Repro:
  `/tmp/opencode/review-g49n/nested-template.lite.tsx` emits
  `useState(() => \`${useTarget({ react: 'inner', default: 'inner default' })}\`)` for `-t react`.
  Must be collected or rejected explicitly; add a regression test. Become a bean.
- P2 (`mitosis-rs-hqlr`): `slash_starts_regex` misclassifies a regex literal preceded by a line
  comment because whitespace skipping crosses the newline before the backward `//` check
  (`builder/mod.rs:506-538`). Repro:
  `/tmp/opencode/review-g49n/comment-regex.lite.tsx` (branch value on the line after
  `// leading comment`, regex `/a\)b/`) exits 1 with `invalid useTarget options: Unterminated
  regular expression`, the exact early-termination symptom hqlr targets. Handle comments in the
  backward scan (or pass the comment-stripped view) and add a test. Become a bean.
- P3 (`mitosis-rs-hqlr`): the added regression test only exercises escaped parentheses `/a\)b/`;
  character-class handling (`skip_js_regex` `in_class`) works when manually tested with `/[)]/`
  but has no automated test. Add a character-class case so the hqlr fix cannot regress silently.

## VERDICT: fail

Direct nested/standalone rejections are clear and tested and the gate is green, but a nested
`useTarget` inside a template-literal branch still leaks unresolved without import, and a regex
literal after a line comment still breaks the `useTarget` scan, so the g49n and hqlr acceptance
criteria are not fully met.
