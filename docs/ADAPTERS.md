# Adapter (WebAssembly-Component)

Die Schnittstelle steht in `wit/compiler.wit`:

```wit
package mitosis:compiler;
interface compile {
  compile: func(source: string, path: string, target: string) -> result<string, string>;
  emit-ir: func(source: string) -> result<string, string>;
  targets: func() -> list<string>;
}
world compiler { export compile; }
```

`crates/component` exportiert diese Welt als Component (`target/wasm32-wasip2/release/mitosis_rs_component.wasm`, direkt eine Component) und ruft nur `mitosis_rs_core::build` und `codegen::generate` auf.
Adapter bauen: WIT mit den Bordmitteln der Sprache binden und im Component-Host (z. B. Wasmtime) instanziieren.
JS/TS: `npx @bytecodealliance/jco transpile <component.wasm> -o adapters/js/out`, Beispiel `adapters/js/demo.mjs`, Ablauf `scripts/component.sh`.

Heute tragfähig: Rust, Go, TypeScript/JS, C#, Python, C stabil; C++ experimentell; Ruby, Java, Kotlin, Swift geplant.

Grenze: **`build` gehört nicht in die Component** (Glob/Config, Dateisystem); sie exportiert nur `compile`, `emit-ir` und `targets` (rein textbasiert). Projekt-Build bleibt beim WASI-CLI/Binary (`mitosis-rs-build`).
