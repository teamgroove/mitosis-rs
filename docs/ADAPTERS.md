---
title: "Adapters (WebAssembly Component)"
description: "Drive the WebAssembly component from Rust, Python, C and six more hosts."
group: Guide
order: 2
---
# Adapters (WebAssembly Component)

The interface is defined in `wit/compiler.wit`:

```wit
package mitosis:compiler;
interface compile {
  compile: func(source: string, path: string, target: string) -> result<string, string>;
  emit-ir: func(source: string) -> result<string, string>;
  targets: func() -> list<string>;
}
world compiler { export compile; }
```

`crates/component` exports this world as a Component (`target/wasm32-wasip2/release/mitosis_rs_component.wasm`, directly a Component) and only calls `mitosis_rs_core::build` and `codegen::generate`.
Build adapters: bind WIT with the language's built-in tools and instantiate it in the component host (e.g. Wasmtime).
JS/TS: `npx @bytecodealliance/jco transpile <component.wasm> -o adapters/js/out`, example `adapters/js/demo.mjs`, workflow `scripts/component.sh`.

Viable today: Rust, Go, TypeScript/JS, C#, Python, C stable; C++ experimental; Ruby, Java, Kotlin, Swift planned.

Boundary: **`build` does not belong in the Component** (glob/config, filesystem); it exports only `compile`, `emit-ir`, and `targets` (purely text-based). Project build stays with the WASI CLI/binary (`mitosis-rs-build`).
