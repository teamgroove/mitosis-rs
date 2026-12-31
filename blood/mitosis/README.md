# mitosis — Blood package over the `mitosis-rs` C ABI

Idiomatic Blood bindings for compiling Mitosis Lite components and IR without
spawning a process. The package links the `mitosis-rs-capi` static library and
hides every raw C pointer inside one low-level module (`ffi.blood`).

Built against **Blood 0.0.28** (`blood 0.0.28`, store vintage `#b6a0044a`).

## Public API

```blood
namespace mitosis

pub fn compile(lite: str, target: str) -> Result<str, Error> needs { mitosis.ffi.Backend }
pub fn compile_ir(ir_json: str, target: str) -> Result<str, Error> needs { mitosis.ffi.Backend }
pub fn targets() -> Result<Vec<str>, Error> needs { mitosis.ffi.Backend }
pub fn version() -> str needs { mitosis.ffi.Backend }
```

`Error` is `pub struct Error { pub message: str }` and derives `Show`.
Successful `compile` / `compile_ir` output is byte-identical to the standard
CLI's stdout, including exactly one trailing newline.

Blood 0.0.28 requires a C-calling function to thread its service through
`needs`. The package therefore exposes the `mitosis.ffi.Backend` service
(default layer `mitosis.ffi.Live`, which needs the raw `mitosis.ffi.C` extern
service). Callers never handle pointers: they only provide the layer once at a
root, for example:

```blood
provide { std.sys.Host, mitosis.ffi.Live } {
    let out = mitosis.compile(source, "vue")?
}
```

A `pub fn main()` can instead declare `needs { std.sys.Host, mitosis.ffi.Backend }`
to receive the default `Live` layer.

## Build and test

Run from anywhere:

```sh
blood/mitosis/test.sh
```

The script:

1. builds `mitosis-rs-capi` and `mitosis-rs-cli` with
   `cargo build --locked -p mitosis-rs-capi -p mitosis-rs-cli`, honoring
   `CARGO_TARGET_DIR` if set (otherwise `<repo>/target`);
2. copies `<target-dir>/debug/libmitosis_rs_capi.a` into `vendor/lib/` (the
   path named in `package.blood` is package-relative, never absolute);
3. runs `blood check`, `blood lint`, and `blood test` from the package cwd.

The staticlib is linked, so no `LD_LIBRARY_PATH` or rpath is required at
runtime. `package.blood` links `libmitosis_rs_capi.a` with `-pthread`.

### Running Blood directly

Blood 0.0.28 discovers packages from the current directory, so run from
`blood/mitosis`. After `test.sh` has populated `vendor/lib/`:

```sh
cd blood/mitosis
blood check
blood lint
blood test
```

Tests use paths relative to the package cwd by default:

- CLI: `../../target/debug/mitosis-rs`
- fixture: `../../testdata/typed/card.lite.tsx`
- C API manifest: `../../crates/capi/Cargo.toml`

`test.sh` overrides the CLI and fixture through `MITOSIS_CLI` and
`MITOSIS_FIXTURE` when `CARGO_TARGET_DIR` puts the build elsewhere. The test
binary links the static archive, so it needs no loader environment.

## Error behavior and refusals

- Every failure returns an explicit `Err(mitosis.Error)`. The message is copied
  from `mitosis_rs_last_error` and that C string is freed before returning. If
  the C ABI reports NULL (or invalid UTF-8), the error text names the operation,
  e.g. `mitosis compile failed: C ABI returned no error message`.
- A bad target produces the C ABI message naming the target, e.g.
  `unknown target: not-a-target (known: ...)`; the test also confirms the process
  continues and compiles a valid target afterwards.
- Interior NUL bytes in `lite`, `ir_json`, or `target` are rejected before any C
  call by `std.ffi.CStr.from_str`; nothing is silently truncated.
- `targets()` parses the C ABI's JSON array with `std.json.Value.parse` and
  returns an error on malformed JSON, a non-array value, or a non-string entry.
- Every returned pointer from compile, compile_ir, targets, and last_error is
  freed exactly once with `mitosis_rs_free`, including on error paths.
- The static pointer from `mitosis_rs_version` is never freed. `version()` has
  no `Result` in its API; the impossible-but-defensive NULL or invalid-UTF-8
  case returns the explicit string `"unknown"` rather than silently freeing or
  defaulting to empty.
- No API is unported. `compile`, `compile_ir`, `targets`, and `version` all call
  the corresponding C ABI entry point.

## Files

- `package.blood` — manifest, `ffi` symbol whitelist, relative staticlib link
- `error.blood` — `mitosis.Error`
- `ffi.blood` — the only module with `extern service C`, `CStr` handling,
  `Backend` service + `Live` layer, and the pointer/free helpers
- `mitosis.blood` — public `compile`, `compile_ir`, `targets`, `version`
- `mitosis_tests.blood` — CLI byte-comparison (Lite and IR), bad target,
  21-target list, version check
- `test.sh` — reproducible build + check/lint/test driver
