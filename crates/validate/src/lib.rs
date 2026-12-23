//! Gültigkeitsprüfung für die Ausgabe aller Ziele.
//!
//! Die Prüfung ist absichtlich unabhängig von den Textvergleichen der Goldens:
//! Zielcode muss sich mit dem jeweiligen Parser wieder einlesen lassen.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// Ziele, deren Ausgabe JavaScript/JSX/TypeScript ist und mit oxc geparst wird.
pub const JS_TARGETS: &[&str] = &[
    "react", "solid", "angular", "qwik", "stencil", "lit", "preact", "rsc", "webcomponent",
    "customElement", "taro", "reactNative",
];

/// Alle Ziele, die das Gültigkeits-Gate kennt.
// Marko ist keine JavaScript-Syntax (eigene class {}/style {}-Blöcke) und wird
// deshalb nicht mit oxc geprüft — ohne Marko-Compiler gibt es dafür keine Prüfung.
pub const NICHT_JS_GEPRUEFT: &[&str] = &["marko", "alpine", "liquid", "swift", "mitosis", "template"];

pub const TARGETS: &[&str] = &[
    "react", "solid", "svelte", "vue", "html", "angular", "qwik", "stencil", "lit",
    "preact", "rsc", "webcomponent", "customElement", "marko", "taro", "reactNative",
];

/// Parst JavaScript/TypeScript/JSX mit oxc und liefert jeden Fehler-Diagnose-Text.
pub fn validate_js(source: &str) -> Result<(), Vec<String>> {
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, SourceType::tsx()).parse();
    let errors: Vec<String> = ret
        .diagnostics
        .errors()
        .map(|diagnostic| diagnostic.to_string())
        .collect();
    if errors.is_empty() && !ret.fatal_error {
        Ok(())
    } else if errors.is_empty() {
        Err(vec!["fataler Parserfehler ohne Diagnose".to_string()])
    } else {
        Err(errors)
    }
}

fn js_like(target: &str) -> bool {
    JS_TARGETS.contains(&target)
}

/// Prüft Svelte- bzw. Vue-Quelltext mit dem jeweiligen Original-Compiler.
///
/// Das Node-Skript `scripts/parse-check.mjs` wird mit `NODE_PATH` auf die
/// vorhandenen Pakete gestellt. Fehlt ein Paket, ist das ein Fehler und wird
/// nicht stillschweigend übersprungen.
pub fn validate_with_node(target: &str, source: &str, filename: &str) -> Result<(), Vec<String>> {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("parse-check.mjs");
    if !script.is_file() {
        return Err(vec![format!("Prüfskript fehlt: {}", script.display())]);
    }

    let node_path = {
        let default = "/home/agents/workspace/projects/mitosis-astro-demo/node_modules";
        match std::env::var("NODE_PATH") {
            Ok(existing) if !existing.is_empty() => format!("{existing}:{default}"),
            _ => default.to_string(),
        }
    };

    let mut child = match Command::new("node")
        .arg(&script)
        .arg(target)
        .arg(filename)
        .env("NODE_PATH", node_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => return Err(vec![format!("node konnte nicht gestartet werden: {err}")]),
    };

    if let Some(mut stdin) = child.stdin.take()
        && let Err(err) = stdin.write_all(source.as_bytes())
    {
        return Err(vec![format!("node-Eingabe fehlgeschlagen: {err}")]);
    }

    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(err) => return Err(vec![format!("node-Prüfung fehlgeschlagen: {err}")]),
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        return Ok(());
    }

    let mut messages: Vec<String> = stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if messages.is_empty() {
        let text = stderr.trim();
        if text.is_empty() {
            messages.push(format!(
                "{target}-Parser meldete Fehler ohne Meldung (Exit {:?})",
                output.status.code()
            ));
        } else {
            messages.extend(
                text.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(ToOwned::to_owned),
            );
        }
    }
    Err(messages)
}

fn is_void_element(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Prüft die HTML-Struktur: Tag-Klammern balanciert, schließende Tags passend,
/// keine nackten `<template>`-Reste (die `data-bind`/`data-el`-Marker des
/// HTML-Generators sind erlaubt) und keine rohen JSX-Kontrolltags.
pub fn validate_html(source: &str) -> Result<(), Vec<String>> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    let advance_to = |from: usize, to: usize, line: &mut usize| {
        for b in &bytes[from..to] {
            if *b == b'\n' {
                *line += 1;
            }
        }
    };

    while i < len {
        if bytes[i] != b'<' {
            if bytes[i] == b'\n' {
                line += 1;
            }
            i += 1;
            continue;
        }

        // Kommentar
        if source[i..].starts_with("<!--") {
            if let Some(end) = source[i + 4..].find("-->") {
                let next = i + 4 + end + 3;
                advance_to(i, next, &mut line);
                i = next;
            } else {
                errors.push(format!("Zeile {line}: nicht geschlossener HTML-Kommentar"));
                break;
            }
            continue;
        }

        // Doctype / Deklaration / Processing Instruction
        if source[i..].starts_with("<!") || source[i..].starts_with("<?") {
            if let Some(end) = source[i..].find('>') {
                let next = i + end + 1;
                advance_to(i, next, &mut line);
                i = next;
            } else {
                errors.push(format!("Zeile {line}: nicht geschlossene Deklaration"));
                break;
            }
            continue;
        }

        // Schließendes Tag
        if source[i..].starts_with("</") {
            let tag_line = line;
            let start = i + 2;
            let mut j = start;
            while j < len && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'-' | b':' | b'_')) {
                j += 1;
            }
            let name = source[start..j].to_ascii_lowercase();
            let Some(end) = source[j..].find('>') else {
                errors.push(format!("Zeile {tag_line}: schließendes Tag </{name}> nicht beendet"));
                break;
            };
            let next = j + end + 1;
            advance_to(i, next, &mut line);
            i = next;
            if name.is_empty() {
                errors.push(format!("Zeile {tag_line}: leeres schließendes Tag"));
                continue;
            }
            match stack.pop() {
                Some((open, _open_line)) if open == name => {}
                Some((open, open_line)) => {
                    errors.push(format!(
                        "Zeile {tag_line}: </{name}> passt nicht zu <{open}> aus Zeile {open_line}"
                    ));
                }
                None => errors.push(format!(
                    "Zeile {tag_line}: schließendes Tag </{name}> ohne geöffnetes Tag"
                )),
            }
            continue;
        }

        // Öffnendes Tag
        let tag_line = line;
        let start = i + 1;
        if start >= len || !bytes[start].is_ascii_alphabetic() {
            errors.push(format!("Zeile {tag_line}: ungültige Tag-Klammer"));
            i += 1;
            continue;
        }
        let mut j = start;
        while j < len
            && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'-' | b':' | b'_'))
        {
            j += 1;
        }
        let name_raw = &source[start..j];
        let name = name_raw.to_ascii_lowercase();

        // Attribute bis zum schließenden '>' durchlaufen, Quoting beachten.
        let mut quote: Option<u8> = None;
        let mut end = None;
        let mut k = j;
        while k < len {
            let b = bytes[k];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                end = Some(k);
                break;
            }
            k += 1;
        }
        let Some(gt) = end else {
            errors.push(format!(
                "Zeile {tag_line}: öffnende Tag-Klammer <{name_raw}> nicht geschlossen"
            ));
            break;
        };

        let attrs = source[j..gt].trim();
        let self_closing = attrs.ends_with('/');
        let attrs_clean = attrs.trim_end_matches('/').trim();
        let next = gt + 1;
        advance_to(i, next, &mut line);
        i = next;

        if matches!(name.as_str(), "show" | "for" | "fragment") {
            errors.push(format!(
                "Zeile {tag_line}: roher JSX-Rest <{name_raw}> in HTML-Ausgabe"
            ));
        }

        if name == "template" && attrs_clean.is_empty() {
            errors.push(format!(
                "Zeile {tag_line}: nackter <template>-Rest in HTML-Ausgabe"
            ));
        }

        if name == "script" || name == "style" || name == "textarea" || name == "title" {
            // Raw-Text-Inhalt bis zum passenden schließenden Tag überspringen.
            let lower_rest = source[i..].to_ascii_lowercase();
            let needle = format!("</{name}");
            if let Some(rel) = lower_rest.find(&needle) {
                let close_start = i + rel;
                let close_end = match source[close_start..].find('>') {
                    Some(off) => close_start + off + 1,
                    None => {
                        errors.push(format!(
                            "Zeile {tag_line}: schließendes Tag </{name}> nicht beendet"
                        ));
                        break;
                    }
                };
                advance_to(i, close_end, &mut line);
                i = close_end;
            } else {
                errors.push(format!(
                    "Zeile {tag_line}: <{name_raw}> ohne schließendes Tag"
                ));
                break;
            }
            continue;
        }

        if self_closing || is_void_element(&name) {
            continue;
        }
        stack.push((name, tag_line));
    }

    for (name, line_no) in stack.into_iter().rev() {
        errors.push(format!(
            "Zeile {line_no}: geöffnetes Tag <{name}> wurde nicht geschlossen"
        ));
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Prüft Zielcode unabhängig vom Zielnamen.
pub fn validate_output(target: &str, source: &str, filename: &str) -> Result<(), Vec<String>> {
    if js_like(target) {
        validate_js(source)
    } else if target == "svelte" || target == "vue" {
        validate_with_node(target, source, filename)
    } else if target == "html" {
        validate_html(source)
    } else if NICHT_JS_GEPRUEFT.contains(&target) {
        // Diese Ziele haben ihre eigene Syntax (Marko, Alpine, Liquid, Swift, Mitosis selbst)
        // oder sind gar kein Code (template). Ohne den jeweiligen Compiler gibt es hier nichts
        // zu prüfen — das ist ein Überspringen, kein Fehler.
        Err(vec![UEBERSPRUNGEN.to_string()])
    } else {
        Err(vec![format!("keine Gültigkeitsprüfung für Ziel {target}")])
    }
}

/// Marker, den der Aufrufer als "übersprungen" wertet statt als Fehler.
pub const UEBERSPRUNGEN: &str = "__uebersprungen__";
