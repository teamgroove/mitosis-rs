//! `mitosis-rs-build` — Projekt-Build für Mitosis-Komponenten.
mod build;
mod transpile;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = if args.first().map(String::as_str) == Some("build") {
        &args[1..]
    } else {
        &args[..]
    };
    let code = build::run(args);
    if code != 0 {
        std::process::exit(code);
    }
}
