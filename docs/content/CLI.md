---
title: "CLI"
description: "Command-line input paths: --emit-ir and --from-ir, IR version 1, flags that compose, and error behavior."
group: Reference
order: 4
---
# CLI

`mitosis-rs` translates `.lite.tsx` components to any of 21 targets, or reads a component tree directly as JSON Mitosis IR.

## `--emit-ir`

`--emit-ir <file>` (or `-` for stdin) parses the component and prints the Mitosis IR as pretty JSON on stdout. Standard output carries a top-level numeric `version` field:

```json
{
  "@type": "@builder.io/mitosis/component",
  "name": "Button",
  "version": 1
}
```

`version` is the IR format version (`1`). It is envelope metadata: consumers can refuse a shape they do not understand, and `--from-ir` strips it before handing the component tree to codegen.

Compatibility mode (`--compat --emit-ir`) omits `version` so its output stays byte-identical to the recorded goldens under `testdata/golden/`.

## `--from-ir`

`--from-ir <file>` reads Mitosis IR JSON from a file, and `--from-ir -` reads it from stdin. The input is deserialised into the typed `ir::Component` contract (the same IR `--emit-ir` prints), then runs the same codegen path as `.lite.tsx` source input:

```sh
mitosis-rs --from-ir component.ir.json -t vue
mitosis-rs --emit-ir Card.lite.tsx | mitosis-rs --from-ir - -t react
mitosis-rs --from-ir component.ir.json -t react --out-dir out
mitosis-rs --from-ir component.ir.json -t react --emit-types --out-dir out
```

Flags compose as they do for source input:

- `-t, --to <target>` chooses any of the 21 targets (stdout unless `--out-dir` is given).
- `--out-dir <dir>` writes one output file per input; with `--from-ir card.json` the output stem is `card`.
- `--emit-types` writes the `<name>.d.ts` prop-type sidecar where the target supports it (`react`, `solid`, `vue`, `svelte`, `angular`), and still requires `--out-dir`.

`--from-ir` requires `-t <target>` and cannot be combined with `--emit-ir` or positional source files. Missing option values and those combinations are usage errors (exit code `2` in standard mode).

For every component fixture in `testdata`, output from `--emit-ir` followed by `--from-ir -t X` is byte-identical to `-t X` from the `.lite.tsx` source for all 21 targets.

### Version handling

`--from-ir` accepts `version: 1` and version-less IR (compatibility-mode and legacy/golden shape). Any other value is refused before codegen:

```text
version: unsupported IR version 2 (this build supports version 1)
```

### Errors

Malformed input fails with a non-zero exit code and a message naming the offending field or JSON location instead of only serde's line/column:

- Invalid JSON syntax: `invalid IR JSON: ... at line 1 column 2` (line/column from the parser).
- Missing required field: `name: missing field`.
- Wrongly typed field: `name: expected string, found number`, or nested `children[0].name: expected string, found number`.
- Unsupported version: `version: unsupported IR version 999 (this build supports version 1)`.
- Missing or unreadable file: `cannot read <path>: ...` (exit code `1`, like source input errors).

The WebAssembly component exposes the same entry as `compile-ir`; see [Adapters](ADAPTERS.md).
