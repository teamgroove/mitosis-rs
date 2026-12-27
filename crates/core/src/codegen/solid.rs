//! IR → Solid. Reference: testdata/golden/<name>.solid.txt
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

/// Like `normalize_quotes`, but backtick- and string-safe: template strings and
/// nested quotes remain untouched in content.
fn normalize_style_quotes(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            let mut buf = String::new();
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    let next = chars[i + 1];
                    if next == '\'' {
                        buf.push('\'');
                        i += 2;
                        continue;
                    } else if next == '"' {
                        buf.push_str("\\\"");
                        i += 2;
                        continue;
                    } else {
                        buf.push('\\');
                        buf.push(next);
                        i += 2;
                        continue;
                    }
                }
                if ch == '\'' {
                    i += 1;
                    break;
                }
                if ch == '"' {
                    buf.push_str("\\\"");
                } else {
                    buf.push(ch);
                }
                i += 1;
            }
            out.push('"');
            out.push_str(&buf);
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

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn replace_state_refs(code: &str, signals: &[String], plains: &[String]) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if is_ident_start(chars[i])
            && (i == 0 || !is_ident_char(chars[i - 1]))
            && chars[i..].starts_with(&['s', 't', 'a', 't', 'e'])
            && (i + 5 >= chars.len() || !is_ident_char(chars[i + 5]))
        {
            let mut j = i + 5;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == '.' {
                j += 1;
                while j < chars.len() && chars[j] == ' ' {
                    j += 1;
                }
                let start = j;
                while j < chars.len() && is_ident_char(chars[j]) {
                    j += 1;
                }
                let prop: String = chars[start..j].iter().collect();
                if signals.contains(&prop) {
                    let mut k = j;
                    while k < chars.len() && chars[k].is_whitespace() {
                        k += 1;
                    }
                    if k < chars.len()
                        && chars[k] == '='
                        && chars.get(k + 1) != Some(&'=')
                        && chars.get(k + 1) != Some(&'>')
                    {
                        let mut r = k + 1;
                        while r < chars.len() && chars[r].is_whitespace() {
                            r += 1;
                        }
                        let rhs_start = r;
                        let mut depth = 0i32;
                        let mut quote: Option<char> = None;
                        while r < chars.len() {
                            let ch = chars[r];
                            if let Some(q) = quote {
                                if ch == '\\' {
                                    r += 2;
                                    continue;
                                }
                                if ch == q {
                                    quote = None;
                                }
                                r += 1;
                                continue;
                            }
                            match ch {
                                '\'' | '"' | '`' => {
                                    quote = Some(ch);
                                    r += 1;
                                }
                                '(' | '[' | '{' => {
                                    depth += 1;
                                    r += 1;
                                }
                                ')' | ']' | '}' => {
                                    if depth == 0 {
                                        break;
                                    }
                                    depth -= 1;
                                    r += 1;
                                }
                                ';' | ',' if depth == 0 => break,
                                _ => r += 1,
                            }
                        }
                        let rhs: String = chars[rhs_start..r].iter().collect();
                        let rhs = replace_state_refs(rhs.trim(), signals, plains);
                        out.push_str(&format!("set{}({})", capitalize(&prop), rhs));
                        i = r;
                        continue;
                    }
                    out.push_str(&prop);
                    out.push_str("()");
                    i = j;
                    continue;
                }
                if plains.contains(&prop) {
                    out.push_str(&prop);
                    i = j;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn transform_state_lines(code: &str, keys: &[String], signals: &[String], plains: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        let indent_len = line.len() - line.trim_start().len();
        let indent = &line[..indent_len];
        let mut handled = false;
        for key in keys {
            let prefix = format!("state.{key}");
            if let Some(rest) = trimmed.strip_prefix(&prefix) {
                let rest_trim = rest.trim_start();
                if let Some(after_eq) = rest_trim.strip_prefix('=')
                    && !after_eq.starts_with('=') && !after_eq.starts_with('>')
                {
                    let rhs = after_eq.trim().trim_end_matches(';');
                    let rhs = replace_state_refs(rhs, signals, plains);
                    out.push(format!("{indent}set{}({});", capitalize(key), rhs));
                    handled = true;
                    break;
                }
            }
        }
        if !handled {
            out.push(format!("{indent}{}", replace_state_refs(trimmed, signals, plains)));
        }
    }
    out.join("\n")
}

fn method_to_function(code: &str, keys: &[String], signals: &[String], plains: &[String]) -> String {
    let transformed = transform_state_lines(code, keys, signals, plains);
    let trimmed = transformed.trim();
    format!("function {trimmed}")
}

fn getter_to_memo_body(code: &str, keys: &[String], signals: &[String], plains: &[String]) -> String {
    let start = code.find('{');
    let end = code.rfind('}');
    let body = match (start, end) {
        (Some(s), Some(e)) if e > s => &code[s + 1..e],
        _ => code,
    };
    transform_state_lines(body.trim(), keys, signals, plains)
}

fn transform_code(code: &str, keys: &[String], signals: &[String], plains: &[String]) -> String {
    let trimmed = code.trim();
    // Simple top-level state setter assignment: state.key = rhs
    for key in keys {
        let prefix = format!("state.{key}");
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            let rest_trim = rest.trim_start();
            if let Some(after_eq) = rest_trim.strip_prefix('=')
                && !after_eq.starts_with('=') && !after_eq.starts_with('>') {
                    let rhs = after_eq.trim();
                    let rhs = replace_state_refs(rhs, signals, plains);
                    return format!("set{}({})", capitalize(key), rhs);
                }
        }
    }
    replace_state_refs(trimmed, signals, plains)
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

fn transform_hook_code(
    code: &str,
    keys: &[String],
    signals: &[String],
    plains: &[String],
) -> String {
    let normalized = normalize_quotes(code);
    let raw_lines: Vec<&str> = normalized.lines().collect();
    let mut out_lines = Vec::new();
    for raw in &raw_lines {
        let raw = *raw;
        let leading: String = raw.chars().take_while(|c| *c == ' ').collect();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (body, has_semi) = match trimmed.strip_suffix(';') {
            Some(b) => (b, true),
            None => (trimmed, false),
        };
        let mut transformed = transform_code(body, keys, signals, plains);
        let ends_block = transformed.ends_with('{') || transformed.ends_with('}');
        let is_last = raw_lines
            .iter()
            .rev()
            .find(|l| !l.trim().is_empty())
            .is_some_and(|l| l.trim() == trimmed);
        if has_semi || (!ends_block && is_last) {
            transformed.push(';');
        }
        out_lines.push(format!("{leading}{transformed}"));
    }
    out_lines.join("\n")
}

fn dep_name(dep: &str) -> String {
    let trimmed = dep.trim();
    let base = trimmed.strip_prefix("state.").unwrap_or(trimmed);
    base.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn has_node_name(node: &Value, name: &str) -> bool {
    if node_name(node) == name {
        return true;
    }
    node_children(node).iter().any(|c| has_node_name(c, name))
}

fn state_keys(component: &Value) -> Vec<String> {
    component
        .get("state")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

struct Ctx<'a> {
    keys: &'a [String],
    signals: &'a [String],
    plains: &'a [String],
    modern: bool,
}

fn attr_value(node: &Value, ctx: &Ctx) -> Vec<(String, String)> {
    let mut normal: Vec<(String, String)> = Vec::new();
    let mut events: Vec<(String, String)> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key == "className" || key.starts_with('$') {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let out_key = if key == "css" && ctx.modern {
                "style"
            } else {
                key.as_str()
            };
            normal.push((out_key.to_string(), format!("\"{s}\"")));
        }
    }
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_text"
                || key == "when"
                || key == "each"
                || key == "is"
                || (key == "css" && !ctx.modern)
            {
                continue;
            }
            if val.get("type").and_then(Value::as_str) == Some("spread") {
                continue;
            }
            let code = val.get("code").and_then(Value::as_str).unwrap_or("");
            if code.is_empty() {
                continue;
            }
            let transformed = transform_code(code, ctx.keys, ctx.signals, ctx.plains);
            if is_event_key(key) {
                let args: Vec<String> = val
                    .get("arguments")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .filter(|v: &Vec<String>| !v.is_empty())
                    .unwrap_or_else(|| vec!["event".to_string()]);
                let use_key = if key == "onChange" && node_name(node) == "input" {
                    "onInput".to_string()
                } else {
                    key.clone()
                };
                let async_kw = if val.get("async").and_then(Value::as_bool).unwrap_or(false) {
                    "async "
                } else {
                    ""
                };
                events.push((
                    use_key,
                    format!("{{{async_kw}({}) => {}}}", args.join(", "), normalize_quotes(&transformed)),
                ));
            } else if key == "innerHTML" {
                events.push(("innerHTML".to_string(), format!("{{{transformed}}}")));
            } else if key == "css" {
                let style_code = normalize_style_quotes(&transformed);
                normal.push(("style".to_string(), format!("{{{style_code}}}")));
            } else {
                normal.push((key.clone(), format!("{{{transformed}}}")));
            }
        }
    }
    normal.extend(events);
    normal
}

fn with_loop_key(node: &Value, key_binding: Option<&Value>) -> Value {
    let Some(key_binding) = key_binding else {
        return node.clone();
    };
    let name = node.get("name").and_then(Value::as_str).unwrap_or("div");
    let is_text = node
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(|p| p.contains_key("_text"))
        || node
            .get("bindings")
            .and_then(Value::as_object)
            .is_some_and(|b| b.contains_key("_text"));
    let has_own_key = node
        .get("bindings")
        .and_then(Value::as_object)
        .is_some_and(|b| b.contains_key("key"))
        || node
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|p| p.contains_key("key"));
    if matches!(name, "Show" | "For") || is_text || has_own_key {
        return node.clone();
    }
    let mut cloned = node.clone();
    if let Some(bindings) = cloned.get_mut("bindings").and_then(Value::as_object_mut) {
        bindings.insert("key".to_string(), key_binding.clone());
    }
    cloned
}

fn render_for(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let each = transform_code(binding_code(node, "each").unwrap_or(""), ctx.keys, ctx.signals, ctx.plains);
    let index_name = node
        .get("scope")
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str)
        .unwrap_or("index");
    let for_name = node
        .get("scope")
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let mut lines = Vec::new();
    lines.push(format!("{prec}<For each={{{each}}}>"));
    lines.push(format!("{prec}  {{({for_name}, _index) => {{"));
    lines.push(format!("{prec}    const {index_name} = _index();"));
    let key_binding = if ctx.modern {
        node.get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("key"))
            .cloned()
    } else {
        None
    };
    let children: Vec<Value> = node_children(node)
        .iter()
        .map(|c| with_loop_key(c, key_binding.as_ref()))
        .collect();
    if children.len() == 1 {
        let child_lines = render_node(&children[0], ctx, indent + 6);
        let stripped: Vec<String> = child_lines.iter().map(|l| l.trim().to_string()).collect();
        if stripped.len() == 1 && stripped[0].len() + indent + 6 + 7 < 80 {
            lines.push(format!("{prec}    return {};", stripped[0]));
        } else {
            lines.push(format!("{prec}    return ("));
            for l in child_lines {
                lines.push(l);
            }
            lines.push(format!("{prec}    );"));
        }
    } else {
        let needs_wrapper = children.len() != 1;
        if needs_wrapper {
            lines.push(format!("{prec}    return ("));
            lines.push(format!("{prec}      <>"));
            for c in &children {
                lines.extend(render_node(c, ctx, indent + 8));
            }
            lines.push(format!("{prec}      </>"));
            lines.push(format!("{prec}    );"));
        }
    }
    lines.push(format!("{prec}  }}}}"));
    lines.push(format!("{prec}</For>"));
    lines
}

fn render_style_tag(css: &str, indent: usize) -> String {
    let escaped = super::css::escape_template_literal(css);
    format!("{}<style>{{`{escaped}`}}</style>", " ".repeat(indent))
}

fn render_node(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name = node_name(node);
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty() {
            return vec![format!("{prec}{text}")];
        }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty() {
            let transformed = normalize_quotes(&transform_code(code, ctx.keys, ctx.signals, ctx.plains));
            return vec![format!("{prec}{{{transformed}}}")];
        }
    if name == "Fragment" {
        let children = node_children(node);
        let key_binding = node
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("key"))
            .cloned();
        let is_text = |child: &Value| {
            properties(child)
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
                .is_some_and(|t| !t.is_empty())
                || binding_code(child, "_text").is_some_and(|c| !c.is_empty())
        };
        if let Some(key_binding) = key_binding
            && children.len() == 1
            && !is_text(&children[0])
        {
            let child = with_loop_key(&children[0], Some(&key_binding));
            return render_node(&child, ctx, indent);
        }
        let mut lines = Vec::new();
        for child in children {
            lines.extend(render_node(child, ctx, indent));
        }
        return lines;
    }
    if name == "For" {
        return render_for(node, ctx, indent);
    }
    if name == "Show" {
        let when = transform_code(binding_code(node, "when").unwrap_or(""), ctx.keys, ctx.signals, ctx.plains);
        let else_value = node.get("meta").and_then(|m| m.get("else"));
        let open = if let Some(alt) = else_value {
            let fallback = if let Some(text) = properties(alt)
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
            {
                format!("<>{}</>", text.trim())
            } else if let Some(code) = binding_code(alt, "_text") {
                format!("{{{}}}", transform_code(code, ctx.keys, ctx.signals, ctx.plains))
            } else {
                let rendered = render_node(alt, ctx, 0);
                let joined = rendered.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
                if joined.starts_with('<') {
                    joined
                } else {
                    format!("<>{joined}</>")
                }
            };
            format!("{prec}<Show fallback={{{fallback}}} when={{{when}}}>")
        } else {
            format!("{prec}<Show when={{{when}}}>")
        };
        let mut lines = vec![open];
        for child in node_children(node) {
            lines.extend(render_node(child, ctx, indent + 2));
        }
        lines.push(format!("{prec}</Show>"));
        return lines;
    }

    let attrs = attr_value(node, ctx);
    let attr_join = if attrs.is_empty() {
        String::new()
    } else {
        format!(" {}", attrs.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "))
    };

    if matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    ) {
        let one = format!("{prec}<{name}{attr_join} />");
        if attrs.len() > 1 && one.len() > 80 {
            let mut lines = vec![format!("{prec}<{name}")];
            for (k, v) in &attrs {
                lines.push(format!("{prec}  {k}={v}"));
            }
            lines.push(format!("{prec}/>"));
            return lines;
        }
        return vec![one];
    }

    let children = node_children(node);
    if children.is_empty() {
        return vec![format!("{prec}<{name}{attr_join}></{name}>")];
    }
    if children.len() > 1
        && children.iter().all(|c| {
            binding_code(c, "_text")
                .is_some_and(|code| !code.is_empty())
                || properties(c)
                    .and_then(|p| p.get("_text"))
                    .and_then(Value::as_str)
                    .is_some_and(|t| !t.is_empty())
        })
    {
        let mut seq: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut prev_expr = false;
        for child in children {
            if let Some(code) = binding_code(child, "_text") {
                if prev_expr && !current.is_empty() {
                    seq.push(current);
                    current = String::new();
                }
                current.push_str(&format!(
                    "{{{}}}",
                    transform_code(code, ctx.keys, ctx.signals, ctx.plains)
                ));
                prev_expr = true;
            } else if let Some(text) = properties(child)
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
            {
                current.push_str(text.trim());
                prev_expr = false;
            }
        }
        if !current.is_empty() {
            seq.push(current);
        }
        let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
        for line in seq {
            lines.push(format!("{}  {}", prec, line));
        }
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }

    let mut child_blocks: Vec<Vec<String>> = Vec::new();
    for child in children {
        child_blocks.push(render_node(child, ctx, indent + 2));
    }
    if children.len() == 1 && child_blocks[0].len() == 1 {
        let child = &children[0];
        let is_text = properties(child)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
            .is_some()
            || binding_code(child, "_text").is_some();
        if is_text {
            let child_text = child_blocks[0][0].trim();
            let one = format!("{prec}<{name}{attr_join}>{child_text}</{name}>");
            if one.len() <= 80 {
                return vec![one];
            }
        }
    }
    let mut lines = vec![format!("{prec}<{name}{attr_join}>")];
    for b in child_blocks {
        lines.extend(b);
    }
    lines.push(format!("{prec}</{name}>"));
    lines
}

/// Emits a Mitosis context module (`*.context.lite.ts`) as a Solid context.
pub fn generate_context(context: &Value) -> Result<String, String> {
    let object = super::render_context_object(context)?;
    Ok(format!(
        "import {{ createContext }} from \"solid-js\";\n\nexport default createContext({object});\n"
    ))
}

pub fn generate(component: &Value, _path: &str, options: super::Options) -> String {
    let mut media_component = component.clone();
    let refs = super::refs_of(component);
    let forward_ref = super::is_forward_ref(component);
    if !refs.is_empty() || forward_ref {
        let mut replacements: Vec<(String, String)> = refs
            .iter()
            .map(|r| (r.name.clone(), format!("{}()", r.name)))
            .collect();
        if forward_ref {
            replacements.push(("ref".to_string(), "ref()".to_string()));
        }
        super::walk_code_strings(&mut media_component, &mut |code| {
            *code = super::rewrite_ref_members(code, &replacements);
        });
        super::rewrite_bindings(&mut media_component, &mut |key, code| {
            if key != "ref" {
                return super::rewrite_ref_members(code, &replacements);
            }
            if let Some(r) = refs.iter().find(|r| r.name == code.trim()) {
                return format!("set{}", capitalize(&r.name));
            }
            if forward_ref && code.trim() == "ref" {
                return "props.ref".to_string();
            }
            code.to_string()
        });
    }
    let mut media_css = super::css::hoist_media_css(&mut media_component);
    media_css = super::css::merge_component_style(media_css, component);
    let component = &media_component;
    let keys = state_keys(component);
    let mut signals: Vec<String> = Vec::new();
    let mut plains: Vec<String> = Vec::new();
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            if kind == "property" || kind == "normal" || kind == "getter" {
                signals.push(key.clone());
            } else {
                plains.push(key.clone());
            }
        }
    }
    let ctx = Ctx { keys: &keys, signals: &signals, plains: &plains, modern: options.modern };
    let name = component.get("name").and_then(Value::as_str).unwrap_or("Component");

    let has_show = component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|ch| ch.iter().any(|c| has_node_name(c, "Show")));
    let has_for = component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|ch| ch.iter().any(|c| has_node_name(c, "For")));

    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");

    let mut imports: Vec<&str> = Vec::new();
    let context_get = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object);
    if context_get.is_some_and(|m| !m.is_empty()) {
        imports.push("useContext");
    }
    if has_show {
        imports.push("Show");
    }
    if has_for {
        imports.push("For");
    }
    if !on_mount.is_empty() {
        imports.push("onMount");
    }
    let has_update_deps = on_update.iter().any(|h| {
        h.get("depsArray")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
    });
    if !on_update.is_empty() {
        if has_update_deps {
            imports.push("on");
        }
        imports.push("createEffect");
    }
    if !keys.is_empty() {
        if !on_update.is_empty() {
            imports.push("createMemo");
            imports.push("createSignal");
        } else {
            imports.push("createSignal");
            imports.push("createMemo");
        }
    }
    if !refs.is_empty() && !imports.contains(&"createSignal") {
        imports.push("createSignal");
    }

    let mut out = String::new();
    if !imports.is_empty() {
        out.push_str(&format!("import {{ {} }} from \"solid-js\";\n\n", imports.join(", ")));
    }
    let user_imports = render_user_imports(component, "solid", options.modern);
    if !user_imports.is_empty() {
        for line in &user_imports {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    let typed = options.types && options.modern;
    if typed
        && let Some(interface) = super::types::props_interface(component)
    {
        out.push_str(&interface);
        out.push('\n');
    }
    let props_parameter = if typed {
        format!("props: {}", super::types::props_parameter_type(component))
    } else {
        "props".to_string()
    };
    out.push_str(&format!("function {name}({props_parameter}) {{\n"));
    if forward_ref {
        out.push_str("  const ref = () => props.ref;\n\n");
    }
    for r in &refs {
        out.push_str(&format!(
            "  const [{name}, set{setter}] = createSignal();\n\n",
            name = r.name,
            setter = capitalize(&r.name)
        ));
    }
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        let mut normal_keys: Vec<String> = Vec::new();
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            if kind == "property" || kind == "normal" {
                normal_keys.push(key.clone());
            }
        }
        let mut entries: Vec<(u8, String, String)> = Vec::new();
        for (key, val) in state {
            let kind = val.get("type").and_then(Value::as_str).unwrap_or("property");
            let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
            let (rank, piece) = match kind {
                "getter" => {
                    let body = getter_to_memo_body(code, &normal_keys, &normal_keys, &plains);
                    (
                        1,
                        format!(
                            "  const {key} = createMemo(() => {{\n{}\n  }});",
                            normalize_quotes(&body)
                        ),
                    )
                }
                "method" | "setter" => {
                    let func = method_to_function(code, &normal_keys, &normal_keys, &plains);
                    (2, format!("  {}", normalize_quotes(&func)))
                }
                "function" => (
                    3,
                    format!("  const {key} = {};", normalize_quotes(code)),
                ),
                _ => {
                    let converted = normalize_quotes(&transform_code(code, &keys, &signals, &plains));
                    (
                        0,
                        format!(
                            "  const [{key}, set{}] = createSignal({converted});",
                            capitalize(key)
                        ),
                    )
                }
            };
            entries.push((rank, key.clone(), piece));
        }
        entries.sort_by_key(|(rank, _, _)| *rank);
        for (_, _, piece) in entries {
            out.push_str(&piece);
            out.push_str("\n\n");
        }
    }
    if let Some(get) = context_get {
        for (var, info) in get {
            let ctx_name = info
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Context");
            let ctx_name = normalize_quotes(ctx_name);
            out.push_str(&format!("  const {var} = useContext({ctx_name});\n"));
        }
        if !get.is_empty() {
            out.push('\n');
        }
    }
    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        out.push_str("  onMount(() => {\n");
        for line in transform_hook_code(code, &keys, &signals, &plains).lines() {
            out.push_str(&format!("    {line}\n"));
        }
        out.push_str("  });\n\n");
    }
    for (idx, hook) in on_update.iter().enumerate() {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let deps: Vec<String> = hook
            .get("depsArray")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let mut memo_names = Vec::new();
        for dep in &deps {
            let name = dep_name(dep);
            let memo = format!("onUpdateFn_{idx}_{name}__");
            let getter = transform_code(dep, &keys, &signals, &plains);
            out.push_str(&format!(
                "  const {memo} = createMemo(() => {getter});\n"
            ));
            memo_names.push(memo);
        }
        out.push_str(&format!("  function onUpdateFn_{idx}() {{\n"));
        for line in transform_hook_code(code, &keys, &signals, &plains).lines() {
            out.push_str(&format!("    {line}\n"));
        }
        out.push_str("  }\n");
        if memo_names.is_empty() {
            out.push_str(&format!("  createEffect(onUpdateFn_{idx});\n\n"));
        } else {
            let memo_refs = memo_names
                .iter()
                .map(|n| format!("{n}()"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "  createEffect(on(() => [{memo_refs}], onUpdateFn_{idx}));\n\n"
            ));
        }
    }

    let children: Vec<&Value> = component
        .get("children")
        .and_then(Value::as_array)
        .map(|v| v.iter().collect())
        .unwrap_or_default();
    if let Some((pname, provider_value)) = context_provider(component) {
        out.push_str("  return (\n");
        out.push_str(&format!("    <{pname}.Provider\n"));
        match provider_value {
            ContextProviderValue::Object(lines) => {
                out.push_str("      value={{\n");
                for line in &lines {
                    out.push_str(&format!("        {line},\n"));
                }
                out.push_str("      }}\n");
            }
            ContextProviderValue::Expr(expr) => {
                out.push_str(&format!("      value={{{expr}}}\n"));
            }
        }
        out.push_str("    >\n");
        if !media_css.is_empty() {
            out.push_str(&render_style_tag(&media_css, 6));
            out.push('\n');
        }
        for child in &children {
            for l in render_node(child, &ctx, 6) {
                out.push_str(&l);
                out.push('\n');
            }
        }
        out.push_str(&format!("    </{pname}.Provider>\n"));
        out.push_str("  );\n");
        out.push_str("}\n\nexport default ");
        out.push_str(name);
        out.push_str(";\n");
        return out;
    }
    if !media_css.is_empty() {
        out.push_str("  return (\n    <>\n");
        out.push_str(&render_style_tag(&media_css, 6));
        out.push('\n');
        for child in &children {
            for l in render_node(child, &ctx, 6) {
                out.push_str(&l);
                out.push('\n');
            }
        }
        out.push_str("    </>\n  );\n");
    } else {
        let mut root_lines: Vec<String> = Vec::new();
        if children.len() == 1 {
            root_lines = render_node(children[0], &ctx, 4);
        } else {
            for child in &children {
                root_lines.extend(render_node(child, &ctx, 4));
            }
        }
        let all_one = root_lines.len() == 1;
        if all_one {
            let line = root_lines[0].trim();
            if line.len() + 11 <= 80 {
                out.push_str(&format!("  return {line};\n"));
            } else {
                out.push_str("  return (\n");
                out.push_str(&root_lines[0]);
                out.push('\n');
                out.push_str("  );\n");
            }
        } else {
            out.push_str("  return (\n");
            if children.len() != 1 {
                out.push_str("    <>\n");
                for l in &root_lines {
                    out.push_str("  ");
                    out.push_str(l.trim_start());
                    out.push('\n');
                }
                out.push_str("    </>\n");
            } else {
                for l in &root_lines {
                    out.push_str(l);
                    out.push('\n');
                }
            }
            out.push_str("  );\n");
        }
    }
    out.push_str("}\n\nexport default ");
    out.push_str(name);
    out.push_str(";\n");
    // On a page whose tsconfig sets Qwik as jsxImportSource (for @qwikdev/astro),
    // this output needs its own counterpart — otherwise the bundler compiles its JSX
    // with Qwik's runtime. Only in standard mode so --compat stays byte-identical.
    if options.modern {
        out = format!("/** @jsxImportSource solid-js */\n{out}");
    }
    out
}


fn render_user_imports(component: &Value, target: &str, modern: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(imports) = component.get("imports").and_then(Value::as_array) else {
        return lines;
    };
    for import in imports {
        if let Some(line) = super::render_extra_import(import, target, modern) {
            lines.push(line);
            continue;
        }
        let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
        let path = super::rewrite_import_path(raw_path, target, modern);
        let Some(map) = import.get("imports").and_then(Value::as_object) else {
            continue;
        };
        let mut defaults = Vec::new();
        let mut named = Vec::new();
        let mut namespace = None;
        for (local, imported) in map {
            match imported.as_str() {
                Some("default") => defaults.push(local.clone()),
                Some("*") => namespace = Some(local.clone()),
                Some(imported) => {
                    if local == imported {
                        named.push(local.clone());
                    } else {
                        named.push(format!("{imported} as {local}"));
                    }
                }
                None => {}
            }
        }
        if let Some(ns) = namespace {
            lines.push(format!("import * as {ns} from \"{path}\";"));
        } else if !defaults.is_empty() {
            let default = defaults[0].clone();
            if named.is_empty() {
                lines.push(format!("import {default} from \"{path}\";"));
            } else {
                lines.push(format!(
                    "import {default}, {{ {} }} from \"{path}\";",
                    named.join(", ")
                ));
            }
        } else if !named.is_empty() {
            lines.push(format!("import {{ {} }} from \"{path}\";", named.join(", ")));
        }
    }
    lines
}

enum ContextProviderValue {
    Object(Vec<String>),
    Expr(String),
}

fn context_provider(component: &Value) -> Option<(String, ContextProviderValue)> {
    let set = component
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)?;
    let entry = set.values().next()?;
    let name = entry.get("name").and_then(Value::as_str)?.to_string();
    let value = entry.get("value")?;
    let obj = value.as_object()?;
    if let Some(code) = obj.get("code").and_then(Value::as_str) {
        return Some((name, ContextProviderValue::Expr(normalize_quotes(code))));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some((name, ContextProviderValue::Expr(normalize_quotes(r))));
    }
    let mut lines = Vec::new();
    for (key, val) in obj {
        let rendered = render_context_scalar(val)?;
        lines.push(format!("{key}: {rendered}"));
    }
    Some((name, ContextProviderValue::Object(lines)))
}

fn render_context_scalar(value: &Value) -> Option<String> {
    let obj = value.as_object()?;
    if let Some(code) = obj.get("code").and_then(Value::as_str) {
        return Some(normalize_quotes(code));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some(normalize_quotes(r));
    }
    let mut parts = Vec::new();
    for (key, val) in obj {
        parts.push(format!("{key}: {}", render_context_scalar(val)?));
    }
    if parts.is_empty() {
        Some("{}".to_string())
    } else {
        Some(format!("{{ {}, }}", parts.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(s: &str) -> String {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn on_update_without_or_empty_deps_emits_plain_create_effect() {
        let ir = crate::build(include_str!(
            "../../../../testdata/challenges/hook-onupdate-all.lite.tsx"
        ))
        .expect("valid component");
        let out = generate(
            &ir,
            "testdata/challenges/hook-onupdate-all.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            out.contains("console.log(\"every update\", count());\n  }\n  createEffect(onUpdateFn_0);"),
            "absent deps must emit a plain createEffect:\n{out}"
        );
        assert!(
            out.contains("console.log(\"empty deps\", count());\n  }\n  createEffect(onUpdateFn_1);"),
            "empty deps must emit a plain createEffect:\n{out}"
        );
        assert!(
            out.contains("createEffect(on(() => [onUpdateFn_2_count__()], onUpdateFn_2));"),
            "non-empty deps must keep the on() form:\n{out}"
        );
    }

    #[test]
    fn goldens() {
        for name in ["button", "counter", "form", "list", "repro", "slots"] {
            let ir_path = format!("{}/../../testdata/golden/{}.ir.json", env!("CARGO_MANIFEST_DIR"), name);
            let golden_path = format!("{}/../../testdata/golden/{}.solid.txt", env!("CARGO_MANIFEST_DIR"), name);
            let ir: Value = serde_json::from_str(&std::fs::read_to_string(&ir_path).unwrap()).unwrap();
            let golden = std::fs::read_to_string(&golden_path).unwrap();
            let path = format!("testdata/components/{}.lite.tsx", name);
            let got = generate(&ir, &path, crate::codegen::Options::COMPAT);
            assert_eq!(normalize(&got), normalize(&golden), "solid golden mismatch: {name}\n--- got ---\n{got}\n--- want ---\n{golden}");
        }
    }

    #[test]
    fn inline_state_assignment_emits_setter_call() {
        let component = crate::build(
            r#"import { useStore } from '@builder.io/mitosis';
export default function InlineAssign(props) {
    const state = useStore({ label: '' });
    return <input value={state.label} onChange={(event) => (state.label = event.target.value)} />;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "inline.lite.tsx", crate::codegen::Options::MODERN);
        assert!(out.contains("setLabel(event.target.value)"), "{out}");
        assert!(!out.contains("label() ="), "{out}");
    }

    const FRAGMENT_KEYED_FIXTURE: &str =
        include_str!("../../../../testdata/challenges/fragment-keyed.lite.tsx");

    #[test]
    fn keyed_fragment_keeps_key_on_rendered_child() {
        let ir = crate::build(FRAGMENT_KEYED_FIXTURE).expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options);
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(
                out.contains("<span key={`key-${option}`}>{option}</span>"),
                "{out}"
            );
        }
    }
}
