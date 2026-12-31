# Blood Vue emitter spike — report

Package: `blood/vue-emitter` (Blood 0.0.28).

## Result

The Blood emitter reads the IR JSON produced by `mitosis-rs --emit-ir <fixture>` and emits the Vue SFC. All six Vue fixtures are byte-identical to the Rust CLI reference in standard mode, including the trailing newline.

| fixture | Rust `-t vue` stdout bytes | Blood emitter bytes | standard stdout | Blood `--compat` vs Rust `--compat` | checked-in `.vue.txt` bytes | relation |
|---|---:|---:|---|---|---:|---|
| button | 261 | 261 | identical | identical | 311 | differs (golden is compat) |
| counter | 557 | 557 | identical | identical | 651 | differs (golden is compat) |
| form | 299 | 299 | identical | identical | 319 | differs (golden is compat) |
| list | 357 | 357 | identical | identical | 345 | differs (golden is compat) |
| repro | 494 | 494 | identical | identical | 418 | differs (golden is compat) |
| slots | 189 | 189 | identical | identical | 173 | differs (golden is compat) |

Measured by `./compare.sh`:

```
Summary: standard stdout byte-identical 6/6; --compat reference byte-identical 6/6; Rust --compat == checked-in golden 6/6; Blood --compat == checked-in golden 6/6
```

Reference relation: the checked-in `testdata/golden/<name>.vue.txt` files are Rust's `--compat -t vue` output (compatibility mode, with the legacy `Could not replace node.` prefix lines and legacy CSS class names). The standard CLI invocation `mitosis-rs -t vue <fixture>` uses modern mode by default and produces different bytes. The compare script therefore treats standard `-t vue` stdout as the byte reference and reports the compat/golden relation separately; `--compat` was also implemented and matches both the Rust compat emitter and the six checked-in goldens. The script obtains fresh IR with `--emit-ir` as specified; the checked-in `testdata/golden/list.ir.json` is older and omits the `key` binding now present in the fixture source.

## How much of `vue.rs` was reproduced

Measured with `wc -l` / `awk`:

- `crates/core/src/codegen/vue.rs`: 2386 lines total; 2214 lines before `#[cfg(test)]` (production code), 172 lines of Rust tests.
- `crates/core/src/codegen/css.rs`: 1353 lines total; 768 lines before its tests. Vue calls only the CSS object parser/renderer and class/style merge subset; those helpers were reproduced in `css.blood`.
- Blood package line counts: `emitter.blood` 2577 lines (90 functions), `css.blood` 594 lines (28 functions), `json.blood` 237 lines (22 functions), `main.blood` 63 lines, `package.blood` 5 lines; 3476 lines of `.blood` total. `compare.sh` is 88 lines.

Implemented features (ported from `vue.rs` plus the helpers it calls):

- template rendering: `Fragment`, `Slot`, `Show` (including `else` branches), `For` (key placement, long-line wrapping, template index fallback), inline-fragment vs block layout, whitespace/blank-line rules, attribute and event binding rendering, block/self-closing tag tables;
- CSS collection in both modes: compatibility class naming/counting/hashes, modern namespace class naming and unique suffixes, generated class stripping, dynamic style merging, scoped style block, component `style` merging, CSS object parser/renderer with nested blocks and dynamic custom properties, dash-case properties;
- prop/noise scanning (`count_refs`, template bindings, hooks, state, context set values), compatibility `Could not replace node.` prefix reproduction, generated `props` sections and defaults;
- refs/forwardRef member rewriting, modern template/script ref rewriting (`state.x`/`props.x`), template key expression modernization;
- imports (including modern side-effect/export-all/re-export forms and path rewriting), state `data`/`computed`/`methods`, `onMount`/`onUpdate` (including `updated` merging and dependency watches), `onUnMount`, inline context `provide`/`inject`;
- JSON handling via a small ordered JSON value layer (`json.blood`) replacing `serde_json::Value`/`Map` order semantics.

Explicitly partial / not ported:

- TypeScript prop interfaces and `options.types` (`super::types::{props_interface, types_of, props_type_name}`), so the typed `props_interface` section is always absent;
- `.context.lite` module emission (`generate_context` / `render_context_object`);
- pre-dispatch transforms outside `vue.rs` (`resolve_target_blocks`, `apply_context_provider`), which the Rust CLI runs before `vue::generate`; this spike starts from the IR JSON emitted by `--emit-ir`;
- CSS helpers not used by Vue (`hoist_media_css`, style-object template helpers).

All six fixtures exercise the ported standard and compat paths; the unported branches above are documented rather than silently stubbed.

## What Blood made easier

- `std.json.Value.parse` plus a tiny conversion gave a working ordered JSON tree without external dependencies; the whole package builds as a single executable.
- `blood check` diagnostics were precise about ownership, moves, view escapes, and failure propagation, and caught real mutation/aliasing hazards while porting the JSON-tree transformations. `blood test` and `blood lint` run quickly and gave actionable fixes (the final package has 0 lint findings).
- `for ... in move` and explicit `mut`/`move` parameters made control-flow ownership visible, and `str` interpolation made most code generation concise once literal `$` was escaped.

## What Blood made harder

- There is no serde-like dynamic JSON/object API with ergonomic in-place mutation; every JSON mutation (`class`, `style`, `key`, `meta`, scripts) required rebuilding or cloning paths through a custom `J` layer. Rust's `&mut Value` is much terser here.
- Pattern matching an owned enum does not automatically move payloads: functions consuming a `J` or `std.json.Value` needed `move` parameters and `match move`, and loops over borrowed entries needed owned conversion to avoid view-escape errors. This accounting was the largest source of compiler-iteration time.
- A few ergonomic gaps showed up: no `if let`, no `let mut` (fine, but the port required mechanical rewrites), no `str::chars().rev()`/string method convenience used by the Rust code (chars were materialized and scanned), and nested string interpolation with escaped quotes had to be precomputed or pushed piecewise.
- Blood 0.0.28 discovers packages from the working directory: `blood check blood/vue-emitter` from the repository root fails with `no Blood workspace or package found`; the package commands must be run from `blood/vue-emitter` (`blood check .`, `blood lint .`, `blood test .`).

## Maintainability verdict

**Maintainable, conditional on shared infrastructure.** Blood hosts this emitter without language blockers and reaches byte parity on all six fixtures in both standard and compat modes (6/6 each). The emitter module itself is 2577 Blood lines against 2214 non-test Rust lines in `vue.rs` — comparable, with the extra lines mostly the explicit ownership/JSON plumbing, not a different algorithm. A full port would be worthwhile if the JSON value layer and CSS parser are extracted as reusable Blood modules (they are 237 + 594 lines here and the CSS subset parallels `css.rs`), rather than duplicated in every target emitter. If each emitter must carry its own JSON/CSS shim, the maintenance cost is higher than keeping the Rust generator. The remaining unported Vue branches (typed props interfaces, context modules, pre-dispatch target/provider resolution) are bounded features, not evidence that Blood cannot host the emitter.
