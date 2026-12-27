//! IR → React. Lane B.
//!
//! Reference: testdata/golden/<name>.react.txt — that is what the output must match.
//! As long as the IR builder (Lane E) does not provide output yet, this generator
//! works directly against the golden JSONs.
use serde_json::Value;
use std::collections::HashMap;

/// Generates React Native code from a Mitosis IR component.
pub fn generate(component: &Value, _path: &str, options: super::Options) -> Result<String, String> {
    let mut transformed = component.clone();
    transform_native_tree(&mut transformed);
    strip_media_css_blocks(&mut transformed);

    let modern = options.modern.then(|| prepare_modern(&transformed));
    let is_modern = options.modern;
    let component = modern
        .as_ref()
        .map(|m| &m.component)
        .unwrap_or(&transformed);
    let name = component
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("MyComponent");

    let mut out = String::new();
    out.push_str("import * as React from \"react\";\n");
    let native_imports = native_import_names(component);
    if !native_imports.is_empty() {
        out.push_str(&format!(
            "import {{ {} }} from \"react-native\";\n",
            native_imports.join(", ")
        ));
    }
    if modern.as_ref().is_some_and(|m| m.uses_use_state) {
        out.push_str("import { useState } from \"react\";\n");
    }
    if modern.as_ref().is_some_and(|m| m.needs_valtio_import) {
        out.push_str("import { useLocalProxy } from \"valtio/utils\";\n");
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
    for line in render_user_imports(component, "reactNative", options.modern) {
        out.push_str(&line);
        out.push('\n');
    }
    out.push('\n');

    if super::is_forward_ref(component) {
        out.push_str(&format!(
            "const {name} = React.forwardRef(function {name}(props, ref) {{\n"
        ));
    } else {
        out.push_str(&format!("function {name}(props) {{\n"));
    }

    let refs = super::refs_of(component);
    if !refs.is_empty() {
        for r in &refs {
            let argument = r.argument.trim();
            let argument = if argument.is_empty() { "null" } else { argument };
            out.push_str(&format!("  const {} = React.useRef({argument});\n", r.name));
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
            out.push_str(&format!(
                "  const state = useLocalProxy({});\n\n",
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
                out.push_str(&indent_lines(
                    &render_node_single_root(children, is_modern),
                    4,
                ));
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
    Ok(out)
}

fn is_node_value(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.get("@type").and_then(Value::as_str) == Some("@builder.io/mitosis/node")
}

fn visit_nodes<'a>(value: &'a Value, f: &mut impl FnMut(&'a Value)) {
    match value {
        Value::Object(map) => {
            if is_node_value(value) {
                f(value);
            }
            for child in map.values() {
                visit_nodes(child, f);
            }
        }
        Value::Array(items) => {
            for item in items {
                visit_nodes(item, f);
            }
        }
        _ => {}
    }
}

fn is_valid_html_tag(name: &str) -> bool {
    matches!(
        name,
        "html"
            | "base"
            | "head"
            | "link"
            | "meta"
            | "style"
            | "title"
            | "body"
            | "address"
            | "article"
            | "aside"
            | "footer"
            | "header"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "main"
            | "nav"
            | "section"
            | "blockquote"
            | "dd"
            | "div"
            | "dl"
            | "dt"
            | "figcaption"
            | "figure"
            | "hr"
            | "li"
            | "menu"
            | "ol"
            | "p"
            | "pre"
            | "ul"
            | "a"
            | "abbr"
            | "b"
            | "bdi"
            | "bdo"
            | "br"
            | "cite"
            | "code"
            | "data"
            | "dfn"
            | "em"
            | "i"
            | "kbd"
            | "mark"
            | "q"
            | "rp"
            | "rt"
            | "ruby"
            | "s"
            | "samp"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "time"
            | "u"
            | "var"
            | "wbr"
            | "area"
            | "audio"
            | "img"
            | "map"
            | "track"
            | "video"
            | "embed"
            | "iframe"
            | "object"
            | "param"
            | "picture"
            | "portal"
            | "source"
            | "svg"
            | "math"
            | "canvas"
            | "noscript"
            | "script"
            | "del"
            | "ins"
            | "caption"
            | "col"
            | "colgroup"
            | "table"
            | "tbody"
            | "td"
            | "tfoot"
            | "th"
            | "thead"
            | "tr"
            | "button"
            | "datalist"
            | "fieldset"
            | "form"
            | "input"
            | "label"
            | "legend"
            | "meter"
            | "optgroup"
            | "option"
            | "output"
            | "progress"
            | "select"
            | "textarea"
            | "details"
            | "dialog"
            | "summary"
            | "slot"
            | "template"
    )
}

fn compact_js_text(value: &str) -> String {
    value.chars().filter(|c| !c.is_whitespace()).collect()
}

fn native_is_children(node: &Value) -> bool {
    let binding = binding_code(node, "_text").filter(|s| !s.is_empty());
    let prop = prop_str(node, "__text").filter(|s| !s.is_empty());
    let text = binding.or(prop).unwrap_or("");
    let compact = compact_js_text(text);
    matches!(
        compact.as_str(),
        "props.children" | "children" | "children()"
    )
}

fn native_is_slot_property(code: &str) -> bool {
    code.split('.')
        .nth(1)
        .map(|part| part.trim_start().starts_with("slot"))
        .unwrap_or(false)
}

fn transform_native_node(map: &mut serde_json::Map<String, Value>) {
    let name = map
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    if native_is_children(&Value::Object(map.clone())) {
        map.insert("name".to_string(), Value::String(String::new()));
    } else {
        let has_click = map
            .get("bindings")
            .and_then(Value::as_object)
            .is_some_and(|b| b.contains_key("onClick"));
        if name.to_lowercase() == name && is_valid_html_tag(&name) {
            let mapped = match name.as_str() {
                "input" => "TextInput",
                "img" => "Image",
                "a" => "TouchableOpacity",
                "button" => "Button",
                _ if has_click => "Pressable",
                _ => "View",
            };
            map.insert("name".to_string(), Value::String(mapped.to_string()));
        } else {
            let has_prop_text = map
                .get("properties")
                .and_then(Value::as_object)
                .and_then(|p| p.get("_text"))
                .and_then(Value::as_str)
                .is_some_and(|s| !s.trim().is_empty());
            let has_binding_text = map
                .get("bindings")
                .and_then(Value::as_object)
                .and_then(|b| b.get("_text"))
                .and_then(|b| b.get("code"))
                .and_then(Value::as_str)
                .is_some_and(|s| !s.trim().is_empty());
            if has_prop_text || has_binding_text {
                map.insert("name".to_string(), Value::String("Text".to_string()));
            }
        }
    }

    if let Some(props) = map.get_mut("properties").and_then(Value::as_object_mut) {
        props.remove("class");
        props.remove("className");
    }
    if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut) {
        bindings.remove("class");
        bindings.remove("className");
    }
}

fn strip_media_css_blocks(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let replacement = map
                .get("bindings")
                .and_then(Value::as_object)
                .and_then(|b| b.get("css"))
                .and_then(|b| b.get("code"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .and_then(|code| {
                    let parsed = super::css::parse_css_object(&code);
                    if parsed.has_blocks() {
                        Some(super::css::strip_css_blocks(&code))
                    } else {
                        None
                    }
                });
            if let Some(maybe_code) = replacement
                && let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut)
            {
                match maybe_code {
                    Some(code) => {
                        if let Some(binding) =
                            bindings.get_mut("css").and_then(Value::as_object_mut)
                        {
                            binding.insert("code".to_string(), Value::String(code));
                        }
                    }
                    None => {
                        bindings.remove("css");
                    }
                }
            }
            for child in map.values_mut() {
                strip_media_css_blocks(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                strip_media_css_blocks(item);
            }
        }
        _ => {}
    }
}

fn transform_native_tree(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if map.get("@type").and_then(Value::as_str) == Some("@builder.io/mitosis/node") {
                transform_native_node(map);
            }
            for child in map.values_mut() {
                transform_native_tree(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                transform_native_tree(item);
            }
        }
        _ => {}
    }
}

fn native_import_names(component: &Value) -> Vec<String> {
    let mut known = std::collections::HashSet::new();
    if let Some(imports) = component.get("imports").and_then(Value::as_array) {
        for import in imports {
            if let Some(map) = import.get("imports").and_then(Value::as_object) {
                for key in map.keys() {
                    known.insert(key.clone());
                }
            }
        }
    }
    let mut used = std::collections::HashSet::new();
    visit_nodes(component, &mut |node| {
        let has_prop_text = node
            .get("properties")
            .and_then(Value::as_object)
            .and_then(|p| p.get("_text"))
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
        let has_binding_text = node
            .get("bindings")
            .and_then(Value::as_object)
            .and_then(|b| b.get("_text"))
            .and_then(|b| b.get("code"))
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
        if has_prop_text || has_binding_text {
            used.insert("Text".to_string());
        }
        let has_props = |key: &str| {
            node.get("properties")
                .and_then(Value::as_object)
                .is_some_and(|p| p.contains_key(key))
                || node
                    .get("bindings")
                    .and_then(Value::as_object)
                    .is_some_and(|b| b.contains_key(key))
        };
        if has_props("style") {
            used.insert("StyleSheet".to_string());
        }
        if node.get("name").and_then(Value::as_str) == Some("TouchableOpacity")
            && has_props("href")
        {
            used.insert("Linking".to_string());
        }
        if let Some(name) = node.get("name").and_then(Value::as_str) {
            used.insert(name.to_string());
        }
    });
    [
        "FlatList",
        "ScrollView",
        "View",
        "StyleSheet",
        "Image",
        "Text",
        "Pressable",
        "TextInput",
        "TouchableOpacity",
        "Button",
        "Linking",
    ]
    .into_iter()
    .filter(|name| used.contains(*name) && !known.contains(*name))
    .map(str::to_string)
    .collect()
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
    /// Then it stays on `useLocalProxy`, but **with a declared import**.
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

fn emit_effect(out: &mut String, lines: &[String], deps: &str) {
    out.push_str("  useEffect(() => {\n");
    for line in lines {
        out.push_str(&format!("    {line}\n"));
    }
    out.push_str(&format!("  }}, {deps});\n\n"));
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

fn native_is_text_node(node: &Value) -> bool {
    prop_str(node, "_text").is_some_and(|s| !s.is_empty())
        || node
            .get("bindings")
            .and_then(Value::as_object)
            .is_some_and(|b| b.contains_key("_text"))
}

fn native_text_content(text: &str) -> String {
    if text.contains('\n') {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        text.to_string()
    }
}

fn render_node(node: &Value, indent: usize, modern: bool) -> String {
    render_node_ex(node, indent, false, modern)
}

fn render_node_ex(node: &Value, indent: usize, is_root: bool, modern: bool) -> String {
    let pad = " ".repeat(indent);

    // Text nodes: React Native needs a <Text> element for text content.
    if let Some(text) = prop_str(node, "_text")
        && !text.is_empty()
    {
        if text.trim().is_empty() {
            return format!("{pad}{text}");
        }
        return format!("{pad}<Text>{}</Text>", native_text_content(text));
    }
    if let Some(code) = binding_code(node, "_text")
        && !code.is_empty()
    {
        let converted = convert_quotes(code.trim());
        if native_is_children(node) || native_is_slot_property(code) {
            return format!("{pad}{{{converted}}}");
        }
        return format!("{pad}<Text>{{{converted}}}</Text>");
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
                if children.len() == 1 && !native_is_text_node(&children[0]) {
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
                    return render_node(&child, indent, modern);
                }
                let key_code = binding_code(node, "key")
                    .map(str::to_string)
                    .or_else(|| prop_str(node, "key").map(str::to_string))
                    .unwrap_or_default();
                let parts: Vec<String> = children
                    .iter()
                    .map(|child| render_node(child, indent + 2, modern))
                    .collect();
                return format!(
                    "{pad}<React.Fragment key={{{}}}>\n{}\n{pad}</React.Fragment>",
                    convert_quotes(key_code.trim()),
                    parts.join("\n")
                );
            }
            let wrap = children.len() != 1
                || (children.len() == 1 && native_is_text_node(&children[0]));
            if !wrap && children.len() == 1 {
                return render_node(&children[0], indent, modern);
            }
            let parts: Vec<String> = children
                .iter()
                .map(|child| render_node(child, indent + 2, modern))
                .collect();
            return format!("{pad}<>\n{}\n{pad}</>", parts.join("\n"));
        }
        _ => {}
    }

    let attrs = collect_attrs(node, modern);
    let children = children_of(node);
    let is_self_closing = children.is_empty();

    let attr_inlines: Vec<Option<String>> = attrs.iter().map(|a| a.inline()).collect();
    let all_attrs_inline = attr_inlines.iter().all(|a| a.is_some());
    let attrs_inline_joined = attr_inlines
        .iter()
        .filter_map(|a| a.clone())
        .collect::<Vec<_>>()
        .join(" ");

    let open_inline = if attrs_inline_joined.is_empty() {
        format!("<{name}>")
    } else {
        format!("<{name} {attrs_inline_joined}>")
    };
    let self_open_inline = if attrs_inline_joined.is_empty() {
        format!("<{name} />")
    } else {
        format!("<{name} {attrs_inline_joined} />")
    };

    let mut inline_candidate: Option<String> = None;
    if all_attrs_inline && is_self_closing {
        inline_candidate = Some(self_open_inline.clone());
    } else if all_attrs_inline && children.len() == 1 {
        let child_inline = render_node(&children[0], 0, modern);
        if !child_inline.contains('\n') && child_inline.trim_start().starts_with('{') {
            inline_candidate = Some(format!("{open_inline}{child_inline}</{name}>"));
        }
    }

    if let Some(candidate) = &inline_candidate
        && indent + candidate.len() <= 80
        && !candidate.contains('\n')
    {
        return format!("{pad}{candidate}");
    }

    let open_inline_len = indent + open_inline.len();
    let attrs_multiline = !all_attrs_inline
        || (attrs.len() > 1 && open_inline_len > 80);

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
    out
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
                let args_str = args.join(",");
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
                let event_name = if key == "onClick" { "onPress" } else { key.as_str() };
                event_bindings.push(Attr {
                    name: event_name.to_string(),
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

fn render_slot(node: &Value, indent: usize, modern: bool) -> String {
    let pad = " ".repeat(indent);
    let slot_name = binding_code(node, "name")
        .map(str::to_string)
        .or_else(|| prop_str(node, "name").map(str::to_string));
    let prop = match slot_name {
        Some(raw) => {
            let raw = convert_quotes(raw.trim());
            if raw.starts_with("props.") {
                raw
            } else {
                format!("props.{raw}")
            }
        }
        None => "props.children".to_string(),
    };
    let children = children_of(node);
    if children.is_empty() {
        return format!("{pad}<>{{{prop}}}</>");
    }
    let fallback = children
        .iter()
        .map(|child| render_node(child, indent + 4, modern))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{pad}<>\n{pad}  {{{prop} || (\n{fallback}\n{pad}  )}}\n{pad}</>"
    )
}

fn is_empty_text_node(node: &Value) -> bool {
    prop_str(node, "_text").is_some_and(|s| s.trim().is_empty())
}

fn render_show_branch(value: &Value, indent: usize, modern: bool) -> String {
    match value {
        Value::Array(items) => items
            .iter()
            .filter(|child| !is_empty_text_node(child))
            .map(|child| render_node(child, indent, modern))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => render_node(value, indent, modern),
    }
}

fn show_else_wrap(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            let len = map
                .get("children")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            len != 1 || map.get("name").and_then(Value::as_str) == Some("For")
        }
        Value::Array(items) => items.len() != 1,
        _ => false,
    }
}

fn render_show(node: &Value, indent: usize, is_root: bool, modern: bool) -> String {
    let pad = " ".repeat(indent);
    let when = binding_code(node, "when")
        .map(|s| convert_quotes(s.trim()))
        .unwrap_or_else(|| "false".to_string());
    let raw_children = children_of(node);
    let children: Vec<&Value> = raw_children
        .iter()
        .filter(|child| !is_empty_text_node(child))
        .collect();
    let is_root_text = children.len() == 1 && native_is_text_node(children[0]);
    let wrap = raw_children.len() != 1
        || is_root_text
        || is_root
        || (children.len() == 1
            && matches!(
                children[0].get("name").and_then(Value::as_str).unwrap_or(""),
                "For" | "Show"
            ));
    let body = children
        .iter()
        .map(|child| render_node(child, 0, modern))
        .collect::<Vec<_>>()
        .join("\n");
    let consequent = if wrap {
        format!("<>\n{}\n</>", body)
    } else {
        body
    };
    let else_value = node.get("meta").and_then(|m| m.get("else"));

    if let Some(alt) = else_value
        && !alt.is_null()
    {
        let alt_body = match alt {
            Value::Array(_) => render_show_branch(alt, 0, modern),
            _ => render_node(alt, 0, modern),
        };
        let alternate = if show_else_wrap(alt) {
            format!("<>\n{}\n</>", alt_body)
        } else {
            alt_body
        };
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

    if !consequent.contains('\n') {
        let expr = format!("{{{when} ? {consequent} : null}}");
        if indent + expr.len() <= 80 {
            return format!("{pad}{expr}");
        }
    }
    let cons_indented = indent_lines(&consequent, indent + 2);
    format!(
        "{pad}{{{when} ? (\n{cons_indented}\n{pad}) : null}}"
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

    let children: Vec<&Value> = children_of(node)
        .iter()
        .filter(|child| !is_empty_text_node(child))
        .collect();
    let wrap = children.len() != 1;
    let mut parts = Vec::new();
    if wrap {
        parts.push(format!("{pad}  <>"));
        for child in &children {
            parts.push(render_node(child, indent + 4, modern));
        }
        parts.push(format!("{pad}  </>"));
    } else {
        for child in &children {
            parts.push(render_node(child, indent + 2, modern));
        }
    }
    let body = parts.join("\n");
    let map_head = format!("{{{}?.map(({}) => (", each, args_str);
    if indent + map_head.len() > 80 {
        let broken = break_react_chain(&each);
        return format!(
            "{pad}{{{}\n?.map(({}) => (\n{}\n{pad}))}}",
            broken,
            args_str,
            body
        );
    }
    format!(
        "{pad}{map_head}\n{}\n{pad}))}}",
        body
    )
}

#[cfg(test)]
mod tests {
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
            let out = generate(&ir, "testdata/challenges/fragment-keyed.lite.tsx", options).unwrap();
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(out.contains("<View key={`key-${option}`}>"), "{out}");
            assert!(out.contains("<Text>{option}</Text>"), "{out}");
            assert_eq!(out.matches("key={`key-${option}`}").count(), 1, "{out}");
        }
    }

    #[test]
    fn unkeyed_fragment_behavior_is_unchanged() {
        let ir = crate::build(
            r#"import { For, Fragment } from '@builder.io/mitosis';
export default function UnkeyedFragment(props) {
  return (
    <For each={props.items}>
      {(option) => (
        <Fragment>
          <div>{option}</div>
        </Fragment>
      )}
    </For>
  );
}"#,
        )
        .expect("valid component");
        for options in [
            crate::codegen::Options::COMPAT,
            crate::codegen::Options::MODERN,
        ] {
            let out = generate(&ir, "unkeyed-fragment.lite.tsx", options).unwrap();
            assert!(!out.contains("<Fragment"), "{out}");
            assert!(out.contains("<View>"), "{out}");
            assert!(out.contains("<Text>{option}</Text>"), "{out}");
            assert!(!out.contains("key="), "{out}");
        }
    }
}
