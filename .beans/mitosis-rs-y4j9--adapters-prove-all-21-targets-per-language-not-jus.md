---
# mitosis-rs-y4j9
title: 'adapters: prove all 21 targets per language, not just 8 cases'
status: completed
type: task
priority: high
tags:
    - adapters
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-27T01:24:34Z
parent: mitosis-rs-jg4c
---

Heute prüft jeder Adapter acht Fälle an einer Komponente. Neuer Fall t9 'all targets': jede Sprache kompiliert die Fixture für alle 21 Ziele und vergleicht byteweise gegen eine vom CLI erzeugte Referenz. Erst damit ist '9 Sprachen' auch '9×21 Ziele'.

## Summary of Changes

Bereinigt 2026-12-27: Arbeit ist auf main erledigt (Commit 5dd07a0 test(adapters): add all-targets parity case across all languages); Bean war ohne Lane in-progress haengen geblieben.
