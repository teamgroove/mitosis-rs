//! JS/TS-Transpile in Rust — die Naht für den Projekt-Build.
//!
//! Mitosis' `build` transpiliert zusätzlich alle Nicht-Mitosis-Dateien mit esbuild.
//! Das ist in einem wasm-Ziel unmöglich (kein Subprozess über eine Sprachgrenze,
//! kein Linux-ELF ausführbar). Der Weg in Rust ist dieselbe oxc-Kette, die auch
//! der Parser benutzt: parse -> transform -> codegen.
//!
//! Gehört Lane `transpile`. Signatur bitte stabil halten — `crates/build/src/build.rs` ruft sie auf:
//!
//!   transpile(quelltext, dateipfad, ziel) -> Result<String, String>
//!
//! `path` entscheidet über die Sprache (.ts/.tsx/.js/.jsx), `target` über die
//! Zielsprache des Mitosis-Builds (react, svelte, vue, html, solid) — daraus
//! ergeben sich JSX-Runtime und Endung der Importe.

/// Übersetzt eine einzelne Nicht-Mitosis-Datei nach JavaScript.
// Sobald `src/build.rs` (M5) gemergt ist, ruft der Build diese Funktion auf.
#[allow(dead_code)]
pub fn transpile(_source: &str, _path: &str, _target: &str) -> Result<String, String> {
    Err("Transpile noch nicht implementiert (Lane transpile)".to_string())
}
