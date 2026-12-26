# Contributing

## Commit messages are English

This repository is public. Commit messages are read by people who do not speak German, and
they end up in changelogs, release notes and `git log` output of every clone and fork.

Write every commit message in English — subject and body, including trailers and the notes
that agents write about their own work.

```
feat(angular): standalone is the default mode, NgModule is opt-in

The generator emitted NgModule by default, which Angular 19 still accepts but
deprecates. The standalone form needs no `imports` array and matches what
`ng new` produces today.

Refs: #12
```

Conventions, briefly:

- Subject line: imperative, lower case, no trailing period, `type(scope): summary`
  with `type` in `feat`, `fix`, `docs`, `test`, `ci`, `chore`, `refactor`, `perf`.
- Body: why, not what — the diff already shows what changed. Wrap at 72 columns.
- One coherent change per commit. A commit that needs "and" in its subject is two commits.
- Reference the issue or bean when one exists.

## Checking

```bash
scripts/check-commit-language.py                 # last 50 commits
scripts/check-commit-language.py --range -5      # your last five, before you push
scripts/check-commit-language.py --all           # the whole history
```

The check exits non-zero when a message looks German (German-specific letters such as
`ä ö ü ß`, or German function words as whole words). It is a heuristic: it cannot prove a
message is good English, only catch the obvious cases. German words without umlauts are
the blind spot — write in English and it does not matter.

## History

Commits before 2026-12-24 contain German messages. That history is not rewritten, because
the repository is public and rewriting it would break every clone and fork. The check is
the guard for everything after that date.
