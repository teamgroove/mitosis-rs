//! IR → Qwik.
use serde_json::{Map, Value};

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

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn state_entries(component: &Value) -> Vec<(String, String, String)> {
    let mut entries = Vec::new();
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = val
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("property")
                .to_string();
            let code = val.get("code").and_then(Value::as_str).unwrap_or("0");
            entries.push((key.clone(), kind, code.to_string()));
        }
    }
    entries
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

fn has_slot(component: &Value) -> bool {
    fn walk(node: &Value) -> bool {
        if node_name(node) == "Slot" {
            return true;
        }
        if binding_code(node, "_text") == Some("props.children") {
            return true;
        }
        node_children(node).iter().any(walk)
    }
    component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|ch| ch.iter().any(walk))
}

fn has_event(component: &Value) -> bool {
    fn walk(node: &Value) -> bool {
        if bindings(node).is_some_and(|b| b.keys().any(|k| is_event_key(k))) {
            return true;
        }
        node_children(node).iter().any(walk)
    }
    component
        .get("children")
        .and_then(Value::as_array)
        .is_some_and(|ch| ch.iter().any(walk))
}

struct Ctx {
    getters: Vec<String>,
    methods: Vec<String>,
    refs: Vec<String>,
}

fn ref_stubs(component: &Value) -> Vec<(String, String)> {
    let mut refs: Vec<(String, String)> = super::refs_of(component)
        .into_iter()
        .map(|entry| (entry.name, normalize_quotes(&entry.argument)))
        .collect();
    if super::is_forward_ref(component) && !refs.iter().any(|(name, _)| name == "ref") {
        refs.push(("ref".to_string(), "null".to_string()));
    }
    refs
}

fn transform_expr(code: &str, ctx: &Ctx) -> String {
    let mut out = normalize_quotes(code);
    for getter in &ctx.getters {
        out = out.replace(
            &format!("state.{getter}"),
            &format!("{getter}.value"),
        );
    }
    for method in &ctx.methods {
        let prefix = format!("state.{method}(");
        if out.contains(&prefix) {
            let mut params = vec!["props".to_string(), "state".to_string()];
            params.extend(ctx.getters.iter().cloned());
            params.extend(ctx.refs.iter().cloned());
            let no_args = format!("state.{method}()");
            out = out.replace(&no_args, &format!("{method}({})", params.join(", ")));
            let args_prefix = format!("{}, ", params.join(", "));
            out = out.replace(&prefix, &format!("{method}({args_prefix}"));
        }
    }
    out
}

fn attr_value(node: &Value, ctx: &Ctx) -> Vec<(String, String)> {
    let mut normal: Vec<(String, String)> = Vec::new();
    let mut events: Vec<(String, String)> = Vec::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" || key == "$" {
                continue;
            }
            let s = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let out_key = if key == "className" { "class" } else { key.as_str() };
            normal.push((out_key.to_string(), format!("\"{s}\"")));
        }
    }
    if let Some(b) = bindings(node) {
        for (key, val) in b {
            if key == "_text"
                || key == "when"
                || key == "each"
                || key == "is"
                || key == "css"
                || key == "ref"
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
            let transformed = transform_expr(code, ctx);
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
                let body = if looks_like_assignment(&transformed) {
                    format!("({transformed})")
                } else {
                    transformed
                };
                events.push((
                    format!("{key}$"),
                    format!("{{$(({}) => {})}}", args.join(", "), body),
                ));
            } else if key == "innerHTML" {
                events.push(("innerHTML".to_string(), format!("{{{transformed}}}")));
            } else {
                normal.push((key.clone(), format!("{{{transformed}}}")));
            }
        }
    }
    normal.extend(events);
    normal
}

fn looks_like_assignment(code: &str) -> bool {
    let trimmed = code.trim();
    if trimmed.contains(';') {
        return false;
    }
    let mut depth = 0i32;
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'=' if depth == 0 => {
                let prev = if i > 0 { bytes[i - 1] } else { 0 };
                let next = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
                if prev != b'!' && prev != b'<' && prev != b'>' && prev != b'='
                    && next != b'=' && next != b'>'
                {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::new();
    let mut in_ws = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(c);
            in_ws = false;
        }
    }
    out
}

fn is_text_like(node: &Value) -> bool {
    if properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        .is_some_and(|t| !t.is_empty())
    {
        return true;
    }
    binding_code(node, "_text").is_some_and(|c| !c.is_empty() && c != "props.children")
}

fn render_branch(node: &Value, ctx: &Ctx, indent: usize) -> String {
    let prec = " ".repeat(indent);
    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        return format!("<>{}</>", collapse_ws(text).trim());
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if code == "props.children" {
            return "<Slot></Slot>".to_string();
        }
        return format!("{{{}}}", transform_expr(code, ctx));
    }
    let mut lines = render_node(node, ctx, indent);
    if matches!(node_name(node), "Show" | "For") {
        if let Some(first) = lines.first_mut() {
            let trimmed = first.trim_start();
            if let Some(rest) = trimmed.strip_prefix('{') {
                *first = rest.to_string();
            }
        }
        if let Some(last) = lines.last_mut()
            && let Some(stripped) = last.strip_suffix('}')
        {
            *last = stripped.to_string();
        }
    }
    if lines.len() == 1 {
        lines[0].trim().to_string()
    } else {
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            if i == 0 {
                out.push_str(line.trim_start());
            } else {
                out.push('\n');
                out.push_str(line);
            }
        }
        let _ = prec;
        out
    }
}

fn render_show(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let when = transform_expr(binding_code(node, "when").unwrap_or(""), ctx);
    let children = node_children(node);
    let true_branch = if children.len() == 1 {
        render_branch(&children[0], ctx, indent + 2)
    } else if children.is_empty() {
        "null".to_string()
    } else {
        let mut inner = String::from("<>");
        for child in children {
            inner.push_str(&render_branch(child, ctx, indent + 2));
        }
        inner.push_str("</>");
        inner
    };
    let false_branch = if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
        render_branch(alt, ctx, indent + 2)
    } else {
        "null".to_string()
    };
    let expr = format!("{{{when} ? {true_branch} : {false_branch}}}");
    expr.lines()
        .map(|l| {
            if l.starts_with(&prec) {
                l.to_string()
            } else {
                format!("{prec}{l}")
            }
        })
        .collect()
}

fn render_children_inline(children: &[Value], ctx: &Ctx) -> String {
    let mut out = String::new();
    let mut prev_expr = false;
    for child in children {
        if let Some(code) = binding_code(child, "_text") {
            if prev_expr {
                out.push(' ');
            }
            out.push_str(&format!("{{{}}}", transform_expr(code, ctx)));
            prev_expr = true;
        } else if let Some(text) = properties(child)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
        {
            let collapsed = collapse_ws(text);
            let piece = if out.is_empty() {
                collapsed.trim_start()
            } else {
                collapsed.as_str()
            };
            out.push_str(piece);
            prev_expr = false;
        }
    }
    if out.contains(' ') && children.len() == 1 {
        out = out.trim().to_string();
    }
    out
}

fn format_attrs(attrs: &[(String, String)]) -> String {
    if attrs.is_empty() {
        return String::new();
    }
    let joined = attrs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(" ");
    format!(" {joined}")
}

fn render_open_tag(
    name: &str,
    attrs: &[(String, String)],
    indent: usize,
    self_closing: bool,
) -> Vec<String> {
    let prec = " ".repeat(indent);
    let inline_attrs = format_attrs(attrs);
    if self_closing {
        return vec![format!("{prec}<{name}{inline_attrs} />")];
    }
    let inline = format!("{prec}<{name}{inline_attrs}>");
    if attrs.is_empty() || inline.len() <= 80 {
        return vec![inline];
    }
    let mut lines = vec![format!("{prec}<{name}")];
    for (k, v) in attrs {
        let attr_line = format!("{}  {k}={v}", prec);
        if attr_line.len() <= 80 {
            lines.push(attr_line);
        } else if let Some(inner) = v
            .strip_prefix("{$(")
            .and_then(|s| s.strip_suffix(")}"))
            && let Some(pos) = inner.find(" => ")
        {
            let head = &inner[..pos];
            let body = &inner[pos + 4..];
            lines.push(format!("{}  {k}={{$({head} =>", prec));
            lines.push(format!("{}    {body}", prec));
            lines.push(format!("{}  )}}", prec));
        } else {
            lines.push(attr_line);
        }
    }
    lines.push(format!("{prec}>"));
    lines
}

fn render_for(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let each = transform_expr(binding_code(node, "each").unwrap_or(""), ctx);
    let index_name = node
        .get("scope")
        .and_then(|s| s.get("indexName"))
        .and_then(Value::as_str);
    let for_name = node
        .get("scope")
        .and_then(|s| s.get("forName"))
        .and_then(Value::as_str)
        .unwrap_or("item");
    let args = match index_name {
        Some(index) => format!("{for_name}, {index}"),
        None => for_name.to_string(),
    };
    let mut lines = Vec::new();
    let compact_first = format!("{prec}{{({each} || []).map(({args}) => {{");
    if compact_first.len() <= 80 {
        lines.push(compact_first);
    } else {
        lines.push(format!("{prec}{{("));
        lines.push(format!("{prec}  {each} || []"));
        lines.push(format!("{prec}).map(({args}) => {{"));
    }

    let children = node_children(node);
    if children.len() == 1 {
        let child_lines = render_node(&children[0], ctx, indent + 4);
        if child_lines.len() == 1 {
            let inline_return = format!("{prec}  return {};", child_lines[0].trim());
            if inline_return.len() <= 80 {
                lines.push(inline_return);
            } else {
                lines.push(format!("{prec}  return ("));
                lines.extend(child_lines);
                lines.push(format!("{prec}  );"));
            }
        } else {
            lines.push(format!("{prec}  return ("));
            lines.extend(child_lines);
            lines.push(format!("{prec}  );"));
        }
    } else if !children.is_empty() {
        lines.push(format!("{prec}  return ("));
        lines.push(format!("{prec}    <>"));
        for child in children {
            lines.extend(render_node(child, ctx, indent + 6));
        }
        lines.push(format!("{prec}    </>"));
        lines.push(format!("{prec}  );"));
    }
    lines.push(format!("{prec}{}", "})}"));
    lines
}

fn render_node(node: &Value, ctx: &Ctx, indent: usize) -> Vec<String> {
    let prec = " ".repeat(indent);
    let name = node_name(node);

    if let Some(text) = properties(node)
        .and_then(|p| p.get("_text"))
        .and_then(Value::as_str)
        && !text.is_empty()
    {
        return vec![format!("{prec}{}", collapse_ws(text).trim())];
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        if code == "props.children" {
            return vec![format!("{prec}<Slot></Slot>")];
        }
        return vec![format!("{prec}{{{}}}", transform_expr(code, ctx))];
    }

    if name == "Fragment" {
        let children = node_children(node);
        let key_binding = node
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("key"))
            .cloned();
        if let Some(key_binding) = key_binding
            && children.len() == 1
            && !is_text_like(&children[0])
        {
            let mut child = children[0].clone();
            let has_own_key = child
                .get("bindings")
                .and_then(Value::as_object)
                .is_some_and(|b| b.contains_key("key"))
                || child
                    .get("properties")
                    .and_then(Value::as_object)
                    .is_some_and(|p| p.contains_key("key"));
            if !has_own_key
                && let Some(obj) = child.as_object_mut()
            {
                let bindings = obj
                    .entry("bindings".to_string())
                    .or_insert_with(|| Value::Object(serde_json::Map::new()));
                if let Some(bindings) = bindings.as_object_mut() {
                    bindings.insert("key".to_string(), key_binding);
                }
            }
            return render_node(&child, ctx, indent);
        }
        let mut lines = Vec::new();
        for child in children {
            lines.extend(render_node(child, ctx, indent));
        }
        return lines;
    }

    if name == "Slot" {
        let attrs = attr_value(node, ctx);
        let attr_join = format_attrs(&attrs);
        let children = node_children(node);
        if children.is_empty() {
            return vec![format!("{prec}<Slot{attr_join}></Slot>")];
        }
        let mut lines = vec![format!("{prec}<Slot{attr_join}>")];
        for child in children {
            lines.extend(render_node(child, ctx, indent + 2));
        }
        lines.push(format!("{prec}</Slot>"));
        return lines;
    }

    if name == "Show" {
        return render_show(node, ctx, indent);
    }
    if name == "For" {
        return render_for(node, ctx, indent);
    }

    let attrs = attr_value(node, ctx);
    let children = node_children(node);
    let void = matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    );

    if void {
        return render_open_tag(name, &attrs, indent, true);
    }

    if children.is_empty() {
        let open = render_open_tag(name, &attrs, indent, false);
        if open.len() == 1 {
            return vec![format!("{}{}</{name}>", open[0], "")];
        }
        let mut lines = open;
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }

    if children.len() == 1 && matches!(node_name(&children[0]), "Show" | "For") {
        let child_lines = render_node(&children[0], ctx, indent);
        let open_inline = format!("{prec}<{name}{}>", format_attrs(&attrs));
        if child_lines.len() == 1 {
            let one_line = format!("{open_inline}{}</{name}>", child_lines[0].trim());
            if one_line.len() <= 80 {
                return vec![one_line];
            }
        }
        let open = render_open_tag(name, &attrs, indent, false);
        let mut lines = open;
        lines.extend(child_lines);
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }

    if children.iter().all(is_text_like) {
        let content = render_children_inline(children, ctx);
        let open_inline = format!(
            "{prec}<{name}{}>",
            format_attrs(&attrs)
        );
        let one_line = format!("{open_inline}{content}</{name}>");
        if children.len() == 1 && one_line.len() <= 80 && !content.is_empty() {
            return vec![one_line];
        }
        let open = render_open_tag(name, &attrs, indent, false);
        let mut lines = open;
        lines.push(format!("{}  {content}", prec));
        lines.push(format!("{prec}</{name}>"));
        return lines;
    }

    let open = render_open_tag(name, &attrs, indent, false);
    let mut lines = open;
    for child in children {
        lines.extend(render_node(child, ctx, indent + 2));
    }
    lines.push(format!("{prec}</{name}>"));
    lines
}

fn reindent_code(code: &str, base: usize) -> Vec<String> {
    let normalized = normalize_quotes(code);
    let raw: Vec<&str> = normalized.lines().filter(|l| !l.trim().is_empty()).collect();
    let min_indent = raw
        .iter()
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut out: Vec<String> = Vec::new();
    for line in &raw {
        let trimmed = &line[min_indent.min(line.len() - line.trim_start().len())..];
        out.push(format!("{}{}", " ".repeat(base), trimmed));
    }
    if let Some(last) = out.last_mut() {
        let t = last.trim_end();
        if !t.ends_with(';') && !t.ends_with('{') && !t.ends_with('}') {
            last.push(';');
        }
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

fn format_import(symbols: &[String]) -> Vec<String> {
    let single = format!(
        "import {{ {} }} from \"@builder.io/qwik\";",
        symbols.join(", ")
    );
    if single.len() <= 80 {
        return vec![single];
    }
    let mut lines = vec!["import {".to_string()];
    for s in symbols {
        lines.push(format!("  {s},"));
    }
    lines.push("} from \"@builder.io/qwik\";".to_string());
    lines
}

fn collect_css(
    component: &mut Value,
    component_name: &str,
) -> Vec<(String, super::css::CssObject)> {
    fn walk(
        node: &mut Value,
        component_name: &str,
        out: &mut Vec<(String, super::css::CssObject)>,
    ) {
        if let Some(code) = binding_code(node, "css").filter(|c| !c.is_empty()).map(str::to_string) {
            let class = format!("{}-{}", node_name(node), component_name);
            let (parsed, dynamic) = super::css::parse_css_for_target(&code, &class);
            if let Some(obj) = node.as_object_mut() {
                if !parsed.is_empty() {
                    super::css::merge_generated_class(obj, &class);
                    out.push((class, parsed));
                }
                if !dynamic.is_empty() {
                    super::css::merge_dynamic_style(obj, &dynamic);
                }
                if let Some(b) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                    b.remove("css");
                }
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            for child in children {
                walk(child, component_name, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(children) = component.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            walk(child, component_name, &mut out);
        }
    }
    out
}

fn render_css(
    rules: &[(String, super::css::CssObject)],
    component_style: Option<&str>,
) -> String {
    let mut out = String::from("export const STYLES = `\n");
    for (class, style) in rules {
        for line in super::css::css_rule_lines(
            &format!(".{class}"),
            style,
            &|prop| css_property_name(prop),
        ) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    if let Some(extra) = component_style {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&super::css::escape_template_literal(extra));
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out.push_str("`;\n");
    out
}

/// `borderRadius` -> `border-radius`, `WebkitTransform` -> `-webkit-transform`.
fn css_property_name(prop: &str) -> String {
    let mut out = String::new();
    for (i, ch) in prop.char_indices() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            if i == 0 && prop.len() > 1 && prop.chars().nth(1).is_some_and(char::is_uppercase) {
                // Vendor prefix: Webkit… -> -webkit…
                out.push('-');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn context_gets(component: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(get) = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object)
    {
        for (var, info) in get {
            let name = info
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Context");
            out.push((var.clone(), normalize_quotes(name)));
        }
    }
    out
}

/// A provided context value: either the parsed fields of an object literal or a
/// single expression (a `<X.Provider value={expr}>` binding, or a `setContext`
/// value that is not an object literal).
enum ContextSet {
    Fields(Vec<(String, String)>),
    Expr(String),
}

fn context_set(component: &Value) -> Option<(String, ContextSet)> {
    let set = component
        .get("context")
        .and_then(|c| c.get("set"))
        .and_then(Value::as_object)?;
    let entry = set.values().next()?;
    let name = entry.get("name").and_then(Value::as_str)?.to_string();
    let value = entry.get("value").and_then(Value::as_object)?;
    if let Some(code) = value.get("code").and_then(Value::as_str) {
        return Some((name, ContextSet::Expr(normalize_quotes(code))));
    }
    if let Some(r) = value.get("ref").and_then(Value::as_str) {
        return Some((name, ContextSet::Expr(normalize_quotes(r))));
    }
    let mut fields = Vec::new();
    for (key, val) in value {
        let code = val.get("code").and_then(Value::as_str).unwrap_or("undefined");
        fields.push((key.clone(), normalize_quotes(code)));
    }
    Some((name, ContextSet::Fields(fields)))
}

fn method_parts(code: &str) -> (String, String, String) {
    let start = code.find('{').unwrap_or(code.len());
    let header = code[..start].trim();
    let open = header.find('(').unwrap_or(header.len());
    let name = header[..open].trim().to_string();
    let params = header[open..]
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim()
        .to_string();
    let end = code.rfind('}').unwrap_or(code.len());
    let body = if end > start { &code[start + 1..end] } else { "" };
    (name, params, body.to_string())
}

fn format_method(code: &str, ctx: &Ctx) -> Vec<String> {
    let (name, params, body) = method_parts(code);
    let mut all_params = vec!["props".to_string(), "state".to_string()];
    all_params.extend(ctx.getters.iter().cloned());
    all_params.extend(ctx.refs.iter().cloned());
    if !params.is_empty() {
        all_params.push(params);
    }
    let body = normalize_quotes(&body).replace("this.", "state.");
    let body = transform_expr(&body, ctx);
    let mut lines = vec![format!(
        "export const {name} = function {name}({}) {{",
        all_params.join(", ")
    )];
    lines.extend(reindent_code(&body, 2));
    lines.push("};".to_string());
    lines
}

pub fn generate(
    component: &Value,
    _path: &str,
    options: super::Options,
) -> Result<String, String> {
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Component");
    let mut comp = component.clone();
    let css_rules = collect_css(&mut comp, name);
    let component_style = super::css::component_style(component);
    let has_css = !css_rules.is_empty() || component_style.is_some();
    let component = &comp;
    let state = state_entries(component);
    let getters: Vec<String> = state
        .iter()
        .filter(|(_, kind, _)| kind == "getter")
        .map(|(key, _, _)| key.clone())
        .collect();
    let methods: Vec<String> = state
        .iter()
        .filter(|(_, kind, _)| kind == "method" || kind == "setter")
        .map(|(key, _, _)| key.clone())
        .collect();
    let ref_stubs = ref_stubs(component);
    let ref_names: Vec<String> = ref_stubs.iter().map(|(name, _)| name.clone()).collect();
    let ctx = Ctx {
        getters: getters.clone(),
        methods: methods.clone(),
        refs: ref_names,
    };
    let has_state = state
        .iter()
        .any(|(_, kind, _)| kind == "property" || kind == "normal");
    let has_getter = !getters.is_empty();
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let has_slot = has_slot(component);
    let has_event = has_event(component);
    let ctx_gets = context_gets(component);
    let ctx_set = context_set(component);

    let mut symbols: Vec<&str> = vec!["Fragment", "component$", "h"];
    if has_event {
        symbols.push("$");
    }
    if has_slot {
        symbols.push("Slot");
    }
    if has_state || has_getter || ctx_set.is_some() {
        symbols.push("useStore");
    }
    if has_getter {
        symbols.push("useComputed$");
    }
    if !ctx_gets.is_empty() {
        symbols.push("useContext");
    }
    if ctx_set.is_some() {
        symbols.push("useContextProvider");
    }
    if has_css {
        symbols.push("useStylesScoped$");
    }
    if !on_mount.is_empty() {
        if on_mount
            .iter()
            .any(|h| h.get("onSSR").and_then(Value::as_bool) == Some(true))
        {
            symbols.push("useTask$");
        } else {
            symbols.push("useVisibleTask$");
        }
    }
    if !on_update.is_empty() {
        symbols.push("useTask$");
    }
    symbols.sort_unstable();
    symbols.dedup();

    let mut out = String::new();
    let user_imports = render_user_imports(component, "qwik", options.modern);
    if !user_imports.is_empty() {
        for line in &user_imports {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    for line in format_import(&symbols.into_iter().map(str::to_string).collect::<Vec<_>>()) {
        out.push_str(&line);
        out.push('\n');
    }
    out.push('\n');
    for (_, kind, code) in &state {
        if kind == "method" || kind == "setter" {
            for line in format_method(code, &ctx) {
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    out.push_str(&format!(
        "export const {name} = component$((props) => {{\n"
    ));
    for (ref_name, argument) in &ref_stubs {
        out.push_str(&format!(
            "  const {ref_name} = {{ current: {argument} }};\n"
        ));
    }
    if !ref_stubs.is_empty() {
        out.push('\n');
    }

    if has_css {
        out.push_str("  useStylesScoped$(STYLES);\n\n");
    }
    for (key, kind, code) in &state {
        if kind == "getter" {
            let start = code.find('{').map(|i| i + 1).unwrap_or(0);
            let end = code.rfind('}').unwrap_or(code.len());
            let body = if end > start { &code[start..end] } else { code };
            let body = transform_expr(body, &ctx);
            out.push_str(&format!("  const {key} = useComputed$(() => {{\n"));
            for line in reindent_code(&body, 4) {
                out.push_str(&line);
                out.push('\n');
            }
            out.push_str("  });\n");
        }
    }
    if has_state {
        let props: Vec<String> = state
            .iter()
            .filter(|(_, kind, _)| kind == "property" || kind == "normal")
            .map(|(key, _, code)| format!("{key}: {}", normalize_quotes(code)))
            .collect();
        out.push_str(&format!(
            "  const state = useStore({{ {} }});\n",
            props.join(", ")
        ));
    }
    for (var, ctx_name) in &ctx_gets {
        out.push_str(&format!("  const {var} = useContext({ctx_name});\n"));
    }
    if let Some((ctx_name, ctx_value)) = &ctx_set {
        let store = match ctx_value {
            ContextSet::Fields(fields) => format!(
                "useStore({{ {} }})",
                fields
                    .iter()
                    .map(|(k, v)| format!("{k}: {v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            ContextSet::Expr(expr) => format!("useStore({expr})"),
        };
        let single = format!("  useContextProvider({ctx_name}, {store});");
        if single.len() <= 80 {
            out.push_str(&single);
            out.push('\n');
        } else {
            out.push_str("  useContextProvider(\n");
            out.push_str(&format!("    {ctx_name},\n"));
            out.push_str(&format!("    {store}\n"));
            out.push_str("  );\n");
        }
    }
    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let on_ssr = hook.get("onSSR").and_then(Value::as_bool).unwrap_or(false);
        let hook_name = if on_ssr { "useTask$" } else { "useVisibleTask$" };
        out.push_str(&format!("  {hook_name}(() => {{\n"));
        for line in reindent_code(code, 4) {
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str("  });\n");
    }
    for hook in &on_update {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        out.push_str("  useTask$(({ track }) => {\n");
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
        for dep in deps {
            out.push_str(&format!(
                "    track(() => {});\n",
                transform_expr(&dep, &ctx)
            ));
        }
        for line in reindent_code(code, 4) {
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str("  });\n");
    }
    if !state.is_empty()
        || !on_mount.is_empty()
        || !on_update.is_empty()
        || !ctx_gets.is_empty()
        || ctx_set.is_some()
        || has_css
    {
        out.push('\n');
    }

    let children: Vec<&Value> = component
        .get("children")
        .and_then(Value::as_array)
        .map(|v| v.iter().collect())
        .unwrap_or_default();

    let needs_fragment = children.len() != 1
        || children
            .first()
            .is_some_and(|c| matches!(node_name(c), "Show" | "For"));
    let mut body_lines: Vec<String> = Vec::new();
    if needs_fragment {
        body_lines.push("    <>".to_string());
        for child in &children {
            body_lines.extend(render_node(child, &ctx, 6));
        }
        body_lines.push("    </>".to_string());
    } else if let Some(child) = children.first() {
        body_lines = render_node(child, &ctx, 4);
    }

    if body_lines.len() == 1 && !needs_fragment {
        let line = body_lines[0].trim();
        let one = format!("  return {line};");
        if one.len() <= 80 {
            out.push_str(&one);
            out.push('\n');
        } else {
            out.push_str("  return (\n");
            out.push_str(&body_lines[0]);
            out.push('\n');
            out.push_str("  );\n");
        }
    } else {
        out.push_str("  return (\n");
        for line in &body_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("  );\n");
    }
    out.push_str("});\n\n");
    out.push_str(&format!("export default {name};\n"));
    if has_css {
        out.push('\n');
        out.push_str(&render_css(&css_rules, component_style.as_deref()));
    }
    // Finding (2026-12-23): a JSX pragma does not help here. @qwikdev/astro sets the
    // JSX runtime itself (automatic) and rejects a pragma; without a pragma, a page with
    // React/Solid uses their runtime. Both together only work if the tsconfig sets Qwik as
    // jsxImportSource — then the other targets need the counterpart. Open, see docs/COMPAT.md.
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
    return <input ref={inputRef} onBlur={() => state.focus()} value={props.value} />;
}"#;

    const FORWARD_REF: &str = r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef(function ForwardInput(props, ref) {
    return <input ref={ref} value={props.value} />;
});"#;

    #[test]
    fn use_ref_and_forward_ref_emit_safe_no_op() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("const inputRef = { current: null };"), "{out}");
        assert!(out.contains("function focus(props, state, inputRef)"), "{out}");
        assert!(!out.contains("ref={inputRef}"), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("const ref = { current: null };"), "{out}");
        assert!(!out.contains("ref={ref}"), "{out}");
    }

    #[test]
    fn use_style_escapes_template_literal_specials() {
        let component = crate::build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function EscapedBox() {
    useStyle('button { content: "`${x}`"; }');
    return <button type="button">Button</button>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "escaped.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("content: \"\\`\\${x}\\`\";"), "{out}");
    }

    #[test]
    fn use_style_escapes_backslash_alongside_template_specials() {
        let component = crate::build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function EscapedBox() {
    useStyle('button { content: "`${x}`\\2192"; }');
    return <button type="button">Button</button>;
}"#,
        )
        .expect("valid component");
        let out = generate(&component, "escaped.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("content: \"\\`\\${x}\\`\\\\2192\";"), "{out}");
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
            assert!(
                out.contains("<span key={`key-${option}`}>{option}</span>"),
                "{out}"
            );
        }
    }
}
