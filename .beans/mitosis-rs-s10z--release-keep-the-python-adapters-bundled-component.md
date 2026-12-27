---
# mitosis-rs-s10z
title: 'release: keep the Python adapter''s bundled component current'
status: completed
type: task
priority: high
tags:
    - distribution
created_at: 2026-12-25T18:14:15Z
updated_at: 2026-12-27T01:24:34Z
parent: mitosis-rs-jg4c
---

adapters/python/mitosis_rs/mitosis_rs_component.wasm ist eingecheckt und war am 25.12. zwei Tage älter als der Core; der Adapter war dadurch grün gegen ein Artefakt, während C und JS korrekt rot waren. Fix: im Release-Weg mitbauen und aktualisieren, plus eine Prüfung, die eine veraltete Kopie als Fehler meldet.

## Summary of Changes

Bereinigt 2026-12-27: Arbeit ist auf main erledigt (Commit a430717 ci(release): automate Homebrew tap and bundled Python component; release.yml baut/aktualisiert adapters/python/mitosis_rs/mitosis_rs_component.wasm); Bean war ohne Lane in-progress haengen geblieben.
