# mitosis-rs — Python-Adapter

> mitosis-rs ist ein inoffizieller Fork und Port von Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Nicht offiziell, nicht von Builder.io unterstützt.

Führt die WebAssembly-Component `mitosis_rs_component.wasm` (WIT-Welt `compiler`)
mit [`wasmtime-py`](https://pypi.org/project/wasmtime/) aus.

## Installation

```bash
uv pip install --python .venv/bin/python wasmtime pytest
uv pip install --python .venv/bin/python -e adapters/python
```

## Beispiel

```python
from pathlib import Path
from mitosis_rs import compile, compile_project, emit_ir, targets

source = Path("testdata/components/counter.lite.tsx").read_text()

print(targets())                       # 21 Ziele, u. a. "react", "svelte", "webcomponent"
print(compile(source, "svelte"))       # generierter Svelte-Code
print(compile(source, "react", path="counter.lite.tsx"))

files = compile_project(
    {
        "App.lite.tsx": source,
        "Header.lite.tsx": source,
    },
    "App.lite.tsx",
    "react",
)                                       # -> {"App.jsx": "...", "Header.jsx": "..."}

print(emit_ir(source))                 # IR als JSON-String
```

## Fehler

Compiler-Fehler werden als `MitosisError` mit der Originalmeldung der Component
weitergegeben:

```python
from mitosis_rs import compile, MitosisError

try:
    compile(source, "gibtsnicht")
except MitosisError as e:
    print(e)
```

## Tests

```bash
.venv/bin/python -m pytest -q
```
