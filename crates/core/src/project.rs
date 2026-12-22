//! Projektlogik: Abhängigkeitsgraph, Reihenfolge, Import-Umschreibung.
//!
//! Reine Funktionen über einer Liste von `(pfad, quelle)` — kein Dateisystem,
//! keine Prozesse. `crates/build` liest/schreibt Dateien und nutzt dieselbe
//! Logik; die WebAssembly-Component exportiert sie direkt.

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
            "unbekanntes Ziel: {target} (bekannt: {})",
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
    let extension = component_extension(target, typescript);
    for suffix in [".lite.tsx", ".lite.jsx", ".lite.ts", ".lite"] {
        if let Some(stem) = rel.strip_suffix(suffix) {
            return format!("{stem}{extension}");
        }
    }
    rel.to_string()
}

pub fn is_component_path(rel: &str) -> bool {
    rel.ends_with(".lite.tsx") || rel.ends_with(".lite.jsx") || rel.ends_with(".lite.ts")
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
                        return Err(format!("Zyklus: {}", cycle.join(" -> ")));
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

/// Baut den Graphen über `selected` aus den bereits gelesenen Quellen und
/// liefert die topologische Reihenfolge (Abhängigkeiten vor Importeuren).
///
/// `all_files` enthält alle im Projekt vorhandenen Pfade (auch Nicht-Komponenten
/// wie CSS), damit ein Import auf eine vorhandene Datei nicht als fehlend gilt.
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
            .ok_or_else(|| format!("{rel}: Quelle fehlt"))?;
        let mut deps = Vec::new();
        for spec in source_relative_imports(source, rel) {
            let Some(resolved) = resolve_relative_import(rel, &spec, all_files) else {
                return Err(format!(
                    "Fehlender Import: {rel} importiert {spec} (Datei nicht gefunden)"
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

/// Übersetzt ein ganzes Projekt (alle Komponenten in `files`) in ein Ziel.
///
/// Die Ausgabepfade spiegeln die Quellpfade mit Zielendung. Die Reihenfolge
/// folgt dem Abhängigkeitsgraphen (Abhängigkeiten zuerst).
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
            "keine Komponenten gefunden: die Dateiliste enthält keine .lite.tsx-Datei".to_string(),
        );
    }
    if entry.is_empty() || !all_files.contains(entry) {
        return Err(format!("Einstiegskomponente nicht gefunden: {entry}"));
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
            .ok_or_else(|| format!("{rel}: Quelle fehlt"))?;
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
