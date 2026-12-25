# Go adapter (`adapters/go`)

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

Go bindings for the mitosis-rs WebAssembly component. Package `mitosisrs` drives the
C adapter (`adapters/c/libmitosis.a`) through cgo, so it needs no third-party Go modules.

## Prerequisites

- Go 1.22+
- gcc and the C toolchain (cgo)
- A wasmtime C API tarball fetched by `adapters/c/build.sh`

## Build the C adapter once

```bash
cd ../c
./build.sh
```

That produces `libmitosis.a`, `mitosis.h`, and `vendor/wasmtime/{include,lib}`.

## Test

```bash
cd adapters/go
go test ./...
```

The suite runs the eight cases from `docs/ADAPTER-TESTS.md` (`t1`–`t8`) against
`testdata/components/counter.lite.tsx` and prints `adapter go: n/8`; it exits non-zero
unless all eight pass.

## Linking choice: static

`mitosis.go` links statically against both `../c/libmitosis.a` and
`../c/vendor/wasmtime/lib/libwasmtime.a` (plus `-lpthread -ldl -lm`) via cgo LDFLAGS.
No `LD_LIBRARY_PATH` or rpath is needed, so `go test` works from a plain shell and from
foreign test runners alike.

If the `libwasmtime.a` static archive is absent from a custom wasmtime distribution,
switch the cgo LDFLAGS in `mitosis.go` to the shared library and set `LD_LIBRARY_PATH`:

```bash
# Replace the static libwasmtime.a entry with:
#   -L${SRCDIR}/../c/vendor/wasmtime/lib -lwasmtime
export LD_LIBRARY_PATH="$(pwd)/../c/vendor/wasmtime/lib:${LD_LIBRARY_PATH:-}"
go test ./...
```

## API

```go
ctx, err := mitosisrs.New()
defer ctx.Close()

targets, err := ctx.Targets()
code, err := ctx.Compile(source, "react", "counter.lite.tsx")
ir, err := ctx.EmitIR(source)
files, err := ctx.CompileProject(map[string]string{
    "App.lite.tsx": source,
}, "App.lite.tsx", "react")
```

Result buffers start at 256 KiB and grow on `MITOSIS_ERR_BUFFER_TOO_SMALL` (rc=1).
A context is single-threaded, like the C API. `Close` is idempotent and a finalizer is
also installed, but callers should prefer explicit `Close`.
