//! Project logic: dependency graph, order, import rewriting.
//!
//! Pure functions over a list of `(path, source)` — no filesystem,
//! no processes. `crates/build` reads/writes files and uses the same
//! logic; the WebAssembly component exports it directly.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path};

use oxc_ast::ast::{ImportOrExportKind, Statement};
use oxc_span::SourceType;

pub const SUPPORTED_TARGETS: &[&str] = &["react", "svelte", "vue", "html", "solid"];

pub fn validate_target(target: &str) -> Result<(), String> {
    if SUPPORTED_TARGETS.contains(&target) {
        Ok(())
    } else {
        Err(format!(
            "unknown target: {target} (known: {})",
            SUPPORTED_TARGETS.join(", ")
        ))
    }
}

pub fn component_extension(target: &str, typescript: bool) -> &'static str {
    match target {
        "react" | "solid" => {
            if typescript {
                ".tsx"
            } else {
                ".jsx"
            }
        }
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
        _ => ".js",
    }
}

pub fn replace_component_extension(rel: &str, target: &str, typescript: bool) -> String {
    // Context modules are plain JS modules for every target (never SFC files).
    if is_context_path(rel)
        && let Some(stem) = rel.strip_suffix(".lite.ts")
    {
        return format!("{stem}.js");
    }
    let extension = component_extension(target, typescript);
    for suffix in [".lite.tsx", ".lite.jsx", ".lite.ts", ".lite"] {
        if let Some(stem) = rel.strip_suffix(suffix) {
            return format!("{stem}{extension}");
        }
    }
    rel.to_string()
}

/// A context module (`*.context.lite.ts`) defines a Mitosis context with
/// `export default createContext({...})`. It is compiled like a component into
/// the target's context primitive.
pub fn is_context_path(rel: &str) -> bool {
    rel.ends_with(".context.lite.ts")
}

/// Welche Dateien eine Mitosis-Komponente sind.
///
/// Genau die Endungen, die das Original in `COMPONENT_EXTENSIONS.jsx`
/// (`@builder.io/mitosis/dist/src/helpers/component-file-extensions.js`) fuehrt:
/// `.lite.tsx` und `.lite.jsx`. `.lite.ts`/`.lite.js` gehoeren bewusst **nicht**
/// dazu — JSX in einer `.ts`-Datei kollidiert mit der TypeScript-Typsyntax, und
/// eine Komponente ohne JSX kennt Mitosis nicht. Einzeldatei-Aufrufe des CLI
/// bleiben davon unberuehrt; die Pruefung greift nur bei der Projekt-Erkennung.
/// Context modules (`*.context.lite.ts`) are selected as well; the builder and
/// codegen dispatch them to the target context primitive.
pub fn is_component_path(rel: &str) -> bool {
    rel.ends_with(".lite.tsx") || rel.ends_with(".lite.jsx") || is_context_path(rel)
}

/// Sieht aus wie eine Komponente, ist aber keine — fuer eine klare Meldung statt
/// eines Parserfehlers auf JSX.
pub fn is_near_miss_component(rel: &str) -> bool {
    (rel.ends_with(".lite.ts") || rel.ends_with(".lite.js")) && !is_context_path(rel)
}

pub fn source_relative_imports(source: &str, file: &str) -> Vec<String> {
    let allocator = oxc_allocator::Allocator::default();
    let source_type = SourceType::from_path(file).unwrap_or_else(|_| SourceType::tsx());
    let ret = oxc_parser::Parser::new(&allocator, source, source_type).parse();
    if ret.diagnostics.has_errors() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for stmt in &ret.program.body {
        let value = match stmt {
            Statement::ImportDeclaration(decl) => {
                if matches!(decl.import_kind, ImportOrExportKind::Type) {
                    continue;
                }
                decl.source.value.as_str().unwrap_or("")
            }
            Statement::ExportFromDeclaration(decl) => {
                if matches!(decl.export_kind, ImportOrExportKind::Type) {
                    continue;
                }
                decl.source.value.as_str().unwrap_or("")
            }
            Statement::ExportAllDeclaration(decl) => {
                if matches!(decl.export_kind, ImportOrExportKind::Type) {
                    continue;
                }
                decl.source.value.as_str().unwrap_or("")
            }
            _ => continue,
        };
        if value.starts_with("./") || value.starts_with("../") {
            out.push(value.to_string());
        }
    }
    out
}

fn normalize_relative_path(path: &Path) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(part) => parts.push(part.to_str()?.to_string()),
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

pub fn resolve_relative_import(
    importer: &str,
    spec: &str,
    all_files: &HashSet<String>,
) -> Option<String> {
    let dir = Path::new(importer).parent().unwrap_or_else(|| Path::new(""));
    let joined = normalize_relative_path(&dir.join(spec))?;
    let mut candidates = vec![joined.clone()];
    for ext in [
        ".lite.tsx",
        ".lite.jsx",
        ".lite.ts",
        ".tsx",
        ".ts",
        ".jsx",
        ".js",
        ".json",
    ] {
        candidates.push(format!("{joined}{ext}"));
    }
    candidates.into_iter().find(|candidate| all_files.contains(candidate))
}

pub fn topological_order(
    nodes: &[String],
    edges: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<String>, String> {
    fn visit(
        node: &str,
        edges: &BTreeMap<String, Vec<String>>,
        state: &mut HashMap<String, u8>,
        stack: &mut Vec<String>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        state.insert(node.to_string(), 1);
        stack.push(node.to_string());
        if let Some(deps) = edges.get(node) {
            for dep in deps {
                match state.get(dep).copied().unwrap_or(0) {
                    1 => {
                        let start = stack
                            .iter()
                            .position(|item| item == dep)
                            .unwrap_or(0);
                        let mut cycle = stack[start..].to_vec();
                        cycle.push(dep.clone());
                        return Err(format!("Cycle: {}", cycle.join(" -> ")));
                    }
                    2 => {}
                    _ => visit(dep, edges, state, stack, order)?,
                }
            }
        }
        stack.pop();
        state.insert(node.to_string(), 2);
        order.push(node.to_string());
        Ok(())
    }

    let mut state = HashMap::new();
    let mut stack = Vec::new();
    let mut order = Vec::new();
    for node in nodes {
        if state.get(node).copied().unwrap_or(0) == 0 {
            visit(node, edges, &mut state, &mut stack, &mut order)?;
        }
    }
    Ok(order)
}

/// Builds the graph over `selected` from the already-read sources and
/// returns the topological order (dependencies before importers).
///
/// `all_files` contains all paths present in the project (also non-components
/// such as CSS), so an import of an existing file is not treated as missing.
pub fn dependency_order(
    sources: &[(String, String)],
    all_files: &HashSet<String>,
    selected: &[String],
) -> Result<Vec<String>, String> {
    let source_map: HashMap<&str, &str> = sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let selected_set: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rel in selected {
        let source = source_map
            .get(rel.as_str())
            .ok_or_else(|| format!("{rel}: source missing"))?;
        let mut deps = Vec::new();
        for spec in source_relative_imports(source, rel) {
            let Some(resolved) = resolve_relative_import(rel, &spec, all_files) else {
                return Err(format!(
                    "Missing import: {rel} imports {spec} (file not found)"
                ));
            };
            if selected_set.contains(resolved.as_str()) {
                deps.push(resolved);
            }
        }
        deps.sort();
        deps.dedup();
        edges.insert(rel.clone(), deps);
    }
    topological_order(selected, &edges)
}

/// Translates a whole project (all components in `files`) into one target.
///
/// The output paths mirror the source paths with the target extension. The order
/// follows the dependency graph (dependencies first).
pub fn compile_project(
    files: &[(String, String)],
    entry: &str,
    target: &str,
) -> Result<Vec<(String, String)>, String> {
    validate_target(target)?;

    let all_files: HashSet<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let mut components: Vec<String> = files
        .iter()
        .filter(|(path, _)| is_component_path(path))
        .map(|(path, _)| path.clone())
        .collect();
    components.sort();
    components.dedup();
    if components.is_empty() {
        return Err(
            "no components found: the file list contains no .lite.tsx file".to_string(),
        );
    }
    if entry.is_empty() || !all_files.contains(entry) {
        return Err(format!("entry component not found: {entry}"));
    }

    let order = dependency_order(files, &all_files, &components)?;
    let source_map: HashMap<&str, &str> = files
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let mut out = Vec::with_capacity(order.len());
    for rel in &order {
        let source = source_map
            .get(rel.as_str())
            .ok_or_else(|| format!("{rel}: source missing"))?;
        let component = crate::build(source).map_err(|e| format!("{rel}: {e}"))?;
        let code = crate::codegen::generate(
            target,
            &component,
            rel,
            crate::codegen::Options::MODERN,
        )
        .map_err(|e| format!("{rel} ({target}): {e}"))?;
        let output_rel = replace_component_extension(rel, target, false);
        out.push((output_rel, code));
    }
    Ok(out)
}

#[cfg(test)]
mod component_extension_tests {
    use super::{is_component_path, is_near_miss_component};

    #[test]
    fn component_extensions_match_the_original() {
        // COMPONENT_EXTENSIONS.jsx in @builder.io/mitosis kennt genau diese beiden.
        assert!(is_component_path("src/button.lite.tsx"));
        assert!(is_component_path("src/button.lite.jsx"));
        assert!(!is_component_path("src/button.lite.ts"));
        assert!(!is_component_path("src/button.lite.js"));
        assert!(!is_component_path("src/helper.ts"));
        assert!(is_component_path("src/theme.context.lite.ts"));
    }

    #[test]
    fn near_miss_is_reported_but_not_a_component() {
        assert!(is_near_miss_component("src/button.lite.ts"));
        assert!(is_near_miss_component("src/button.lite.js"));
        assert!(!is_near_miss_component("src/button.lite.tsx"));
        assert!(!is_near_miss_component("src/other.ts"));
        assert!(!is_near_miss_component("src/theme.context.lite.ts"));
    }
}
