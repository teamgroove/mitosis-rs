//! Shared parser/renderer for the `css` prop object.
//!
//! The Mitosis IR stores the `css` prop as the source object expression. Flat
//! declarations become regular rules, while nested object values (for example a
//! quoted `"@media (max-width: 500px)"` key) must be kept as real blocks
//! instead of being split on the colon inside the quoted key.

use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CssObject {
    pub decls: Vec<(String, String)>,
    pub blocks: Vec<CssBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssBlock {
    pub prelude: String,
    pub decls: Vec<(String, String)>,
    pub blocks: Vec<CssBlock>,
}

impl CssObject {
    pub fn is_empty(&self) -> bool {
        self.decls.is_empty() && self.blocks.is_empty()
    }

    pub fn has_blocks(&self) -> bool {
        !self.blocks.is_empty()
    }
}

fn is_wrapped_braces(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    if chars.first() != Some(&'{') || chars.last() != Some(&'}') {
        return false;
    }
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in chars.iter().enumerate() {
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if *c == '\\' {
                escape = true;
            } else if *c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => quote = Some(*c),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 && idx + 1 < chars.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in s.char_indices() {
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => quote = Some(c),
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&s[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start <= s.len() {
        parts.push(&s[start..]);
    }
    parts
}

fn find_top_level_colon(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escape = false;
    for (idx, c) in s.char_indices() {
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ':' if depth == 0 => return Some(idx),
            _ => {}
        }
    }
    None
}

fn unquote(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.len() >= 2 {
        let first = trimmed.chars().next().unwrap();
        let last = trimmed.chars().last().unwrap();
        if (first == '\'' && last == '\'') || (first == '"' && last == '"') {
            return trimmed[1..trimmed.len() - 1].to_string();
        }
    }
    trimmed.to_string()
}

fn unquote_key(key: &str) -> String {
    key.trim().trim_matches(|c| c == '\'' || c == '"').to_string()
}

pub fn parse_css_object(code: &str) -> CssObject {
    let trimmed = code.trim();
    let inner = if is_wrapped_braces(trimmed) {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    let mut decls = Vec::new();
    let mut blocks = Vec::new();
    for raw_part in split_top_level_commas(inner) {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(colon) = find_top_level_colon(part) else {
            continue;
        };
        let key = unquote_key(&part[..colon]);
        if key.is_empty() {
            continue;
        }
        let raw_value = part[colon + 1..].trim();
        if is_wrapped_braces(raw_value) {
            let nested = parse_css_object(raw_value);
            blocks.push(CssBlock {
                prelude: key,
                decls: nested.decls,
                blocks: nested.blocks,
            });
        } else if raw_value.starts_with('[') {
            continue;
        } else {
            decls.push((key, unquote(raw_value)));
        }
    }
    CssObject { decls, blocks }
}

fn render_object(
    selector: &str,
    obj: &CssObject,
    format_key: &dyn Fn(&str) -> String,
    indent: usize,
    lines: &mut Vec<String>,
) {
    let pad = "  ".repeat(indent);
    if !obj.decls.is_empty() {
        lines.push(format!("{pad}{selector} {{"));
        for (key, value) in &obj.decls {
            lines.push(format!("{pad}  {}: {value};", format_key(key)));
        }
        lines.push(format!("{pad}}}"));
    }
    for block in &obj.blocks {
        let prelude = block.prelude.trim();
        if prelude.is_empty() {
            continue;
        }
        let child = CssObject {
            decls: block.decls.clone(),
            blocks: block.blocks.clone(),
        };
        if prelude.starts_with('@') {
            lines.push(format!("{pad}{prelude} {{"));
            render_object(selector, &child, format_key, indent + 1, lines);
            lines.push(format!("{pad}}}"));
        } else {
            let nested = if prelude.contains('&') {
                prelude.replace('&', selector)
            } else {
                format!("{selector} {prelude}")
            };
            render_object(&nested, &child, format_key, indent, lines);
        }
    }
}

/// Render one class selector plus its nested blocks (for example `@media`).
/// Lines use two-space indentation without a leading indent.
pub fn css_rule_lines(
    selector: &str,
    style: &CssObject,
    format_key: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let mut lines = Vec::new();
    render_object(selector, style, format_key, 0, &mut lines);
    lines
}

/// Render a list of class styles joined by newlines.
fn render_style_sheet(
    styles: &[(String, CssObject)],
    format_key: &dyn Fn(&str) -> String,
) -> String {
    let mut lines = Vec::new();
    for (class, style) in styles {
        if style.is_empty() {
            continue;
        }
        lines.extend(css_rule_lines(&format!(".{class}"), style, format_key));
    }
    lines.join("\n")
}

pub fn css_property_name(prop: &str) -> String {
    if prop.starts_with("--") {
        return prop.to_string();
    }
    let mut out = String::new();
    for (i, ch) in prop.char_indices() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            if i == 0 && prop.len() > 1 && prop.chars().nth(1).is_some_and(char::is_uppercase) {
                out.push('-');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Remove nested block entries from a JS css object expression, keeping the
/// flat declarations as raw source. Used by targets that cannot express media
/// queries in their inline style object.
pub fn strip_css_blocks(code: &str) -> Option<String> {
    let trimmed = code.trim();
    let inner = if is_wrapped_braces(trimmed) {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    let mut kept = Vec::new();
    for raw_part in split_top_level_commas(inner) {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(colon) = find_top_level_colon(part) else {
            continue;
        };
        let raw_value = part[colon + 1..].trim();
        if is_wrapped_braces(raw_value) {
            continue;
        }
        kept.push(part.to_string());
    }
    if kept.is_empty() {
        None
    } else {
        Some(format!("{{ {} }}", kept.join(", ")))
    }
}

pub fn escape_template_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '\\' => out.push_str("\\\\"),
            '`' => out.push_str("\\`"),
            '$' if i + 1 < chars.len() && chars[i + 1] == '{' => {
                out.push_str("\\$");
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

fn class_slug(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !out.is_empty() && !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "component".to_string()
    } else {
        trimmed
    }
}

fn hoist_walk(
    value: &mut Value,
    component_slug: &str,
    styles: &mut Vec<(String, CssObject)>,
    counter: &mut usize,
) {
    if let Value::Object(map) = value {
        let css_code = map
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("css"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(code) = css_code {
            let parsed = parse_css_object(&code);
            if parsed.has_blocks() {
                *counter += 1;
                let class_name = format!("mitosis-{component_slug}-{}", *counter);
                if let Some(props) = map.get_mut("properties").and_then(Value::as_object_mut) {
                    let existing = props
                        .get("class")
                        .or_else(|| props.get("className"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let combined = format!("{existing} {class_name}")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    props.remove("className");
                    props.insert("class".to_string(), Value::String(combined));
                }
                if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut) {
                    bindings.remove("css");
                }
                styles.push((class_name, parsed));
            }
        }
        for child in map.values_mut() {
            hoist_walk(child, component_slug, styles, counter);
        }
    } else if let Value::Array(items) = value {
        for item in items {
            hoist_walk(item, component_slug, styles, counter);
        }
    }
}

/// Hoist css props containing nested blocks (media queries) to generated
/// classes plus a stylesheet string, leaving flat css props untouched for
/// targets whose existing inline-style output is part of the golden output.
pub fn hoist_media_css(component: &mut Value) -> String {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let slug = class_slug(name);
    let mut styles = Vec::new();
    let mut counter = 0usize;
    hoist_walk(component, &slug, &mut styles, &mut counter);
    render_style_sheet(&styles, &css_property_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MEDIA_CSS: &str = "{ color: 'red', padding: '8px', '@media (max-width: 500px)': { color: 'blue', padding: '4px' } }";

    fn media_component() -> Value {
        json!({
            "name": "MediaBox",
            "children": [{
                "name": "div",
                "properties": {},
                "bindings": {
                    "css": {
                        "bindingType": "expression",
                        "code": MEDIA_CSS,
                        "type": "single"
                    }
                },
                "children": []
            }]
        })
    }

    #[test]
    fn parses_flat_declarations_and_media_blocks() {
        let style = parse_css_object("{ color: 'red', padding: '8px' }");
        assert_eq!(
            style.decls,
            vec![
                ("color".to_string(), "red".to_string()),
                ("padding".to_string(), "8px".to_string())
            ]
        );
        assert!(style.blocks.is_empty());

        let style = parse_css_object(MEDIA_CSS);
        assert_eq!(style.decls.len(), 2);
        assert_eq!(style.blocks.len(), 1);
        let block = &style.blocks[0];
        assert_eq!(block.prelude, "@media (max-width: 500px)");
        assert_eq!(
            block.decls,
            vec![
                ("color".to_string(), "blue".to_string()),
                ("padding".to_string(), "4px".to_string())
            ]
        );
    }

    #[test]
    fn renders_nested_media_rule_after_base_rule() {
        let style = parse_css_object(MEDIA_CSS);
        let rules = css_rule_lines(".div", &style, &|key| css_property_name(key)).join("\n");
        assert_eq!(
            rules,
            ".div {\n  color: red;\n  padding: 8px;\n}\n@media (max-width: 500px) {\n  .div {\n    color: blue;\n    padding: 4px;\n  }\n}"
        );
    }

    #[test]
    fn strips_media_blocks_for_react_native() {
        assert_eq!(
            strip_css_blocks(MEDIA_CSS).as_deref(),
            Some("{ color: 'red', padding: '8px' }")
        );
        assert_eq!(
            strip_css_blocks("{ '@media (max-width: 500px)': { color: 'blue' } }"),
            None
        );
    }

    #[test]
    fn hoists_media_css_to_class_and_stylesheet() {
        let mut component = media_component();
        let css = hoist_media_css(&mut component);
        assert!(css.contains(".mitosis-mediabox-1 {"));
        assert!(css.contains("@media (max-width: 500px) {"));
        let node = &component["children"][0];
        assert!(node["bindings"].get("css").is_none());
        assert_eq!(node["properties"]["class"], "mitosis-mediabox-1");
    }

    #[test]
    fn media_query_compiles_in_all_css_targets() {
        let targets = [
            "react",
            "svelte",
            "vue",
            "html",
            "solid",
            "angular",
            "qwik",
            "stencil",
            "lit",
            "preact",
            "rsc",
            "webcomponent",
            "customElement",
            "alpine",
            "liquid",
            "marko",
            "taro",
            "mitosis",
            "template",
        ];
        let component = media_component();
        for target in targets {
            for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
                let out = super::super::generate(target, &component, "media.lite.tsx", options)
                    .unwrap_or_else(|err| panic!("{target} failed: {err}"));
                assert!(
                    !out.contains("media-max-width"),
                    "{target} left a mangled media key:\n{out}"
                );
                assert!(
                    out.contains("@media (max-width: 500px)"),
                    "{target} did not emit a media block:\n{out}"
                );
            }
        }

        for options in [super::super::Options::MODERN, super::super::Options::COMPAT] {
            let react = super::super::generate("react", &component, "media.lite.tsx", options)
                .expect("react");
            assert!(react.contains("<style>{"));
            assert!(react.contains("className=\"mitosis-mediabox-1\""));

            let native = super::super::generate("reactNative", &component, "media.lite.tsx", options)
                .expect("reactNative");
            assert!(!native.contains("@media"));
            assert!(!native.contains("media-max-width"));
        }
    }
}
