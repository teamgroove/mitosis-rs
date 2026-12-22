//! Der Standardmodus ist das Produkt — und wird hier am Binary geprüft, nicht am Generator.
//!
//! Grund: das Options-Objekt, das die CLI baut, beeinflusst die Ausgabe. Ein Test, der
//! `codegen::generate` direkt aufruft, prüft deshalb einen anderen Pfad als den, den ein
//! Nutzer bekommt.
//!
//! Die Golden-Tests in `codegen/*.rs` prüfen `Options::COMPAT`, also die byte-genaue
//! Nachbildung. Ohne diese Datei wäre ausgerechnet die Standardausgabe ungetestet.
use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mitosis-rs")
}

/// Gültige Mitosis-Form: `useState` je Wert über Destrukturierung.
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

/// Objekt-State über `useStore` — dafür erzeugt das Original `useLocalProxy` aus valtio.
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
        .expect("starten");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(source.as_bytes())
        .expect("schreiben");
    let out = child.wait_with_output().expect("warten");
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
    assert!(!out.contains("valtio"), "React zieht weiter valtio:\n{out}");
    assert!(out.contains("useState"), "kein useState in:\n{out}");
}

#[test]
fn svelte_has_no_undocumented_runtime_dependency() {
    let out = run(&["-t", "svelte"]);
    assert!(
        !out.contains("on-change"),
        "Svelte zieht weiter on-change:\n{out}"
    );
}

#[test]
fn html_has_no_builder_artefacts() {
    let out = run(&["-t", "html"]);
    assert!(!out.contains("data-el"), "data-el in HTML:\n{out}");
    assert!(!out.contains("<!--"), "Kommentar-Artefakt in HTML:\n{out}");
}

#[test]
fn vue_has_no_invented_class_names() {
    let out = run(&["-t", "vue"]);
    assert!(!out.contains("class=\"div\""), "erfundene Klasse:\n{out}");
}

#[test]
fn every_target_ends_with_exactly_one_newline() {
    for target in ["react", "svelte", "vue", "html", "solid"] {
        let out = run(&["-t", target]);
        assert!(
            out.ends_with('\n') && !out.ends_with("\n\n"),
            "{target}: erwartet genau ein abschließendes Newline"
        );
    }
}

/// Gegenprobe: der Kompatibilitätsmodus muss die Eigenheiten weiter nachbilden.
/// Fällt dieser Test, prüft das Gate nichts mehr.
#[test]
fn compat_mode_still_reproduces_the_original_warts() {
    assert!(
        run_with(STORE, &["--compat", "-t", "react"]).contains("useLocalProxy("),
        "Kompatibilitätsmodus hat useLocalProxy verloren — das Gate ist dann blind"
    );
    assert!(
        run(&["--compat", "-t", "svelte"]).contains("on-change"),
        "Kompatibilitätsmodus hat on-change verloren"
    );
    assert!(
        run(&["--compat", "-t", "html"]).contains("data-el"),
        "Kompatibilitätsmodus hat die data-el-Attribute verloren"
    );
    assert!(
        run(&["--compat", "-t", "react"]).ends_with("\n\n"),
        "Kompatibilitätsmodus muss das zusätzliche Newline des Originals behalten"
    );
}

/// Im Standardmodus darf aus `useStore` keine valtio-Abhängigkeit werden.
#[test]
fn modern_store_has_no_valtio_either() {
    let out = run_with(STORE, &["-t", "react"]);
    assert!(!out.contains("valtio"), "useStore zieht valtio:\n{out}");
}

/// Die Vue-Ausgabe des Originals trägt eine Diagnose in stdout: "Could not replace node."
/// Im Standardmodus ist das kein Vue-Code und darf nicht in der Datei landen.
#[test]
fn vue_output_carries_no_foreign_diagnostics() {
    let out = run(&["-t", "vue"]);
    assert!(
        !out.contains("Could not replace node"),
        "Diagnose des Originals in der Standardausgabe:\n{out}"
    );
    assert!(
        out.trim_start().starts_with("<template>"),
        "Vue-Ausgabe muss mit <template> beginnen:\n{out}"
    );
}
