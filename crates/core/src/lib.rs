//! Mitosis-Compiler-Kern: die byte-genaue Kette parse → builder → ir → codegen.
//!
//! Keine Prozess- oder Datei-Logik; die Binaries in `crates/cli` und
//! `crates/build` kümmern sich um Argumente und Ein-/Ausgabe.

mod builder;
pub mod codegen;
pub mod ir;
pub mod parse;
pub mod project;

pub use builder::build;
