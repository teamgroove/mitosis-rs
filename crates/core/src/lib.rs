//! Mitosis compiler core: the byte-exact chain parse → builder → IR → codegen.
//!
//! No process or file logic; the binaries in `crates/cli` and
//! `crates/build` handle arguments and I/O.

mod builder;
pub mod codegen;
pub mod ir;
pub mod parse;
pub mod project;

pub use builder::{build, build_compat};
