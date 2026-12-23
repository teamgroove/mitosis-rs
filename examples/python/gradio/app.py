"""Gradio-Beispiel: Mitosis-Komponenten ueber eine Weboberflaeche kompilieren.

Der Kern ist die WebAssembly-Komponente von mitosis-rs, angesprochen ueber
`wasmtime-py` — kein Node, kein JavaScript ausser der Oberflaeche.

    python app.py
"""

from __future__ import annotations

import gradio as gr

import mitosis_rs

COUNTER = """import { useState, Show } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);

  return (
    <div css={{ color: 'red', padding: '8px' }}>
      <button onClick={() => setCount(count + 1)}>+</button>
      <Show when={count > 0}>
        <span>{count}</span>
      </Show>
    </div>
  );
}
"""

TODO = """import { useState, For } from '@builder.io/mitosis';

export default function TodoList(props) {
  const [todos, setTodos] = useState(['Buy milk', 'Write Rust']);

  return (
    <ul css={{ listStyle: 'none', padding: '0' }}>
      <For each={todos}>
        {(todo, index) => <li key={index}>{todo}</li>}
      </For>
    </ul>
  );
}
"""

EXAMPLES = {
    "Counter": COUNTER,
    "TodoList": TODO,
}


def compile_component(source: str, target: str) -> str:
    try:
        return mitosis_rs.compile(source, target, "component.lite.tsx")
    except mitosis_rs.MitosisError as error:
        return f"Fehler: {error}"


def load_example(name: str) -> str:
    return EXAMPLES.get(name, COUNTER)


with gr.Blocks(title="mitosis-rs") as demo:
    gr.Markdown(
        "# mitosis-rs\n"
        "Eine Komponente (.lite.tsx) hier hinein, Ziel waehlen, kompilieren. "
        "Der Kern laeuft als WebAssembly-Komponente direkt aus Python."
    )
    examples = gr.Radio(
        choices=list(EXAMPLES),
        value="Counter",
        label="examples",
    )
    source = gr.Textbox(
        label="source",
        lines=18,
        value=COUNTER,
    )
    target = gr.Dropdown(
        choices=mitosis_rs.targets(),
        value="react",
        label="target",
    )
    run = gr.Button("Compile", variant="primary")
    output = gr.Code(label="output", language="javascript")

    examples.change(load_example, inputs=examples, outputs=source)
    run.click(compile_component, inputs=[source, target], outputs=output)

if __name__ == "__main__":
    demo.launch(server_name="127.0.0.1", server_port=7861)
