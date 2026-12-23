//! IR → Preact.
//!
//! Preact teilt die React-Ausgabe bis auf wenige Punkte: eigener Header
//! (`h`/`Fragment` aus `preact`), Hooks aus `preact/hooks` und `Fragment`
//! statt der JSX-Kurzform `<>` an Stellen, an denen der Original-Generator
//! `openFrag`/`closeFrag` verwendet.
use serde_json::Value;

pub fn generate(
    component: &Value,
    path: &str,
    options: super::Options,
) -> Result<String, String> {
    let react = super::react::generate(component, path, options);
    Ok(convert_to_preact(&react, options.modern))
}

fn convert_to_preact(source: &str, _modern: bool) -> String {
    let mut body_lines: Vec<&str> = source.lines().collect();
    if body_lines
        .first()
        .is_some_and(|line| line.trim() == "/** @jsxImportSource react */")
    {
        body_lines.remove(0);
    }
    if body_lines
        .first()
        .is_some_and(|line| line.trim() == "\"use client\";")
    {
        body_lines.remove(0);
    }
    if body_lines
        .first()
        .is_some_and(|line| line.trim() == "import * as React from \"react\";")
    {
        body_lines.remove(0);
    }

    let body = body_lines
        .into_iter()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("import {")
                && trimmed.ends_with("} from \"react\";")
            {
                return line.replace("from \"react\";", "from \"preact/hooks\";");
            }
            line.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");

    let body = replace_fragments(&body);
    let header = "/** @jsx h */\nimport { h, Fragment } from \"preact\";";
    format!("{header}\n{body}\n")
}

/// Wandelt die JSX-Fragment-Kurzform in `<Fragment>` um — mit Ausnahme der
/// `Slot`-Ausgabe des React-Generators, die auch im Original als `<>` bleibt.
fn replace_fragments(code: &str) -> String {
    let mut out_lines = Vec::new();
    for line in code.lines() {
        let replaced =
            if line.trim_start().starts_with("<>{props.") && line.trim_end().ends_with("</>") {
                line.to_string()
            } else {
                line.replace("</>", "</Fragment>")
                    .replace("<>", "<Fragment>")
            };
        out_lines.extend(reflow_long_inline_line(&replaced));
    }
    out_lines.join("\n")
}

/// Prettier bricht einzeilige Elemente um, sobald sie 80 Spalten überschreiten.
/// Durch `<Fragment>` statt `<>` kann das nach der Umwandlung passieren.
fn reflow_long_inline_line(line: &str) -> Vec<String> {
    if line.chars().count() <= 80 {
        return vec![line.to_string()];
    }
    let indent_len = line.len() - line.trim_start().len();
    let indent = &line[..indent_len];
    let trimmed = &line[indent_len..];
    if !trimmed.starts_with('<') || trimmed.starts_with("</") || trimmed.starts_with("<>") {
        return vec![line.to_string()];
    }
    let Some(open_end) = trimmed.find('>') else {
        return vec![line.to_string()];
    };
    let Some(close_start) = trimmed.rfind("</") else {
        return vec![line.to_string()];
    };
    if close_start <= open_end || !trimmed.ends_with('>') {
        return vec![line.to_string()];
    }
    let open = &trimmed[..=open_end];
    let content = &trimmed[open_end + 1..close_start];
    let close = &trimmed[close_start..];
    if content.trim().is_empty() {
        return vec![line.to_string()];
    }
    vec![
        format!("{indent}{open}"),
        format!("{indent}  {content}"),
        format!("{indent}{close}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counter_ir() -> Value {
        serde_json::from_str(include_str!(
            "../../../../testdata/golden/counter.ir.json"
        ))
        .unwrap()
    }

    #[test]
    fn compat_header_and_no_use_client() {
        let out = generate(
            &counter_ir(),
            "counter.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(out.starts_with(
            "/** @jsx h */\nimport { h, Fragment } from \"preact\";\n"
        ));
        assert!(!out.contains("\"use client\";"));
        assert!(!out.contains("from \"react\""));
    }

    #[test]
    fn hooks_use_preact_hooks() {
        let component: Value = serde_json::json!({
            "name": "Hooked",
            "context": { "get": { "theme": { "name": "Theme" } }, "set": {} },
            "hooks": {
                "onMount": [{ "code": "window.title = props.title;" }]
            },
            "children": [{ "name": "div", "properties": { "_text": "x" }, "bindings": {}, "children": [] }]
        });
        let out = generate(
            &component,
            "hooked.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(out.contains("import { useEffect } from \"preact/hooks\";"));
        assert!(out.contains("import { useContext } from \"preact/hooks\";"));
    }

    #[test]
    fn show_fragments_use_fragment_tag() {
        let component: Value = serde_json::json!({
            "name": "Toggle",
            "children": [{
                "name": "Show",
                "bindings": { "when": { "code": "props.on" } },
                "meta": { "else": { "name": "div", "properties": { "_text": "off" }, "bindings": {}, "children": [] } },
                "children": [{ "name": "div", "properties": { "_text": "on" }, "bindings": {}, "children": [] }]
            }]
        });
        let out = generate(
            &component,
            "toggle.lite.tsx",
            crate::codegen::Options::COMPAT,
        )
        .unwrap();
        assert!(out.contains("<Fragment>on</Fragment>"));
        assert!(out.contains("<Fragment>off</Fragment>"));
    }
}
