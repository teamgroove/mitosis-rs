//! The Rust port of `scripts/orig.ts`.
//!
//! `scripts/mine.sh` ruft denselben Compiler über das Binary `mitosis-rs` auf. Hier
//! liegt eine Kopie der Builder- und Codegen-Module des Projekts (Stand dieses
//! Gate-Crates), damit der Port genauso parst, die IR baut und Zielcode
//! generiert — ohne ein anderes Programm zu starten oder Dateien außerhalb
//! des Crates zu lesen.

#![forbid(unsafe_code)]

#[rustfmt::skip]
#[allow(clippy::collapsible_if, clippy::only_used_in_recursion)]
#[path = "compiler/builder.rs"]
mod builder;

#[rustfmt::skip]
#[allow(
    clippy::collapsible_if,
    clippy::only_used_in_recursion,
    clippy::unnecessary_unwrap
)]
#[path = "compiler/codegen/mod.rs"]
mod codegen;

/// Port of `compile` (`scripts/orig.ts:15`).
pub fn compile(component: String, target: String) -> Result<String, String> {
    let source = match component.as_str() {
        "button" => include_str!("../inputs/button.lite.tsx"),
        "counter" => include_str!("../inputs/counter.lite.tsx"),
        "form" => include_str!("../inputs/form.lite.tsx"),
        "list" => include_str!("../inputs/list.lite.tsx"),
        "slots" => include_str!("../inputs/slots.lite.tsx"),
        _ => {
            return Err(format!(
                "testdata/components/{component}.lite.tsx nicht gefunden"
            ));
        }
    };
    let relative = format!("testdata/components/{component}.lite.tsx");
    let component_ir = builder::build(source)?;
    codegen::generate(&target, &component_ir, &relative)
}
