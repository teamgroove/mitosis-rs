# Lane spec template

Copy this file to `specs/<thema>-<beanid>.md` and fill it in. The section list is not
decoration: a lane spec that skips *Read with lean-ctx* produces a worker that greps and seds
its way through the tree — measured on 2026-12-27: 109 raw shell calls and zero ctx calls in
one lane, while two sibling lanes with the clause made 43 and 35 ctx calls out of 44 and 53
tool calls. The clause belongs in the spec, not in a skill directory the worker never opens.

## Title

One line: what the lane delivers, with the bean ids in parentheses.

## Why

Two or three sentences a stranger can act on. Link the bean: `beans show <id>`.

## Read with lean-ctx — mandatory

- Files: `ctx_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search` / `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no `ctx_*` tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

Paths and function names. The worker should not have to search for the area.

## Rules

1. **Allowed files.** List them explicitly. Anything outside the list is a question to the
   coordinator, not an edit.
2. **Gate.** The exact commands (`./scripts/check.sh`), and which numbers count as evidence.
3. **Invariants that must survive.** For this repo: recorded goldens stay byte-identical; if a
   golden changes, stop and report instead of regenerating it.
4. **Docs move with the code.** Name the file and the row/sentence that has to change.
5. **Commit style.** Conventional prefix, English, bean id in the message. No push.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell evaluates
them). Numbers from the gate, not adjectives.
