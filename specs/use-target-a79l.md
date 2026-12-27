# Lane use-target-a79l — resolve `useTarget` per target (a79l)

You work in `/home/agents/workspace/projects/mitosis-rs-wt/use-target-a79l`, branch
`feat/use-target-a79l`, based on `main` of `mitosis-rs` (a Rust port of the JavaScript
Mitosis compiler). Do not switch branches, do not push, do not merge into main. You may
run `git merge main` inside your branch before reporting, as described below.

## Bean and acceptance criteria

Bean `mitosis-rs-a79l` (read the full body with `beans show mitosis-rs-a79l`):

> resolve `useTarget` per target (missing -> supported)
>
> `useTarget` is carried verbatim into the output with no import and never evaluated per
> target, so a target-specific branch reaches every target as dead code.
>
> Scope:
> - `crates/core/src/builder/mod.rs`: parse `useTarget({ react: ..., vue: ... })` into
>   the IR.
> - `crates/core/src/codegen/`: pick the branch for the emitting target, fall back to
>   `default`.
>
> Acceptance:
> - Fixture with three `useTarget` branches compiles to the right branch in each target.
> - `docs/content/JSX-LITE.md` row `useTarget` says *supported*.
> - `scripts/check.sh` green.

The coordinator updates the `docs/content/JSX-LITE.md` row after the merge, not this
lane.

## Allowed files

Only touch these files:

- `crates/core/src/builder/mod.rs` — only `useTarget` parsing / IR insertion. Do not
  alter hooks, `Show`, `For`, `useStore`, context or ref collection; other lanes are
  working there.
- `crates/core/src/ir.rs` — only fields or types needed to carry `useTarget` choices.
- `crates/core/src/codegen/*.rs` — only `useTarget` resolution and emission. Do not
  touch style emission for the `css` prop (another lane is working there) or the hook,
  `Show`, `For` code paths.
- `testdata/challenges/*.lite.tsx` — a new fixture with three `useTarget` branches (the
  challenge corpus has no stored golden).
- Unit tests inside the allowed files.

Do **not** touch `docs/content/JSX-LITE.md`, `docs/src/**`, `docs/astro.config.mjs`,
`.beans/**`, `scripts/check.sh`.

## Rules

1. **Read with lean-ctx, not with raw shell.** `ctx_read` for files (never `cat`/`sed -n`),
   `ctx_grep`/`ctx_find` for searches (never `grep -rn`/`find` over the tree), `ctx_shell` for
   build and test output so only the summary enters your context, `ctx_diff` for large diffs.
   Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
   A lane without this sentence reads raw: measured 30–68 shell reads per lane against
   0–6 ctx calls.
2. **Existing goldens must stay byte-identical.** `python3 scripts/compare.py` compares
   against recorded goldens under `testdata/golden/`. Do not regenerate or edit any
   existing golden. **If a golden changes, stop and report why instead of regenerating
   it.**
3. **Gate before you report:** `./scripts/check.sh` must be green (build, tests, clippy
   `-D warnings`, goldens, no machine-local paths). Paste the step results in your
   report.
4. **Commit** in English with conventional prefix (`feat(core):`) and mention the bean
   id `mitosis-rs-a79l` in the message. Do not push.
5. **Before you report**, run `git merge main` inside your branch so integration state
   is visible. If that merge has conflicts, do not drop either side's work: stop and
   report the conflicted files so the coordinator resolves them.

## Report

When the gate is green, call `horch done`. The body must be one short paragraph,
**without backticks, `$()` or quotes** (the shell of your pane evaluates it): what
changed, how each target resolves branches and falls back to `default`, and the
check.sh numbers. Then stop — do not start work that is not in this spec.
