//! IR → target code. Dispatch belongs here, the generators live in the sibling files.
//!
//! Seam: `generate(target, &component, path, options) -> Result<String, String>`
mod alpine;
mod css;
mod liquid;
mod marko;
mod mitosis;
mod preact;
mod react_native;
mod rsc;
mod swift;
mod taro;
mod template;
mod types;
mod webcomponent;
/// All targets known to this compiler — the single source of truth. CLI, Component and the
/// validator read them here so they don't have to grow separately in three places.
pub const TARGETS: &[&str] = &[
    "react", "svelte", "vue", "html", "solid", "angular", "qwik", "stencil", "lit",
    "preact", "rsc", "webcomponent", "customElement", "alpine", "liquid", "marko", "taro",
    "mitosis", "template", "swift", "reactNative",
];

mod angular;
mod html;
mod lit;
mod qwik;
mod react;
mod solid;
mod svelte;
mod stencil;
mod vue;

use serde_json::Value;

/// Output mode.
///
/// `modern` (default): cleaner code — no Builder.io artifacts, no hidden
/// runtime dependencies, tidier formatting.
/// `modern == false`: byte-exact like the original CLI. This is compatibility mode and
/// the basis of the byte gate; it also reproduces the original's quirks.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub modern: bool,
    /// TypeScript artifact requested: the emitted component is a `.tsx`/`.ts`, so it
    /// must carry the prop declarations itself. Without this the component stays
    /// type-free and the `.d.ts` sidecar is the typed surface (`.jsx` + `.d.ts`
    /// resolves to the declaration, `.tsx` + `.d.ts` would not).
    pub types: bool,
}

impl Options {
    pub const MODERN: Self = Self {
        modern: true,
        types: false,
    };
    pub const COMPAT: Self = Self {
        modern: false,
        types: false,
    };

    /// Same mode, emitting a typed component (`props: <Name>Props`).
    pub fn with_types(self, types: bool) -> Self {
        Self { types, ..self }
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::MODERN
    }
}

/// Targets that can write a `.d.ts` prop-type sidecar today.
///
/// React, Solid, Vue, Svelte and Angular carry the prop declaration; a caller asking
/// for types on any other target gets an error naming it instead of silence.
pub fn supports_type_sidecar(target: &str) -> bool {
    matches!(target, "react" | "solid" | "vue" | "svelte" | "angular")
}

/// Whether a target can carry prop types inline in its component file whenever
/// types are requested (the SFC/template targets). React and Solid need
/// `typescript: true` to switch from `.jsx` to `.tsx` first.
pub fn types_inline_in_target(target: &str) -> bool {
    matches!(target, "vue" | "svelte" | "angular")
}

/// The `.d.ts` declaration for one component and target.
///
/// `path` is the source path (`src/card.lite.tsx`); it appears in the header so the
/// generated file says where it came from. The declaration is a sidecar artifact —
/// never part of the target's own output, so `--compat` bytes are unaffected.
pub fn generate_types(target: &str, component: &Value, path: &str) -> Result<String, String> {
    if component.get("@type").and_then(Value::as_str) == Some("@builder.io/mitosis/context") {
        return Err(format!(
            "context modules have no props, so there is no type sidecar to emit for {target}"
        ));
    }
    if !supports_type_sidecar(target) {
        return Err(format!(
            "prop-type sidecars are not implemented for target \"{target}\" (supported: react, solid, vue, svelte, angular)"
        ));
    }
    Ok(types::emit_declaration_for(target, component, path))
}

/// The sidecar path for a component output: `src/card.lite.tsx` → `src/card.d.ts`.
pub fn type_sidecar_path(rel: &str) -> String {
    for suffix in [
        ".lite.tsx", ".lite.jsx", ".lite.ts", ".lite", ".tsx", ".jsx", ".ts", ".js", ".vue",
        ".svelte",
    ] {
        if let Some(stem) = rel.strip_suffix(suffix) {
            return format!("{stem}.d.ts");
        }
    }
    format!("{rel}.d.ts")
}


/// Extension that the project build writes for a component in each target.
pub(crate) fn component_extension(target: &str) -> &'static str {
    match target {
        "react" | "solid" => ".jsx",
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
        "angular" => ".ts",
        _ => ".js",
    }
}

/// Rewrites relative component imports in standard mode to the file actually
/// generated. Package imports and relative imports with another extension
/// (e.g. `./x.css`) are left untouched; in compatibility mode everything stays
/// byte-identical to the original CLI.
pub(crate) fn rewrite_import_path(path: &str, target: &str, modern: bool) -> String {
    if !modern || !(path.starts_with("./") || path.starts_with("../")) {
        return path.to_string();
    }
    // Context modules are emitted as plain JS modules for every target.
    if path.contains(".context.lite") {
        for suffix in [".lite.tsx", ".lite.jsx", ".lite.ts", ".lite"] {
            if let Some(stem) = path.strip_suffix(suffix) {
                return format!("{stem}.js");
            }
        }
    }
    for suffix in [".lite.tsx", ".lite.jsx", ".lite.ts", ".lite"] {
        if let Some(stem) = path.strip_suffix(suffix) {
            return format!("{stem}{}", component_extension(target));
        }
    }
    let file_name = path.rsplit('/').next().unwrap_or(path);
    if !file_name.contains('.') {
        return format!("{path}{}", component_extension(target));
    }
    path.to_string()
}

/// Additional import forms from the IR (side effect, re-export). In
/// compatibility mode they are not emitted, just like in the original.
pub(crate) fn render_extra_import(import: &Value, target: &str, modern: bool) -> Option<String> {
    if !modern {
        return None;
    }
    let kind = import.get("kind").and_then(Value::as_str)?;
    let raw_path = import.get("path").and_then(Value::as_str).unwrap_or("");
    let path = rewrite_import_path(raw_path, target, true);
    match kind {
        "sideEffect" => Some(format!("import \"{path}\";")),
        "exportAll" => {
            if let Some(ns) = import.get("exported").and_then(Value::as_str) {
                Some(format!("export * as {ns} from \"{path}\";"))
            } else {
                Some(format!("export * from \"{path}\";"))
            }
        }
        "export" => {
            let mut specs = Vec::new();
            for spec in import
                .get("reexports")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let local = spec.get("local").and_then(Value::as_str).unwrap_or("");
                let exported = spec.get("exported").and_then(Value::as_str).unwrap_or(local);
                if local == exported {
                    specs.push(local.to_string());
                } else {
                    specs.push(format!("{local} as {exported}"));
                }
            }
            if specs.is_empty() {
                None
            } else {
                Some(format!("export {{ {} }} from \"{path}\";", specs.join(", ")))
            }
        }
        _ => None,
    }
}

fn resolve_target_blocks(target: &str, component: &Value) -> Result<Value, String> {
        let mut resolved = component.clone();
        let Some(blocks) = component.get("targetBlocks").and_then(Value::as_object) else {
            return Ok(resolved);
        };
        if blocks.is_empty() {
            if let Some(map) = resolved.as_object_mut() {
                map.remove("targetBlocks");
            }
            return Ok(resolved);
        }
        let blocks = blocks.clone();
        if let Some(map) = resolved.as_object_mut() {
            map.remove("targetBlocks");
        }

        let mut generic_replacements: Vec<(String, String)> = Vec::new();
        let mut quoted_replacements: Vec<(String, String)> = Vec::new();
        for (id, block) in &blocks {
            let branch = block.get(target).or_else(|| block.get("default"));
            let code = match branch.and_then(|b| b.get("code")).and_then(Value::as_str) {
                Some(code) => code.to_string(),
                None => {
                    let requires_default = block
                        .get("settings")
                        .and_then(|settings| settings.get("requiresDefault"))
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                    if requires_default {
                        let name = component
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("component");
                        return Err(format!(
                            "Could not find `useTarget()` value in \"{name}\" for target \"{target}\", and no default value was set."
                        ));
                    }
                    String::new()
                }
            };
            let marker = format!("USE_TARGET_BLOCK_{id}");
            quoted_replacements.push((format!("\"{marker}\""), code.clone()));
            quoted_replacements.push((format!("'{marker}'"), code.clone()));
            generic_replacements.push((marker, code));
        }
        generic_replacements.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
        let mut replacements = quoted_replacements;
        replacements.extend(generic_replacements);
        replace_in_value(&mut resolved, &replacements);
        Ok(resolved)
    }

    fn replace_in_value(value: &mut Value, replacements: &[(String, String)]) {
        match value {
            Value::Object(map) => {
                for (key, val) in map.iter_mut() {
                    if key == "targetBlocks" {
                        continue;
                    }
                    replace_in_value(val, replacements);
                }
            }
            Value::Array(items) => {
                for item in items {
                    replace_in_value(item, replacements);
                }
            }
            Value::String(text) => {
                for (needle, replacement) in replacements {
                    if text.contains(needle.as_str()) {
                        *text = text.replace(needle.as_str(), replacement);
                    }
                }
            }
            _ => {}
        }
    }

pub(crate) struct RefEntry {
    pub name: String,
    pub argument: String,
    pub type_parameter: Option<String>,
}

pub(crate) fn refs_of(component: &Value) -> Vec<RefEntry> {
    let Some(refs) = component.get("refs").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, entry) in refs {
        let argument = entry
            .get("argument")
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_string();
        let type_parameter = entry
            .get("typeParameter")
            .and_then(Value::as_str)
            .map(str::to_string);
        out.push(RefEntry {
            name: name.clone(),
            argument,
            type_parameter,
        });
    }
    out
}

pub(crate) fn is_forward_ref(component: &Value) -> bool {
    component
        .get("forwardRef")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Rewrites `name.current` (and `name?.current`) to the target expression supplied
/// for `name`, leaving property accesses, strings and comments untouched.
pub(crate) fn rewrite_ref_members(code: &str, replacements: &[(String, String)]) -> String {
    if replacements.is_empty() {
        return code.to_string();
    }
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len());
    let mut i = 0usize;
    let mut prev_non_ws = '\0';
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' || c == '`' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                    continue;
                }
                if ch == quote {
                    break;
                }
            }
            prev_non_ws = quote;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\n' {
                    break;
                }
            }
            prev_non_ws = '\n';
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
            if prev_non_ws != '.'
                && let Some((_, replacement)) =
                    replacements.iter().find(|(name, _)| name == &word)
            {
                let mut j = i;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                let mut k = j;
                if chars.get(k) == Some(&'?') {
                    k += 1;
                    while k < chars.len() && chars[k].is_whitespace() {
                        k += 1;
                    }
                }
                if chars.get(k) == Some(&'.') {
                    let mut m = k + 1;
                    while m < chars.len() && chars[m].is_whitespace() {
                        m += 1;
                    }
                    let member_start = m;
                    while m < chars.len()
                        && (chars[m].is_ascii_alphanumeric()
                            || chars[m] == '_'
                            || chars[m] == '$')
                    {
                        m += 1;
                    }
                    let member: String = chars[member_start..m].iter().collect();
                    if member == "current" {
                        out.push_str(replacement);
                        i = m;
                        prev_non_ws = replacement.chars().last().unwrap_or(')');
                        continue;
                    }
                }
            }
            out.push_str(&word);
            prev_non_ws = word.chars().last().unwrap_or('\0');
            continue;
        }
        out.push(c);
        if !c.is_whitespace() {
            prev_non_ws = c;
        }
        i += 1;
    }
    out
}

pub(crate) fn walk_code_strings(value: &mut Value, f: &mut impl FnMut(&mut String)) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(code)) = map.get_mut("code") {
                f(code);
            }
            if let Some(Value::String(deps)) = map.get_mut("deps") {
                f(deps);
            }
            if let Some(Value::Array(items)) = map.get_mut("depsArray") {
                for item in items {
                    if let Value::String(code) = item {
                        f(code);
                    }
                }
            }
            for (key, val) in map.iter_mut() {
                if key == "code" || key == "deps" || key == "depsArray" {
                    continue;
                }
                walk_code_strings(val, f);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_code_strings(item, f);
            }
        }
        _ => {}
    }
}

pub(crate) fn rewrite_bindings(value: &mut Value, f: &mut impl FnMut(&str, &str) -> String) {
    match value {
        Value::Object(map) => {
            if let Some(bindings) = map.get_mut("bindings").and_then(Value::as_object_mut) {
                for (key, val) in bindings.iter_mut() {
                    if let Some(code) = val.get("code").and_then(Value::as_str) {
                        let new_code = f(key, code);
                        if new_code != code
                            && let Some(obj) = val.as_object_mut()
                        {
                            obj.insert("code".to_string(), Value::String(new_code));
                        }
                    }
                }
            }
            for (key, val) in map.iter_mut() {
                if key == "bindings" {
                    continue;
                }
                rewrite_bindings(val, f);
            }
        }
        Value::Array(items) => {
            for item in items {
                rewrite_bindings(item, f);
            }
        }
        _ => {}
    }
}

fn is_context_module(component: &Value) -> bool {
    component.get("@type").and_then(Value::as_str) == Some("@builder.io/mitosis/context")
}

fn dedent_context_code(code: &str) -> String {
    let trimmed = code.trim();
    let lines: Vec<&str> = trimmed.lines().collect();
    if lines.len() <= 1 {
        return trimmed.to_string();
    }
    let indent = lines
        .iter()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|c| c.is_whitespace()).count())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                line.trim_end().to_string()
            } else if line.trim().is_empty() {
                String::new()
            } else {
                line.get(indent..).unwrap_or(line).trim_end().to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_context_key(key: &str) -> String {
    let mut chars = key.chars();
    let valid = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if valid {
        key.to_string()
    } else {
        format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

pub(crate) fn render_context_object(context: &Value) -> Result<String, String> {
    if context.get("type").and_then(Value::as_str) == Some("reactive") {
        return Err(
            "reactive context modules are not supported: createContext option reactive: true is not emitted consistently across targets"
                .to_string(),
        );
    }
    let value = context
        .get("value")
        .and_then(Value::as_object)
        .ok_or_else(|| "context module has no value object".to_string())?;
    if value.is_empty() {
        return Ok("{}".to_string());
    }
    let mut entries = Vec::new();
    for (key, entry) in value {
        let kind = entry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("property");
        let code = entry
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("undefined");
        let rendered = dedent_context_code(code);
        let rendered = match kind {
            "getter" | "method" | "setter" => rendered,
            _ => format!("{}: {}", render_context_key(key), rendered),
        };
        entries.push(rendered);
    }
    let body = entries
        .iter()
        .map(|entry| {
            entry
                .lines()
                .map(|line| format!("  {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect::<Vec<_>>()
        .join(",\n");
    Ok(format!("{{\n{body},\n}}"))
}

fn context_name_from_path(path: &str) -> Option<String> {
    let base = path.rsplit(['/', '\\']).next()?;
    if !base.contains(".context.") {
        return None;
    }
    let stem = base.split('.').next()?;
    let mut out = String::new();
    let mut upper = true;
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() {
            if upper {
                out.push(c.to_ascii_uppercase());
                upper = false;
            } else {
                out.push(c);
            }
        } else {
            upper = true;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// How one target treats a `<X.Provider value>` element carried by the IR.
///
/// The builder keeps the JSX member tag as an ordinary node named `X.Provider`,
/// so every generator meets it. Three outcomes are honest; silence is not:
/// the same JSX the input uses, a translation into the target's own context
/// API, or a compile error naming the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProviderSupport {
    /// The target consumes the same JSX: React, React Native, Preact, RSC,
    /// Taro, Solid and Mitosis all read `<X.Provider>` as a real construct.
    Passthrough,
    /// The root provider is rewritten into the target's own context API.
    Translated,
    /// No way to provide context; generation must fail with a reason.
    Unsupported(&'static str),
}

/// The one place that decides the per-target outcome, shared by `generate` and
/// the matrix test so the two can never disagree.
pub(crate) fn provider_support(target: &str) -> ProviderSupport {
    use ProviderSupport::{Passthrough, Translated, Unsupported};
    match target {
        "react" | "reactNative" | "preact" | "rsc" | "taro" | "solid" | "mitosis" => Passthrough,
        "svelte" | "vue" | "qwik" => Translated,
        "html" => {
            Unsupported("the generated HTML has no runtime context — pass the value through props")
        }
        "angular" => Unsupported("use dependency injection instead of a provider element"),
        "stencil" => {
            Unsupported("stencil has no context provider — pass the value through props")
        }
        "lit" => Unsupported(
            "lit has no core context API — use @lit/context or pass the value through props",
        ),
        "alpine" => Unsupported("use Alpine.store instead of a provider element"),
        "liquid" => {
            Unsupported("liquid templates have no context API — pass the value through props")
        }
        "marko" => Unsupported("marko has no context provider — pass the value through props"),
        "template" => {
            Unsupported("the template target has no context API — pass the value through props")
        }
        "swift" => Unsupported(
            "swiftui environment values are not emitted yet — pass the value through props",
        ),
        "webcomponent" | "customElement" => Unsupported(
            "the web component target has no provided context — pass the value through props",
        ),
        _ => Unsupported("this target has no context provider — pass the value through props"),
    }
}

/// `<X.Provider>` → `X`, and only for a single member segment so that a dotted
/// tag such as `<a.b.Provider>` is not mistaken for a context.
fn provider_context_name(node: &Value) -> Option<String> {
    let name = node.get("name").and_then(Value::as_str)?;
    let context = name.strip_suffix(".Provider")?;
    let mut chars = context.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase()
        || context.contains('.')
        || !context.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
    {
        return None;
    }
    Some(context.to_string())
}

fn collect_provider_names(nodes: &[Value], out: &mut Vec<String>) {
    for node in nodes {
        if let Some(context) = provider_context_name(node) {
            out.push(context);
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            collect_provider_names(children, out);
        }
        if let Some(alt) = node.get("meta").and_then(|m| m.get("else")) {
            collect_provider_names(std::slice::from_ref(alt), out);
        }
    }
}

/// The `value` of a provider node as the expression the context machinery
/// understands: the parsed binding when present, otherwise the static attribute.
fn provider_value(node: &Value) -> Option<Value> {
    if let Some(binding) = node
        .get("bindings")
        .and_then(Value::as_object)
        .and_then(|b| b.get("value"))
    {
        return Some(binding.clone());
    }
    let value = node.get("properties").and_then(Value::as_object)?.get("value")?;
    let code = match value {
        Value::String(s) => Value::String(s.clone()).to_string(),
        other => other.to_string(),
    };
    let mut map = serde_json::Map::new();
    map.insert("code".to_string(), Value::String(code));
    Some(Value::Object(map))
}

/// Rewrites a root `<X.Provider value>` into `context.set` for targets whose
/// generator already emits a real context API, and reports the targets that
/// cannot. `Ok(None)` means "leave the component exactly as it is".
fn apply_context_provider(target: &str, component: &Value) -> Result<Option<Value>, String> {
    // Unknown targets keep the shared "unknown target" error from the dispatch.
    if !TARGETS.contains(&target) {
        return Ok(None);
    }
    let children = component
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut names = Vec::new();
    collect_provider_names(children, &mut names);
    let Some(first) = names.first() else {
        return Ok(None);
    };
    match provider_support(target) {
        ProviderSupport::Passthrough => {
            if target == "mitosis" {
                // Mitosis source keeps the provider tag, but the consumer next to
                // it must be carried too or the emitted component reads an
                // undeclared variable. Marked so a plain `useContext` fixture
                // still reproduces the original byte-for-byte.
                let mut effective = component.clone();
                if let Some(map) = effective.as_object_mut() {
                    map.insert("fromProvider".to_string(), Value::Bool(true));
                }
                return Ok(Some(effective));
            }
            Ok(None)
        }
        ProviderSupport::Unsupported(reason) => Err(format!(
            "context provider <{first}.Provider> is not portable to {target}; {reason}"
        )),
        ProviderSupport::Translated => {
            if names.len() > 1 {
                return Err(format!(
                    "context provider <{first}.Provider> appears more than once and is not \
                     portable to {target} as nested providers; translate at most one root \
                     <{first}.Provider> per component."
                ));
            }
            if children.len() != 1 || provider_context_name(&children[0]).is_none() {
                return Err(format!(
                    "context provider <{first}.Provider> is not portable to {target} outside the \
                     component root; make <{first}.Provider> the single root element of the component."
                ));
            }
            let node = &children[0];
            let value = provider_value(node).ok_or_else(|| {
                format!(
                    "context provider <{first}.Provider> has no value attribute to translate \
                     for {target}"
                )
            })?;
            let mut effective = component.clone();
            let map = effective
                .as_object_mut()
                .ok_or_else(|| "component IR is not an object".to_string())?;
            let context = map
                .entry("context")
                .or_insert_with(|| {
                    Value::Object(serde_json::Map::from_iter([
                        ("get".to_string(), Value::Object(serde_json::Map::new())),
                        ("set".to_string(), Value::Object(serde_json::Map::new())),
                    ]))
                })
                .as_object_mut()
                .ok_or_else(|| "component context IR is not an object".to_string())?;
            let set = context
                .entry("set")
                .or_insert_with(|| Value::Object(serde_json::Map::new()))
                .as_object_mut()
                .ok_or_else(|| "component context.set IR is not an object".to_string())?;
            let mut entry = serde_json::Map::new();
            entry.insert("name".to_string(), Value::String(first.clone()));
            entry.insert("value".to_string(), value);
            // Marks this entry as moved from a provider element: a target that
            // reads script-level context values can normalise the moved
            // expression (Vue compat: `props.x` → `this.x`) without changing
            // the output for a hand-written `setContext`.
            entry.insert("fromProvider".to_string(), Value::Bool(true));
            if let Some(existing) = set.get(first.as_str()) {
                // Same context provided twice: the element is the more specific
                // value, so it replaces the setContext value.
                if existing.get("name").and_then(Value::as_str) != Some(first.as_str()) {
                    return Err(format!(
                        "component provides more than one context and {target} can only emit \
                         one provider per component"
                    ));
                }
            } else if !set.is_empty() {
                return Err(format!(
                    "component provides more than one context and {target} can only emit one \
                     provider per component"
                ));
            }
            set.insert(first.clone(), Value::Object(entry));
            let inner = node
                .get("children")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            map.insert("children".to_string(), Value::Array(inner));
            Ok(Some(effective))
        }
    }
}

pub fn generate(
    target: &str,
    component: &Value,
    path: &str,
    options: Options,
) -> Result<String, String> {
    if is_context_module(component) {
        let mut effective = component.clone();
        if let Some(name) = context_name_from_path(path)
            && let Some(map) = effective.as_object_mut()
        {
            map.insert("name".to_string(), Value::String(name));
        }
        let context = &effective;
        return match target {
            "react" => react::generate_context(context),
            "solid" => solid::generate_context(context),
            "svelte" => svelte::generate_context(context),
            "vue" => vue::generate_context(context),
            "html" => html::generate_context(context),
            other => Err(format!(
                "context modules are not supported for target \"{other}\" (supported: react, solid, svelte, vue; html emits a no-op placeholder)"
            )),
        };
    }
    let resolved = resolve_target_blocks(target, component)?;
    // A `<X.Provider>` element must either be translated into the target's own
    // context API or rejected with the target named — never emitted as a tag that
    // means nothing there.
    let provider_component;
    let resolved = match apply_context_provider(target, &resolved)? {
        Some(effective) => {
            provider_component = effective;
            &provider_component
        }
        None => &resolved,
    };
    let component = resolved;
    match target {
        "react" => Ok(react::generate(component, path, options)),
        "svelte" => Ok(svelte::generate(component, path, options)),
        "vue" => Ok(vue::generate(component, path, options)),
        "html" => Ok(html::generate(component, path, options)),
        "solid" => Ok(solid::generate(component, path, options)),
        "angular" => angular::generate(component, path, options),
        "qwik" => qwik::generate(component, path, options),
        "stencil" => stencil::generate(component, path, options),
        "lit" => lit::generate(component, path, options),
        "alpine" => alpine::generate(component, path, options),
        // The original emits exactly the same output for customElement as for webcomponent
        // (measured: identical). So this is an alias instead of a second generator.
        "customElement" => webcomponent::generate(component, path, options),
        "liquid" => liquid::generate(component, path, options),
        "marko" => marko::generate(component, path, options),
        "mitosis" => mitosis::generate(component, path, options),
        "preact" => preact::generate(component, path, options),
        "reactNative" => react_native::generate(component, path, options),
        "rsc" => rsc::generate(component, path, options),
        "swift" => swift::generate(component, path, options),
        "taro" => taro::generate(component, path, options),
        "template" => template::generate(component, path, options),
        "webcomponent" => webcomponent::generate(component, path, options),
        other => Err(format!(
            "unknown target: {other} (known: react, svelte, vue, html, solid, angular, qwik, stencil, lit, alpine, customElement, liquid, marko, mitosis, preact, reactNative, rsc, swift, taro, template, webcomponent)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build;

    const TARGET_SOURCE: &str = r#"import { useStore, useTarget } from '@builder.io/mitosis';

export default function TargetBox() {
    const state = useStore({
        get label() {
            const value = useTarget({
                react: 'React branch',
                vue: 'Vue branch',
                default: 'Default branch',
            });
            return value;
        },
    });

    return <div>{state.label}</div>;
}"#;

    fn render(source: &str, target: &str) -> String {
        let component = build(source).expect("valid component");
        generate(target, &component, "use-target.lite.tsx", Options::COMPAT).expect("generation")
    }

    #[test]
    fn use_target_selects_the_matching_branch_per_target() {
        let component = build(TARGET_SOURCE).expect("valid component");
        assert!(component.get("targetBlocks").is_some());

        let react = render(TARGET_SOURCE, "react");
        assert!(react.contains("React branch"), "{react}");
        assert!(!react.contains("Vue branch"), "{react}");
        assert!(!react.contains("Default branch"), "{react}");

        let vue = render(TARGET_SOURCE, "vue");
        assert!(vue.contains("Vue branch"), "{vue}");
        assert!(!vue.contains("React branch"), "{vue}");
        assert!(!vue.contains("Default branch"), "{vue}");
    }

    #[test]
    fn use_target_falls_back_to_default_for_unlisted_targets() {
        let solid = render(TARGET_SOURCE, "solid");
        assert!(solid.contains("Default branch"), "{solid}");
        assert!(!solid.contains("React branch"), "{solid}");
        assert!(!solid.contains("Vue branch"), "{solid}");

        let svelte = render(TARGET_SOURCE, "svelte");
        assert!(svelte.contains("Default branch"), "{svelte}");
        assert!(!svelte.contains("React branch"), "{svelte}");
        assert!(!svelte.contains("Vue branch"), "{svelte}");
    }

    #[test]
    fn use_target_in_function_body_inlines_the_selected_branch() {
        let source = r#"import { onMount, useTarget } from '@builder.io/mitosis';

export default function TargetHook() {
    onMount(() => {
        useTarget({
            react: () => { console.log('react hook'); },
            vue: () => { console.log('vue hook'); },
            default: () => { console.log('default hook'); },
        });
    });
    return <div>ok</div>;
}"#;
        let react = render(source, "react");
        assert!(react.contains("react hook"), "{react}");
        assert!(!react.contains("vue hook"), "{react}");
        assert!(!react.contains("default hook"), "{react}");

        let solid = render(source, "solid");
        assert!(solid.contains("default hook"), "{solid}");
        assert!(!solid.contains("react hook"), "{solid}");
    }

    #[test]
    fn use_target_top_level_binding_resolves_per_target() {
        let source = r#"import { useTarget } from '@builder.io/mitosis';

export default function TargetBinding() {
    const label = useTarget({ react: 'React binding', vue: 'Vue binding', default: 'Default binding' });
    return <div>{label}</div>;
}"#;
        let react = render(source, "react");
        assert!(react.contains("React binding"), "{react}");
        assert!(!react.contains("Vue binding"), "{react}");

        let html = render(source, "html");
        assert!(html.contains("Default binding"), "{html}");
        assert!(!html.contains("React binding"), "{html}");
    }

    #[test]
    fn use_target_without_default_rejects_unlisted_target() {
        let source = r#"import { useStore, useTarget } from '@builder.io/mitosis';

export default function TargetOnly() {
    const state = useStore({
        get label() {
            const value = useTarget({ react: 'R', vue: 'V' });
            return value;
        },
    });
    return <div>{state.label}</div>;
}"#;
        let component = build(source).expect("valid component");
        assert!(generate("react", &component, "only.lite.tsx", Options::COMPAT).is_ok());
        let err = generate("svelte", &component, "only.lite.tsx", Options::COMPAT)
            .expect_err("missing default must be reported");
        assert!(err.contains("useTarget"), "{err}");
    }

    const REF_SOURCE: &str = r#"import { useRef, useStore } from '@builder.io/mitosis';
export default function RefBox(props) {
    const inputRef = useRef<HTMLInputElement>(null);
    const state = useStore({
        read() {
            return inputRef.current?.value ?? '';
        },
    });
    return <input ref={inputRef} value={state.read()} />;
}"#;

    #[test]
    fn use_ref_emits_per_target_ref_idioms() {
        let component = build(REF_SOURCE).expect("valid component");
        assert_eq!(component["refs"]["inputRef"]["argument"], "null");

        let react = generate("react", &component, "ref.lite.tsx", Options::MODERN).unwrap();
        assert!(react.contains("const inputRef = React.useRef(null);"), "{react}");
        assert!(react.contains("ref={inputRef}"), "{react}");
        assert!(react.contains("inputRef.current?.value"), "{react}");

        let preact = generate("preact", &component, "ref.lite.tsx", Options::MODERN).unwrap();
        assert!(preact.contains("useRef(null)"), "{preact}");
        assert!(preact.contains("ref={inputRef}"), "{preact}");

        let svelte = generate("svelte", &component, "ref.lite.tsx", Options::MODERN).unwrap();
        assert!(svelte.contains("let inputRef;"), "{svelte}");
        assert!(svelte.contains("bind:this={inputRef}"), "{svelte}");
        assert!(svelte.contains("inputRef?.value"), "{svelte}");
        assert!(!svelte.contains("inputRef.current"), "{svelte}");

        let vue = generate("vue", &component, "ref.lite.tsx", Options::MODERN).unwrap();
        assert!(vue.contains("import { ref } from \"vue\";"), "{vue}");
        assert!(vue.contains("const inputRef = ref(null);"), "{vue}");
        assert!(vue.contains("ref=\"inputRef\""), "{vue}");
        assert!(vue.contains("this.inputRef?.value"), "{vue}");
        assert!(!vue.contains("inputRef.current"), "{vue}");

        let solid = generate("solid", &component, "ref.lite.tsx", Options::MODERN).unwrap();
        assert!(solid.contains("const [inputRef, setInputRef] = createSignal();"), "{solid}");
        assert!(solid.contains("ref={setInputRef}"), "{solid}");
        assert!(solid.contains("inputRef()?.value"), "{solid}");
        assert!(!solid.contains("inputRef.current"), "{solid}");
    }

    #[test]
    fn forward_ref_wraps_react_and_adapts_other_targets() {
        let source = r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef(function ForwardInput(props, ref) {
    return <input ref={ref} value={props.value} />;
});"#;
        let component = build(source).expect("valid component");
        assert_eq!(component["forwardRef"], true);

        let react = generate("react", &component, "forward.lite.tsx", Options::MODERN).unwrap();
        assert!(react.contains("React.forwardRef(function ForwardInput(props, ref)"), "{react}");
        assert!(react.contains("ref={ref}"), "{react}");

        let preact = generate("preact", &component, "forward.lite.tsx", Options::MODERN).unwrap();
        assert!(preact.contains("forwardRef(function ForwardInput(props, ref)"), "{preact}");
        assert!(preact.contains("import { h, Fragment, forwardRef }"), "{preact}");

        let svelte = generate("svelte", &component, "forward.lite.tsx", Options::MODERN).unwrap();
        assert!(svelte.contains("export let ref;"), "{svelte}");
        assert!(svelte.contains("bind:this={ref}"), "{svelte}");

        let vue = generate("vue", &component, "forward.lite.tsx", Options::MODERN).unwrap();
        assert!(vue.contains("ref=\"ref\""), "{vue}");

        let solid = generate("solid", &component, "forward.lite.tsx", Options::MODERN).unwrap();
        assert!(solid.contains("ref={props.ref}"), "{solid}");
    }

    #[test]
    fn use_target_branch_with_regex_parenthesis_resolves_per_target() {
        let source = r#"import { useStore, useTarget } from '@builder.io/mitosis';

export default function RegexTarget() {
    const state = useStore({
        get label() {
            const value = useTarget({
                react: /a\)b/.test('a)b') ? 'React regex' : 'React fallback',
                vue: 'Vue branch',
                default: 'Default branch',
            });
            return value;
        },
    });
    return <div>{state.label}</div>;
}"#;
        let react = render(source, "react");
        assert!(react.contains("React regex"), "{react}");
        assert!(!react.contains("Vue branch"), "{react}");
        assert!(!react.contains("Default branch"), "{react}");

        let vue = render(source, "vue");
        assert!(vue.contains("Vue branch"), "{vue}");
        assert!(!vue.contains("React regex"), "{vue}");
    }

    #[test]
    fn use_target_branch_with_regex_character_class_resolves_per_target() {
        let source = r#"import { useStore, useTarget } from '@builder.io/mitosis';

export default function RegexClassTarget() {
    const state = useStore({
        get label() {
            const value = useTarget({
                react: /[)]/.test(')') ? 'React class regex' : 'React fallback',
                vue: 'Vue class branch',
                default: 'Default class branch',
            });
            return value;
        },
    });
    return <div>{state.label}</div>;
}"#;
        let react = render(source, "react");
        assert!(react.contains("React class regex"), "{react}");
        assert!(!react.contains("Vue class branch"), "{react}");
        assert!(!react.contains("Default class branch"), "{react}");

        let html = render(source, "html");
        assert!(html.contains("Default class branch"), "{html}");
        assert!(!html.contains("React class regex"), "{html}");
    }

    #[test]
    fn use_target_branch_with_regex_after_line_comment_resolves_per_target() {
        let source = r#"import { useStore, useTarget } from '@builder.io/mitosis';

export default function RegexCommentTarget() {
    const state = useStore({
        get label() {
            const value = useTarget({
                react:
                    // leading comment
                    /a\)b/.test('a)b') ? 'React comment regex' : 'React fallback',
                vue: 'Vue comment branch',
                default: 'Default comment branch',
            });
            return value;
        },
    });
    return <div>{state.label}</div>;
}"#;
        let react = render(source, "react");
        assert!(react.contains("React comment regex"), "{react}");
        assert!(!react.contains("Vue comment branch"), "{react}");
        assert!(!react.contains("Default comment branch"), "{react}");

        let svelte = render(source, "svelte");
        assert!(svelte.contains("Default comment branch"), "{svelte}");
        assert!(!svelte.contains("React comment regex"), "{svelte}");
    }

    #[test]
    fn context_provider_basic_is_carried_or_rejected_by_every_target() {
        const FIXTURE: &str =
            include_str!("../../../../testdata/challenges/context-provider-basic.lite.tsx");
        let component = build(FIXTURE).expect("valid component");
        // Every target in the matrix, not a hand-picked subset: a new target
        // must decide its outcome instead of inheriting silence. The number is
        // pinned so adding a target fails here until it is classified.
        assert_eq!(TARGETS.len(), 21);
        for target in TARGETS {
            let out = generate(
                target,
                &component,
                "context-provider-basic.lite.tsx",
                Options::MODERN,
            );
            match provider_support(target) {
                ProviderSupport::Passthrough => {
                    let out = out.unwrap_or_else(|err| panic!("{target}: {err}"));
                    assert!(
                        out.contains("<Context.Provider"),
                        "{target} must keep the JSX provider tag:\n{out}"
                    );
                    // The consumer must survive next to the provider.
                    assert!(
                        out.contains("const theme = useContext(Context)"),
                        "{target} dropped the consumer binding:\n{out}"
                    );
                    assert!(
                        out.contains("theme.label"),
                        "{target} dropped the consumer read:\n{out}"
                    );
                    if *target == "mitosis" {
                        // The passthrough must be re-readable Mitosis source.
                        crate::build(&out)
                            .unwrap_or_else(|err| panic!("mitosis output does not parse: {err}\n{out}"));
                    }
                }
                ProviderSupport::Translated => {
                    let out = out.unwrap_or_else(|err| panic!("{target}: {err}"));
                    assert!(
                        !out.contains("<Context.Provider"),
                        "{target} must not emit a literal provider tag:\n{out}"
                    );
                    let construct = match *target {
                        "svelte" => "setContext(Context.key",
                        "vue" => "provide()",
                        "qwik" => "useContextProvider(Context",
                        other => panic!("{other} claims a translation without a construct"),
                    };
                    assert!(
                        out.contains(construct),
                        "{target} must emit {construct}:\n{out}"
                    );
                    let consumer = match *target {
                        "svelte" => "let theme = getContext(Context.key);",
                        "vue" => "theme: Context.key",
                        "qwik" => "const theme = useContext(Context);",
                        other => panic!("{other} claims a translation without a consumer"),
                    };
                    assert!(
                        out.contains(consumer),
                        "{target} dropped the consumer binding {consumer}:\n{out}"
                    );
                }
                ProviderSupport::Unsupported(_) => {
                    let err = out.expect_err("an unsupported target must fail loudly");
                    assert!(err.contains(target), "the error must name {target}: {err}");
                    assert!(err.contains("Provider"), "{target}: {err}");
                }
            }
        }
        // The Mitosis passthrough is our source form, not the original's: a
        // provider component carries its consumer in both modes, because the
        // provider tag is only meaningful next to a declared consumer.
        for options in [Options::MODERN, Options::COMPAT] {
            let out = generate(
                "mitosis",
                &component,
                "context-provider-basic.lite.tsx",
                options,
            )
            .expect("mitosis");
            assert!(
                out.contains("const theme = useContext(Context)"),
                "mitosis dropped the consumer:\n{out}"
            );
            assert!(out.contains("useContext"), "{out}");
        }
    }

    #[test]
    fn mitosis_keeps_its_compat_output_for_a_plain_context_consumer() {
        let source = r#"import { setContext, useContext } from '@builder.io/mitosis';
import ThemeContext from './theme.context.lite';

export default function PlainConsumer(props) {
    setContext(ThemeContext, { color: 'red' });
    const theme = useContext(ThemeContext);
    return <div>{theme.color}</div>;
}"#;
        let component = build(source).expect("valid component");
        // The original drops the consumer here; a plain consumer stays
        // byte-compatible in compatibility mode.
        let compat = generate("mitosis", &component, "plain.lite.tsx", Options::COMPAT)
            .expect("mitosis compat");
        assert!(!compat.contains("const theme = useContext"), "{compat}");
        // Standard mode is where the fix lives.
        let modern = generate("mitosis", &component, "plain.lite.tsx", Options::MODERN)
            .expect("mitosis modern");
        assert!(modern.contains("const theme = useContext(ThemeContext)"), "{modern}");
    }

    #[test]
    fn translated_context_provider_declares_props_in_both_modes() {
        const FIXTURE: &str =
            include_str!("../../../../testdata/challenges/context-provider-basic.lite.tsx");
        let component = build(FIXTURE).expect("valid component");
        for options in [Options::MODERN, Options::COMPAT] {
            let svelte = generate(
                "svelte",
                &component,
                "context-provider-basic.lite.tsx",
                options,
            )
            .expect("svelte");
            assert!(svelte.contains("export let label;"), "{svelte}");
            assert!(svelte.contains("let theme = getContext(Context.key);"), "{svelte}");
            assert!(svelte.contains("setContext(Context.key, {"), "{svelte}");
            assert!(svelte.contains("label: label"), "{svelte}");
            assert!(
                !svelte.contains("props.label"),
                "the moved value must not keep the raw props identifier:\n{svelte}"
            );
            assert!(
                svelte.contains("<script>") && svelte.contains("</script>"),
                "not a valid SFC:\n{svelte}"
            );

            let vue = generate(
                "vue",
                &component,
                "context-provider-basic.lite.tsx",
                options,
            )
            .expect("vue");
            assert!(vue.contains("props: [\"label\"]"), "{vue}");
            assert!(vue.contains("provide() {"), "{vue}");
            assert!(vue.contains("label: this.label"), "{vue}");
            assert!(vue.contains("theme: Context.key"), "{vue}");
            assert!(
                !vue.contains("props.label"),
                "the moved value must not keep the raw props identifier:\n{vue}"
            );
            assert!(
                vue.contains("<template>")
                    && vue.contains("<template>")
                    && vue.contains("</template>")
                    && vue.contains("export default defineComponent({"),
                "not a valid SFC:\n{vue}"
            );
        }
    }

    #[test]
    fn context_provider_misuse_is_rejected_with_the_target_named() {
        let nested = r#"import { useContext } from '@builder.io/mitosis';
import Context from './simple.context.lite';

export default function NestedProvider(props) {
    const theme = useContext(Context);
    return (
        <section>
            <Context.Provider value={{ label: props.label }}>
                <div>{theme.label}</div>
            </Context.Provider>
        </section>
    );
}"#;
        let siblings = r#"import Context from './simple.context.lite';

export default function SiblingProvider(props) {
    return (
        <>
            <Context.Provider value={{ label: props.label }}>
                <div>{props.label}</div>
            </Context.Provider>
            <div>after</div>
        </>
    );
}"#;
        let twice = r#"import Context from './simple.context.lite';

export default function TwoProviders(props) {
    return (
        <>
            <Context.Provider value={{ label: props.label }}>
                <div>{props.label}</div>
            </Context.Provider>
            <Context.Provider value={{ label: 'second' }}>
                <div>after</div>
            </Context.Provider>
        </>
    );
}"#;
        let no_value = r#"import Context from './simple.context.lite';

export default function NoValue(props) {
    return (
        <Context.Provider>
            <div>{props.label}</div>
        </Context.Provider>
    );
}"#;
        // React keeps the JSX form wherever it sits.
        for source in [nested, siblings, twice, no_value] {
            let component = build(source).expect("valid component");
            generate("react", &component, "misuse.lite.tsx", Options::MODERN)
                .expect("react passthrough");
        }
        let cases = [
            (nested, "root"),
            (siblings, "root"),
            (twice, "more than once"),
            (no_value, "no value attribute"),
        ];
        for (source, expected) in cases {
            let component = build(source).expect("valid component");
            for target in ["svelte", "vue", "qwik"] {
                let err = generate(target, &component, "misuse.lite.tsx", Options::MODERN)
                    .expect_err("misuse must be rejected");
                assert!(err.contains(target), "{target}: {err}");
                assert!(err.contains(expected), "{target}: {err}");
            }
        }
    }

    #[test]
    fn create_context_module_emits_target_primitives() {
        let source = r#"import { createContext } from '@builder.io/mitosis';

export default createContext({
    foo: 'bar',
    get fooUpperCase(): string {
        return this.foo.toUpperCase();
    },
    someMethod(prefix: string): string {
        return prefix + this.fooUpperCase.toLowerCase();
    },
    label(): string {
        return "it's fine";
    },
});"#;
        let context = build(source).expect("valid context module");
        assert_eq!(context["@type"], "@builder.io/mitosis/context");
        assert_eq!(context["name"], "Context");
        assert_eq!(context["value"]["foo"]["code"], "'bar'");
        assert_eq!(context["value"]["fooUpperCase"]["type"], "getter");
        assert!(
            !context["value"]["fooUpperCase"]["code"]
                .as_str()
                .unwrap()
                .contains(": string")
        );
        assert_eq!(context["value"]["someMethod"]["type"], "method");

        let path = "src/theme.context.lite.ts";
        let react = generate("react", &context, path, Options::MODERN).expect("react context");
        assert!(react.contains("import { createContext } from \"react\";"), "{react}");
        assert!(react.contains("foo: 'bar'"), "{react}");
        assert!(react.contains("get fooUpperCase()"), "{react}");
        assert!(react.contains("someMethod(prefix)"), "{react}");
        assert!(react.contains("\"it's fine\""), "{react}");
        assert!(!react.contains(": string"), "{react}");

        let solid = generate("solid", &context, path, Options::MODERN).expect("solid context");
        assert!(solid.contains("from \"solid-js\""), "{solid}");
        assert!(solid.contains("createContext("), "{solid}");

        let svelte = generate("svelte", &context, path, Options::MODERN).expect("svelte context");
        assert!(svelte.contains("Theme:"), "{svelte}");
        assert!(svelte.contains("key"), "{svelte}");
        assert!(!svelte.contains("writable"), "{svelte}");

        let vue = generate("vue", &context, path, Options::MODERN).expect("vue context");
        assert!(vue.contains("Theme:"), "{vue}");
        assert!(vue.contains("Symbol()"), "{vue}");

        let html = generate("html", &context, path, Options::MODERN).expect("html placeholder");
        assert!(html.contains("export default {};"), "{html}");

        let err = generate("qwik", &context, path, Options::MODERN)
            .expect_err("unsupported target must be reported");
        assert!(err.contains("not supported"), "{err}");
    }

    #[test]
    fn reactive_context_ir_is_rejected_for_all_script_targets() {
        let context = serde_json::json!({
            "@type": "@builder.io/mitosis/context",
            "name": "Theme",
            "type": "reactive",
            "value": {
                "foo": {
                    "code": "'bar'",
                    "type": "property",
                    "propertyType": "normal"
                }
            }
        });
        for target in ["react", "solid", "svelte", "vue"] {
            let err = generate(target, &context, "src/theme.context.lite.ts", Options::MODERN)
                .expect_err("reactive context must be rejected consistently");
            assert!(err.contains("reactive"), "{target}: {err}");
            assert!(err.contains("not supported"), "{target}: {err}");
        }
    }

    #[test]
    fn use_style_emits_stylesheet_in_css_targets() {
        let source = r#"import { useStyle } from '@builder.io/mitosis';

export default function StyledBox() {
    useStyle(`
        button {
            font-size: 12px;
        }
    `);
    return <button type="button">Button</button>;
}"#;
        let component = build(source).expect("valid component");
        for target in ["react", "solid", "vue", "svelte", "html", "qwik", "angular", "stencil", "webcomponent"] {
            for options in [Options::MODERN, Options::COMPAT] {
                let out = generate(target, &component, "use-style.lite.tsx", options)
                    .unwrap_or_else(|err| panic!("{target} failed: {err}"));
                assert!(out.contains("font-size: 12px;"), "{target}:\n{out}");
            }
        }
        let react = generate("react", &component, "use-style.lite.tsx", Options::MODERN)
            .expect("react");
        assert!(react.contains("<style>{`button {"), "{react}");
        let vue = generate("vue", &component, "use-style.lite.tsx", Options::MODERN)
            .expect("vue");
        assert!(vue.contains("<style scoped>"), "{vue}");
        let svelte = generate("svelte", &component, "use-style.lite.tsx", Options::MODERN)
            .expect("svelte");
        assert!(svelte.contains("<style>"), "{svelte}");
    }
}
