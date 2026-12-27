//! IR → Template (string template). Compatibility reproduces the original generator.
use serde_json::{Map, Value};

pub fn generate(
    component: &Value,
    _path: &str,
    _options: super::Options,
) -> Result<String, String> {
    Ok(generate_impl(component))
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

fn properties(node: &Value) -> Option<&Map<String, Value>> {
    node.get("properties").and_then(Value::as_object)
}

fn bindings(node: &Value) -> Option<&Map<String, Value>> {
    node.get("bindings").and_then(Value::as_object)
}

fn binding_code<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    bindings(node)?.get(key)?.get("code")?.as_str()
}

fn prop_string(node: &Value, key: &str) -> Option<String> {
    let value = properties(node)?.get(key)?;
    match value {
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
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
        } else if c == '"' || c == '`' {
            let quote = c;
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
                if ch == quote {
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

fn state_kind(val: &Value) -> &str {
    val.get("type").and_then(Value::as_str).unwrap_or("property")
}

fn render_state(component: &Value) -> String {
    let Some(state) = component.get("state").and_then(Value::as_object) else {
        return "{}".to_string();
    };
    let mut entries: Vec<(u8, String, String)> = Vec::new();
    for (key, val) in state {
        let code = val
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("undefined")
            .trim();
        let kind = state_kind(val);
        let converted = convert_quotes(code);
        let (rank, piece) = match kind {
            "getter" => (1, converted),
            "method" | "setter" => (2, converted),
            "function" => (3, format!("{key}: {converted}")),
            _ => (0, format!("{key}: {converted}")),
        };
        entries.push((rank, key.clone(), piece));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let multiline = entries.iter().any(|(r, _, _)| *r > 0);
    if entries.is_empty() {
        return "{}".to_string();
    }
    if !multiline {
        let joined = entries
            .into_iter()
            .map(|(_, _, p)| p)
            .collect::<Vec<_>>()
            .join(", ");
        format!("{{ {joined} }}")
    } else {
        let mut out = String::from("{\n");
        for (_, _, piece) in entries {
            for (idx, line) in piece.lines().enumerate() {
                if idx == 0 {
                    out.push_str("    ");
                    out.push_str(line);
                } else {
                    out.push('\n');
                    out.push_str("    ");
                    out.push_str(line);
                }
            }
            out.push_str(",\n");
        }
        out.push_str("  }");
        out
    }
}

fn is_event_key(key: &str) -> bool {
    key.starts_with("on") && key.chars().nth(2).is_some_and(|c| c.is_ascii_uppercase())
}

fn is_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link"
            | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn simple_path(code: &str) -> bool {
    let code = code.trim();
    if code.is_empty() {
        return false;
    }
    let mut expect_ident = true;
    for c in code.chars() {
        if expect_ident {
            if c.is_ascii_alphabetic() || c == '_' || c == '$' {
                expect_ident = false;
            } else {
                return false;
            }
        } else if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
            continue;
        } else if c == '.' {
            expect_ident = true;
        } else {
            return false;
        }
    }
    !expect_ident
}

fn kebab_case(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn sanitize_class(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.is_empty() {
        "div".to_string()
    } else {
        cleaned
    }
}

fn collect_css(node: &mut Value, styles: &mut Vec<(String, super::css::CssObject)>) {
    let name = node_name(node).to_string();
    let css_code = binding_code(node, "css").map(str::to_string);
    if let Some(code) = css_code {
        let class = sanitize_class(&name);
        let (parsed, dynamic) = super::css::parse_css_for_target(&code, &class);
        if let Some(obj) = node.as_object_mut() {
            if !parsed.is_empty() {
                super::css::merge_generated_class(obj, &class);
                styles.push((class, parsed));
            }
            if !dynamic.is_empty() {
                super::css::merge_dynamic_style(obj, &dynamic);
            }
            if let Some(bindings) = obj.get_mut("bindings").and_then(Value::as_object_mut) {
                bindings.remove("css");
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css(child, styles);
        }
    }
}

fn ref_stubs(component: &Value) -> Vec<(String, String)> {
    let mut refs: Vec<(String, String)> = super::refs_of(component)
        .into_iter()
        .map(|entry| (entry.name, convert_quotes(&entry.argument)))
        .collect();
    if super::is_forward_ref(component) && !refs.iter().any(|(name, _)| name == "ref") {
        refs.push(("ref".to_string(), "null".to_string()));
    }
    refs
}

fn generate_impl(component: &Value) -> String {
    let mut comp = component.clone();
    let mut styles = Vec::new();
    if let Some(children) = comp.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            collect_css(child, &mut styles);
        }
    }
    let mut body = comp
        .get("children")
        .and_then(Value::as_array)
        .map(|children| {
            children
                .iter()
                .map(render_block)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let component_css = super::css::component_style(&comp);
    if !styles.is_empty() || component_css.is_some() {
        let rules = styles
            .iter()
            .filter(|(_, style)| !style.is_empty())
            .map(|(class, style)| {
                super::css::css_rule_lines(&format!(".{class}"), style, &|key| kebab_case(key))
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join(" ");
        let content = super::css::merge_component_style(rules, &comp);
        body.push_str(&format!("<style>{content}</style>"));
    }
    let body = collapse_ws_keep_edges(&body);
    let state = render_state(&comp);
    let ret = format_template_return(&body);
    let mut ref_lines = String::new();
    for (name, argument) in ref_stubs(&comp) {
        ref_lines.push_str(&format!(
            "  const {name} = {{ current: {argument} }};\n"
        ));
    }
    format!(
        "export default function template(props) {{\n{ref_lines}  let state = {state};\n\n{ret}\n}}\n"
    )
}

fn collapse_ws_keep_edges(s: &str) -> String {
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

fn render_block(node: &Value) -> String {
    let name = node_name(node);
    if let Some(text) = prop_string(node, "_text") {
        return text;
    }
    if let Some(code) = binding_code(node, "_text") {
        return format!("${{{}}}", convert_quotes(code));
    }
    if name == "Show" {
        let when = binding_code(node, "when").unwrap_or("").trim();
        let when = convert_quotes(when);
        let neg = if simple_path(&when) {
            format!("!{when}")
        } else {
            format!("!({when})")
        };
        let inner = node_children(node)
            .iter()
            .map(render_block)
            .collect::<Vec<_>>()
            .join("\n");
        return format!("${{{neg} ? \"\" : `{inner}`}}");
    }
    if name == "For" {
        let each = binding_code(node, "each").unwrap_or("").trim();
        let each = convert_quotes(each);
        let item = node
            .get("scope")
            .and_then(|s| s.get("forName"))
            .and_then(Value::as_str)
            .unwrap_or("_");
        let inner = node_children(node)
            .iter()
            .map(render_block)
            .collect::<Vec<_>>()
            .join("\n");
        return format!("${{{each}?.map(({item}) => `{inner}`).join(\"\")}}");
    }

    if name == "Fragment" {
        return node_children(node)
            .iter()
            .map(render_block)
            .collect::<Vec<_>>()
            .join("");
    }

    let mut attrs = String::new();
    if let Some(props) = properties(node) {
        for (key, value) in props {
            if key == "_text" {
                continue;
            }
            let value = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            attrs.push_str(&format!(" {key}=\"{value}\""));
        }
    }
    if let Some(binds) = bindings(node) {
        for (key, binding) in binds {
            if key == "_text" || key == "css" || key == "ref" || is_event_key(key) {
                continue;
            }
            let Some(code) = binding.get("code").and_then(Value::as_str) else {
                continue;
            };
            if code.is_empty() {
                continue;
            }
            let code = convert_quotes(code.trim());
            if key == "style" {
                if let Some(css_template) = super::css::style_object_to_css_template(&code) {
                    attrs.push_str(&format!(" style=\"{css_template}\""));
                } else {
                    attrs.push_str(&format!(" {key}=\"${{{code}}}\""));
                }
                continue;
            }
            attrs.push_str(&format!(" {key}=\"${{{code}}}\""));
        }
    }
    if is_void_tag(name) {
        return format!("<{name}{attrs} />");
    }
    let inner = node_children(node)
        .iter()
        .map(render_block)
        .collect::<Vec<_>>()
        .join("\n");
    format!("<{name}{attrs} >{inner}</{name}>")
}


#[derive(Debug, Clone)]
enum Doc {
    Text(String),
    Concat(Vec<Doc>),
    Group(Box<Doc>),
    Indent(Box<Doc>),
    Line,
    Softline,
}

impl Doc {
    fn concat(parts: Vec<Doc>) -> Doc {
        let mut flat = Vec::new();
        for part in parts {
            match part {
                Doc::Concat(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        if flat.is_empty() {
            Doc::Text(String::new())
        } else if flat.len() == 1 {
            flat.pop().unwrap()
        } else {
            Doc::Concat(flat)
        }
    }
}

fn flat_len(doc: &Doc) -> usize {
    match doc {
        Doc::Text(s) => s.chars().count(),
        Doc::Concat(parts) => parts.iter().map(flat_len).sum(),
        Doc::Group(inner) | Doc::Indent(inner) => flat_len(inner),
        Doc::Line => 1,
        Doc::Softline => 0,
    }
}

struct Printer {
    out: String,
    col: usize,
    width: usize,
}

impl Printer {
    fn new(width: usize) -> Self {
        Self {
            out: String::new(),
            col: 0,
            width,
        }
    }

    fn newline(&mut self, indent: usize) {
        self.out.push('\n');
        for _ in 0..indent {
            self.out.push(' ');
        }
        self.col = indent;
    }

    fn print(&mut self, doc: &Doc, indent: usize, flat: bool) {
        match doc {
            Doc::Text(s) => {
                self.out.push_str(s);
                self.col += s.chars().count();
            }
            Doc::Concat(parts) => {
                for part in parts {
                    self.print(part, indent, flat);
                }
            }
            Doc::Indent(inner) => self.print(inner, indent + 2, flat),
            Doc::Group(inner) => {
                let flat_group = flat || self.col + flat_len(inner) <= self.width;
                self.print(inner, indent, flat_group);
            }
            Doc::Line => {
                if flat {
                    self.out.push(' ');
                    self.col += 1;
                } else {
                    self.newline(indent);
                }
            }
            Doc::Softline => {
                if !flat {
                    self.newline(indent);
                }
            }
        }
    }
}

fn format_template_return(body: &str) -> String {
    let doc = Doc::concat(vec![
        Doc::Text("  return `".to_string()),
        parse_template_body(body),
        Doc::Text("`;".to_string()),
    ]);
    let mut printer = Printer::new(80);
    printer.print(&doc, 2, false);
    printer.out
}

fn is_simple_path_expr(code: &str) -> bool {
    let code = code.trim();
    match parse_chain(code) {
        Some((head, segments)) => segments.is_empty() && head == code,
        None => false,
    }
}

fn template_exprs(body: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut exprs = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            let start = i + 2;
            let end = find_matching_brace(&chars, start).unwrap_or(chars.len());
            let expr: String = chars[start..end].iter().collect();
            exprs.push(expr);
            i = if end < chars.len() { end + 1 } else { end };
        } else {
            i += 1;
        }
    }
    exprs
}

fn parse_template_body(body: &str) -> Doc {
    let allow_simple_break = template_exprs(body)
        .iter()
        .any(|expr| !is_simple_path_expr(expr));
    let chars: Vec<char> = body.chars().collect();
    let mut parts: Vec<Doc> = Vec::new();
    let mut raw = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            raw.push(chars[i]);
            raw.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            if !raw.is_empty() {
                parts.push(Doc::Text(std::mem::take(&mut raw)));
            }
            let start = i + 2;
            let end = find_matching_brace(&chars, start).unwrap_or(chars.len());
            let expr: String = chars[start..end].iter().collect();
            parts.push(interpolation_doc(&expr, allow_simple_break));
            i = if end < chars.len() { end + 1 } else { end };
        } else {
            raw.push(chars[i]);
            i += 1;
        }
    }
    if !raw.is_empty() {
        parts.push(Doc::Text(raw));
    }
    Doc::concat(parts)
}

fn skip_string(chars: &[char], mut i: usize, quote: char) -> usize {
    i += 1;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if chars[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    chars.len()
}

fn skip_template_literal(chars: &[char], mut i: usize) -> usize {
    i += 1;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            return i + 1;
        }
        if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            if let Some(end) = find_matching_brace(chars, i + 2) {
                i = if end < chars.len() { end + 1 } else { end };
                continue;
            }
            return chars.len();
        }
        i += 1;
    }
    chars.len()
}

fn find_matching_brace(chars: &[char], start: usize) -> Option<usize> {
    let mut depth = 1usize;
    let mut i = start;
    while i < chars.len() {
        match chars[i] {
            '"' | '\'' => i = skip_string(chars, i, chars[i]),
            '`' => i = skip_template_literal(chars, i),
            '{' => {
                depth += 1;
                i += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

fn interpolation_doc(expr: &str, allow_simple_break: bool) -> Doc {
    let code = expr.trim();
    let (head, segments) = match parse_chain(code) {
        Some(parsed) => parsed,
        None => {
            if is_template_literal(code) {
                return Doc::concat(vec![
                    Doc::Text("${".to_string()),
                    template_literal_doc(code),
                    Doc::Text("}".to_string()),
                ]);
            }
            return wrapper_interpolation(expr_doc_inner(code));
        }
    };
    if segments.is_empty() {
        if !allow_simple_break && head == code {
            return Doc::Text(format!("${{{expr}}}"));
        }
        return wrapper_interpolation(expr_doc_inner(code));
    }
    Doc::concat(vec![
        Doc::Text("${".to_string()),
        chain_doc(&head, &segments),
        Doc::Text("}".to_string()),
    ])
}

fn wrapper_interpolation(inner: Doc) -> Doc {
    Doc::Group(Box::new(Doc::concat(vec![
        Doc::Text("${".to_string()),
        Doc::Indent(Box::new(Doc::concat(vec![Doc::Softline, inner]))),
        Doc::Softline,
        Doc::Text("}".to_string()),
    ])))
}

fn is_template_literal(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    if chars.first() != Some(&'`') {
        return false;
    }
    let end = skip_template_literal(&chars, 0);
    end == chars.len()
}

fn template_literal_doc(code: &str) -> Doc {
    let chars: Vec<char> = code.chars().collect();
    if chars.len() < 2 || chars.first() != Some(&'`') {
        return Doc::Text(code.to_string());
    }
    let inner: String = chars[1..chars.len() - 1].iter().collect();
    Doc::concat(vec![
        Doc::Text("`".to_string()),
        parse_template_body(&inner),
        Doc::Text("`".to_string()),
    ])
}

#[derive(Debug, Clone)]
struct ChainSegment {
    dot: String,
    name: String,
    args: Option<String>,
}

fn ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn parse_chain(code: &str) -> Option<(String, Vec<ChainSegment>)> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut i = 0;
    while i < n && chars[i].is_whitespace() {
        i += 1;
    }
    if i >= n || !ident_start(chars[i]) {
        return None;
    }
    let start = i;
    while i < n && ident_char(chars[i]) {
        i += 1;
    }
    let mut head: String = chars[start..i].iter().collect();
    let mut segments: Vec<ChainSegment> = Vec::new();
    while i < n {
        let dot = if chars[i] == '.' {
            i += 1;
            ".".to_string()
        } else if chars[i] == '?' && i + 1 < n && chars[i + 1] == '.' {
            i += 2;
            "?.".to_string()
        } else {
            break;
        };
        if i >= n || !ident_start(chars[i]) {
            return None;
        }
        let name_start = i;
        while i < n && ident_char(chars[i]) {
            i += 1;
        }
        let name: String = chars[name_start..i].iter().collect();
        if i < n && chars[i] == '(' {
            let end = find_matching_paren(&chars, i)?;
            let args: String = chars[i + 1..end - 1].iter().collect();
            segments.push(ChainSegment {
                dot,
                name,
                args: Some(args),
            });
            i = end;
        } else if segments.is_empty() {
            head.push_str(&dot);
            head.push_str(&name);
        } else {
            let last = segments.last_mut()?;
            last.name.push_str(&dot);
            last.name.push_str(&name);
        }
    }
    while i < n && chars[i].is_whitespace() {
        i += 1;
    }
    if i != n {
        return None;
    }
    Some((head, segments))
}

fn find_matching_paren(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < chars.len() {
        match chars[i] {
            '"' | '\'' => i = skip_string(chars, i, chars[i]),
            '`' => i = skip_template_literal(chars, i),
            '(' => {
                depth += 1;
                i += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                i += 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => i += 1,
        }
    }
    None
}

fn split_top_level_args(args: &str) -> Vec<String> {
    let chars: Vec<char> = args.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '"' | '\'' | '`' => {
                let end = if chars[i] == '`' {
                    skip_template_literal(&chars, i)
                } else {
                    skip_string(&chars, i, chars[i])
                };
                cur.extend(chars[i..end].iter());
                i = end;
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(chars[i]);
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(chars[i]);
                i += 1;
            }
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut cur));
                i += 1;
            }
            c => {
                cur.push(c);
                i += 1;
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn find_top_level_arrow(code: &str) -> Option<usize> {
    let chars: Vec<char> = code.chars().collect();
    let mut depth = 0i32;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '"' | '\'' | '`' => {
                let end = if chars[i] == '`' {
                    skip_template_literal(&chars, i)
                } else {
                    skip_string(&chars, i, chars[i])
                };
                i = end;
            }
            '(' | '[' | '{' => {
                depth += 1;
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                i += 1;
            }
            '=' if depth == 0 && i + 1 < chars.len() && chars[i + 1] == '>' => {
                return Some(i);
            }
            _ => i += 1,
        }
    }
    None
}

fn call_args_doc(args: &str) -> Doc {
    let args = args.trim();
    if args.is_empty() {
        return Doc::Text("()".to_string());
    }
    let mut docs = Vec::new();
    for (idx, arg) in split_top_level_args(args).into_iter().enumerate() {
        if idx > 0 {
            docs.push(Doc::Text(",".to_string()));
            docs.push(Doc::Line);
        }
        docs.push(arg_doc(arg.trim()));
    }
    Doc::Group(Box::new(Doc::concat(vec![
        Doc::Text("(".to_string()),
        Doc::Indent(Box::new(Doc::concat(vec![
            Doc::Softline,
            Doc::concat(docs),
        ]))),
        Doc::Softline,
        Doc::Text(")".to_string()),
    ])))
}

fn arg_doc(arg: &str) -> Doc {
    if let Some(arrow) = find_top_level_arrow(arg) {
        let chars: Vec<char> = arg.chars().collect();
        let left: String = chars[..arrow].iter().collect();
        let right: String = chars[arrow + 2..].iter().collect();
        let body = expr_doc_inner(right.trim());
        return Doc::Group(Box::new(Doc::concat(vec![
            Doc::Text(left.trim_end().to_string()),
            Doc::Text(" =>".to_string()),
            Doc::Indent(Box::new(Doc::concat(vec![Doc::Line, body]))),
        ])));
    }
    expr_doc_inner(arg)
}

fn chain_doc(head: &str, segments: &[ChainSegment]) -> Doc {
    let mut inner = Vec::new();
    for seg in segments {
        inner.push(Doc::Softline);
        inner.push(Doc::Text(format!("{}{}", seg.dot, seg.name)));
        if let Some(args) = &seg.args {
            inner.push(call_args_doc(args));
        }
    }
    Doc::Group(Box::new(Doc::concat(vec![
        Doc::Text(head.to_string()),
        Doc::Indent(Box::new(Doc::concat(inner))),
    ])))
}

fn find_top_level_ternary(code: &str) -> Option<(usize, usize)> {
    let chars: Vec<char> = code.chars().collect();
    let mut depth = 0i32;
    let mut q: Option<usize> = None;
    let mut nested = 0i32;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '"' | '\'' | '`' => {
                let end = if chars[i] == '`' {
                    skip_template_literal(&chars, i)
                } else {
                    skip_string(&chars, i, chars[i])
                };
                i = end;
            }
            '(' | '[' | '{' => {
                depth += 1;
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                i += 1;
            }
            '?' if depth == 0 => {
                let prev_dot = i > 0 && chars[i - 1] == '.';
                let next_dot = i + 1 < chars.len() && chars[i + 1] == '.';
                let next_q = i + 1 < chars.len() && chars[i + 1] == '?';
                let prev_q = i > 0 && chars[i - 1] == '?';
                if prev_dot || next_dot || next_q || prev_q {
                    i += 1;
                    continue;
                }
                if q.is_none() {
                    q = Some(i);
                } else {
                    nested += 1;
                }
                i += 1;
            }
            ':' if depth == 0 && q.is_some() => {
                if nested > 0 {
                    nested -= 1;
                    i += 1;
                } else {
                    return Some((q.unwrap(), i));
                }
            }
            _ => i += 1,
        }
    }
    None
}

fn expr_doc_inner(code: &str) -> Doc {
    let code = code.trim();
    if is_template_literal(code) {
        return template_literal_doc(code);
    }
    if let Some((q, c)) = find_top_level_ternary(code) {
        let chars: Vec<char> = code.chars().collect();
        let cond: String = chars[..q].iter().collect();
        let then_branch: String = chars[q + 1..c].iter().collect();
        let else_branch: String = chars[c + 1..].iter().collect();
        return Doc::Group(Box::new(Doc::concat(vec![
            expr_doc_inner(cond.trim()),
            Doc::Indent(Box::new(Doc::concat(vec![
                Doc::Line,
                Doc::Text("? ".to_string()),
                expr_doc_inner(then_branch.trim()),
            ]))),
            Doc::Indent(Box::new(Doc::concat(vec![
                Doc::Line,
                Doc::Text(": ".to_string()),
                expr_doc_inner(else_branch.trim()),
            ]))),
        ])));
    }
    if let Some((head, segments)) = parse_chain(code) {
        if segments.is_empty() {
            return Doc::Text(head);
        }
        return chain_doc(&head, &segments);
    }
    Doc::Text(code.to_string())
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
    fn use_style_emits_raw_css_in_style_tag() {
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

    #[test]
    fn use_ref_and_forward_ref_emit_safe_no_op() {
        let component = crate::build(USE_REF).expect("valid component");
        let out = generate(&component, "ref.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("const inputRef = { current: null };"), "{out}");
        assert!(!out.contains("ref=\"${inputRef}\""), "{out}");

        let component = crate::build(FORWARD_REF).expect("valid component");
        let out = generate(&component, "forward.lite.tsx", super::super::Options::MODERN).unwrap();
        assert!(out.contains("const ref = { current: null };"), "{out}");
        assert!(!out.contains("ref=\"${ref}\""), "{out}");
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
            assert!(out.contains("<span >${option}</span>"), "{out}");
        }
    }
}
