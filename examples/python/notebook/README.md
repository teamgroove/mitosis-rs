# Python · Jupyter-Notebook

Ein ausführbares Notebook, das den Python-Adapter von `mitosis-rs` zeigt. Es
spricht die WebAssembly-Komponente direkt über `wasmtime-py` an — ohne Node und
ohne JavaScript.

## Ausführen

```bash
uv venv .venv
source .venv/bin/activate
uv pip install -r requirements.txt
jupyter nbconvert --to notebook --execute --inplace compile.ipynb
jupyter lab compile.ipynb   # optional: interaktiv öffnen
```

`requirements.txt` installiert `jupyter`, `nbconvert` und den Adapter aus dem
Repo (`-e ../../../adapters/python`). Die Zellen werden mit
`--execute --inplace` ausgeführt und die Ausgaben im Notebook gespeichert.

## Was das Notebook zeigt

1. **Setup** — Version und Pfad des installierten Adapters (`mitosis_rs`).
2. **Alle 21 Ziele** — `mitosis_rs.targets()` listet die Ziel-Frameworks auf
   (u. a. `react`, `svelte`, `vue`, `angular`, `webcomponent`).
3. **Eine Komponente, drei Ziele** — dieselbe `.lite.tsx`-Quelle wird per
   `mitosis_rs.compile(source, target, path)` nach React, Svelte und Vue
   kompiliert; die Ausgabe zeigt den erzeugten Code je Ziel.
4. **Mitosis-IR als JSON** — `mitosis_rs.emit_ir(source)` liefert die
   Zwischensprache als JSON-String, hier mit `json.loads` geparst und
   formatiert ausgegeben.
5. **Fehlerfälle** — ein unbekanntes Ziel wirft `MitosisError` mit der
   Originalmeldung der Komponente.

Verifiziert in diesem Worktree: `compile.ipynb` wurde mit `nbconvert`
ausgeführt und enthält gespeicherte Ausgaben (u. a. `<script>` im Svelte- und
`<template>` im Vue-Output sowie die IR-JSON).
