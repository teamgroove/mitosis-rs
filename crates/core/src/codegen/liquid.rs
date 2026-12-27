//! IR → Liquid. Mirrors the original generator (`liquid/generator.ts`).
use serde_json::{Map, Value};

fn node_name(node: &Value) -> &str {
    node.get("name").and_then(Value::as_str).unwrap_or("div")
}

fn node_children(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    bindings(node)?
        .get(key)?
        .get("code")?
        .as_str()
}

fn dash_case(s: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            if prev_lower {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            prev_lower = false;
        } else if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_lower = true;
        } else if c == '-' || c == '_' || c == ' ' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = false;
        }
    }
    out.trim_matches('-').to_string()
}

fn normalize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.is_empty() || cleaned.chars().all(|c| c.is_ascii_digit() || c == '-') {
        let digits: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
        return if digits.is_empty() {
            String::new()
        } else {
            format!("css{digits}")
        };
    }
    cleaned
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '-')
        .to_string()
}

fn collect_css_node(node: &mut Value, styles: &mut Vec<(String, super::css::CssObject)>) {
    let raw_name = node_name(node).to_string();
    let css_code = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("css"))
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(code) = css_code {
        let norm = normalize_name(&raw_name);
        let base = dash_case(if norm.is_empty() { "div" } else { &norm });
        let base = if base.is_empty() { "div".to_string() } else { base };
        let (parsed, dynamic) = super::css::parse_css_for_target(&code, &base);
        let existing = node
            .get("properties")
            .and_then(Value::as_object)
            .and_then(|p| p.get("class"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let class_value = format!("{existing} {base}")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(obj) = node.as_object_mut() {
            if !parsed.is_empty()
                && let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut)
            {
                props.insert("class".to_string(), Value::String(class_value));
            }
            if !dynamic.is_empty() {
                super::css::merge_dynamic_style(obj, &dynamic);
            }
            if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                b.remove("css");
            }
        }
        if !parsed.is_empty() {
            if let Some(existing_style) = styles.iter_mut().find(|(c, _)| *c == base) {
                existing_style.1 = parsed;
            } else {
                styles.push((base, parsed));
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, styles);
        }
    }
}

fn css_to_string(styles: &[(String, super::css::CssObject)]) -> String {
    let mut out = Vec::new();
    for (class, style) in styles {
        if style.is_empty() {
            continue;
        }
        out.extend(super::css::css_rule_lines(
            &format!(".{class}"),
            style,
            &|key| dash_case(key),
        ));
    }
    out.join("\n")
}

fn strip_state_and_props_refs(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let is_start = chars[i].is_ascii_alphabetic() || chars[i] == '_' || chars[i] == '$';
        let prev = i > 0 && {
            let c = chars[i - 1];
            c.is_ascii_alphanumeric() || c == '_' || c == '$'
        };
        if is_start && !prev {
            let rest: String = chars[i..].iter().take(5).collect();
            let matched = if rest == "state" || rest == "props" {
                Some(5)
            } else {
                None
            };
            if let Some(len) = matched {
                let after = i + len;
                let boundary = after >= chars.len()
                    || !(chars[after].is_ascii_alphanumeric()
                        || chars[after] == '_'
                        || chars[after] == '$');
                if boundary {
                    if after + 1 < chars.len() && chars[after] == '.' {
                        i = after + 1;
                        continue;
                    }
                    if after + 2 < chars.len()
                        && chars[after] == '?'
                        && chars[after + 1] == '.'
                    {
                        i = after + 2;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn is_valid_liquid_binding(code: &str) -> bool {
    if code.is_empty() {
        return false;
    }
    code.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c.is_whitespace())
}

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn is_self_closing(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

enum Doc {
    Empty,
    Text(String),
    Group(Vec<Doc>),
    El {
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Doc>,
        self_closing: bool,
    },
    Block {
        open: String,
        children: Vec<Doc>,
        close: String,
    },
}

fn build_doc(node: &Value) -> Option<Doc> {
    if let Some(text) = properties(node).and_then(|p| p.get("_text")).and_then(Value::as_str)
        && !text.is_empty()
    {
        return Some(Doc::Text(text.to_string()));
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if !is_valid_liquid_binding(code) {
            return Some(Doc::Empty);
        }
        return Some(Doc::Text(format!(
            "{{{{{}}}}}",
            strip_state_and_props_refs(code)
        )));
    }
    let raw_name = node_name(node);
    let name = if raw_name == "Slot" { "slot" } else { raw_name };
    if name == "For" {
        let each = binding_code(node, "each").unwrap_or("");
        let for_name = node
            .get("scope")
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !(is_valid_liquid_binding(each) && is_valid_liquid_binding(for_name)) {
            return Some(Doc::Empty);
        }
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::Block {
            open: format!(
                "{{% for {for_name} in {} %}}",
                strip_state_and_props_refs(each)
            ),
            children,
            close: "{% endfor %}".to_string(),
        });
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("");
        if !is_valid_liquid_binding(when) {
            return Some(Doc::Empty);
        }
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::Block {
            open: format!("{{% if {} %}}", strip_state_and_props_refs(when)),
            children,
            close: "{% endif %}".to_string(),
        });
    }
    if name == "Fragment" {
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::Group(children));
    }
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut static_class: Option<String> = None;
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key.starts_with('$') {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            if key == "class" || key == "className" {
                static_class = Some(s);
                continue;
            }
            attrs.push((key.clone(), format!("\"{s}\"")));
        }
    }
    let mut dynamic_class: Option<String> = None;
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_spread" || key == "ref" || key == "css" || key == "_text" || is_event_key(key) {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            let use_value = strip_state_and_props_refs(code);
            if key == "class" || key == "className" {
                if is_valid_liquid_binding(&use_value) {
                    dynamic_class = Some(use_value);
                }
                continue;
            }
            if is_valid_liquid_binding(&use_value) {
                attrs.push((key.clone(), format!("\"{{{{{use_value}}}}}\"")));
            }
        }
    }
    if let Some(dyn_cls) = dynamic_class {
        let value = match static_class {
            Some(s) if !s.is_empty() => format!("\"{s} {{{{{dyn_cls}}}}}\""),
            _ => format!("\"{{{{{dyn_cls}}}}}\""),
        };
        attrs.push(("class".to_string(), value));
    } else if let Some(s) = static_class {
        attrs.push(("class".to_string(), format!("\"{s}\"")));
    }
    let children = node_children(node).iter().filter_map(build_doc).collect();
    Some(Doc::El {
        name: name.to_string(),
        attrs,
        children,
        self_closing: is_self_closing(name),
    })
}

fn block_inline(doc: &Doc) -> bool {
    match doc {
        Doc::Empty => true,
        Doc::Text(_) => true,
        Doc::Group(children) => children.iter().all(block_inline),
        Doc::Block { children, .. } => children.iter().all(|c| matches!(c, Doc::Text(_))),
        Doc::El { .. } => false,
    }
}

fn inline_repr(doc: &Doc) -> Option<String> {
    match doc {
        Doc::Empty => Some(String::new()),
        Doc::Text(t) => Some(collapse_ws(t)),
        Doc::Group(children) => {
            let mut out = String::new();
            for child in children {
                out.push_str(&inline_repr(child)?);
            }
            Some(out)
        }
        Doc::El {
            name,
            attrs,
            children,
            self_closing,
        } => {
            let attrs_str: String = attrs
                .iter()
                .map(|(k, v)| format!(" {k}={v}"))
                .collect();
            if *self_closing {
                return Some(format!("<{name}{attrs_str} />"));
            }
            let mut inner = String::new();
            for (i, child) in children.iter().enumerate() {
                let r = inline_repr(child)?;
                if i > 0 && !inner.is_empty() && !r.is_empty() {
                    inner.push(' ');
                }
                inner.push_str(&r);
            }
            Some(format!("<{name}{attrs_str}>{inner}</{name}>"))
        }
        Doc::Block {
            open,
            children,
            close,
        } => {
            if !block_inline(doc) {
                return None;
            }
            let mut inner = String::new();
            for (i, child) in children.iter().enumerate() {
                let r = inline_repr(child)?;
                if i > 0 && !inner.is_empty() && !r.is_empty() {
                    inner.push(' ');
                }
                inner.push_str(&r);
            }
            Some(format!("{open}{inner}{close}"))
        }
    }
}

fn format_doc(doc: &Doc, indent: usize, out: &mut Vec<String>) {
    let prec = " ".repeat(indent * 2);
    match doc {
        Doc::Empty => {}
        Doc::Text(t) => {
            let text = collapse_ws(t);
            if !text.is_empty() {
                out.push(format!("{prec}{text}"));
            }
        }
        Doc::Group(children) => {
            for child in children {
                format_doc(child, indent, out);
            }
        }
        Doc::El {
            name,
            attrs,
            children,
            self_closing,
        } => {
            let attrs_str: String = attrs
                .iter()
                .map(|(k, v)| format!(" {k}={v}"))
                .collect();
            if *self_closing {
                out.push(format!("{prec}<{name}{attrs_str} />"));
                return;
            }
            let can_inline = children.is_empty()
                || (children.len() == 1 && inline_repr(&children[0]).is_some())
                || children.iter().all(|c| matches!(c, Doc::Text(_)));
            if can_inline
                && let Some(inner) = inline_repr(doc)
                && prec.len() + inner.len() <= 80
            {
                out.push(format!("{prec}{inner}"));
                return;
            }
            out.push(format!("{prec}<{name}{attrs_str}>"));
            let nonempty: Vec<usize> = children
                .iter()
                .enumerate()
                .filter(|(_, c)| !matches!(c, Doc::Empty))
                .map(|(i, _)| i)
                .collect();
            let first = nonempty.first().copied();
            let last = nonempty.last().copied();
            for (idx, child) in children.iter().enumerate() {
                if matches!(child, Doc::Empty) {
                    if first.is_some_and(|f| idx > f) && last.is_some_and(|l| idx < l) {
                        out.push(String::new());
                    }
                    continue;
                }
                if matches!(child, Doc::Text(_))
                    && idx > 0
                    && matches!(&children[idx - 1], Doc::Block { .. })
                    && let Some(last) = out.last_mut()
                {
                    if let Doc::Text(t) = child {
                        let text = collapse_ws(t);
                        if !text.is_empty() {
                            last.push(' ');
                            last.push_str(&text);
                        }
                    }
                } else {
                    format_doc(child, indent + 1, out);
                }
            }
            out.push(format!("{prec}</{name}>"));
        }
        Doc::Block {
            open,
            children,
            close,
        } => {
            if block_inline(doc)
                && let Some(inline) = inline_repr(doc)
                && prec.len() + inline.len() <= 80
            {
                out.push(format!("{prec}{inline}"));
                return;
            }
            // Nested single Liquid blocks stick together like in the original.
            let mut opens = vec![open.clone()];
            let mut closes = vec![close.clone()];
            let mut current: &[Doc] = children;
            loop {
                if current.len() == 1
                    && let Doc::Block {
                        open: o,
                        children: c,
                        close: cl,
                    } = &current[0]
                    && !block_inline(&current[0])
                {
                    opens.push(o.clone());
                    closes.insert(0, cl.clone());
                    current = c;
                    continue;
                }
                break;
            }
            out.push(format!("{prec}{}", opens.concat()));
            if current.len() == 1 {
                format_doc(&current[0], indent, out);
            } else {
                for child in current {
                    format_doc(child, indent, out);
                }
            }
            out.push(format!("{prec}{}", closes.concat()));
        }
    }
}

fn ref_names(component: &Value) -> Vec<String> {
    let mut names: Vec<String> = super::refs_of(component)
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    if super::is_forward_ref(component) && !names.iter().any(|name| name == "ref") {
        names.push("ref".to_string());
    }
    names
}

fn code_mentions_ref(code: &str, names: &[String]) -> bool {
    if names.is_empty() {
        return false;
    }
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            let quote = c;
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                if ch == '\\' && i < chars.len() {
                    i += 1;
                } else if ch == quote {
                    break;
                }
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if names.iter().any(|name| name == &word) {
                return true;
            }
            continue;
        }
        i += 1;
    }
    false
}

fn strip_ref_bindings(node: &mut Value, names: &[String]) {
    if let Some(bindings) = node.get_mut("bindings").and_then(Value::as_object_mut) {
        for (key, binding) in bindings.iter_mut() {
            let mentions = binding
                .get("code")
                .and_then(Value::as_str)
                .is_some_and(|code| code_mentions_ref(code, names));
            if (key == "ref" || mentions)
                && let Some(obj) = binding.as_object_mut()
            {
                obj.insert("code".to_string(), Value::String("(".to_string()));
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            strip_ref_bindings(child, names);
        }
    }
    if let Some(else_val) = node.get_mut("meta").and_then(|m| m.get_mut("else")) {
        match else_val {
            Value::Array(items) => {
                for item in items.iter_mut() {
                    strip_ref_bindings(item, names);
                }
            }
            Value::Object(_) => strip_ref_bindings(else_val, names),
            _ => {}
        }
    }
}

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let mut comp = component.clone();
    let mut styles: Vec<(String, super::css::CssObject)> = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut styles);
        }
    }
    let ref_names = ref_names(&comp);
    if !ref_names.is_empty()
        && let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut)
    {
        for child in children.iter_mut() {
            strip_ref_bindings(child, &ref_names);
        }
    }
    let css = super::css::merge_component_style(css_to_string(&styles), &comp);
    let mut lines = Vec::new();
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            if let Some(doc) = build_doc(child) {
                format_doc(&doc, 0, &mut lines);
            }
        }
    }
    if !css.trim().is_empty() && !lines.is_empty() {
        lines.push("<style>".to_string());
        for l in css.lines() {
            if l.is_empty() {
                lines.push(String::new());
            } else {
                lines.push(format!("  {l}"));
            }
        }
        lines.push("</style>".to_string());
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const USE_REF: &str = r#"import { useRef, useStore } from '@builder.io/mitosis';
export default function RefBox(props) {
    const inputRef = useRef<HTMLInputElement>(null);
    const state = useStore({
        focus() {
            inputRef.current?.focus();
        },
    });
    return <div><input ref={inputRef} onBlur={() => state.focus()} /><span>{inputRef.current.value}</span></div>;
}"#;

    const FORWARD_REF: &str = r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef(function ForwardInput(props, ref) {
    return <input ref={ref} value={props.value} />;
});"#;

    #[test]
    fn use_style_preserves_static_css_and_skips_dynamic_values() {
        const USE_STYLE: &str =
            include_str!("../../../../testdata/challenges/use-style-combined.lite.tsx");
        let component = crate::build(USE_STYLE).expect("styled fixture");
        let out = generate(
            &component,
            "use-style-combined.lite.tsx",
            super::super::Options::MODERN,
        )
        .unwrap();
        assert!(out.contains("<style>"), "{out}");
        assert!(out.contains("border: 1px solid black;"), "{out}");
        assert!(out.contains("padding: 4px;"), "{out}");
        assert!(!out.contains("color: props.color"), "{out}");
    }

    #[test]
    fn use_ref_and_forward_ref_emit_no_refs() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(!out.contains("inputRef"), "{out}");
        assert!(!out.contains("ref="), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(!out.contains("ref"), "{out}");
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn keyed_fragment_renders_child_without_fragment_tag() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options).unwrap();
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(out.contains("<span>{{option}}</span>"), "{out}");
        }
    }
}
