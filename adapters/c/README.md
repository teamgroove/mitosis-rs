# C adapter (`adapters/c`)

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

A thin C library that runs the WebAssembly component `mitosis-rs-component`
(`wasm32-wasip2`, WIT world `compiler` in `wit/compiler.wit`) through the
**wasmtime C API**. It is the shared foundation for languages without their own
component-model hosting (PHP, Ruby, Lua, C#, Java/JNI, Go/cgo, …).

## Quick start / acceptance

```bash
cd adapters/c
./build.sh
./test
```

`build.sh` builds the component (if `target/wasm32-wasip2/release/mitosis_rs_component.wasm`
is missing yet), fetches the wasmtime C API tarball into `vendor/wasmtime` when needed,
and invokes `make`. Output:

- `libmitosis.a` – `mitosis.o` + embedded component (`component.o`)
- `libmitosis.so` – the same code as a shared library for hosts that can only `dlopen`
  (PHP FFI, Ruby Fiddle, C# P/Invoke); its `DT_RUNPATH` points at `vendor/wasmtime/lib`
- `test` – the acceptance tests
- headers: `mitosis.h` (API), `vendor/wasmtime/include` (wasmtime C API)

Prerequisites: a C compiler (`cc`, `ld`, `objcopy`, `ar`), `curl`, `tar` with xz,
and Rust/Cargo with the `wasm32-wasip2` target. On x86_64/aarch64 Linux the matching
tarball is fetched automatically.

## Getting the wasmtime C API

Default is version `52.0.1` (override with `WASMTIME_VERSION=…`):

```bash
curl -fL -o wasmtime.tar.xz \
  https://github.com/bytecodealliance/wasmtime/releases/download/v52.0.1/wasmtime-v52.0.1-x86_64-linux-c-api.tar.xz
tar -xJf wasmtime.tar.xz
mkdir -p vendor && cp -a wasmtime-v52.0.1-x86_64-linux-c-api/{include,lib} vendor/wasmtime/
make WASMTIME_DIR=vendor/wasmtime
```

The tarball contains `include/` and `lib/libwasmtime.a` as well as `lib/libwasmtime.so`.
Linking uses the shared library by default with
`-Wl,-rpath,'$ORIGIN/vendor/wasmtime/lib'`; for static linking in your own programs pass
`vendor/wasmtime/lib/libwasmtime.a` instead of `-lwasmtime` (plus `-lpthread -ldl -lm`).
An existing system/own directory can be used via
`WASMTIME_DIR=/path/to/wasmtime ./build.sh`. `vendor/` is gitignored and re-fetched by
`build.sh` when needed.

Alternatively the C API can be built from the wasmtime source tree:
`cargo build --release -p wasmtime-c-api` (see
<https://github.com/bytecodealliance/wasmtime/tree/main/crates/c-api>).

## Component: embedded

The roughly 3 MB component is **embedded**, not loaded from disk at runtime: `build.sh`
copies `target/wasm32-wasip2/release/mitosis_rs_component.wasm` to `component.wasm`,
`ld -r -b binary` turns it into `component.o` (symbols
`_binary_component_wasm_start/_end`), `objcopy` places the data in `.rodata`.
The result is a single-file-capable `libmitosis.a` with no path dependencies; the
component is only rebuilt when the wasm is missing from the workspace target. To load
dynamically, read `component.wasm` at runtime and feed it to `wasmtime_component_new`.

## API (`mitosis.h`)

```c
mitosis_ctx *mitosis_new(void);
void         mitosis_free_ctx(mitosis_ctx *);
int          mitosis_compile(mitosis_ctx *, const char *source,
                             const char *target, const char *path,
                             char *out, size_t out_len);
int          mitosis_compile_project(mitosis_ctx *, const char **paths,
                                     const char **sources, size_t count,
                                     const char *entry, const char *target,
                                     char *out, size_t out_len);
int          mitosis_targets(mitosis_ctx *, char *out, size_t out_len);
int          mitosis_emit_ir(mitosis_ctx *, const char *source,
                             char *out, size_t out_len);
const char  *mitosis_last_error(mitosis_ctx *);
```

- `mitosis_compile` passes `compile(source, path, target)` to the component in WIT
  order; the C signature is `(source, target, path)` as above.
- `mitosis_compile_project` passes `compile-project(files, entry, target)` where
  `files` is built from the parallel `paths`/`sources` arrays (`count` entries). The
  result is serialized to `out` as a JSON object mapping output filename to generated
  code: `{"App.jsx":"…","Header.jsx":"…"}`, with JSON-escaped string values and a
  terminating NUL.
- Returns `0` (`MITOSIS_OK`) or an error code (`1` buffer too small, `2` component
  returned `Err(string)`, `3` wasmtime error/trap, `4` invalid argument). The error
  text is available from `mitosis_last_error` (never `NULL`). A buffer that is too
  small always returns `MITOSIS_ERR_BUFFER_TOO_SMALL` instead of truncating.
- `mitosis_targets` writes the 21 targets comma-separated, NUL-terminated.
- The context wraps engine, store (with WASI-p2 configuration), linker, component
  instance and the exported functions from the interface export
  `mitosis:compiler/compile`. It is not thread-safe; instantiate per thread/context.
- `build.sh` builds the component from `"${CARGO_TARGET_DIR:-$ROOT/target}"`, so
  shared cargo caches work as well as a plain `./build.sh` with the repo-local target.
- Call example and acceptance tests: `test.c`.

## Acceptance

`./test` runs the eight cases from `docs/ADAPTER-TESTS.md` against
`testdata/components/counter.lite.tsx`, prints `t<n> ok` or `t<n> FAIL <reason>` per
case, prints `adapter c: n/8` at the end, and exits 0 only at 8/8:

1. `t1` – `targets()` returns exactly 21 entries, including `react`, `svelte`,
   `webcomponent`.
2. `t2` – `compile(..., "react")` contains `function Counter` and `useState`.
3. `t3` – `compile(..., "svelte")` contains `<script>` and `{#if count > 0}`.
4. `t4` – `compile(..., "gibtsnicht")` errors with a message containing
   `unbekanntes Ziel: gibtsnicht`.
5. `t5` – compiling `export default function (` errors with a non-empty message.
6. `t6` – `emit_ir()` returns valid JSON with `@type` =
   `@builder.io/mitosis/component` and `name` = `Counter`.
7. `t7` – `compile_project` on `App.lite.tsx` + `Header.lite.tsx` yields keys
   `App.jsx` / `Header.jsx` whose bodies contain `function Counter` /
   `function Header`.
8. `t8` – `compile_project` with target `gibtsnicht` errors with a message containing
   `unbekanntes Ziel`.

Known difference: the generator currently emits English target validation errors
(`unknown target: …`) while cases `t4`/`t8` assert the German text required by the
matrix (`unbekanntes Ziel …`). The C adapter reports those two cases as failing
rather than weakening the assertion; `crates/` is intentionally unchanged.
