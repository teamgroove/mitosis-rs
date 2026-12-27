---
# mitosis-rs-v43a
title: 'chore: ignore the gate report that every run rewrites'
status: completed
type: task
priority: normal
tags:
    - chore
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-27T01:24:34Z
parent: mitosis-rs-jg4c
---

testdata/gate/report.json wird von scripts/gate.sh bei jedem Lauf neu geschrieben und war am 25.12. zweimal kurz vor einem Commit. Gehört in .gitignore; der Report ist ein Messprotokoll, kein Quelltext.

## Summary of Changes

Bereinigt 2026-12-27: Arbeit ist auf main erledigt (Commit 995f162 chore: ignore the gate report that every run rewrites; .gitignore enthaelt testdata/gate/report.json); Bean war ohne Lane in-progress haengen geblieben.
