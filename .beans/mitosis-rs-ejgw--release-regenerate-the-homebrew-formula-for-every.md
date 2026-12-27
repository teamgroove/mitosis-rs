---
# mitosis-rs-ejgw
title: 'release: regenerate the Homebrew formula for every tag'
status: completed
type: task
priority: high
tags:
    - distribution
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-27T01:24:34Z
parent: mitosis-rs-jg4c
---

Die Formula im Tap teamgroove/homebrew-tap steht auf 0.0.2, das Release ist 0.0.3 — 'brew install teamgroove/tap/mitosis-rs' liefert die alte Version. Fix: der Release-Job erzeugt die Formula nach dem Tag mit scripts/brew-formula.mjs aus den Release-Assets und pusht sie in den Tap (Secret TAP_TOKEN). Zusätzlich jetzt einmal 0.0.3 nachziehen.

## Summary of Changes

Bereinigt 2026-12-27: Arbeit ist auf main erledigt (Commit a430717 ci(release): automate Homebrew tap and bundled Python component; release.yml regenerates formula via scripts/brew-formula.mjs and pushes to teamgroove/homebrew-tap); Bean war ohne Lane in-progress haengen geblieben.
