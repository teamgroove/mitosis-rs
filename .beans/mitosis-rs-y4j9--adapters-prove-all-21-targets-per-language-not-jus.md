---
# mitosis-rs-y4j9
title: 'adapters: prove all 21 targets per language, not just 8 cases'
status: in-progress
type: task
priority: high
tags:
    - adapters
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-25T18:14:15Z
parent: mitosis-rs-jg4c
---

Heute prüft jeder Adapter acht Fälle an einer Komponente. Neuer Fall t9 'all targets': jede Sprache kompiliert die Fixture für alle 21 Ziele und vergleicht byteweise gegen eine vom CLI erzeugte Referenz. Erst damit ist '9 Sprachen' auch '9×21 Ziele'.
