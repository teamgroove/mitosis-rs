---
# mitosis-rs-s10z
title: 'release: keep the Python adapter''s bundled component current'
status: in-progress
type: task
priority: high
tags:
    - distribution
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-25T18:14:15Z
parent: mitosis-rs-jg4c
---

adapters/python/mitosis_rs/mitosis_rs_component.wasm ist eingecheckt und war am 25.12. zwei Tage älter als der Core; der Adapter war dadurch grün gegen ein Artefakt, während C und JS korrekt rot waren. Fix: im Release-Weg mitbauen und aktualisieren, plus eine Prüfung, die eine veraltete Kopie als Fehler meldet.
