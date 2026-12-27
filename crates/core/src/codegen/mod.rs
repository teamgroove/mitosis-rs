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
}

impl Options {
    pub const MODERN: Self = Self { modern: true };
    pub const COMPAT: Self = Self { modern: false };
}

impl Default for Options {
    fn default() -> Self {
        Self::MODERN
    }
}

/// Extension that the project build writes for a component in each target.
pub(crate) fn component_extension(target: &str) -> &'static str {
    match target {
        "react" | "solid" => ".jsx",
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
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
    let component = &resolved;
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
