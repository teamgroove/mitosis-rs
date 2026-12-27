//! IR → Alpine.js. Mirrors the original generator (`alpine/generate.ts`).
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

fn normalize_quotes(code: &str) -> String {
    let mut out = String::new();
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            out.push('"');
            let mut buf = String::new();
            while let Some(n) = chars.next() {
                if n == '\\' {
                    if let Some(esc) = chars.next() {
                        match esc {
                            '\'' => buf.push('\''),
                            '"' => buf.push_str("\\\""),
                            other => {
                                buf.push('\\');
                                buf.push(other);
                            }
                        }
                    }
                } else if n == '\'' {
                    break;
                } else if n == '"' {
                    buf.push_str("\\\"");
                } else {
                    buf.push(n);
                }
            }
            out.push_str(&buf);
            out.push('"');
        } else {
            out.push(c);
        }
    }
    out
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

fn camel_case(s: &str) -> String {
    let mut out = String::new();
    let mut cap_next = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            if out.is_empty() {
                out.push(c.to_ascii_lowercase());
            } else if cap_next {
                out.push(c.to_ascii_uppercase());
                cap_next = false;
            } else {
                out.push(c);
            }
        } else {
            cap_next = true;
        }
    }
    out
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
        if let Some(obj) = node.as_object_mut() {
            if !parsed.is_empty() {
                super::css::merge_generated_class(obj, &base);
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
            if rest == "state" || rest == "props" {
                let after = i + 5;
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

fn replace_state_with_this(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let prev_ok = i == 0 || {
            let c = chars[i - 1];
            !(c.is_ascii_alphanumeric() || c == '_' || c == '$')
        };
        if prev_ok && chars[i..].starts_with(&['s', 't', 'a', 't', 'e']) {
            let after = i + 5;
            if after < chars.len() && chars[after] == '.' {
                out.push_str("this.");
                i = after + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn normalize_arrow_parens(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '(' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            let start = j;
            while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_' || chars[j] == '$') {
                j += 1;
            }
            let ident: String = chars[start..j].iter().collect();
            let ident_ok = !ident.is_empty() && !ident.chars().next().is_some_and(|c| c.is_ascii_digit());
            let mut k = j;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            if ident_ok && k < chars.len() && chars[k] == ')' {
                let mut m = k + 1;
                while m < chars.len() && chars[m] == ' ' {
                    m += 1;
                }
                if m + 1 < chars.len() && chars[m] == '=' && chars[m + 1] == '>' {
                    out.push_str(&ident);
                    i = k + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn replace_event_ident(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let prev_ok = i == 0 || {
            let c = chars[i - 1];
            !(c.is_ascii_alphanumeric() || c == '_' || c == '$')
        };
        if prev_ok && chars[i..].starts_with(&['e', 'v', 'e', 'n', 't']) {
            let after = i + 5;
            let next_ok = after >= chars.len()
                || !(chars[after].is_ascii_alphanumeric()
                    || chars[after] == '_'
                    || chars[after] == '$');
            if next_ok {
                out.push_str("$event");
                i = after;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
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

fn remove_surrounding_block(code: &str) -> &str {
    let t = code.trim();
    if t.starts_with('{') && t.ends_with('}') && t.len() >= 2 {
        t[1..t.len() - 1].trim()
    } else {
        t
    }
}

fn event_handler_value(code: &str) -> String {
    let stripped = strip_state_and_props_refs(code);
    let inner = remove_surrounding_block(&stripped);
    let trimmed = inner.trim().trim_end_matches(';').trim();
    replace_event_ident(trimmed)
}

#[derive(Clone)]
enum Doc {
    Text(String),
    Group(Vec<Doc>),
    El {
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Doc>,
        self_closing: bool,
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
        return Some(Doc::El {
            name: "span".to_string(),
            attrs: vec![(
                "x-html".to_string(),
                normalize_arrow_parens(&strip_state_and_props_refs(code)),
            )],
            children: Vec::new(),
            self_closing: false,
        });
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
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::El {
            name: "template".to_string(),
            attrs: vec![(
                "x-for".to_string(),
                format!("{for_name} in {}", normalize_arrow_parens(&strip_state_and_props_refs(each))),
            )],
            children,
            self_closing: false,
        });
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("");
        let children = node_children(node).iter().filter_map(build_doc).collect();
        return Some(Doc::El {
            name: "template".to_string(),
            attrs: vec![("x-if".to_string(), normalize_arrow_parens(&strip_state_and_props_refs(when)))],
            children,
            self_closing: false,
        });
    }
    if name == "Fragment" {
        let mut docs: Vec<Doc> = node_children(node).iter().filter_map(build_doc).collect();
        let key_attr = binding_code(node, "key")
            .map(|code| normalize_arrow_parens(&strip_state_and_props_refs(code)))
            .or_else(|| {
                properties(node)
                    .and_then(|p| p.get("key"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            });
        if let Some(key) = key_attr
            && let Some(Doc::El { attrs, .. }) =
                docs.iter_mut().find(|d| matches!(d, Doc::El { .. }))
        {
            attrs.push(("x-bind:key".to_string(), key));
        }
        return Some(Doc::Group(docs));
    }
    let mut attrs: Vec<(String, String)> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key.starts_with('$') {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push((key.clone(), s));
        }
    }
    if let Some(b) = bindings(node) {
        let mut normal: Vec<(String, String)> = Vec::new();
        let mut events: Vec<(String, String)> = Vec::new();
        for (key, val) in b {
            if key == "_spread" || key == "css" || key == "_text" {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            let use_value = normalize_arrow_parens(&strip_state_and_props_refs(code));
            if is_event_key(key) {
                let event_name = key.strip_prefix("on").unwrap_or(key);
                events.push((
                    format!("x-on:{}", dash_case(event_name)),
                    event_handler_value(code),
                ));
            } else if key == "ref" {
                normal.push(("x-ref".to_string(), use_value));
            } else {
                normal.push((format!("x-bind:{key}"), use_value));
            }
        }
        attrs.extend(normal);
        attrs.extend(events);
    }
    let children = node_children(node).iter().filter_map(build_doc).collect();
    Some(Doc::El {
        name: name.to_string(),
        attrs,
        children,
        self_closing: is_self_closing(name),
    })
}

fn attrs_string(attrs: &[(String, String)]) -> String {
    attrs
        .iter()
        .map(|(k, v)| format!(" {k}=\"{}\"", v.replace('"', "&quot;")))
        .collect()
}

/// Returns a single-line version if the structure allows it.
fn inline_repr(doc: &Doc) -> Option<String> {
    match doc {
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
            let attrs_str = attrs_string(attrs);
            if *self_closing {
                return Some(format!("<{name}{attrs_str} />"));
            }
            if children.is_empty() {
                return Some(format!("<{name}{attrs_str}></{name}>"));
            }
            if children.len() == 1 {
                let inner = inline_repr(&children[0])?;
                return Some(format!("<{name}{attrs_str}>{inner}</{name}>"));
            }
            if children.iter().all(|c| matches!(c, Doc::Text(_))) {
                let mut inner = String::new();
                for (i, child) in children.iter().enumerate() {
                    let r = inline_repr(child)?;
                    if i > 0 && !inner.is_empty() && !r.is_empty() {
                        inner.push(' ');
                    }
                    inner.push_str(&r);
                }
                return Some(format!("<{name}{attrs_str}>{inner}</{name}>"));
            }
            None
        }
    }
}

fn render_el(
    name: &str,
    attrs: &[(String, String)],
    children: &[Doc],
    self_closing: bool,
    indent: usize,
    out: &mut Vec<String>,
) {
    let prec = " ".repeat(indent * 2);
    let attrs_str = attrs_string(attrs);
    if self_closing {
        let one = format!("{prec}<{name}{attrs_str} />");
        if one.len() <= 80 {
            out.push(one);
            return;
        }
        out.push(format!("{prec}<{name}"));
        for (k, v) in attrs {
            out.push(format!("{}  {k}=\"{}\"", prec, v.replace('"', "&quot;")));
        }
        out.push(format!("{prec}/>"));
        return;
    }
    if let Some(inner) = inline_repr(&Doc::El {
        name: name.to_string(),
        attrs: attrs.to_vec(),
        children: children.to_vec(),
        self_closing: false,
    }) && prec.len() + inner.len() <= 80
    {
        out.push(format!("{prec}{inner}"));
        return;
    }
    let start = format!("{prec}<{name}{attrs_str}>");
    if start.len() <= 80 {
        out.push(start);
    } else {
        out.push(format!("{prec}<{name}"));
        for (k, v) in attrs {
            out.push(format!("{}  {k}=\"{}\"", prec, v.replace('"', "&quot;")));
        }
        out.push(format!("{prec}>"));
    }
    for child in children {
        render_doc(child, indent + 1, out);
    }
    out.push(format!("{prec}</{name}>"));
}

fn render_doc(doc: &Doc, indent: usize, out: &mut Vec<String>) {
    let prec = " ".repeat(indent * 2);
    match doc {
        Doc::Text(t) => {
            let text = collapse_ws(t);
            if !text.is_empty() {
                out.push(format!("{prec}{text}"));
            }
        }
        Doc::Group(children) => {
            for child in children {
                render_doc(child, indent, out);
            }
        }
        Doc::El {
            name,
            attrs,
            children,
            self_closing,
        } => {
            if *self_closing {
                render_el(name, attrs, children, true, indent, out);
            } else if let Some(inner) = inline_repr(doc)
                && prec.len() + inner.len() <= 80
            {
                out.push(format!("{prec}{inner}"));
            } else {
                render_el(name, attrs, children, false, indent, out);
            }
        }
    }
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

fn hook_deps(hook: &Value) -> String {
    hook.get("deps").and_then(Value::as_str).unwrap_or("").to_string()
}

fn format_js_code(code: &str, quote_safe: bool, state_to_this: bool) -> Vec<String> {
    let code = if state_to_this {
        replace_state_with_this(code)
    } else {
        code.to_string()
    };
    let code = if quote_safe {
        normalize_quotes(&code)
    } else {
        code
    };
    let mut out = Vec::new();
    let mut depth = 0i32;
    for raw in code.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('}') {
            depth = (depth - 1).max(0);
        }
        let mut line = trimmed.to_string();
        let ends_open = line.ends_with('{');
        let ends_close = line.ends_with('}');
        let ends_special = line.ends_with(';')
            || line.ends_with(',')
            || ends_open
            || ends_close
            || line.ends_with(':');
        if !ends_special {
            line.push(';');
        }
        out.push(format!("{}{}", "  ".repeat(depth as usize), line));
        if ends_open {
            depth += 1;
        }
        if trimmed.starts_with('}') && (trimmed.ends_with('{')) {
            depth += 1;
        }
    }
    out
}

struct StateEntry {
    rank: u8,
    key: String,
    kind: String,
    code: String,
}

fn state_entries(component: &Value) -> Vec<StateEntry> {
    let mut entries = Vec::new();
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = val
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("property")
                .to_string();
            let code = val.get("code").and_then(Value::as_str).unwrap_or("0").to_string();
            let rank = match kind.as_str() {
                "property" | "normal" => 0,
                "getter" => 1,
                "method" | "setter" => 2,
                "function" => 3,
                _ => 0,
            };
            entries.push(StateEntry {
                rank,
                key: key.clone(),
                kind,
                code,
            });
        }
    }
    entries.sort_by_key(|e| e.rank);
    entries
}

fn watch_deps(hook: &Value) -> Vec<String> {
    let deps = hook_deps(hook);
    let inner = deps
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    inner
        .split(',')
        .map(str::trim)
        .filter(|d| !d.is_empty() && (d.contains("state") || d.contains("this")))
        .map(str::to_string)
        .collect()
}

fn build_state_lines(component: &Value, component_name: &str) -> Vec<String> {
    let entries = state_entries(component);
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let watch_hooks: Vec<&Value> = on_update
        .iter()
        .copied()
        .filter(|h| hook_deps(h).contains("state") || hook_deps(h).contains("this"))
        .collect();
    let root_update: Vec<&Value> = on_update
        .iter()
        .copied()
        .filter(|h| hook_deps(h).is_empty())
        .collect();
    let has_watch = !watch_hooks.is_empty();
    let should_mount = !on_mount.is_empty() || has_watch;

    // Build object entries as (inline/multi-line).
    let mut entries_lines: Vec<Vec<String>> = Vec::new();
    for entry in &entries {
        match entry.kind.as_str() {
            "getter" | "method" | "setter" | "function" => {
                let lines = format_js_code(&entry.code, true, true);
                let mut block = Vec::new();
                for (idx, line) in lines.iter().enumerate() {
                    let mut l = line.clone();
                    if idx == lines.len() - 1 {
                        l.push(',');
                    }
                    block.push(l);
                }
                entries_lines.push(block);
            }
            _ => {
                let value = normalize_quotes(&replace_state_with_this(&entry.code));
                entries_lines.push(vec![format!("{}: {},", entry.key, value)]);
            }
        }
    }
    if should_mount {
        let mut block = vec!["init() {".to_string()];
        for hook in &watch_hooks {
            let deps = watch_deps(hook);
            let hook_code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            let code_lines = format_js_code(hook_code, true, true);
            for dep in deps {
                let name = dep
                    .strip_prefix("state.")
                    .or_else(|| dep.strip_prefix("this."))
                    .unwrap_or(&dep)
                    .to_string();
                block.push(format!(
                    "  this.$watch(\"{name}\", (value, oldValue) => {{"
                ));
                for line in &code_lines {
                    block.push(format!("    {line}"));
                }
                block.push("  });".to_string());
            }
        }
        for hook in &on_mount {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            for line in format_js_code(code, true, true) {
                block.push(format!("  {line}"));
            }
        }
        block.push("},".to_string());
        entries_lines.push(block);
    }
    if !root_update.is_empty() {
        let mut block = vec!["onUpdate() {".to_string()];
        for hook in &root_update {
            let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
            for line in format_js_code(code, true, true) {
                block.push(format!("  {line}"));
            }
        }
        block.push("},".to_string());
        entries_lines.push(block);
    }

    let mut lines = Vec::new();
    if entries_lines.is_empty() {
        lines.push(format!(
            "    Alpine.data(\"{component_name}\", () => ({{}}));"
        ));
    } else {
        lines.push(format!(
            "    Alpine.data(\"{component_name}\", () => ({{"
        ));
        for block in entries_lines {
            for line in block {
                lines.push(format!("      {line}"));
            }
        }
        lines.push("    }));".to_string());
    }
    lines
}

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    let mut comp = component.clone();
    let refs = super::refs_of(component);
    let forward_ref = super::is_forward_ref(component);
    if !refs.is_empty() || forward_ref {
        let mut script_replacements: Vec<(String, String)> = refs
            .iter()
            .map(|r| (r.name.clone(), format!("this.$refs.{}", r.name)))
            .collect();
        let mut template_replacements: Vec<(String, String)> = refs
            .iter()
            .map(|r| (r.name.clone(), format!("$refs.{}", r.name)))
            .collect();
        if forward_ref {
            script_replacements.push(("ref".to_string(), "this.$refs.ref".to_string()));
            template_replacements.push(("ref".to_string(), "$refs.ref".to_string()));
        }
        if let Some(state) = comp.get_mut("state") {
            super::walk_code_strings(state, &mut |code| {
                *code = super::rewrite_ref_members(code, &script_replacements);
            });
        }
        if let Some(hooks) = comp.get_mut("hooks") {
            super::walk_code_strings(hooks, &mut |code| {
                *code = super::rewrite_ref_members(code, &script_replacements);
            });
        }
        if let Some(children) = comp.get_mut("children") {
            super::rewrite_bindings(children, &mut |key, code| {
                if key == "ref" {
                    code.to_string()
                } else {
                    super::rewrite_ref_members(code, &template_replacements)
                }
            });
        }
    }
    let mut styles: Vec<(String, super::css::CssObject)> = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css_node(child, &mut styles);
        }
    }
    let css = super::css::merge_component_style(css_to_string(&styles), &comp);
    let component_name = {
        let raw = comp.get("name").and_then(Value::as_str).unwrap_or("");
        let c = camel_case(raw);
        if c.is_empty() { "MyComponent".to_string() } else { c }
    };
    let has_root_update = hook_array(&comp, "onUpdate")
        .iter()
        .any(|h| hook_deps(h).is_empty());

    if let Some(first) = comp
        .get_mut("children")
        .and_then(Value::as_array_mut)
        .and_then(|a| a.first_mut())
        && let Some(props) = first.get_mut("properties").and_then(Value::as_object_mut)
    {
        props.insert(
            "x-data".to_string(),
            Value::String(format!("{component_name}()")),
        );
        if has_root_update {
            props.insert("x-effect".to_string(), Value::String("onUpdate".to_string()));
        }
    }

    let mut lines = Vec::new();
    if !css.trim().is_empty() {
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
    if let Some(children) = comp.get("children").and_then(Value::as_array) {
        for child in children {
            if let Some(doc) = build_doc(child) {
                render_doc(&doc, 0, &mut lines);
            }
        }
    }
    lines.push("<script>".to_string());
    lines.push("  document.addEventListener(\"alpine:init\", () => {".to_string());
    lines.extend(build_state_lines(&comp, &component_name));
    lines.push("  });".to_string());
    lines.push("</script>".to_string());

    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_style_emits_raw_css_in_style_block() {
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
            assert!(out.contains("x-bind:key=\"`key-${option}`\""), "{out}");
            assert!(out.contains("<span x-html=\"option\"></span>"), "{out}");
        }
    }
}
