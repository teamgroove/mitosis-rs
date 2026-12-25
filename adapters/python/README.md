# mitosis-rs — Python adapter

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

Runs the WebAssembly component `mitosis_rs_component.wasm` (WIT world `compiler`)
with [`wasmtime-py`](https://pypi.org/project/wasmtime/).

## Installation

```bash
uv pip install --python .venv/bin/python wasmtime pytest
uv pip install --python .venv/bin/python -e adapters/python
```

## Example

```python
from pathlib import Path
from mitosis_rs import compile, compile_project, emit_ir, targets

source = Path("testdata/components/counter.lite.tsx").read_text()

print(targets())                       # 21 targets, incl. "react", "svelte", "webcomponent"
print(compile(source, "svelte"))       # generated Svelte code
print(compile(source, "react", path="counter.lite.tsx"))

files = compile_project(
    {
        "App.lite.tsx": source,
        "Header.lite.tsx": source,
    },
    "App.lite.tsx",
    "react",
)                                       # -> {"App.jsx": "...", "Header.jsx": "..."}

print(emit_ir(source))                 # IR as a JSON string
```

## Errors

Compiler errors are raised as `MitosisError` carrying the component's original message:

```python
from mitosis_rs import compile, MitosisError

try:
    compile(source, "doesnotexist")
except MitosisError as e:
    print(e)
```

## Tests

```bash
cd adapters/python && uv run --with wasmtime --with pytest --python 3.13 pytest -q tests
```

Test names carry the case ids `t1`–`t9` from `docs/ADAPTER-TESTS.md` so coverage is machine-checkable.
