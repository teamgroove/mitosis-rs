---
title: "Adapters (WebAssembly Component)"
description: "Drive the WebAssembly component from Rust, Python, C and six more hosts."
group: Guide
order: 3
---
# Adapters (WebAssembly Component)

The interface is defined in `wit/compiler.wit`:

```wit
package mitosis:compiler;
interface compile {
  compile: func(source: string, path: string, target: string) -> result<string, string>;
  compile-project: func(files: list<tuple<string, string>>, entry: string, target: string) -> result<list<tuple<string, string>>, string>;
  compile-ir: func(ir: string, path: string, target: string) -> result<string, string>;
  emit-ir: func(source: string) -> result<string, string>;
  targets: func() -> list<string>;
}
world compiler { export compile; }
```

`crates/component` exports this world as a Component (`target/wasm32-wasip2/release/mitosis_rs_component.wasm`, directly a Component) and only calls `mitosis_rs_core::build`, `mitosis_rs_core::from_ir`, and `codegen::generate`. `emit-ir` returns IR with `version: 1`; `compile-ir` accepts that shape (or version-less IR), refuses unknown versions, and emits the same output as `compile`.
Build adapters: bind WIT with the language's built-in tools and instantiate it in the component host (e.g. Wasmtime).
JS/TS: `npx @bytecodealliance/jco transpile <component.wasm> -o adapters/js/out`, example `adapters/js/demo.mjs`, workflow `scripts/component.sh`.

Viable today: Rust, Go, TypeScript/JS, C#, Python, C stable; C++ experimental; Ruby, Java, Kotlin, Swift planned.

The Python adapter bundles a prebuilt copy at `adapters/python/mitosis_rs/mitosis_rs_component.wasm`. Verify it against a fresh build of the current core (requires the `wasm32-wasip2` target, no network access) and refresh it after core changes with:

```sh
scripts/check-python-component.sh
scripts/check-python-component.sh --refresh
```

The check fails with both hashes and sizes when the bundled component is stale or mismatched. It runs automatically in the `test` and `extras` jobs of `.github/workflows/release.yml` (both install the `wasm32-wasip2` target) on pull requests, pushes to `main` and tag releases, so drift fails CI; hosts without the target must skip it explicitly because the script exits non-zero.

Boundary: **`build` does not belong in the Component** (glob/config, filesystem); it exports only `compile`, `compile-project`, `compile-ir`, `emit-ir`, and `targets` (purely text-based). Project build stays with the WASI CLI/binary (`mitosis-rs-build`).
