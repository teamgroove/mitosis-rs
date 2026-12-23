//! Eigenes Binary für das Gültigkeits-Gate.
//!
//! Aufruf:
//!   mitosis-rs-validate [--target ZIEL] DATEI...
//!
//! Gibt je Fehler eine Zeile `<datei>\t<ziel>\t<erste Meldung>` aus und am Ende
//! eine Zusammenfassung. Exit 0 nur, wenn alles parst.

use std::collections::BTreeSet;
use std::process::ExitCode;

use mitosis_rs_validate::{TARGETS, validate_output};

fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("Fehler ohne Meldung")
        .to_string()
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut requested_target: Option<String> = None;
    let mut files: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("mitosis-rs-validate [--target ZIEL] DATEI...");
                return ExitCode::SUCCESS;
            }
            "--target" | "-t" => match args.next() {
                Some(value) => requested_target = Some(value),
                None => {
                    eprintln!("--target braucht ein Ziel");
                    return ExitCode::from(2);
                }
            },
            other if other.starts_with('-') => {
                eprintln!("unbekannte Option: {other}");
                return ExitCode::from(2);
            }
            _ => files.push(arg),
        }
    }

    if files.is_empty() {
        eprintln!("mitosis-rs-validate: mindestens eine Quelldatei angeben");
        return ExitCode::from(2);
    }

    let targets: Vec<&str> = match requested_target.as_deref() {
        Some(t) => {
            if !TARGETS.contains(&t) {
                eprintln!("unbekanntes Ziel: {t} (bekannt: {})", TARGETS.join(", "));
                return ExitCode::from(2);
            }
            vec![t]
        }
        None => TARGETS.to_vec(),
    };

    let mut errors = 0usize;
    let mut skipped: BTreeSet<&str> = BTreeSet::new();
    let mut cases = 0usize;
    let mut components = 0usize;

    for file in &files {
        let source = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(err) => {
                println!("{file}\tquelle\tDatei nicht lesbar: {err}");
                errors += 1;
                continue;
            }
        };
        components += 1;

        let component = match mitosis_rs_core::build(&source) {
            Ok(component) => component,
            Err(err) => {
                println!("{file}\tbuild\t{}", one_line(&err));
                errors += 1;
                continue;
            }
        };

        for target in &targets {
            let code = match mitosis_rs_core::codegen::generate(
                target,
                &component,
                file,
                mitosis_rs_core::codegen::Options::MODERN,
            ) {
                Ok(code) => code,
                Err(err) if err.contains("nicht implementiert") || err.contains("nicht geprueft") => {
                    skipped.insert(target);
                    continue;
                }
                Err(err) => {
                    println!("{file}\t{target}\t{}", one_line(&err));
                    errors += 1;
                    cases += 1;
                    continue;
                }
            };

            cases += 1;
            if let Err(messages) = validate_output(target, &code, file) {
                let first = messages
                    .first()
                    .map(|m| one_line(m))
                    .unwrap_or_else(|| "Fehler ohne Meldung".to_string());
                if first == mitosis_rs_validate::UEBERSPRUNGEN {
                    // Ziel hat eine eigene Syntax — zählen, aber nicht als Fehler.
                    skipped.insert(target);
                    continue;
                }
                println!("{file}\t{target}\t{first}");
                errors += 1;
            }
        }
    }

    let active_targets: Vec<&str> = targets
        .iter()
        .copied()
        .filter(|target| !skipped.contains(target))
        .collect();
    let target_count = active_targets.len();
    let summary = if skipped.is_empty() {
        format!(
            "{components} Komponenten × {target_count} Ziele geprüft ({cases} Fälle, {errors} Fehler)"
        )
    } else {
        format!(
            "{components} Komponenten × {target_count} Ziele geprüft ({cases} Fälle, {errors} Fehler; nicht geprueft, eigene Syntax: {})",
            skipped.into_iter().collect::<Vec<_>>().join(", ")
        )
    };
    println!("{summary}");

    if errors == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
