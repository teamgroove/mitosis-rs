# Python · FastAPI

An HTTP service that compiles Mitosis components. It talks to the WebAssembly component of
`mitosis-rs` directly — through `wasmtime-py`, without Node and without JavaScript.

```bash
python3 -m venv .venv && . .venv/bin/activate
pip install -r requirements.txt
uvicorn app:app --reload
```

Then open <http://127.0.0.1:8000> — the page has a text field and a target selector and
prints the generated code.

## Endpoints

| Method | Path | Purpose |
|---|---|---|
| `GET` | `/health` | status and number of targets |
| `GET` | `/targets` | all 21 targets |
| `POST` | `/compile` | `{source, target, path}` -> `{target, code}` |
| `POST` | `/ir` | `{source}` -> the Mitosis IR as JSON |

```bash
curl -s localhost:8000/compile \
  -H 'content-type: application/json' \
  -d '{"source":"export default function A(p){return <div>{p.x}</div>;}","target":"svelte"}' \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])'
```

Unknown targets and syntax errors come back as `422` with the component's own message —
the component checks both itself; the service only passes it through.

## Why `wasmtime-py` and not the CLI

This example shows the route through the **component**: the same core that runs as a binary
and in the browser, here driven from Python. Someone who only wants to compile uses the CLI
(`mitosis-rs`).
