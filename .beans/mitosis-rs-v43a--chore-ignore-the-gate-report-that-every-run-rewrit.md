---
# mitosis-rs-v43a
title: 'chore: ignore the gate report that every run rewrites'
status: in-progress
type: task
priority: normal
tags:
    - chore
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-25T18:14:15Z
parent: mitosis-rs-jg4c
---

testdata/gate/report.json wird von scripts/gate.sh bei jedem Lauf neu geschrieben und war am 25.12. zweimal kurz vor einem Commit. Gehört in .gitignore; der Report ist ein Messprotokoll, kein Quelltext.
