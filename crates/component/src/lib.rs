//! WebAssembly-Component-Fassade um `mitosis-rs-core`.
//!
//! Exportiert die WIT-Welt `compiler` (`wit/compiler.wit`) über
//! `wit-bindgen`. Die Logik bleibt im Kern: hier nur `build` und
//! `codegen::generate` aufrufen.
use serde_json::Value;

wit_bindgen::generate!({
    path: "../../wit",
    world: "compiler",
});

const TARGETS: &[&str] = &["react", "svelte", "vue", "html", "solid", "angular", "qwik", "stencil", "lit", "alpine", "customElement", "liquid", "marko", "mitosis", "preact", "reactNative", "rsc", "swift", "taro", "template", "webcomponent"];

struct Component;

impl exports::mitosis::compiler::compile::Guest for Component {
    fn compile(source: String, path: String, target: String) -> Result<String, String> {
        let component = mitosis_rs_core::build(&source)?;
        mitosis_rs_core::codegen::generate(
            &target,
            &component,
            &path,
            mitosis_rs_core::codegen::Options::MODERN,
        )
    }

    fn compile_project(
        files: Vec<(String, String)>,
        entry: String,
        target: String,
    ) -> Result<Vec<(String, String)>, String> {
        mitosis_rs_core::project::compile_project(&files, &entry, &target)
    }

    fn emit_ir(source: String) -> Result<String, String> {
        let component = mitosis_rs_core::build(&source)?;
        let value: &Value = &component;
        serde_json::to_string_pretty(value).map_err(|e| format!("IR nicht serialisierbar: {e}"))
    }

    fn targets() -> Vec<String> {
        TARGETS.iter().map(|t| (*t).to_string()).collect()
    }
}

export!(Component);
