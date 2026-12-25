# Lua adapter (`adapters/lua`)

Lua 5.4 binding for the mitosis C adapter (`adapters/c`). Lua 5.4 has no FFI,
so `src/mitosis_lua.c` is a small C module wrapping the C library and Wasmtime
C API.

## Prerequisites

- `lua5.4`
- `liblua5.4-dev` (plus `pkg-config`)
- `gcc` / `make`
- The C adapter built once: `cd ../c && ./build.sh` (produces `libmitosis.a`,
  `mitosis.h`, and `vendor/wasmtime/`)

No LuaRocks dependencies are required.

## Build and test

```bash
cd adapters/lua
make
lua5.4 test/adapter_test.lua
```

`make` builds `build/mitosis.so`. The test suite runs the eight cases from
`docs/ADAPTER-TESTS.md` (`t1`–`t8`) and exits 0 only when all eight pass.

## API

```lua
package.cpath = ".../adapters/lua/build/?.so;" .. package.cpath
local mitosis = require("mitosis")

local ctx = mitosis.new()          -- userdata, __gc frees the context
ctx:targets()                      -- comma-separated target list
ctx:compile(source, target[, path])-- generated code string
ctx:compile_project(files, entry, target)
                                   -- files: { ["App.lite.tsx"] = source, ... }
                                   -- returns JSON object string
ctx:emit_ir(source)                -- IR as JSON string
```

Errors are raised with `luaL_error` carrying the component's error message.
