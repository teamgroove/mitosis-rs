//! Standard mode is the product — and is checked here at the binary, not at the generator.
//!
//! Reason: the options object that the CLI builds affects the output. A test that
//! calls `codegen::generate` directly checks a different path than the one a user
//! gets.
//!
//! The golden tests in `codegen/*.rs` check `Options::COMPAT`, i.e. the byte-exact
//! reproduction. Without this file, the standard output would be the one thing untested.
use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs")
}

/// Valid Mitosis form: `useState` per value via destructuring.
const COUNTER: &str = r#"import { useState, Show, For } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);
  const [items, setItems] = useState(['a', 'b']);

  return (
    <div css={{ color: 'red', padding: '8px' }}>
      <button onClick={() => setCount(count + 1)}>+</button>
      <Show when={count > 0}><span>{count}</span></Show>
      <For each={items}>{(item, index) => <p key={index}>{item}</p>}</For>
    </div>
  );
}
"#;

/// Object state via `useStore` — for this the original emits `useLocalProxy` from valtio.
const STORE: &str = r#"import { useStore } from '@builder.io/mitosis';

export default function Holder(props) {
  const state = useStore({ first: 'Ada', last: 'Lovelace' });
  return <div>{state.first}</div>;
}
"#;

fn run_with(source: &str, args: &[&str]) -> String {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(source.as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("wait");
    assert!(
        out.status.success(),
        "exit {:?}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf8")
}

fn run(args: &[&str]) -> String {
    run_with(COUNTER, args)
}

#[test]
fn react_has_no_undocumented_runtime_dependency() {
    let out = run(&["-t", "react"]);
    assert!(!out.contains("valtio"), "React still pulls in valtio:\n{out}");
    assert!(out.contains("useState"), "no useState in:\n{out}");
}

#[test]
fn svelte_has_no_undocumented_runtime_dependency() {
    let out = run(&["-t", "svelte"]);
    assert!(
        !out.contains("on-change"),
        "Svelte still pulls in on-change:\n{out}"
    );
}

#[test]
fn html_has_no_builder_artefacts() {
    let out = run(&["-t", "html"]);
    assert!(!out.contains("data-el"), "data-el in HTML:\n{out}");
    assert!(!out.contains("<!--"), "comment artifact in HTML:\n{out}");
}

#[test]
fn vue_has_no_invented_class_names() {
    let out = run(&["-t", "vue"]);
    assert!(!out.contains("class=\"div\""), "invented class:\n{out}");
}

#[test]
fn every_target_ends_with_exactly_one_newline() {
    for target in ["react", "svelte", "vue", "html", "solid"] {
        let out = run(&["-t", target]);
        assert!(
            out.ends_with('\n') && !out.ends_with("\n\n"),
            "{target}: expected exactly one trailing newline"
        );
    }
}

/// Counter-check: compatibility mode must keep reproducing the quirks.
/// If this test fails, the gate no longer checks anything.
#[test]
fn compat_mode_still_reproduces_the_original_warts() {
    assert!(
        run_with(STORE, &["--compat", "-t", "react"]).contains("useLocalProxy("),
        "compatibility mode lost useLocalProxy — the gate is blind then"
    );
    assert!(
        run(&["--compat", "-t", "svelte"]).contains("on-change"),
        "compatibility mode lost on-change"
    );
    assert!(
        run(&["--compat", "-t", "html"]).contains("data-el"),
        "compatibility mode lost the data-el attributes"
    );
    assert!(
        run(&["--compat", "-t", "react"]).ends_with("\n\n"),
        "compatibility mode must keep the extra newline of the original"
    );
}

/// In standard mode, `useStore` must not become a valtio dependency.
#[test]
fn modern_store_has_no_valtio_either() {
    let out = run_with(STORE, &["-t", "react"]);
    assert!(!out.contains("valtio"), "useStore zieht valtio:\n{out}");
}

/// The original's Vue output carries a diagnostic on stdout: "Could not replace node."
/// In standard mode that is not Vue code and must not end up in the file.
#[test]
fn vue_output_carries_no_foreign_diagnostics() {
    let out = run(&["-t", "vue"]);
    assert!(
        !out.contains("Could not replace node"),
        "original diagnostic in standard output:\n{out}"
    );
    assert!(
        out.trim_start().starts_with("<template>"),
        "Vue output must start with <template>:\n{out}"
    );
}
