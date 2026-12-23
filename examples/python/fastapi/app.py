"""FastAPI-Beispiel: Mitosis-Komponenten ueber HTTP kompilieren.

Der Dienst haengt an der WebAssembly-Component von mitosis-rs — kein Node, kein
JavaScript, nur `wasmtime-py` und die Komponente.

    uvicorn app:app --reload

Autor: René Seimann. Unofficial fork and port of Mitosis (BuilderIO/mitosis).
"""

from __future__ import annotations

from fastapi import FastAPI, HTTPException
from fastapi.responses import HTMLResponse
from pydantic import BaseModel, Field

import mitosis_rs

app = FastAPI(
    title="mitosis-rs",
    description="Compile a Mitosis component (.lite.tsx) into any of the 21 targets.",
    version="0.0.2",
)

SAMPLE = """import { useState, Show, For } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);
  const [items, setItems] = useState(['a', 'b']);

  return (
    <div css={{ color: 'red', padding: '8px' }}>
      <button onClick={() => setCount(count + 1)}>+</button>
      <Show when={count > 0}>
        <span>{count}</span>
      </Show>
      <For each={items}>
        {(item) => <p>{item}</p>}
      </For>
    </div>
  );
}
"""


class CompileRequest(BaseModel):
    source: str = Field(..., description="Inhalt der .lite.tsx-Datei")
    target: str = Field("react", description="Ziel, z. B. react, svelte, vue")
    path: str = Field("component.lite.tsx", description="Dateiname, bestimmt den Parser")


@app.get("/health")
def health() -> dict:
    return {"status": "ok", "targets": len(mitosis_rs.targets()), "version": "0.0.2"}


@app.get("/targets")
def targets() -> dict:
    return {"targets": mitosis_rs.targets()}


@app.post("/compile")
def compile_component(request: CompileRequest) -> dict:
    """Kompiliert eine Komponente und gibt den erzeugten Code zurueck."""
    try:
        code = mitosis_rs.compile(request.source, request.target, request.path)
    except mitosis_rs.MitosisError as error:
        # Die Komponente meldet unbekannte Ziele und Syntaxfehler selbst.
        raise HTTPException(status_code=422, detail=str(error)) from error
    return {"target": request.target, "code": code}


@app.post("/ir")
def ir(request: CompileRequest) -> dict:
    """Gibt die Mitosis-IR als JSON aus, statt sie weiterzugeben."""
    try:
        return {"ir": mitosis_rs.emit_ir(request.source)}
    except mitosis_rs.MitosisError as error:
        raise HTTPException(status_code=422, detail=str(error)) from error


@app.get("/", response_class=HTMLResponse)
def index() -> str:
    return f"""<!doctype html>
<meta charset="utf-8">
<title>mitosis-rs — compile from Python</title>
<style>
  body {{ font: 15px/1.6 system-ui, sans-serif; max-width: 860px; margin: 2rem auto; padding: 0 1rem; }}
  textarea, select, button {{ font: inherit; }}
  textarea {{ width: 100%; height: 200px; }}
  pre {{ background: #161b22; color: #c9d1d9; padding: 1rem; overflow: auto; border-radius: 8px; }}
  .row {{ display: flex; gap: .5rem; align-items: center; margin: .75rem 0; }}
</style>
<h1>mitosis-rs</h1>
<p>Eine Komponente hier hinein, Ziel waehlen, kompilieren. Der Dienst laeuft in Python und
spricht die WebAssembly-Komponente direkt an.</p>
<div class="row">
  <select id="target"></select>
  <button id="run">Compile</button>
  <span id="status"></span>
</div>
<textarea id="source">{SAMPLE}</textarea>
<pre id="out">—</pre>
<script type="module">
const target = document.getElementById('target');
const status = document.getElementById('status');
const out = document.getElementById('out');
const source = document.getElementById('source');
const list = await (await fetch('/targets')).json();
for (const name of list.targets) {{
  const option = document.createElement('option');
  option.value = option.textContent = name;
  target.append(option);
}}
document.getElementById('run').onclick = async () => {{
  status.textContent = 'laeuft …';
  const response = await fetch('/compile', {{
    method: 'POST',
    headers: {{ 'content-type': 'application/json' }},
    body: JSON.stringify({{ source: source.value, target: target.value }}),
  }});
  const body = await response.json();
  status.textContent = response.ok ? 'ok' : 'Fehler';
  out.textContent = response.ok ? body.code : body.detail;
}};
</script>
"""
