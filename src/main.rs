// mitosis-rs — Mitosis-Komponenten nach Zielsprachen übersetzen.
//
// Modulschnitt = Lane-Schnitt. Jede Datei gehört genau einer Lane, damit
// parallele Agenten sich nicht in die Quere kommen:
//
//   src/parse.rs        M0 JSX-Outline (Debug-Ausgabe)
//   src/ir.rs           Vertrag: typisierte Mitosis-IR      [Lane A]
//   src/builder/mod.rs  AST → IR                            [Lane E]
//   src/codegen/react.rs    IR → React                        [Lane B]
//   src/codegen/{svelte,vue,html,solid}.rs                   [Lane C]
//   src/cli.rs          Argumente, stdin, Dateien           [Lane D]
//
// main.rs gehört keiner Lane. Neue Module hier eintragen, sonst nichts.
mod builder;
mod cli;
mod codegen;
mod ir;
mod parse;
mod transpile;

fn main() {
    cli::run();
}
