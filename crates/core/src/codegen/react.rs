//! IR → React. Gehört Lane B.
//!
//! Referenz: testdata/golden/<name>.react.txt — dort steht, was herauskommen muss.
//! Solange der IR-Builder (Lane E) nicht liefert, arbeitet dieser Generator gegen
//! die Golden-JSONs direkt.
use serde_json::Value;

/// Generiert React-Code aus einer Mitosis-IR-Komponente (als `serde_json::Value`).
pub fn generate(component: &Value, _path: &str, _options: super::Options) -> String {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("MyComponent");

    let mut out = String::new();

    if is_client_component(component) {
        out.push_str("\"use client\";\n");
    }
    out.push_str("import * as React from \"react\";\n");
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let on_unmount = hook_object(component, "onUnMount");
    let has_hooks = !on_mount.is_empty() || !on_update.is_empty() || on_unmount.is_some();
    if has_hooks {
        out.push_str("import { useEffect } from \"react\";\n");
    }
    out.push('\n');

    out.push_str(&format!("function {name}(props) {{\n"));

    if let Some(defaults) = component.get("defaultProps").and_then(Value::as_object)
        && !defaults.is_empty()
    {
        let entries: Vec<String> = defaults
            .iter()
            .map(|(key, val)| {
                let code = val
                    .get("code")
                    .and_then(Value::as_str)
                    .unwrap_or("undefined")
                    .trim();
                format!("{key}: {}", convert_quotes(code))
            })
            .collect();
        out.push_str(&format!("  props = {{ {}, ...props }};\n", entries.join(", ")));
    }

    if let Some(state) = component.get("state").and_then(Value::as_object)
        && !state.is_empty()
    {
        out.push_str(&format!(
            "  const state = useLocalProxy({});\n\n",
            render_state_object(state)
        ));
    }

    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        emit_effect(&mut out, &hook_body_lines(code), "[]");
    }
    for hook in &on_update {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let deps = hook.get("deps").and_then(Value::as_str).unwrap_or("[]");
        emit_effect(&mut out, &hook_body_lines(code), &convert_quotes(deps));
    }
    if let Some(hook) = on_unmount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        out.push_str("  useEffect(() => {\n    return () => {\n");
        for line in hook_body_lines(code) {
            out.push_str(&format!("      {line}\n"));
        }
        out.push_str("    };\n  }, []);\n\n");
    }

    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[]);

    let root_text = children.len() == 1 && child_text_inline(&children[0]).is_some();
    let root_special = children.len() == 1
        && matches!(
            children[0].get("name").and_then(Value::as_str).unwrap_or("div"),
            "Show" | "For"
        );
    let root_wrap = children.len() != 1 || root_text || root_special;

    let root = if children.len() == 1 {
        render_node_ex(&children[0], 0, true)
    } else if children.is_empty() {
        String::new()
    } else {
        // Mehrere Wurzeln: als Fragment rendern.
        let mut inner = Vec::new();
        for child in children {
            inner.push(render_node(child, 4));
        }
        format!("<>\n{}\n    </>", inner.join("\n"))
    };

    if !root.contains('\n') && !(root_wrap && children.len() == 1) {
        let line_len = 2 + "return ".len() + root.len() + 1;
        if line_len <= 80 {
            out.push_str(&format!("  return {root};\n"));
        } else {
            out.push_str("  return (\n");
            out.push_str(&indent_lines(&render_node_single_root(children), 4));
            out.push_str("\n  );\n");
        }
    } else if children.len() == 1 && root_wrap {
        let rendered = render_node_ex(&children[0], 6, true);
        out.push_str("  return (\n    <>\n");
        out.push_str(&rendered);
        out.push_str("\n    </>\n  );\n");
    } else {
        let rendered = if children.len() == 1 {
            render_node_ex(&children[0], 4, true)
        } else {
            indent_lines(&root, 4)
        };
        out.push_str("  return (\n");
        out.push_str(&rendered);
        out.push_str("\n  );\n");
    }

    out.push_str("}\n\n");
    out.push_str(&format!("export default {name};\n"));
    out
}

fn hook_array<'a>(component: &'a Value, key: &str) -> Vec<&'a Value> {
    component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

fn hook_object<'a>(component: &'a Value, key: &str) -> Option<&'a Value> {
    component
        .get("hooks")
        .and_then(Value::as_object)
        .and_then(|h| h.get(key))
        .filter(|v| {
            v.get("code")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        })
}

fn hook_body_lines(code: &str) -> Vec<String> {
    let converted = convert_quotes(code);
    let mut trimmed = converted.trim_end().to_string();
    if !trimmed.is_empty() && !trimmed.ends_with(';') && !trimmed.ends_with('}') {
        trimmed.push(';');
    }
    trimmed.lines().map(str::to_string).collect()
}

fn emit_effect(out: &mut String, lines: &[String], deps: &str) {
    out.push_str("  useEffect(() => {\n");
    for line in lines {
        out.push_str(&format!("    {line}\n"));
    }
    out.push_str(&format!("  }}, {deps});\n\n"));
}

fn render_node_single_root(children: &[Value]) -> String {
    if children.len() == 1 {
        render_node(&children[0], 0)
    } else {
        children
            .iter()
            .map(|c| render_node(c, 0))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn indent_lines(s: &str, amount: usize) -> String {
    let pad = " ".repeat(amount);
    s.lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("{pad}{}", line.trim_start())
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_state_object(state: &serde_json::Map<String, Value>) -> String {
    let mut entries: Vec<(u8, String)> = Vec::new();
    for (key, val) in state {
        let code = val
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("undefined")
            .trim();
        let kind = val
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("property");
        let converted = convert_quotes(code);
        let (rank, piece) = match kind {
            "getter" => (1, converted),
            "method" | "setter" => (2, converted),
            "function" => (3, format!("{key}: {converted}")),
            _ => (0, format!("{key}: {converted}")),
        };
        entries.push((rank, piece));
    }
    entries.sort_by_key(|(rank, _)| *rank);
    let multiline = entries.iter().any(|(rank, _)| *rank > 0);
    let joined = entries
        .into_iter()
        .map(|(_, piece)| piece)
        .collect::<Vec<_>>()
        .join(", ");
    if multiline {
        format!("{{ {}, }}", joined)
    } else {
        format!("{{ {} }}", joined)
    }
}

fn is_client_component(component: &Value) -> bool {
    if let Some(state) = component.get("state").and_then(Value::as_object)
        && !state.is_empty()
    {
        return true;
    }
    if let Some(refs) = component.get("refs").and_then(Value::as_object)
        && !refs.is_empty()
    {
        return true;
    }
    if let Some(context) = component.get("context").and_then(Value::as_object) {
        for key in ["get", "set"] {
            if context
                .get(key)
                .and_then(Value::as_object)
                .map(|m| !m.is_empty())
                .unwrap_or(false)
            {
                return true;
            }
        }
    }
    if let Some(hooks) = component.get("hooks").and_then(Value::as_object) {
        if hooks
            .get("onMount")
            .and_then(Value::as_array)
            .map(|a| !a.is_empty())
            .unwrap_or(false)
        {
            return true;
        }
        if hooks
            .get("onUpdate")
            .and_then(Value::as_array)
            .map(|a| !a.is_empty())
            .unwrap_or(false)
        {
            return true;
        }
        if hooks
            .get("onUnMount")
            .and_then(|v| v.get("code"))
            .and_then(Value::as_str)
            .map(|s| !s.is_empty())
            .unwrap_or(false)
        {
            return true;
        }
    }
    let mut found_event = false;
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            if node_has_event(child) {
                found_event = true;
                break;
            }
        }
    }
    found_event
}

fn node_has_event(node: &Value) -> bool {
    if let Some(bindings) = node.get("bindings").and_then(Value::as_object)
        && bindings.keys().any(|k| is_event_name(k))
    {
        return true;
    }
    if let Some(children) = node.get("children").and_then(Value::as_array)
        && children.iter().any(node_has_event)
    {
        return true;
    }
    false
}

fn is_event_name(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some('o') => {}
        _ => return false,
    }
    match chars.next() {
        Some('n') => {}
        _ => return false,
    }
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
}

fn convert_quotes(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            let mut s = String::new();
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    let next = chars[i + 1];
                    if next == '\'' {
                        s.push('\'');
                        i += 2;
                        continue;
                    } else if next == '"' {
                        s.push_str("\\\"");
                        i += 2;
                        continue;
                    } else {
                        s.push('\\');
                        s.push(next);
                        i += 2;
                        continue;
                    }
                }
                if ch == '\'' {
                    i += 1;
                    break;
                }
                if ch == '"' {
                    s.push_str("\\\"");
                } else {
                    s.push(ch);
                }
                i += 1;
            }
            out.push('"');
            out.push_str(&s);
            out.push('"');
        } else if c == '"' {
            out.push(c);
            i += 1;
            while i < len {
                let ch = chars[i];
                out.push(ch);
                if ch == '\\' && i + 1 < len {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if ch == '"' {
                    break;
                }
            }
        } else if c == '`' {
            out.push(c);
            i += 1;
            while i < len {
                let ch = chars[i];
                out.push(ch);
                if ch == '\\' && i + 1 < len {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if ch == '`' {
                    break;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn format_code(raw: &str) -> String {
    let converted = convert_quotes(raw);
    let trimmed = converted.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') && trimmed.contains('\n') {
        let lines: Vec<&str> = trimmed
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() >= 2 {
            let mut out = String::new();
            out.push_str(lines[0]);
            for line in &lines[1..lines.len() - 1] {
                out.push('\n');
                out.push_str("  ");
                out.push_str(line);
                if !line.ends_with(',') && !line.ends_with('{') && !line.ends_with('}') {
                    out.push(',');
                }
            }
            out.push('\n');
            out.push_str(lines[lines.len() - 1]);
            return out;
        }
    }
    trimmed.to_string()
}

fn is_assignment_expression(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let mut quote: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            '\'' | '"' | '`' => quote = Some(c),
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            '{' => brace += 1,
            '}' => brace = brace.saturating_sub(1),
            '=' if paren == 0 && bracket == 0 && brace == 0 => {
                let prev = if i > 0 { Some(chars[i - 1]) } else { None };
                let next = chars.get(i + 1).copied();
                if next == Some('>') || next == Some('=') {
                    i += 1;
                    continue;
                }
                if matches!(prev, Some('=') | Some('!') | Some('<') | Some('>')) {
                    i += 1;
                    continue;
                }
                return true;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

struct Attr {
    name: String,
    value: String,
    is_string: bool,
}

impl Attr {
    fn inline(&self) -> Option<String> {
        if self.is_string {
            let escaped = self.value.replace('"', "&quot;");
            Some(format!("{}=\"{}\"", self.name, escaped))
        } else if self.value.contains('\n') {
            None
        } else if self.value == "true" {
            Some(self.name.clone())
        } else {
            Some(format!("{}={{{}}}", self.name, self.value))
        }
    }

    fn multiline_lines(&self, attr_indent: usize) -> Vec<String> {
        let pad = " ".repeat(attr_indent);
        if self.is_string {
            return vec![format!("{}{}", pad, self.inline().unwrap_or_default())];
        }
        if !self.value.contains('\n') {
            return vec![format!("{}{}", pad, self.inline().unwrap_or_default())];
        }

        let lines: Vec<&str> = self
            .value
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() >= 2 && lines[0] == "{" && lines[lines.len() - 1] == "}" {
            let mut out = Vec::new();
            out.push(format!("{}{}={}{}", pad, self.name, "{", lines[0]));
            for line in &lines[1..lines.len() - 1] {
                out.push(format!("{pad}  {line}"));
            }
            out.push(format!("{pad}{}{}", lines[lines.len() - 1], "}"));
            out
        } else {
            let mut out = Vec::new();
            for (idx, line) in lines.iter().enumerate() {
                if idx == 0 {
                    out.push(format!("{}{}={{ {}", pad, self.name, line));
                } else if idx == lines.len() - 1 {
                    out.push(format!("{pad}  {line} }}"));
                } else {
                    out.push(format!("{pad}  {line}"));
                }
            }
            out
        }
    }
}

fn prop_str<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get("properties")
        .and_then(Value::as_object)
        .and_then(|props| props.get(key))
        .and_then(Value::as_str)
}

fn binding_obj<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    node.get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get(key))
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    binding_obj(node, key)
        .and_then(|b| b.get("code"))
        .and_then(Value::as_str)
}

fn children_of(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

fn child_text_inline(node: &Value) -> Option<String> {
    if let Some(code) = binding_code(node, "_text") {
        return Some(format!("{{{}}}", convert_quotes(code.trim())));
    }
    if let Some(text) = prop_str(node, "_text") {
        return Some(text.to_string());
    }
    None
}

fn render_node(node: &Value, indent: usize) -> String {
    render_node_ex(node, indent, false)
}

fn render_node_ex(node: &Value, indent: usize, is_root: bool) -> String {
    let pad = " ".repeat(indent);

    // Textknoten (Mitosis kodiert sie als Knoten mit _text-Binding/-Property).
    if let Some(text) = child_text_inline(node) {
        return format!("{pad}{text}");
    }

    let name = node.get("name").and_then(Value::as_str).unwrap_or("div");

    match name {
        "Show" => return render_show(node, indent, is_root),
        "For" => return render_for(node, indent),
        "Fragment" => {
            let mut parts = Vec::new();
            for child in children_of(node) {
                parts.push(render_node(child, indent + 2));
            }
            if parts.is_empty() {
                return format!("{pad}<></>");
            }
            return format!("{pad}<>\n{}\n{pad}</>", parts.join("\n"));
        }
        _ => {}
    }

    let attrs = collect_attrs(node);

    // Inhalt bestimmen.
    let children = children_of(node);
    let own_text = prop_str(node, "_text").map(|s| s.to_string());
    let mut text_content: Option<String> = None;
    let mut child_is_text = false;

    if let Some(t) = own_text {
        text_content = Some(t);
    } else if children.len() == 1
        && let Some(t) = child_text_inline(&children[0])
    {
        text_content = Some(t);
        child_is_text = true;
    }

    let sequence_lines = if text_content.is_none()
        && children.len() > 1
        && children.iter().all(|c| child_text_inline(c).is_some())
    {
        Some(render_text_sequence(children))
    } else {
        None
    };

    let is_self_closing = children.is_empty() && text_content.is_none();

    let attr_inlines: Vec<Option<String>> = attrs.iter().map(|a| a.inline()).collect();
    let all_attrs_inline = attr_inlines.iter().all(|a| a.is_some());
    let attrs_inline_joined = attr_inlines
        .iter()
        .filter_map(|a| a.clone())
        .collect::<Vec<_>>()
        .join(" ");

    // Kann das Element komplett in einer Zeile stehen?
    let mut inline_candidate: Option<String> = None;
    if let Some(content) = &text_content
        && all_attrs_inline
        && !is_self_closing
    {
        let open = if attrs_inline_joined.is_empty() {
            format!("<{name}>")
        } else {
            format!("<{name} {attrs_inline_joined}>")
        };
        inline_candidate = Some(format!("{open}{content}</{name}>"));
    } else if all_attrs_inline && is_self_closing {
        let open = if attrs_inline_joined.is_empty() {
            format!("<{name} />")
        } else {
            format!("<{name} {attrs_inline_joined} />")
        };
        inline_candidate = Some(open);
    } else if all_attrs_inline && children.len() == 1 && !child_is_text {
        let child_inline = render_node(&children[0], 0);
        if !child_inline.contains('\n') {
            let open = if attrs_inline_joined.is_empty() {
                format!("<{name}>")
            } else {
                format!("<{name} {attrs_inline_joined}>")
            };
            inline_candidate = Some(format!("{open}{child_inline}</{name}>"));
        }
    }

    if sequence_lines.is_none()
        && let Some(candidate) = &inline_candidate
        && indent + candidate.len() <= 80
        && !candidate.contains('\n')
    {
        return format!("{pad}{candidate}");
    }

    // Mehrzeiliges Element.
    let open_inline_len = {
        let tag_start = if is_self_closing {
            format!("<{name} {attrs_inline_joined} />")
        } else if attrs_inline_joined.is_empty() {
            format!("<{name}>")
        } else {
            format!("<{name} {attrs_inline_joined}>")
        };
        indent + tag_start.len()
    };

    let attrs_multiline = !all_attrs_inline
        || (is_self_closing && attrs.len() > 1 && open_inline_len > 80)
        || (!is_self_closing && attrs.len() > 1 && open_inline_len > 80);
    let mut out = String::new();
    let mut closed_own_line = false;
    if attrs.is_empty() {
        out.push_str(&format!("{pad}<{name}"));
    } else if !attrs_multiline {
        out.push_str(&format!("{pad}<{name} {attrs_inline_joined}"));
    } else {
        out.push_str(&format!("{pad}<{name}"));
        for attr in &attrs {
            out.push('\n');
            out.push_str(&attr.multiline_lines(indent + 2).join("\n"));
        }
        out.push('\n');
        out.push_str(&pad);
        closed_own_line = true;
    }

    if is_self_closing {
        out.push_str(if closed_own_line { "/>" } else { " />" });
        return out;
    }

    out.push('>');

    if let Some(lines) = sequence_lines {
        out.push('\n');
        for line in lines {
            out.push_str(&format!("{pad}  {line}\n"));
        }
        out.push_str(&format!("{pad}</{name}>"));
        return out;
    }

    // Kinder
    if let Some(content) = &text_content {
        out.push('\n');
        out.push_str(&format!("{pad}  {content}"));
        out.push('\n');
        out.push_str(&format!("{pad}</{name}>"));
    } else {
        let mut rendered_children = Vec::new();
        for child in children {
            rendered_children.push(render_node(child, indent + 2));
        }
        if !rendered_children.is_empty() {
            out.push('\n');
            out.push_str(&rendered_children.join("\n"));
            out.push('\n');
            out.push_str(&pad);
        }
        out.push_str(&format!("</{name}>"));
    }
    out
}

fn render_text_sequence(children: &[Value]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut prev_expr = false;
    for child in children {
        if let Some(code) = binding_code(child, "_text") {
            if prev_expr && !current.is_empty() {
                lines.push(current);
                current = String::new();
            }
            current.push_str(&format!("{{{}}}", convert_quotes(code.trim())));
            prev_expr = true;
        } else if let Some(text) = prop_str(child, "_text") {
            let trimmed = text.trim_start();
            current.push_str(trimmed);
            prev_expr = false;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn collect_attrs(node: &Value) -> Vec<Attr> {
    let mut props_attrs = Vec::new();
    let mut normal_bindings = Vec::new();
    let mut event_bindings = Vec::new();

    if let Some(props) = node.get("properties").and_then(Value::as_object) {
        for (key, value) in props {
            if key == "_text" {
                continue;
            }
            let val = value.as_str().map(str::to_string).unwrap_or_else(|| {
                if value.is_null() {
                    String::new()
                } else {
                    value.to_string()
                }
            });
            let attr_name = match key.as_str() {
                "class" => "className".to_string(),
                "for" => "htmlFor".to_string(),
                "spellcheck" => "spellCheck".to_string(),
                "autocapitalize" => "autoCapitalize".to_string(),
                "autocomplete" => "autoComplete".to_string(),
                other => other.to_string(),
            };
            props_attrs.push(Attr {
                name: attr_name,
                value: val,
                is_string: true,
            });
        }
    }

    if let Some(bindings) = node.get("bindings").and_then(Value::as_object) {
        for (key, binding) in bindings {
            if key == "_text" {
                continue;
            }
            let raw_code = binding
                .get("code")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_default();
            let binding_type = binding
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("single");

            if binding_type == "spread" {
                normal_bindings.push(Attr {
                    name: String::new(),
                    value: format!("{{...({})}}", convert_quotes(raw_code.trim())),
                    is_string: false,
                });
                continue;
            }

            if is_event_name(key) {
                let converted = convert_quotes(raw_code.trim());
                let expr = if is_assignment_expression(&converted) {
                    format!("({converted})")
                } else {
                    converted
                };
                let args = match binding.get("arguments").and_then(Value::as_array) {
                    Some(arr) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>(),
                    None => vec!["event".to_string()],
                };
                let args_str = if args.len() <= 1 {
                    args.join(",")
                } else {
                    args.join(", ")
                };
                let async_kw = if binding
                    .get("async")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    "async "
                } else {
                    ""
                };
                let _ = binding_type;
                event_bindings.push(Attr {
                    name: key.clone(),
                    value: format!("{async_kw}({args_str}) => {expr}"),
                    is_string: false,
                });
                continue;
            }

            let attr_name = match key.as_str() {
                "class" => "className".to_string(),
                other => other.to_string(),
            };
            let value = if key == "css" {
                format_code(&raw_code)
            } else {
                convert_quotes(raw_code.trim()).to_string()
            };
            normal_bindings.push(Attr {
                name: attr_name,
                value,
                is_string: false,
            });
        }
    }

    let mut attrs = Vec::new();
    attrs.extend(props_attrs);
    attrs.extend(normal_bindings);
    attrs.extend(event_bindings);
    attrs
}

fn render_show_branch(value: &Value, indent: usize) -> String {
    if let Some(arr) = value.as_array() {
        let parts: Vec<String> = arr
            .iter()
            .map(|child| render_show_branch(child, indent))
            .collect();
        return parts.join("\n");
    }
    if let Some(text) = prop_str(value, "_text") {
        return format!("<>{text}</>");
    }
    if let Some(code) = binding_code(value, "_text") {
        return format!("{{{}}}", convert_quotes(code.trim()));
    }
    render_node(value, indent)
}

fn render_show(node: &Value, indent: usize, is_root: bool) -> String {
    let pad = " ".repeat(indent);
    let when = binding_code(node, "when")
        .map(|s| convert_quotes(s.trim()))
        .unwrap_or_else(|| "false".to_string());
    let children = children_of(node);
    let is_root_text =
        children.len() == 1 && child_text_inline(&children[0]).is_some();
    let wrap = children.len() != 1
        || is_root_text
        || is_root
        || (children.len() == 1
            && matches!(
                children[0].get("name").and_then(Value::as_str).unwrap_or("div"),
                "For" | "Show"
            ));
    let else_value = node.get("meta").and_then(|m| m.get("else"));

    if let Some(alt) = else_value {
        let consequent = if children.len() == 1 {
            render_show_branch(&children[0], 0)
        } else {
            let parts: Vec<String> = children
                .iter()
                .map(|c| render_show_branch(c, 0))
                .collect();
            format!("<>\n{}\n</>", parts.join("\n"))
        };
        let alternate = render_show_branch(alt, 0);
        if !consequent.contains('\n') && !alternate.contains('\n') {
            let expr = format!("{{{when} ? {consequent} : {alternate}}}");
            if indent + expr.len() <= 80 {
                return format!("{pad}{expr}");
            }
        }
        let cons_indented = indent_lines(&consequent, indent + 2);
        let alt_indented = indent_lines(&alternate, indent + 2);
        return format!(
            "{pad}{{{when} ? (\n{cons_indented}\n{pad}) : (\n{alt_indented}\n{pad})}}"
        );
    }

    if !wrap && children.len() == 1 {
        let child = render_node(&children[0], 0);
        if !child.contains('\n') {
            let expr = format!("{{{when} ? {child} : null}}");
            if indent + expr.len() <= 80 {
                return format!("{pad}{expr}");
            }
        }
    }

    let mut parts = Vec::new();
    if wrap {
        parts.push(format!("{pad}  <>"));
        for child in children {
            parts.push(render_node(child, indent + 4));
        }
        parts.push(format!("{pad}  </>"));
    } else {
        for child in children {
            parts.push(render_node(child, indent + 2));
        }
    }
    format!(
        "{pad}{{{when} ? (\n{}\n{pad}) : null}}",
        parts.join("\n")
    )
}

fn break_react_chain(each: &str) -> String {
    let bytes = each.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            out.push(b as char);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i] as char);
            } else if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'\'' | b'"' | b'`' => {
                quote = Some(b);
                out.push(b as char);
                i += 1;
            }
            b'(' | b'[' | b'{' => {
                depth += 1;
                out.push(b as char);
                i += 1;
            }
            b')' | b']' | b'}' => {
                depth -= 1;
                out.push(b as char);
                i += 1;
            }
            b'.' if depth == 0 => {
                let dot_start = i;
                let mut j = i + 1;
                while j < bytes.len()
                    && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'$')
                {
                    j += 1;
                }
                let mut k = j;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                let is_call = k < bytes.len() && bytes[k] == b'(';
                if is_call && dot_start > 0 {
                    out.push('\n');
                }
                out.push_str(&each[dot_start..j]);
                i = j;
            }
            _ => {
                if b < 0x80 {
                    out.push(b as char);
                    i += 1;
                } else {
                    let ch = each[i..].chars().next().unwrap();
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
    }
    out
}

fn render_for(node: &Value, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let each = binding_code(node, "each")
        .map(|s| convert_quotes(s.trim()))
        .unwrap_or_else(|| "[]".to_string());
    let scope = node.get("scope").and_then(Value::as_object);
    let for_name = scope
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let mut args = vec![for_name.to_string()];
    if let Some(idx) = scope.and_then(|s| s.get("indexName")).and_then(Value::as_str) {
        args.push(idx.to_string());
    }
    if let Some(col) = scope
        .and_then(|s| s.get("collectionName"))
        .and_then(Value::as_str)
    {
        args.push(col.to_string());
    }
    let args_str = args.join(", ");

    let children = children_of(node);
    let mut parts = Vec::new();
    for child in children {
        parts.push(render_node(child, indent + 2));
    }
    let map_head = format!("{{{}?.map(({}) => (", each, args_str);
    if indent + map_head.len() > 80 {
        let broken = break_react_chain(&each);
        return format!(
            "{pad}{{{}\n?.map(({}) => (\n{}\n{pad}))}}",
            broken,
            args_str,
            parts.join("\n")
        );
    }
    format!(
        "{pad}{map_head}\n{}\n{pad}))}}",
        parts.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn normalize(s: &str) -> String {
        s.lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn golden_components() {
        let cases: [(&str, &str, &str); 5] = [
            (
                "button",
                include_str!("../../../../testdata/golden/button.ir.json"),
                include_str!("../../../../testdata/golden/button.react.txt"),
            ),
            (
                "counter",
                include_str!("../../../../testdata/golden/counter.ir.json"),
                include_str!("../../../../testdata/golden/counter.react.txt"),
            ),
            (
                "form",
                include_str!("../../../../testdata/golden/form.ir.json"),
                include_str!("../../../../testdata/golden/form.react.txt"),
            ),
            (
                "list",
                include_str!("../../../../testdata/golden/list.ir.json"),
                include_str!("../../../../testdata/golden/list.react.txt"),
            ),
            (
                "slots",
                include_str!("../../../../testdata/golden/slots.ir.json"),
                include_str!("../../../../testdata/golden/slots.react.txt"),
            ),
        ];

        let mut failures = Vec::new();
        for (name, ir, expected) in cases {
            let component: Value = serde_json::from_str(ir).expect("gültige IR");
            let actual = generate(&component, &format!("{name}.lite.tsx"), crate::codegen::Options::COMPAT);
            let actual_norm = normalize(&actual);
            let expected_norm = normalize(expected);
            if actual_norm != expected_norm {
                failures.push(format!(
                    "=== {name} ===\n--- erwartet ---\n{expected_norm}\n--- erhalten ---\n{actual_norm}"
                ));
            }
        }
        assert!(
            failures.is_empty(),
            "React-Golden-Abweichungen:\n{}",
            failures.join("\n\n")
        );
    }
}
