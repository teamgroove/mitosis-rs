// mitosis-rs — Mitosis-Komponenten nach Zielsprachen übersetzen.
//
// Dünnes CLI-Binary für eine Datei bzw. stdin. Die Compiler-Kette liegt in
// `mitosis-rs-core`; der Projekt-Build ist ein eigenes Binary
// (`mitosis-rs-build` in crates/build).
mod cli;

fn main() {
    cli::run();
}
