---
title: "Architecture"
description: "How the codebase is organised: six crates, their dependency direction, and the Rust pipeline from JSX-Lite source to target code."
group: Guide
order: 1
---

# Architecture

`mitosis-rs` compiles Mitosis components written in JSX-Lite (`.lite.tsx` / `.lite.jsx`)
into source code for 21 target frameworks, in a cleaned-up modern mode and a byte-exact
compatibility mode. The compiler chain lives in a pure Rust library (`crates/core`); thin
binaries and facades around it add the single-file CLI, the project build, the WebAssembly
component, the validity gate and the HTTP/MCP edge service.

## Crate map

The workspace has six crates. The only internal dependency edge is that every other crate
depends on `mitosis-rs-core`; no leaf crate depends on another leaf crate.

| Crate | Kind / artifact | Responsibility | Depends on (manifest) | Depended on by |
|---|---|---|---|---|
| `crates/core` | lib `mitosis-rs-core` | The compiler chain: builder, IR, codegen and project helpers. It contains no process or file logic. | `oxc_allocator`, `oxc_ast`, `oxc_parser`, `oxc_span`, `serde`, `serde_json` | `cli`, `build`, `component`, `validate`, `edge` |
| `crates/cli` | bin `mitosis-rs` | Single-file and stdin front end: argument parsing, debug outline, `--emit-ir`, `-t <target>`, `--out-dir`, `--emit-types`. | `mitosis-rs-core`, `serde_json` | — |
| `crates/build` | bin `mitosis-rs-build` | Project build: reads `mitosis.config.json`, walks files, orders components by imports, compiles each component per target, transpiles plain JS/TS files, copies stylesheets and writes type sidecars. | `mitosis-rs-core`, `oxc_allocator`, `oxc_ast`, `oxc_codegen`, `oxc_parser`, `oxc_semantic`, `oxc_span`, `oxc_transformer`, `serde`, `serde_json` | — |
| `crates/component` | cdylib `mitosis-rs-component` | WebAssembly component facade over `wit/compiler.wit`: exports `compile`, `compile_project`, `emit_ir`, `targets`; all logic stays in core. | `mitosis-rs-core`, `serde_json`, `wit-bindgen` | — |
| `crates/validate` | lib + bin `mitosis-rs-validate` | Validity gate for emitted code: re-parses JS-like targets with oxc, checks Svelte/Vue with the Node parse checker and HTML structurally. | `mitosis-rs-core`, `oxc_allocator`, `oxc_parser`, `oxc_span` | — |
| `crates/edge` | bin `mitosis-edge` | HTTP service on Wasmer Edge (WASIX) using axum; `api::route` holds the JSON API, including compile, project compile, IR and MCP endpoints. | `mitosis-rs-core`, `axum`, `tokio`, `serde_json` | — |

Dependency diagram (arrows point from a crate to what it depends on):

```text
+---------------------+        +---------------------------------+
|     crates/cli      | -----> |           crates/core           |
|     mitosis-rs      |        |         mitosis-rs-core         |
+---------------------+        |                                 |
+---------------------+        |    Every other crate depends    |
|    crates/build     | -----> |     on core; no leaf crate      |
|  mitosis-rs-build   |        |    depends on another leaf.     |
+---------------------+        |                                 |
+---------------------+        |                                 |
|  crates/component   | -----> |                                 |
|  component (wasm)   |        |                                 |
+---------------------+        |                                 |
+---------------------+        |                                 |
|   crates/validate   | -----> |                                 |
| mitosis-rs-validate |        |                                 |
+---------------------+        |                                 |
+---------------------+        |                                 |
|     crates/edge     | -----> |                                 |
|    mitosis-edge     |        |                                 |
+---------------------+        +---------------------------------+
```

## The Rust pipeline

### Input and parser/builder

The input is JSX-Lite source text (`.lite.tsx` or `.lite.jsx`, plus
`*.context.lite.ts` context modules). There is **no separate parser module in the
component pipeline**: `crates/core/src/builder/mod.rs` parses and builds the IR in one
pass.

- `crates/core/src/builder/mod.rs` is the builder. `build`, `build_compat` and
  `build_with_file` call `build_with_file_mode`, which parses with `oxc_parser::Parser`
  (`SourceType::tsx`), finds the exported component function (or parses a context module
  with `parse_context_module`), collects imports, state, props, context, metadata, style
  and lifecycle hooks, walks the returned JSX into `ir::Node` children, and constructs an
  `ir::Component`. The finished `Component` is serialised with `serde_json::to_value`
  and returned as `Result<serde_json::Value, String>`. Compatibility mode
  (`build_compat`) keeps newer IR fields out so the IR matches the original compiler.
- `crates/core/src/ir.rs` defines the IR contract: `Component`, `Node`, `Binding`,
  `StateProperty`, `Meta`, `Types`, `PropField`, `PropType`, `Scope`, `Context` and
  `Hooks`. Structs use camelCase serde names; those that carry an `extra` map
  (`Component`, `Node`, `Binding`, `StateProperty`, `Meta`, `Scope`, `Context`,
  `Hooks`) preserve unknown fields in it with `#[serde(flatten)]`. `Types` and
  `PropField` are fixed camelCase shapes without a flattened extra map, so unknown
  fields on them are not preserved. After the builder, the rest of the pipeline carries
  this state as `serde_json::Value`, not as the typed structs.
- `crates/core/src/parse.rs` is **not** the component parser. It exports only
  `outline`, which turns a source file into a human-readable outline for the CLI's
  no-target debug mode.

### IR to target code (codegen)

`crates/core/src/codegen/mod.rs` is the dispatch seam:
`generate(target, &component, path, Options) -> Result<String, String>`.

1. Context modules are dispatched to `generate_context` in the supported target modules
   (`react`, `solid`, `svelte`, `vue`; `html` emits a placeholder).
2. `resolve_target_blocks` resolves `useTarget({...})` branches for the requested target
   and errors if a required branch has no default.
3. `apply_context_provider` either passes `<X.Provider>` through, translates it into the
   target's context API, or rejects it with the target named.
4. A `match target` calls the sibling generator module; `customElement` is an alias for
   `webcomponent`. The target list is the `TARGETS` constant in the same file.

`Options` carries the two modes (`modern`, `types`) with `Options::MODERN` and
`Options::COMPAT`. Shared heavy lifting lives in sibling modules:

- `crates/core/src/codegen/css.rs` parses and merges style objects into CSS for the
  generators.
- `crates/core/src/codegen/types.rs` renders prop types, props interfaces/parameter
  types and `.d.ts` declarations (`emit_declaration_for`). `generate_types` and
  `type_sidecar_path` in `codegen/mod.rs` produce the sidecar artifact for the targets
  that support one (`react`, `solid`, `vue`, `svelte`, `angular`).
- One module per target under `crates/core/src/codegen/` (for example `react.rs`,
  `svelte.rs`, `vue.rs`, `solid.rs`, `react_native.rs`, `webcomponent.rs`) turns the
  `Value` into target source text.

### Emit and orchestration

Core returns strings; files, processes and HTTP live outside it.

- **CLI:** `crates/cli/src/cli.rs` (`parse_args`, `run`, `build_component`) reads files or
  stdin, validates/camel-cases the target name, prints the outline via
  `mitosis_rs_core::parse::outline` when no target is given, prints IR with
  `--emit-ir`, and for `-t <target>` calls `codegen::generate`, writing to stdout or
  `--out-dir` (with an optional `.d.ts` sidecar from `generate_types`).
  `crates/cli/src/main.rs` only calls `cli::run`.
- **Project build:** `crates/build/src/build.rs` (`execute`, `run`) reads
  `mitosis.config.json`, resolves the project root and output directory, walks files,
  detects components with `project::is_component_path`, orders them with
  `project::dependency_order`, then calls `mitosis_rs_core::build` and
  `codegen::generate` per component and target. It writes
  `<dest>/<target>/<relative-path>` (rewriting the component extension), copies
  stylesheets and emits type sidecars. Plain non-Mitosis JS/TS files go through
  `crates/build/src/transpile.rs` (oxc parse → semantic → transform → codegen) and are
  written as `.js`. `crates/build/src/main.rs` strips a leading `build` argument and calls
  `build::run`.
- **Project helpers in core:** `crates/core/src/project.rs` is pure logic over
  `(path, source)` pairs: `validate_target` (project-level `SUPPORTED_TARGETS` are
  `react`, `svelte`, `vue`, `html`, `solid`), `dependency_order`/`topological_order`,
  `source_relative_imports`, `resolve_relative_import`, `compile_project` and path
  predicates. `crates/build` implements its own file I/O around these helpers.
- **WebAssembly component:** `crates/component/src/lib.rs` implements the WIT world
  from `wit/compiler.wit` by calling core directly (`build` + `codegen::generate` with
  `Options::MODERN`, `project::compile_project`, and pretty-printed IR for `emit_ir`).
- **HTTP/MCP edge:** `crates/edge/src/api.rs` contains `route(method, path, body)` and
  the endpoint/MCP logic on top of core. `crates/edge/src/main.rs` is only the axum
  shell.
- **Validity gate:** `crates/validate/src/lib.rs` exposes `validate_output`, the
  format-specific checks (`validate_js`, `validate_html`, `validate_with_node`) and
  re-exports `codegen::TARGETS` from core as its target list. `crates/validate/src/main.rs`
  builds each input with core and runs the checks with a report; targets without an
  available parser (`marko`, `alpine`, `liquid`, `swift`, `mitosis`, `template`)
  are reported as skipped rather than errors.

Data-flow diagram:

```text
  .lite.tsx / .lite.jsx  (or *.context.lite.ts)
            |
            |  source: &str, path
            v
  crates/core/src/builder/mod.rs
  build / build_compat / build_with_file
  (oxc_parser parses TSX, collects state/props/hooks/JSX)
            |
            |  serde_json::Value (IR JSON from ir::Component)
            v
  crates/core/src/codegen/mod.rs
  generate(target, &Value, path, Options)
  (resolve_target_blocks -> apply_context_provider -> dispatch)
            |
            +--> per-target generators in crates/core/src/codegen/*.rs
            |    helpers: css.rs (styles), types.rs (props/.d.ts)
            |
            v
  String (target source)  [+ optional .d.ts from generate_types]
            |
            +--> crates/cli/src/cli.rs ............ stdout / --out-dir
            +--> crates/build/src/build.rs ........ dest/<target>/...
            |    (transpile.rs for plain JS/TS, stylesheet copies)
            +--> crates/component/src/lib.rs ...... WIT compile / emit_ir
            +--> crates/edge/src/api.rs ........... HTTP / MCP JSON

  Separate debug path, not part of compilation:
  source -> crates/core/src/parse.rs::outline -> text (CLI without -t)
```

## Where do I change X?

| Task | Files |
|---|---|
| Add a target | `crates/core/src/codegen/mod.rs` (`TARGETS`, `generate` dispatch) and a new generator module under `crates/core/src/codegen/`; also update the duplicate lists/registration in `crates/cli/src/cli.rs`, `crates/component/src/lib.rs` and, for project builds, `crates/core/src/project.rs`; `crates/validate` reads the core `TARGETS` constant directly. |
| Change a prop type | `crates/core/src/ir.rs` (`PropType`, `PropField`, `Types`), `crates/core/src/builder/mod.rs` (`prop_type`, `types_from_params`, `types_from_metadata`), `crates/core/src/codegen/types.rs` (`render_prop_type`, `props_interface`, `emit_declaration_for`), then the affected target generator. |
| Touch the CLI | `crates/cli/src/cli.rs` (`parse_args`, `usage`, `run`) and `crates/cli/src/main.rs`. |
| Touch packaging | `packaging/npm/mitosis-rs/package.json`, `packaging/npm/mitosis-rs/lib/run.js`, `packaging/homebrew/mitosis-rs.rb`; generator scripts `scripts/npm-packages.mjs` and `scripts/brew-formula.mjs`. |
| Add a validation rule | `crates/validate/src/lib.rs` (`validate_output` and `validate_js` / `validate_html` / `validate_with_node`), with coverage in `crates/validate/tests/regression.rs`. |

## Non-goals and known limits

- **No runtime or bundled framework:** the compiler only parses source and emits target
  source strings; the targets provide their own runtime.
- **No plugin system:** target selection is a compile-time `match` over `TARGETS` and
  sibling generator modules in `crates/core/src/codegen/mod.rs`; there is no plugin
  loading mechanism.
- **No file or process I/O in core:** `crates/core` is a library of compiler and project
  helpers; file walking, config reading, writes and HTTP live in `cli`, `build`,
  `component`, `validate` and `edge`.
- **No JavaScript config or bundler:** the project build reads `mitosis.config.json`
  (not `.js`/`.ts` configs), and transpiles plain JS/TS files one by one with oxc instead
  of running a JavaScript bundler.
- **No full TypeScript type model or type checker:** `PropType` is a deliberately small
  vocabulary with an `Any` fallback, and validation re-parses emitted output rather than
  type-checking it. Several target outputs (`marko`, `alpine`, `liquid`, `swift`,
  `mitosis`, `template`) are skipped by the validity gate because no parser is available
  for them.
- **Project target list is narrower than codegen:** `crates/core/src/project.rs`'s
  `validate_target` accepts `react`, `svelte`, `vue`, `html`, `solid`, and
  `crates/build` additionally exempts `angular`; the single-file CLI and codegen `TARGETS`
  know the full 21-target set.
