# Python · Jupyter notebook

A runnable notebook that demonstrates the Python adapter of `mitosis-rs`. It talks to the
WebAssembly component directly through `wasmtime-py` — without Node and without JavaScript.

## Running it

```bash
uv venv .venv
source .venv/bin/activate
uv pip install -r requirements.txt
jupyter nbconvert --to notebook --execute --inplace compile.ipynb
jupyter lab compile.ipynb   # optional: open it interactively
```

`requirements.txt` installs `jupyter`, `nbconvert` and the adapter from the repository
(`-e ../../../adapters/python`). The cells run through `--execute --inplace` and the
outputs are stored inside the notebook.

## What the notebook shows

1. **Setup** — version and path of the installed adapter (`mitosis_rs`).
2. **All 21 targets** — `mitosis_rs.targets()` lists the target frameworks
   (among them `react`, `svelte`, `vue`, `angular`, `webcomponent`).
3. **One component, three targets** — the same `.lite.tsx` source is compiled to React,
   Svelte and Vue through `mitosis_rs.compile(source, target, path)`; the output shows the
   generated code per target.
4. **Mitosis IR as JSON** — `mitosis_rs.emit_ir(source)` returns the intermediate
   representation as a JSON string, parsed here with `json.loads` and printed formatted.
5. **Error cases** — an unknown target raises `MitosisError` carrying the component's own
   message.

Verified in this worktree: `compile.ipynb` ran through `nbconvert` and contains stored
outputs (among them `<script>` in the Svelte output and `<template>` in the Vue output, plus
the IR JSON).
