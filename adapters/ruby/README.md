# Ruby adapter (`adapters/ruby`)

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

A pure-Ruby binding to the shared C library `adapters/c/libmitosis.so`, loaded with
`Fiddle` from the standard library. It drives the embedded `mitosis-rs-component`
WebAssembly component through the wasmtime C API and exposes the same operations as
the C adapter.

## Requirements

- Ruby >= 3.0 (standard library only: `fiddle` and `json`; no gems)
- The C adapter built first:

```bash
cd adapters/c && ./build.sh
```

`libmitosis.so` carries a `DT_RUNPATH` to `adapters/c/vendor/wasmtime/lib`, so no
`LD_LIBRARY_PATH` is needed. The Ruby library loads `../../c/libmitosis.so` relative
to its own file (`adapters/ruby/lib/mitosis_rs.rb`), never via a hardcoded absolute path.

## Usage

```ruby
require_relative "adapters/ruby/lib/mitosis_rs"

source = File.read("testdata/components/counter.lite.tsx", encoding: "UTF-8")

ctx = MitosisRs::Context.new
begin
  ctx.targets                    # => ["react", "svelte", ...] (21 entries)
  js = ctx.compile(source, "react", "counter.lite.tsx")
  svelte = ctx.compile(source, "svelte")
  ir = ctx.emit_ir(source)       # JSON string
  out = ctx.compile_project(
    { "App.lite.tsx" => source, "Header.lite.tsx" => source.gsub("Counter", "Header") },
    "App.lite.tsx",
    "react"
  )                              # => { "App.jsx" => "...", "Header.jsx" => "..." }
ensure
  ctx.close                      # alias: ctx.free; idempotent
end
```

Errors from the component/adapter raise `MitosisRs::Error` with the message reported by
`mitosis_last_error`. Output buffers start at 256 KiB and grow once to 512 KiB when the
C API returns `MITOSIS_ERR_BUFFER_TOO_SMALL` (rc 1).

## Tests

The suite is a plain Ruby script (no minitest/rspec) covering cases `t1`–`t8` from
`docs/ADAPTER-TESTS.md`:

```bash
cd adapters/ruby && ruby test/adapter_test.rb
```

It prints `t<n> ok` or `t<n> FAIL <reason>` per case, then `adapter ruby: n/8`, and
exits 0 only at 8/8.
