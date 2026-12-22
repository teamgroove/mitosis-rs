//! IR → Zielcode. Dispatch gehört hierher, die Generatoren in die Nachbardateien.
//!
//! Naht: `generate(target, &component, path, options) -> Result<String, String>`
mod html;
mod react;
mod solid;
mod svelte;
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
        other => Err(format!(
            "unbekanntes Ziel: {other} (bekannt: react, svelte, vue, html, solid)"
        )),
    }
}
