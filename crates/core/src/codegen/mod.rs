//! IR → Zielcode. Dispatch gehört hierher, die Generatoren in die Nachbardateien.
//!
//! Naht: `generate(target, &component, path, options) -> Result<String, String>`
mod alpine;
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
/// Alle Ziele, die dieser Compiler kennt — die einzige Liste. CLI, Component und der
/// Validator lesen sie hier, damit sie nicht wie bisher an drei Stellen getrennt wachsen muss.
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

/// Betriebsart der Ausgabe.
///
/// `modern` (Standard): aufgeräumter Code — keine Builder.io-Artefakte, keine versteckten
/// Laufzeit-Abhängigkeiten, sauberere Formatierung.
/// `modern == false`: byte-genau wie die Original-CLI. Das ist der Kompatibilitätsmodus und
/// die Grundlage des Byte-Gates; er bildet auch die Schwächen des Originals nach.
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

/// Endung, die der Projekt-Build für eine Komponente im jeweiligen Ziel schreibt.
pub(crate) fn component_extension(target: &str) -> &'static str {
    match target {
        "react" | "solid" => ".jsx",
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
        _ => ".js",
    }
}

/// Schreibt relative Komponenten-Importe im Standardmodus auf die tatsächlich
/// erzeugte Datei um. Paket-Importe und relative Importe mit anderer Endung
/// (z. B. `./x.css`) bleiben unberührt; im Kompatibilitätsmodus bleibt alles
/// byte-gleich zur Original-CLI.
pub(crate) fn rewrite_import_path(path: &str, target: &str, modern: bool) -> String {
    if !modern || !(path.starts_with("./") || path.starts_with("../")) {
        return path.to_string();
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

/// Zusätzliche Import-Formen aus der IR (Seiteneffekt, Re-Export). Im
/// Kompatibilitätsmodus werden sie wie im Original nicht ausgegeben.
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

pub fn generate(
    target: &str,
    component: &Value,
    path: &str,
    options: Options,
) -> Result<String, String> {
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
        // Das Original gibt fuer customElement genau dieselbe Ausgabe wie fuer webcomponent
        // (gemessen: identisch). Deshalb ein Alias statt eines zweiten Generators.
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
            "unbekanntes Ziel: {other} (bekannt: react, svelte, vue, html, solid, angular, qwik, stencil, lit, alpine, customElement, liquid, marko, mitosis, preact, reactNative, rsc, swift, taro, template, webcomponent)"
        )),
    }
}
