//! WebAssembly component facade around `mitosis-rs-core`.
//!
//! Exports the WIT world `compiler` (`wit/compiler.wit`) via
//! `wit-bindgen`. The logic stays in the core: this only calls `build` and
//! `codegen::generate`.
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
        let code = mitosis_rs_core::codegen::generate(
            &target,
            &component,
            &path,
            mitosis_rs_core::codegen::Options::MODERN,
        )?;
        // Match the modern CLI's stdout: exactly one trailing newline, no
        // additional normalisation.
        Ok(format!("{}\n", code.trim_end_matches('\n')))
    }

    fn compile_project(
        files: Vec<(String, String)>,
        entry: String,
        target: String,
    ) -> Result<Vec<(String, String)>, String> {
        mitosis_rs_core::project::compile_project(&files, &entry, &target)
    }

    fn compile_ir(ir: String, path: String, target: String) -> Result<String, String> {
        let component = mitosis_rs_core::from_ir(&ir)?;
        let value = serde_json::to_value(&component)
            .map_err(|e| format!("invalid IR: {e}"))?;
        let code = mitosis_rs_core::codegen::generate(
            &target,
            &value,
            &path,
            mitosis_rs_core::codegen::Options::MODERN,
        )?;
        Ok(format!("{}\n", code.trim_end_matches('\n')))
    }

    fn emit_ir(source: String) -> Result<String, String> {
        let component = mitosis_rs_core::build(&source)?;
        let mut value: Value = component;
        mitosis_rs_core::stamp_version(&mut value);
        serde_json::to_string_pretty(&value).map_err(|e| format!("IR not serializable: {e}"))
    }

    fn targets() -> Vec<String> {
        TARGETS.iter().map(|t| (*t).to_string()).collect()
    }
}

export!(Component);
