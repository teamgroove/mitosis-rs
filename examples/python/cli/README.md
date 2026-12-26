# Python · CLI

A command-line tool that compiles every `*.lite.tsx` below a directory, recursively, into
an output directory. It talks to the WebAssembly component of `mitosis-rs` directly through
the Python adapter — no Node, no JavaScript.

```bash
uv venv .venv
uv pip install -r requirements.txt
. .venv/bin/activate
python compile_dir.py ../../../testdata/components -t svelte -o out
```

Calling convention: `compile_dir.py <input> -t <target> [-o <outdir>]`.
`-t/--target` (or `--to`) is required. With `-o/--out-dir` the files are written into the
output directory; without `-o` the generated code goes to `stdout`. `-h/--help` prints the
usage line.

The file extensions in the output directory follow the target: `.jsx` for `react` and
`solid`, `.svelte` for `svelte`, `.vue` for `vue`, `.html` for `html`, otherwise `.js`.

## Output

Real output for `../../../testdata/components` (at this state of the repository):

```text
button        svelte       148 bytes  -> out/button.svelte
counter       svelte       339 bytes  -> out/counter.svelte
form          svelte        80 bytes  -> out/form.svelte
list          svelte       157 bytes  -> out/list.svelte
slots         svelte        35 bytes  -> out/slots.svelte
5 compiled, 0 failed, 5 total, 759 bytes
```

Every line names the component, the target, the size in bytes and the path written.
The last line sums up the number of successful, failed and total components found, plus
the total size.

## Errors

When a component fails (syntax error or unknown target), the cause is reported with the
file name on `stderr`; the remaining components keep running and the process exits with
code `1`.

```text
error: broken.lite.tsx: <eingabe>: parse: parse error: Expected `:` but found `<`
0 compiled, 1 failed, 1 total, 0 bytes
```
