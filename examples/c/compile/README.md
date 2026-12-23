# C · compile CLI

A small C program that compiles a Mitosis `.lite.tsx` component to any of the
21 targets and prints the generated code (or writes it to an output directory
with `-o`). It runs the embedded
`wasm32-wasip2` component through the wasmtime C API.

## Build

```bash
make
```

The Makefile builds a local `libmitosis.a` from the unmodified adapter sources
in `../../../adapters/c` (`mitosis.c`, `mitosis.h`) plus the workspace's
`mitosis_rs_component.wasm` (found via `CARGO_TARGET_DIR`, building it with
Cargo if missing). Wasmtime's C API is downloaded once into the gitignored
`vendor/wasmtime`. Nothing outside this directory is modified; the adapter is
reused by compiling it directly rather than copying it (so there is no copy to
drift).

## Run

```bash
./compile ../../../testdata/components/counter.lite.tsx -t svelte
```

Invocation convention: `./compile <input> -t <target> [-o <outdir>]`.
`-t/--target` (or `--to`) is required. `-o/--out-dir` is optional: with `-o`
the program writes the code to `<outdir>/<stem><extension>` (e.g. `-o out`
→ `out/counter.svelte`), without `-o` it goes to stdout. Errors go to stderr;
`-h/--help` prints the usage line.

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

## C API (`adapters/c/mitosis.h`)

```c
typedef struct mitosis_ctx mitosis_ctx;

/* Return codes */
#define MITOSIS_OK                    0
#define MITOSIS_ERR_BUFFER_TOO_SMALL  1
#define MITOSIS_ERR_COMPILE           2  /* component returned Err(string) */
#define MITOSIS_ERR_WASMTIME          3  /* runtime/trap error */
#define MITOSIS_ERR_INVALID           4  /* NULL argument etc. */

mitosis_ctx *mitosis_new(void);
void         mitosis_free_ctx(mitosis_ctx *ctx);

/* Compile source for target (e.g. "svelte", "react"); path is the logical
 * filename (e.g. "counter.lite.tsx"). Writes NUL-terminated code to out. */
int mitosis_compile(mitosis_ctx *ctx, const char *source, const char *target,
                    const char *path, char *out, size_t out_len);

/* Supported targets, comma-separated, NUL-terminated. */
int mitosis_targets(mitosis_ctx *ctx, char *out, size_t out_len);

/* Emit the Mitosis IR as JSON. */
int mitosis_emit_ir(mitosis_ctx *ctx, const char *source,
                    char *out, size_t out_len);

/* Last error text for the context (never NULL). */
const char *mitosis_last_error(mitosis_ctx *ctx);
```

`compile.c` starts with a 64 KiB output buffer and doubles it on
`MITOSIS_ERR_BUFFER_TOO_SMALL`. A non-zero return code is reported with
`mitosis_last_error(ctx)`.
