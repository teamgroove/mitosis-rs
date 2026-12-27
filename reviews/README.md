# reviews/

One file per reviewed lane, written by the reviewer agent, not by the author and not by the
coordinator. The coordinator merges only when the file exists and says `VERDICT: pass`.

Why a file: a review that lives in a pane scrollback or in the coordinator's own reasoning is
invisible to everyone else and gone at the next turn. René has to be able to read a verdict weeks
later, and the next agent has to be able to check what was actually verified.

## Naming

`reviews/<bean-id>-<lane-name>.md` — e.g. `reviews/ulv4-css-media-ulv4.md`.

## Format

```markdown
# Review <bean-id> <lane>

- lane: <branch> → merged into main as <sha> (or: not merged)
- range: git diff main...<branch>      (files touched: N)
- reviewer: <agent name>, fresh context, read-only
- date: YYYY-MM-DDTHH:MMZ

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok / fail |
| test | cargo test --workspace | N tests, N pass, N fail |
| clippy | ./scripts/clippy.sh | ok / N warnings |
| goldens | python3 scripts/compare.py | N/N identical |

## Acceptance (from the bean)

- [ ] criterion 1 — evidence
- [ ] criterion 2 — evidence

## Findings

- P2: <what is wrong, where, why it matters>
- P3: <…>

Each P2/P3 becomes a bean before the merge. Findings do not stay in this file only.

## VERDICT: pass | fail

One sentence of reasoning. A pass without the gate table above is not a pass.
```

## Rules

- The reviewer runs the gate itself. "The author said the tests pass" is not evidence.
- The reviewer is a **fresh agent** — not the author, not the coordinator that will merge.
- Read-only: the reviewer writes this file and nothing else in the repo.
- `fail` sends the findings back to the author's lane; no merge, no partial merge.
