---
title: "Build & Packaging"
description: "Build the CLI, the wasm component and the packages from source."
group: Guide
order: 2
---
# Build & Packaging

## Crate Structure

The code lives in the workspace with seven crates:

```text
crates/
  core/       lib              mitosis-rs-core       parse.rs, ir.rs, builder/, codegen/
  cli/        bin              mitosis-rs            arguments, stdin/file, -t, --emit-ir
  build/      bin              mitosis-rs-build      glob, config, project output; build.rs + transpile.rs
  component/  cdylib           mitosis-rs-component  wasm component facade over wit/compiler.wit
  validate/   lib+bin          mitosis-rs-validate   validity gate for emitted output
  edge/       bin              mitosis-edge          HTTP/MCP service on Wasmer Edge (api.rs, mcp.rs)
  capi/       cdylib+staticlib mitosis-rs-capi      C ABI over core (compile Lite/IR, targets, version, last_error, free)
```

`crates/core` contains the byte-exact compiler chain without process and file
logic; the public API is `build`, `codegen::generate`, the `ir` types, and
`parse::outline`. The binaries are thin and call the core.

`crates/capi` exposes the compiler to C and other FFI hosts as `libmitosis_rs_capi.so` /
`.dylib` / `.a`, with a committed header at `crates/capi/include/mitosis_rs.h` generated
by cbindgen from the Rust declarations. Its compile functions take Lite source or IR JSON
plus a target and return heap-allocated UTF-8 strings matching the CLI's stdout bytes,
with NULL plus a thread-local `mitosis_rs_last_error()` on failure; `mitosis_rs_free()`
releases them (`mitosis_rs_version()` is static and must not be freed). Panics are caught
and never cross the boundary. `scripts/check-capi.sh` builds the crate and runs the C
harness that compares C ABI output byte-for-byte with the CLI.

The project build lives in its own binary `mitosis-rs-build` (same options as
described below with `mitosis-rs build`; `mitosis-rs-build [OPTIONS]`).
The wasm interface accordingly has two modules/commands: `mitosis` (cli,
`target/wasm32-wasip1/release/mitosis-rs.wasm`) and `mitosis-build` (build,
`target/wasm32-wasip1/release/mitosis-rs-build.wasm`).

## Project Build

`mitosis-rs build` translates an entire project with multiple components and
targets in one invocation:

```bash
mitosis-rs build                              # config from the working directory
mitosis-rs build --config x.json              # explicit config file
mitosis-rs build --out-dir dist --targets react,svelte
mitosis-rs build --dry-run                    # only print what would be written
```

### Configuration: `mitosis.config.json`

The original reads `mitosis.config.js`. A Rust binary cannot execute JavaScript;
therefore there is the JSON variant with the same fields:

```json
{
  "files": "src/**/*.lite.tsx",
  "targets": ["react", "svelte"],
  "dest": "dist",
  "exclude": ["**/*.test.lite.tsx"],
  "options": {
    "react": { "typescript": false },
    "svelte": { "typescript": false }
  }
}
```

| Field | Meaning |
|---|---|
| `files` | Glob relative to the working directory (string or list); default `**/*.lite.tsx` and `**/*.lite.jsx` |
| `targets` | Targets, e.g. `["react", "svelte"]` (supported: `react`, `svelte`, `vue`, `html`, `solid`, `angular`) |
| `dest` | Output directory; default `dist`, overridable via `--out-dir` |
| `exclude` | optional exclude globs (string or list) |
| `types` | optional; write `<name>.d.ts` sidecars and typed component output for `react`, `solid`, `vue`, `svelte`, `angular`; asking any other target for types is an error |
| `options` | optional; `options.<target>.typescript: true` generates `.tsx` instead of `.jsx` for `react`/`solid`; `options.<target>.types: true` requests types for one target |

If there is only a `mitosis.config.js` (or `.ts`/`.mjs`/`.cjs`) and no
`.json`, `build` aborts with an error message and points to
`mitosis.config.json` — no defaults are guessed.

### Output Layout

As measured on the original:

```text
<dest>/<target>/<relative-source-path-with-target-extension>
```

Example for `src/nested/badge.lite.tsx` with targets `react` and `svelte`:

```text
dist/react/src/nested/badge.jsx
dist/svelte/src/nested/badge.svelte
```

Subdirectories are preserved. Extensions per target: `react`/`solid` → `.jsx`
(with `typescript: true` `.tsx`), `svelte` → `.svelte`, `vue` → `.vue`,
`html` → `.html`, `angular` → `.ts`. With `types: true` (or
`options.<target>.types: true`) a `<name>.d.ts` sidecar is written next to each
component for `react`, `solid`, `vue`, `svelte` and `angular`; `.tsx` / `.vue` /
`.svelte` / `.ts` also carry the prop declarations inline as described in the
JSX Lite guide's type-artifact table.

`--targets` overrides the targets from the configuration,
`--exclude-targets` removes targets. `--dry-run` writes nothing and only prints
the planned output paths. Exit code 0 only if everything was translated;
otherwise 1 with a list of failed files.

### Which files are components

A file is treated as a Mitosis component only if it ends in `.lite.tsx` or
`.lite.jsx` — the same two extensions the original lists in `COMPONENT_EXTENSIONS.jsx`.
There is no `.lite.ts` and no `.lite.js`: JSX in a `.ts` file collides with TypeScript's
type syntax (`<T>value` is a cast), and Mitosis has no component dialect without JSX.
Unlike Vue, no `lang` attribute is needed — the extension carries the language:
`.tsx` is TypeScript, `.jsx` is JavaScript.

A `.lite.ts`/`.lite.js` file in a project is therefore handled like any other plain
JS/TS file. If it contains JSX, the build fails and says so explicitly instead of
reporting a bare parser error. Single-file CLI calls (`mitosis-rs -t react x.lite.ts`)
are not affected — the original compiles those too.

### Known Limitation

The original hands non-Mitosis JS/TS files (`.js`, `.ts`, …) to
`esbuild.transform(..., { target: 'es6' })`. `mitosis-rs` does the same work through
oxc — parse, transform, codegen — in `crates/build/src/transpile.rs`, one file per
target, and lowers the same syntax to ES6 (optional chaining, nullish coalescing,
`**`, logical assignment, static blocks, `for await`, object rest/spread).

Two differences remain:

- **Private class fields (`#x`)** are left as they are. oxc's `class_properties`
  transform pulls helper functions from `@oxc-project/runtime` into the generated
  code; esbuild inlines its helpers instead. Rather than add a runtime dependency to
  the output, the transform stays off.
- esbuild's helper *style* (`__pow`, `__privateGet`, `== null ? void 0`, hoisted
  `export { … }`) is not reproduced byte for byte. The semantics are the same; the
  `--compat` formatting pass only covers the cases measured in `testdata/transpile`.

## Prerequisites

- Rust toolchain with `cargo` and `rustup`
- Target `wasm32-wasip1` (added as needed by `scripts/build-wasm.sh`)
- [Wasmer](https://wasmer.io/) CLI, e.g. under `~/.wasmer/bin/wasmer`

## Building wasm

```bash
scripts/build-wasm.sh
```

The script:

1. installs `wasm32-wasip1` via `rustup target add` if missing,
2. builds `cargo build --release --target wasm32-wasip1`,
3. prints the size of `target/wasm32-wasip1/release/mitosis-rs.wasm`,
4. aborts with exit code != 0 if the artifact is larger than
   `SIZE_BUDGET_MB` (default `3`).

Override the budget:

```bash
SIZE_BUDGET_MB=2.5 scripts/build-wasm.sh
```

Build manually:

```bash
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
ls -lh target/wasm32-wasip1/release/mitosis-rs.wasm
```

## Smoke Test

```bash
scripts/smoke.sh
```

Builds the wasm, writes `testdata/smoke/button.lite.tsx` (a Mitosis component
with `<button>` and `onClick`), runs the compiler under Wasmer, and checks
exit code 0 as well as non-empty output. `wasmer` is looked up under
`~/.wasmer/bin/wasmer` (or via `WASMER`).

## Building the Package

```bash
~/.wasmer/bin/wasmer package build
```

The manifest `wasmer.toml` defines the private package `wasmer-groove/mitosis-rs`
(the Wasmer account is `wasmer-groove`; `teamgroove` is the GitHub org, not a registry namespace)
(version `0.0.6`, MIT) with the module `mitosis` (WASI, source
`target/wasm32-wasip1/release/mitosis-rs.wasm`) and the command `mitosis`
via the WASI runner `https://webc.org/runner/wasi`. The wasm must be built
beforehand.

## Deploying the API app

`deploy/` holds the Edge app `wasmer-groove/mitosis-api` (`api.mitosis.apps.aicore.run`), built from
`crates/edge` for `wasm32-wasmer-wasi`. One command, including the `/health` verification:

```bash
scripts/deploy-edge.sh            # build, deploy, verify
scripts/deploy-edge.sh --dry-run  # build only
```

`WASMER_TOKEN` must be set. On a `v*` tag the CI job `deploy-edge` does the same, switched on with
the repository variable `WASMER_EDGE_DEPLOY=true`. Current blocker and unblock options:
[`deploy/README.md`](deploy/README.md).

## WASI Target: Limits and Preopens

The WASI sandbox model has no access to the host file system by default.
So the compiler can read a component file or write files, the desired host
directory must be mapped as a preopen.

With Wasmer (current syntax with `--volume`, `--dir` is deprecated):

```bash
~/.wasmer/bin/wasmer run target/wasm32-wasip1/release/mitosis-rs.wasm \
  --volume .:/ -- testdata/smoke/button.lite.tsx
```

Without a preopen, file access fails (`No such file or directory`), and
the process cannot read `argv` paths. Further limits:

- No network, thread, or process APIs without corresponding WASI features.
- Access is limited to explicitly mapped directories; paths are resolved
  relative to the guest path (here `/`).
- `--cwd` has no effect with WASI preview 1 modules; therefore specify paths
  relative to the preopen mapping.
- The binary alternatively reads from `stdin` if no file path is passed.
