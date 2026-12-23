//! Validity check for the output of all targets.
//!
//! The check is deliberately independent of the golden text comparisons:
//! target code must be parseable again by the respective parser.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// Targets whose output is JavaScript/JSX/TypeScript and is parsed with oxc.
pub const JS_TARGETS: &[&str] = &[
    "react", "solid", "angular", "qwik", "stencil", "lit", "preact", "rsc", "webcomponent",
    "customElement", "taro", "reactNative",
];

/// All targets known to the validity gate.
// Marko is not JavaScript syntax (custom class {}/style {} blocks) and is
// therefore not checked with oxc — without a Marko compiler there is no check for it.
pub const NICHT_JS_GEPRUEFT: &[&str] = &["marko", "alpine", "liquid", "swift", "mitosis", "template"];

pub const TARGETS: &[&str] = &[
    "react", "solid", "svelte", "vue", "html", "angular", "qwik", "stencil", "lit",
    "preact", "rsc", "webcomponent", "customElement", "marko", "taro", "reactNative",
];

/// Parses JavaScript/TypeScript/JSX with oxc and returns every error diagnostic text.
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
        Err(vec!["fatal parser error without diagnostic".to_string()])
    } else {
        Err(errors)
    }
}

fn js_like(target: &str) -> bool {
    JS_TARGETS.contains(&target)
}

/// Checks Svelte or Vue source with the respective original compiler.
///
/// The Node script `scripts/parse-check.mjs` is run with `NODE_PATH` pointing
/// at the available packages. A missing package is an error and is not
/// silently skipped.
pub fn validate_with_node(target: &str, source: &str, filename: &str) -> Result<(), Vec<String>> {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("parse-check.mjs");
    if !script.is_file() {
        return Err(vec![format!("check script missing: {}", script.display())]);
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
        Err(err) => return Err(vec![format!("node could not be started: {err}")]),
    };

    if let Some(mut stdin) = child.stdin.take()
        && let Err(err) = stdin.write_all(source.as_bytes())
    {
        return Err(vec![format!("node input failed: {err}")]);
    }

    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(err) => return Err(vec![format!("node check failed: {err}")]),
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
                "{target} parser reported an error without a message (exit {:?})",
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

/// Checks HTML structure: balanced tag brackets, matching closing tags,
/// no bare `<template>` leftovers (the `data-bind`/`data-el` markers of the
/// HTML generator are allowed) and no raw JSX control tags.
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

        // Comment
        if source[i..].starts_with("<!--") {
            if let Some(end) = source[i + 4..].find("-->") {
                let next = i + 4 + end + 3;
                advance_to(i, next, &mut line);
                i = next;
            } else {
                errors.push(format!("line {line}: unclosed HTML comment"));
                break;
            }
            continue;
        }

        // Doctype / declaration / processing instruction
        if source[i..].starts_with("<!") || source[i..].starts_with("<?") {
            if let Some(end) = source[i..].find('>') {
                let next = i + end + 1;
                advance_to(i, next, &mut line);
                i = next;
            } else {
                errors.push(format!("line {line}: unclosed declaration"));
                break;
            }
            continue;
        }

        // Closing tag
        if source[i..].starts_with("</") {
            let tag_line = line;
            let start = i + 2;
            let mut j = start;
            while j < len && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'-' | b':' | b'_')) {
                j += 1;
            }
            let name = source[start..j].to_ascii_lowercase();
            let Some(end) = source[j..].find('>') else {
                errors.push(format!("line {tag_line}: closing tag </{name}> not terminated"));
                break;
            };
            let next = j + end + 1;
            advance_to(i, next, &mut line);
            i = next;
            if name.is_empty() {
                errors.push(format!("line {tag_line}: empty closing tag"));
                continue;
            }
            match stack.pop() {
                Some((open, _open_line)) if open == name => {}
                Some((open, open_line)) => {
                    errors.push(format!(
                        "line {tag_line}: </{name}> does not match <{open}> from line {open_line}"
                    ));
                }
                None => errors.push(format!(
                    "line {tag_line}: closing tag </{name}> without an opening tag"
                )),
            }
            continue;
        }

        // Opening tag
        let tag_line = line;
        let start = i + 1;
        if start >= len || !bytes[start].is_ascii_alphabetic() {
            errors.push(format!("line {tag_line}: invalid tag bracket"));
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

        // Walk attributes up to the closing '>', respecting quoting.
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
                "line {tag_line}: opening tag bracket <{name_raw}> not closed"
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
                "line {tag_line}: raw JSX leftover <{name_raw}> in HTML output"
            ));
        }

        if name == "template" && attrs_clean.is_empty() {
            errors.push(format!(
                "line {tag_line}: bare <template> leftover in HTML output"
            ));
        }

        if name == "script" || name == "style" || name == "textarea" || name == "title" {
            // Skip raw-text content up to the matching closing tag.
            let lower_rest = source[i..].to_ascii_lowercase();
            let needle = format!("</{name}");
            if let Some(rel) = lower_rest.find(&needle) {
                let close_start = i + rel;
                let close_end = match source[close_start..].find('>') {
                    Some(off) => close_start + off + 1,
                    None => {
                        errors.push(format!(
                            "line {tag_line}: closing tag </{name}> not terminated"
                        ));
                        break;
                    }
                };
                advance_to(i, close_end, &mut line);
                i = close_end;
            } else {
                errors.push(format!(
                    "line {tag_line}: <{name_raw}> without closing tag"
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
            "line {line_no}: opening tag <{name}> was not closed"
        ));
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Checks target code independently of the target name.
pub fn validate_output(target: &str, source: &str, filename: &str) -> Result<(), Vec<String>> {
    if js_like(target) {
        validate_js(source)
    } else if target == "svelte" || target == "vue" {
        validate_with_node(target, source, filename)
    } else if target == "html" {
        validate_html(source)
    } else if NICHT_JS_GEPRUEFT.contains(&target) {
        // These targets have their own syntax (Marko, Alpine, Liquid, Swift, Mitosis itself)
        // or are not code at all (template). Without the respective compiler there is nothing
        // to check here — that is a skip, not an error.
        Err(vec![UEBERSPRUNGEN.to_string()])
    } else {
        Err(vec![format!("no validity check for target {target}")])
    }
}

/// Marker that the caller treats as "skipped" instead of an error.
pub const UEBERSPRUNGEN: &str = "__uebersprungen__";
