# JavaScript adapter (`adapters/js`)

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis,
> https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

A thin Node binding for the mitosis-rs WebAssembly component (`wasm32-wasip2`,
WIT world `compiler` in `wit/compiler.wit`) through `jco` transpilation — no
bundler required. `demo.mjs` prints one compiled component; `test/` holds the
adapter test suite.

## Setup

Run from the repository root:

```bash
cargo build --release --target wasm32-wasip2 -p mitosis-rs-component
npm install --prefix adapters/js --no-audit --no-fund
COMP="${CARGO_TARGET_DIR:-$PWD/target}/wasm32-wasip2/release/mitosis_rs_component.wasm"
npx --yes @bytecodealliance/jco transpile "$COMP" -o adapters/js/out
```

`node_modules/`, `out/`, and the Rust build artifacts are gitignored, so a fresh
clone needs these steps before running anything.

## Tests

```bash
cd adapters/js && npm test
```

or directly:

```bash
cd adapters/js && node --test test/
```

`test/adapter.test.mjs` uses Node's built-in `node:test` and
`node:assert/strict` against the shared fixture
`testdata/components/counter.lite.tsx`. The suite is the eight-case matrix from
`docs/ADAPTER-TESTS.md`: cases `t1`–`t8` cover targets, React/Svelte output,
unknown target, invalid source, IR emission, and project compilation/errors.

## Demo

```bash
cd adapters/js && node demo.mjs
```

Compiles `testdata/components/counter.lite.tsx` to React and writes the result
to stdout.
