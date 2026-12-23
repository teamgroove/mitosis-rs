// mitosis-rs — compile Mitosis components to target languages.
//
// Thin CLI binary for one file or stdin. The compiler chain lives in
// `mitosis-rs-core`; the project build is a separate binary
// (`mitosis-rs-build` in crates/build).
mod cli;

fn main() {
    cli::run();
}
