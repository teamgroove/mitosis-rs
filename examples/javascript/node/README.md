# JavaScript · Node.js

Compiles a `.lite.tsx` component through the `mitosis-rs` WebAssembly component
using the `jco`-generated Node binding.

## Setup

From `examples/javascript/node`:

```bash
npm install
```

## Run

```bash
node compile.mjs ../../../testdata/components/counter.lite.tsx -t svelte
```

Invocation convention: `node compile.mjs <input> -t <target> [-o <outdir>]`.
`-t/--target` (or `--to`) is required. `-o/--out-dir` is optional: with `-o`
the code is written to `<outdir>/<stem><extension>` (e.g. `-o out` writes
`out/counter.svelte`); without `-o` it goes to stdout. `-h/--help` prints the
usage line.

The first run transpiles the WebAssembly component with `jco` into `out/`
(gitignored); later runs reuse it. By default it uses
the release component under your Cargo target directory (honoring `CARGO_TARGET_DIR`)
if you built it with `cargo build --release --target wasm32-wasip2 -p mitosis-rs-component`,
and otherwise the component checked in under `adapters/python/mitosis_rs/`.
Set `MITOSIS_WASM=/path/to/mitosis_rs_component.wasm` to pick another build.

Real output for `counter.lite.tsx` with target `svelte`:

```svelte
<script>

  let count = 0;
  let items = ["a", "b"];
</script>

<div class="div">
  <button
    on:click={(event) => {
      count = count + 1;
    }}>+</button
  >
  {#if count > 0}
    <span>{count}</span>
  {/if}
  {#each items as item}
    <p>{item}</p>
  {/each}
</div>

<style>
  .div {
    color: red;
    padding: 8px;
  }
</style>
```

## Why jco

The compiler is a WebAssembly **component** that speaks **WASI preview 2**
(component model and canonical ABI), which Node's built-in `WebAssembly` does
not instantiate directly; `jco` transpiles it into a plain JS module plus a
`.core.wasm`, and `@bytecodealliance/preview2-shim` supplies the WASI preview 2
imports at runtime.
