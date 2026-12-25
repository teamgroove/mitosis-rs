---
# mitosis-rs-ejgw
title: 'release: regenerate the Homebrew formula for every tag'
status: in-progress
type: task
priority: high
tags:
    - distribution
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-25T18:14:15Z
parent: mitosis-rs-jg4c
---

Die Formula im Tap teamgroove/homebrew-tap steht auf 0.0.2, das Release ist 0.0.3 — 'brew install teamgroove/tap/mitosis-rs' liefert die alte Version. Fix: der Release-Job erzeugt die Formula nach dem Tag mit scripts/brew-formula.mjs aus den Release-Assets und pusht sie in den Tap (Secret TAP_TOKEN). Zusätzlich jetzt einmal 0.0.3 nachziehen.
