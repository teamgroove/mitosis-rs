//! IR → React. Lane B.
//!
//! Reference: testdata/golden/<name>.react.txt — that is what the output must match.
//! As long as the IR builder (Lane E) does not provide output yet, this generator
//! works directly against the golden JSONs.
use serde_json::Value;
use std::collections::HashMap;

/// Emits a Mitosis context module (`*.context.lite.ts`) as a React context.
pub fn generate_context(context: &Value) -> Result<String, String> {
    let object = super::render_context_object(context)?;
    Ok(format!(
        "import {{ createContext }} from \"react\";\n\nexport default createContext({object});\n"
    ))
}

/// Generates React code from a Mitosis IR component (as `serde_json::Value`).
pub fn generate(component: &Value, _path: &str, options: super::Options) -> String {
    let modern = options.modern.then(|| prepare_modern(component));
    let is_modern = options.modern;
    let mut media_component = modern
        .as_ref()
        .map(|m| m.component.clone())
        .unwrap_or_else(|| component.clone());
    let mut media_css = super::css::hoist_media_css(&mut media_component);
    media_css = super::css::merge_component_style(media_css, component);
    let component = &media_component;
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("MyComponent");

    let mut out = String::new();

    if !is_modern && is_client_component(component) {
        out.push_str("\"use client\";\n");
    }
    out.push_str("import * as React from \"react\";\n");
    if modern.as_ref().is_some_and(|m| m.uses_use_state) {
        out.push_str("import { useState } from \"react\";\n");
    }
    let on_mount = hook_array(component, "onMount");
    let on_update = hook_array(component, "onUpdate");
    let on_unmount = hook_object(component, "onUnMount");
    let has_hooks = !on_mount.is_empty() || !on_update.is_empty() || on_unmount.is_some();
    if has_hooks {
        out.push_str("import { useEffect } from \"react\";\n");
    }
    let context_get = component
        .get("context")
        .and_then(|c| c.get("get"))
        .and_then(Value::as_object);
    if context_get.is_some_and(|m| !m.is_empty()) {
        out.push_str("import { useContext } from \"react\";\n");
    }
    for line in render_user_imports(component, "react", options.modern) {
        out.push_str(&line);
        out.push('\n');
    }
    out.push('\n');

    if modern.as_ref().is_some_and(|m| m.needs_valtio_import) {
        out.push_str(
            r#"function useLocalStore(initial) {
  const [, rerender] = React.useReducer((count) => count + 1, 0);
  const store = React.useRef(null);
  if (store.current === null) {
    const cache = new WeakMap();
    const proxies = new WeakSet();
    const wrap = (target) => {
      if (target === null || typeof target !== "object" || proxies.has(target)) {
        return target;
      }
      const proto = Object.getPrototypeOf(target);
      if (!Array.isArray(target) && proto !== Object.prototype && proto !== null) {
        return target;
      }
      if (cache.has(target)) return cache.get(target);
      const proxy = new Proxy(target, {
        get(t, key, receiver) {
          return wrap(Reflect.get(t, key, receiver));
        },
        set(t, key, value) {
          t[key] = value;
          rerender();
          return true;
        },
      });
      cache.set(target, proxy);
      proxies.add(proxy);
      return proxy;
    };
    store.current = wrap(initial);
  }
  return store.current;
}

"#,
        );
    }

    // Compatibility mode never carries types, whatever the caller asked for: its bytes
    // are the gate.
    let typed = options.types && options.modern;
    if typed
        && let Some(interface) = super::types::props_interface(component)
    {
        // The component is emitted as TypeScript: it must carry its own prop
        // declaration, because a `.tsx` shadows the `.d.ts` next to it.
        out.push_str(&interface);
        out.push('\n');
    }
    let props_parameter = if typed {
        format!(
            "props: {}",
            super::types::props_parameter_type(component)
        )
    } else {
        "props".to_string()
    };

    if super::is_forward_ref(component) {
        out.push_str(&format!(
            "const {name} = React.forwardRef(function {name}({props_parameter}, ref) {{\n"
        ));
    } else {
        out.push_str(&format!("function {name}({props_parameter}) {{\n"));
    }

    let refs = super::refs_of(component);
    if !refs.is_empty() {
        for r in &refs {
            let argument = r.argument.trim();
            let argument = if argument.is_empty() { "null" } else { argument };
            out.push_str(&format!(
                "  const {name} = React.useRef({argument});\n",
                name = r.name
            ));
        }
        out.push('\n');
    }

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

    if let Some(m) = &modern {
        if !m.declarations.is_empty() {
            for decl in &m.declarations {
                for line in decl.lines() {
                    out.push_str("  ");
                    out.push_str(line);
                    out.push('\n');
                }
            }
            out.push('\n');
        } else if m.needs_valtio_import
            && let Some(state) = component.get("state").and_then(Value::as_object)
            && !state.is_empty()
        {
            // Getters/setters/methods: keep a local proxy store instead of converting them into functions.
            out.push_str(&format!(
                "  const state = useLocalStore({});\n\n",
                render_state_object(state)
            ));
        }
    } else if let Some(state) = component.get("state").and_then(Value::as_object)
        && !state.is_empty()
    {
        out.push_str(&format!(
            "  const state = useLocalProxy({});\n\n",
            render_state_object(state)
        ));
    }

    if let Some(get) = context_get {
        for (var, info) in get {
            let ctx_name = info
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Context");
            let ctx_name = convert_quotes(ctx_name);
            out.push_str(&format!("  const {var} = useContext({ctx_name});\n"));
        }
        if !get.is_empty() {
            out.push('\n');
        }
    }

    for hook in &on_mount {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        emit_effect(&mut out, &hook_body_lines(code), Some("[]"));
    }
    for hook in &on_update {
        let code = hook.get("code").and_then(Value::as_str).unwrap_or("");
        let has_deps = hook
            .get("depsArray")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty());
        let deps = if has_deps {
            hook.get("deps")
                .and_then(Value::as_str)
                .map(convert_quotes)
        } else {
            None
        };
        emit_effect(&mut out, &hook_body_lines(code), deps.as_deref());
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
        if children.len() == 1 {
            out.push_str(&render_node_ex(&children[0], 6, true, is_modern));
        } else {
            out.push_str(
                &children
                    .iter()
                    .map(|child| render_node_ex(child, 6, true, is_modern))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        out.push_str(&format!("\n    </{pname}.Provider>\n  );\n"));
    } else if !media_css.is_empty() {
        out.push_str("  return (\n    <>\n");
        out.push_str(&render_style_tag(&media_css, 6));
        out.push('\n');
        if children.len() == 1 {
            out.push_str(&render_node_ex(&children[0], 6, true, is_modern));
            out.push('\n');
        } else if !children.is_empty() {
            for (idx, child) in children.iter().enumerate() {
                if idx > 0 {
                    out.push('\n');
                }
                out.push_str(&render_node_ex(child, 6, true, is_modern));
            }
            out.push('\n');
        }
        out.push_str("    </>\n  );\n");
    } else {
    let root_text = children.len() == 1 && child_text_inline(&children[0]).is_some();
    let root_special = children.len() == 1
        && matches!(
            children[0].get("name").and_then(Value::as_str).unwrap_or("div"),
            "Show" | "For"
        );
    let root_wrap = children.len() != 1 || root_text || root_special;

    let root = if children.len() == 1 {
        render_node_ex(&children[0], 0, true, is_modern)
    } else if children.is_empty() {
        String::new()
    } else {
        // Multiple roots: render as a fragment.
        let mut inner = Vec::new();
        for child in children {
            inner.push(render_node(child, 4, is_modern));
        }
        format!("<>\n{}\n    </>", inner.join("\n"))
    };

    if !root.contains('\n') && !(root_wrap && children.len() == 1) {
        let line_len = 2 + "return ".len() + root.len() + 1;
        if line_len <= 80 {
            out.push_str(&format!("  return {root};\n"));
        } else {
            out.push_str("  return (\n");
            out.push_str(&indent_lines(&render_node_single_root(children, is_modern), 4));
            out.push_str("\n  );\n");
        }
    } else if children.len() == 1 && root_wrap {
        let rendered = render_node_ex(&children[0], 6, true, is_modern);
        out.push_str("  return (\n    <>\n");
        out.push_str(&rendered);
        out.push_str("\n    </>\n  );\n");
    } else {
        let rendered = if children.len() == 1 {
            render_node_ex(&children[0], 4, true, is_modern)
        } else {
            indent_lines(&root, 4)
        };
        out.push_str("  return (\n");
        out.push_str(&rendered);
        out.push_str("\n  );\n");
    }
    }

    if super::is_forward_ref(component) {
        out.push_str("});\n\n");
    } else {
        out.push_str("}\n\n");
    }
    out.push_str(&format!("export default {name};\n"));
    // On a page whose tsconfig sets Qwik as jsxImportSource (for @qwikdev/astro),
    // this output needs its own counterpart — otherwise the bundler compiles its JSX
    // with Qwik's runtime. Only in standard mode so --compat stays byte-identical.
    if options.modern {
        out = format!("/** @jsxImportSource react */\n{out}");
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
        return Some((name, ContextProviderValue::Expr(convert_quotes(code))));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some((name, ContextProviderValue::Expr(convert_quotes(r))));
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
        return Some(convert_quotes(code));
    }
    if let Some(r) = obj.get("ref").and_then(Value::as_str) {
        return Some(convert_quotes(r));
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModernStateKind {
    Property,
    Getter,
    Method,
    Setter,
    Function,
}

struct ModernState {
    component: Value,
    declarations: Vec<String>,
    uses_use_state: bool,
    /// The state contains getters/setters/methods — with `useState` per field this cannot
    /// be represented without changing semantics (a getter would become a function reference).
    /// Then it uses the self-contained `useLocalStore` helper emitted in the file.
    needs_valtio_import: bool,
}

fn modern_state_kind(val: &Value) -> ModernStateKind {
    match val.get("type").and_then(Value::as_str).unwrap_or("property") {
        "getter" => ModernStateKind::Getter,
        "method" => ModernStateKind::Method,
        "setter" => ModernStateKind::Setter,
        "function" => ModernStateKind::Function,
        _ => ModernStateKind::Property,
    }
}

fn setter_name(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => format!("set{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => "set".to_string(),
    }
}

fn prepare_modern(component: &Value) -> ModernState {
    let mut kinds: HashMap<String, ModernStateKind> = HashMap::new();
    let mut entries: Vec<(u8, String, Value)> = Vec::new();
    if let Some(state) = component.get("state").and_then(Value::as_object) {
        for (key, val) in state {
            let kind = modern_state_kind(val);
            let rank = match kind {
                ModernStateKind::Property => 0,
                ModernStateKind::Getter => 1,
                ModernStateKind::Method | ModernStateKind::Setter => 2,
                ModernStateKind::Function => 3,
            };
            kinds.insert(key.clone(), kind);
            entries.push((rank, key.clone(), val.clone()));
        }
    }
    entries.sort_by_key(|(rank, _, _)| *rank);

    let mut declarations = Vec::new();
    let mut uses_use_state = false;
    // Getters/setters/methods cannot be represented with `useState` per field without
    // changing semantics (`state.fullName` would become a function reference). Then the
    // store stays a proxy — but with a declared import.
    let needs_valtio_import = entries
        .iter()
        .any(|(_, _, v)| !matches!(modern_state_kind(v), ModernStateKind::Property));
    for (_, key, val) in entries {
        if needs_valtio_import {
            continue;
        }
        let kind = modern_state_kind(&val);
        let raw = val
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or(if kind == ModernStateKind::Property {
                "undefined"
            } else {
                ""
            });
        match kind {
            ModernStateKind::Property => {
                let rewritten = rewrite_react_state_code(raw, &kinds, true);
                let mut init = convert_quotes(rewritten.trim()).trim().to_string();
                if init.is_empty() {
                    init = "undefined".to_string();
                }
                if init.starts_with('{') {
                    init = format!("({init})");
                }
                declarations.push(format!(
                    "const [{key}, {}] = useState(() => {init});",
                    setter_name(&key)
                ));
                uses_use_state = true;
            }
            ModernStateKind::Getter => {
                let rewritten = rewrite_react_state_code(raw, &kinds, true);
                let converted = convert_quotes(rewritten.trim());
                let mut s = converted.trim().to_string();
                if let Some(rest) = s.strip_prefix("get ") {
                    s = rest.trim_start().to_string();
                } else if let Some(rest) = s.strip_prefix("get\t") {
                    s = rest.trim_start().to_string();
                }
                if s.starts_with("function ") {
                    declarations.push(s);
                } else if s.starts_with('{') {
                    declarations.push(format!("function {key}() {s}"));
                } else {
                    declarations.push(format!("function {s}"));
                }
            }
            ModernStateKind::Method | ModernStateKind::Setter => {
                let rewritten = rewrite_react_state_code(raw, &kinds, true);
                let mut s = convert_quotes(rewritten.trim()).trim().to_string();
                if kind == ModernStateKind::Setter
                    && let Some(rest) = s
                        .strip_prefix("set ")
                        .or_else(|| s.strip_prefix("set\t"))
                    && let Some(paren) = rest.find('(')
                {
                    let prop = rest[..paren].trim();
                    s = format!("{}{}", setter_name(prop), &rest[paren..]);
                }
                if s.starts_with("function ") {
                    declarations.push(s);
                } else {
                    declarations.push(format!("function {s}"));
                }
            }
            ModernStateKind::Function => {
                let rewritten = rewrite_react_state_code(raw, &kinds, true);
                let converted = convert_quotes(rewritten.trim());
                declarations.push(format!("const {key} = {converted};"));
            }
        }
    }

    let mut transformed = component.clone();
    // Only rewrite when actually mapped to useState per field. Otherwise
    // `state.…` accesses remain and hit the proxy.
    if !needs_valtio_import {
        rewrite_react_component_value(&mut transformed, &kinds);
    }
    ModernState {
        component: transformed,
        declarations,
        uses_use_state,
        needs_valtio_import,
    }
}

fn rewrite_react_component_value(
    value: &mut Value,
    kinds: &HashMap<String, ModernStateKind>,
) {
    match value {
        Value::Object(map) => {
            for (key, val) in map.iter_mut() {
                if key == "state" || key == "properties" {
                    continue;
                }
                if (key == "code" || key == "deps")
                    && let Value::String(code) = val {
                        *code = rewrite_react_state_code(code, kinds, false);
                        continue;
                    }
                if key == "depsArray" {
                    if let Value::Array(items) = val {
                        for item in items {
                            if let Value::String(code) = item {
                                *code = rewrite_react_state_code(code, kinds, false);
                            }
                        }
                    }
                    continue;
                }
                rewrite_react_component_value(val, kinds);
            }
        }
        Value::Array(items) => {
            for item in items {
                rewrite_react_component_value(item, kinds);
            }
        }
        _ => {}
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_ident_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn skip_quoted(chars: &[char], start: usize) -> usize {
    let quote = chars[start];
    let mut i = start + 1;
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

fn find_matching_brace(chars: &[char], start: usize) -> usize {
    let mut depth = 1usize;
    let mut i = start;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' {
            i = skip_quoted(chars, i);
            continue;
        }
        if c == '`' {
            i = skip_template(chars, i);
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
        i += 1;
    }
    chars.len()
}

fn skip_template(chars: &[char], start: usize) -> usize {
    let mut i = start + 1;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if c == '`' {
            return i + 1;
        }
        if c == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            let close = find_matching_brace(chars, i + 2);
            if close >= chars.len() {
                return chars.len();
            }
            i = close + 1;
            continue;
        }
        i += 1;
    }
    chars.len()
}

fn parse_assignment_op(chars: &[char], p: usize) -> Option<(&'static str, usize)> {
    if p >= chars.len() {
        return None;
    }
    let c = chars[p];
    if c == '=' {
        if p + 1 < chars.len() && (chars[p + 1] == '=' || chars[p + 1] == '>') {
            return None;
        }
        return Some(("", p + 1));
    }
    if p + 2 < chars.len() && chars[p + 2] == '=' {
        match (c, chars[p + 1]) {
            ('*', '*') => return Some(("**", p + 3)),
            ('&', '&') => return Some(("&&", p + 3)),
            ('|', '|') => return Some(("||", p + 3)),
            ('?', '?') => return Some(("??", p + 3)),
            _ => {}
        }
    }
    if p + 1 < chars.len() && chars[p + 1] == '=' {
        let op = match c {
            '+' => "+",
            '-' => "-",
            '*' => "*",
            '/' => "/",
            '%' => "%",
            '&' => "&",
            '|' => "|",
            '^' => "^",
            _ => return None,
        };
        return Some((op, p + 2));
    }
    None
}

fn find_assignment_rhs_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    let mut paren = 0i32;
    let mut bracket = 0i32;
    let mut brace = 0i32;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' {
            i = skip_quoted(chars, i);
            continue;
        }
        if c == '`' {
            i = skip_template(chars, i);
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        let at_top = paren == 0 && bracket == 0 && brace == 0;
        match c {
            '(' => {
                paren += 1;
                i += 1;
            }
            ')' => {
                if at_top {
                    break;
                }
                paren -= 1;
                i += 1;
            }
            '[' => {
                bracket += 1;
                i += 1;
            }
            ']' => {
                if at_top {
                    break;
                }
                bracket -= 1;
                i += 1;
            }
            '{' => {
                brace += 1;
                i += 1;
            }
            '}' => {
                if at_top {
                    break;
                }
                brace -= 1;
                i += 1;
            }
            ';' | ',' if at_top => break,
            _ => i += 1,
        }
    }
    i
}

fn rewrite_react_state_code(
    code: &str,
    kinds: &HashMap<String, ModernStateKind>,
    allow_this: bool,
) -> String {
    let chars: Vec<char> = code.chars().collect();
    rewrite_react_segment(&chars, kinds, allow_this)
}

fn rewrite_react_segment(
    chars: &[char],
    kinds: &HashMap<String, ModernStateKind>,
    allow_this: bool,
) -> String {
    let mut out = String::new();
    let len = chars.len();
    let mut i = 0usize;
    while i < len {
        let c = chars[i];
        if c == '\'' || c == '"' {
            let end = skip_quoted(chars, i);
            out.extend(&chars[i..end]);
            i = end;
            continue;
        }
        if c == '`' {
            out.push('`');
            i += 1;
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    out.push(ch);
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if ch == '`' {
                    out.push(ch);
                    i += 1;
                    break;
                }
                if ch == '$' && i + 1 < len && chars[i + 1] == '{' {
                    out.push('$');
                    out.push('{');
                    let expr_start = i + 2;
                    let close = find_matching_brace(chars, expr_start);
                    if close >= len {
                        out.extend(&chars[expr_start..]);
                        i = len;
                        break;
                    }
                    let rewritten =
                        rewrite_react_segment(&chars[expr_start..close], kinds, allow_this);
                    out.push_str(&rewritten);
                    out.push('}');
                    i = close + 1;
                    continue;
                }
                out.push(ch);
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < len && chars[i + 1] == '/' {
            let start = i;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            out.extend(&chars[start..i]);
            continue;
        }
        if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(len);
            out.extend(&chars[start..i]);
            continue;
        }
        let prev_ok = i == 0 || (!is_ident_part(chars[i - 1]) && chars[i - 1] != '.');
        if prev_ok && is_ident_start(c) {
            let mut kw_end = i;
            while kw_end < len && is_ident_part(chars[kw_end]) {
                kw_end += 1;
            }
            let kw: String = chars[i..kw_end].iter().collect();
            let is_state = kw == "state";
            let is_this = allow_this && kw == "this";
            if is_state || is_this {
                let mut j = kw_end;
                while j < len && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < len && chars[j] == '.' {
                    j += 1;
                    while j < len && chars[j].is_whitespace() {
                        j += 1;
                    }
                    let prop_start = j;
                    while j < len && is_ident_part(chars[j]) {
                        j += 1;
                    }
                    if j > prop_start {
                        let prop: String = chars[prop_start..j].iter().collect();
                        if let Some(kind) = kinds.get(&prop) {
                            let mut p = j;
                            while p < len && chars[p].is_whitespace() {
                                p += 1;
                            }
                            if let Some((base_op, after_op)) = parse_assignment_op(chars, p)
                                && *kind != ModernStateKind::Getter
                            {
                                let mut rhs_start = after_op;
                                while rhs_start < len && chars[rhs_start].is_whitespace() {
                                    rhs_start += 1;
                                }
                                let rhs_end_raw = find_assignment_rhs_end(chars, rhs_start);
                                let mut rhs_end = rhs_end_raw;
                                while rhs_end > rhs_start && chars[rhs_end - 1].is_whitespace() {
                                    rhs_end -= 1;
                                }
                                let rhs = rewrite_react_segment(
                                    &chars[rhs_start..rhs_end],
                                    kinds,
                                    allow_this,
                                );
                                let setter = setter_name(&prop);
                                if base_op.is_empty() {
                                    out.push_str(&format!("{setter}({rhs})"));
                                } else {
                                    out.push_str(&format!(
                                        "{setter}({prop} {base_op} {rhs})"
                                    ));
                                }
                                i = rhs_end_raw;
                                continue;
                            }
                            if *kind == ModernStateKind::Getter {
                                out.push_str(&prop);
                                out.push_str("()");
                            } else {
                                out.push_str(&prop);
                            }
                            i = j;
                            continue;
                        }
                    }
                }
            }
            out.extend(&chars[i..kw_end]);
            i = kw_end;
            continue;
        }
        out.push(c);
        i += 1;
    }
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

fn emit_effect(out: &mut String, lines: &[String], deps: Option<&str>) {
    out.push_str("  useEffect(() => {\n");
    for line in lines {
        out.push_str(&format!("    {line}\n"));
    }
    match deps {
        Some(deps) => out.push_str(&format!("  }}, {deps});\n\n")),
        None => out.push_str("  });\n\n"),
    }
}

fn render_style_tag(css: &str, indent: usize) -> String {
    let escaped = super::css::escape_template_literal(css);
    format!("{}<style>{{`{escaped}`}}</style>", " ".repeat(indent))
}

fn render_node_single_root(children: &[Value], modern: bool) -> String {
    if children.len() == 1 {
        render_node(&children[0], 0, modern)
    } else {
        children
            .iter()
            .map(|c| render_node(c, 0, modern))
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
    preserve_content: bool,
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

        if self.preserve_content {
            let lines: Vec<&str> = self.value.split('\n').collect();
            let mut out = Vec::new();
            if let Some(first) = lines.first() {
                out.push(format!("{pad}{}={}{first}", self.name, "{"));
            }
            for (idx, line) in lines.iter().enumerate().skip(1) {
                if idx + 1 == lines.len() {
                    out.push(format!("{line}}}"));
                } else {
                    out.push((*line).to_string());
                }
            }
            return out;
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

fn render_node(node: &Value, indent: usize, modern: bool) -> String {
    render_node_ex(node, indent, false, modern)
}

fn render_node_ex(node: &Value, indent: usize, is_root: bool, modern: bool) -> String {
    let pad = " ".repeat(indent);

    // Text nodes (Mitosis encodes them as a node with a _text binding/property).
    if let Some(text) = child_text_inline(node) {
        return format!("{pad}{text}");
    }

    let name = node.get("name").and_then(Value::as_str).unwrap_or("div");

    match name {
        "Show" => return render_show(node, indent, is_root, modern),
        "For" => return render_for(node, indent, modern),
        "Slot" => return render_slot(node, indent, modern),
        "Fragment" => {
            let children = children_of(node);
            let key_binding = node
                .get("bindings")
                .and_then(Value::as_object)
                .and_then(|b| b.get("key"))
                .cloned()
                .or_else(|| {
                    prop_str(node, "key").map(|k| {
                        serde_json::json!({
                            "bindingType": "expression",
                            "code": k,
                            "type": "single"
                        })
                    })
                });
            if let Some(key_binding) = key_binding {
                if children.len() == 1 && child_text_inline(&children[0]).is_none() {
                    let child = with_loop_key(&children[0], Some(&key_binding));
                    return render_node(&child, indent, modern);
                }
                let key_code = key_binding
                    .get("code")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                let mut parts = Vec::new();
                for child in children {
                    parts.push(render_node(child, indent + 2, modern));
                }
                return format!(
                    "{pad}<React.Fragment key={{{}}}>\n{}\n{pad}</React.Fragment>",
                    convert_quotes(key_code),
                    parts.join("\n")
                );
            }
            let mut parts = Vec::new();
            for child in children {
                parts.push(render_node(child, indent + 2, modern));
            }
            if parts.is_empty() {
                return format!("{pad}<></>");
            }
            return format!("{pad}<>\n{}\n{pad}</>", parts.join("\n"));
        }
        _ => {}
    }

    let attrs = collect_attrs(node, modern);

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

    // Can the element fit completely on one line?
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
        let child_inline = render_node(&children[0], 0, modern);
        if !child_inline.contains('\n') && child_inline.trim_start().starts_with('{') {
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

    // Children
    if let Some(content) = &text_content {
        out.push('\n');
        out.push_str(&format!("{pad}  {content}"));
        out.push('\n');
        out.push_str(&format!("{pad}</{name}>"));
    } else {
        let mut rendered_children = Vec::new();
        for child in children {
            rendered_children.push(render_node(child, indent + 2, modern));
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

fn collect_attrs(node: &Value, modern: bool) -> Vec<Attr> {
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
                preserve_content: false,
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
                    preserve_content: false,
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
                    preserve_content: false,
                });
                continue;
            }

            let is_css = key == "css";
            let attr_name = if is_css && modern {
                "style".to_string()
            } else {
                match key.as_str() {
                    "class" => "className".to_string(),
                    other => other.to_string(),
                }
            };
            let value = if is_css {
                if modern {
                    convert_quotes(raw_code.trim())
                } else {
                    format_code(&raw_code)
                }
            } else {
                convert_quotes(raw_code.trim())
            };
            normal_bindings.push(Attr {
                name: attr_name,
                value,
                is_string: false,
                preserve_content: is_css && modern,
            });
        }
    }

    let mut attrs = Vec::new();
    attrs.extend(props_attrs);
    attrs.extend(normal_bindings);
    attrs.extend(event_bindings);
    attrs
}

fn render_slot_fallback(child: &Value, modern: bool) -> String {
    if let Some(code) = binding_code(child, "_text") {
        return convert_quotes(code.trim());
    }
    if let Some(text) = prop_str(child, "_text") {
        let text = text.trim();
        return serde_json::to_string(text)
            .unwrap_or_else(|_| format!("\"{}\"", text.replace('"', "\\\"")));
    }
    render_node(child, 0, modern).trim().to_string()
}

fn render_slot(node: &Value, indent: usize, modern: bool) -> String {
    let pad = " ".repeat(indent);
    let prop = prop_str(node, "name")
        .map(|name| format!("props.{name}"))
        .unwrap_or_else(|| "props.children".to_string());
    let children = children_of(node);
    if children.is_empty() {
        return format!("{pad}<>{{{prop}}}</>");
    }
    let fallback = children
        .iter()
        .map(|child| render_slot_fallback(child, modern))
        .collect::<Vec<_>>()
        .join(" ");
    format!("{pad}<>{{{prop} || {fallback}}}</>")
}

fn render_show_branch(value: &Value, indent: usize, modern: bool) -> String {
    if let Some(arr) = value.as_array() {
        let parts: Vec<String> = arr
            .iter()
            .map(|child| render_show_branch(child, indent, modern))
            .collect();
        return parts.join("\n");
    }
    if let Some(text) = prop_str(value, "_text") {
        return format!("<>{text}</>");
    }
    if let Some(code) = binding_code(value, "_text") {
        return format!("{{{}}}", convert_quotes(code.trim()));
    }
    render_node(value, indent, modern)
}

fn render_show(node: &Value, indent: usize, is_root: bool, modern: bool) -> String {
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
            render_show_branch(&children[0], 0, modern)
        } else {
            let parts: Vec<String> = children
                .iter()
                .map(|c| render_show_branch(c, 0, modern))
                .collect();
            format!("<>\n{}\n</>", parts.join("\n"))
        };
        let alternate = render_show_branch(alt, 0, modern);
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
        let child = render_node(&children[0], 0, modern);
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
            parts.push(render_node(child, indent + 4, modern));
        }
        parts.push(format!("{pad}  </>"));
    } else {
        for child in children {
            parts.push(render_node(child, indent + 2, modern));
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

fn with_loop_key(node: &Value, key_binding: Option<&Value>) -> Value {
    let Some(_) = key_binding else {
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
        bindings.insert("key".to_string(), key_binding.unwrap().clone());
    }
    cloned
}

fn render_for(node: &Value, indent: usize, modern: bool) -> String {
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

    let key_binding = if modern {
        node.get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("key"))
            .cloned()
    } else {
        None
    };
    let children = children_of(node);
    let mut parts = Vec::new();
    for child in children {
        let child = with_loop_key(child, key_binding.as_ref());
        parts.push(render_node(&child, indent + 2, modern));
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
        let cases: [(&str, &str, &str); 6] = [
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
                "repro",
                include_str!("../../../../testdata/golden/repro.ir.json"),
                include_str!("../../../../testdata/golden/repro.react.txt"),
            ),
            (
                "slots",
                include_str!("../../../../testdata/golden/slots.ir.json"),
                include_str!("../../../../testdata/golden/slots.react.txt"),
            ),
        ];

        let mut failures = Vec::new();
        for (name, ir, expected) in cases {
            let component: Value = serde_json::from_str(ir).expect("valid IR");
            let actual = generate(&component, &format!("{name}.lite.tsx"), crate::codegen::Options::COMPAT);
            let actual_norm = normalize(&actual);
            let expected_norm = normalize(expected);
            if actual_norm != expected_norm {
                failures.push(format!(
                    "=== {name} ===\n--- expected ---\n{expected_norm}\n--- got ---\n{actual_norm}"
                ));
            }
        }
        assert!(
            failures.is_empty(),
            "React golden mismatches:\n{}",
            failures.join("\n\n")
        );
    }

    #[test]
    fn slot_text_fallback_is_quoted_string_literal() {
        let component = crate::build(
            r#"import { Slot } from '@builder.io/mitosis';

export default function Card(props) {
  return (
    <div>
      <Slot name="title">Default title</Slot>
      <Slot>It's "fine"</Slot>
      <Slot>
        <p>Default body</p>
      </Slot>
    </div>
  );
}"#,
        )
        .unwrap();
        let out = generate(
            &component,
            "card.lite.tsx",
            crate::codegen::Options::COMPAT,
        );
        assert!(
            out.contains(r#"props.title || "Default title""#),
            "{out}"
        );
        assert!(
            out.contains(r#"props.children || "It's \"fine\"""#),
            "{out}"
        );
        assert!(
            out.contains(r#"props.children || <p>Default body</p>"#),
            "{out}"
        );
    }

    #[test]
    fn on_update_without_or_empty_deps_emits_use_effect_without_deps() {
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
            out.contains("console.log(\"every update\", state.count);\n  });"),
            "absent deps must emit useEffect without a deps argument:\n{out}"
        );
        assert!(
            out.contains("console.log(\"empty deps\", state.count);\n  });"),
            "empty deps must emit useEffect without a deps argument:\n{out}"
        );
        assert!(
            out.contains("}, [state.count]);"),
            "non-empty deps must keep the deps argument:\n{out}"
        );
    }
}

#[cfg(test)]
mod fragment_tests {
    use super::*;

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
