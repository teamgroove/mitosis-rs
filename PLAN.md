# mitosis-rs — Mitosis in Rust, then as wasm

Status: 2026-12-22, M0 complete.

## 1. Goal

A compiler that translates Mitosis components (`*.lite.tsx`) into the target languages —
written in Rust, built for `wasm32-wasip1`.

The trigger: the JS route through Javy works, but it has three hard limits that cannot be
patched away.

| | Javy/JS | Rust/WASI |
|---|---|---|
| wasm size | 14 MB | 1.49 MB (M0, parser only) |
| runtime | 390–900 ms | 49 ms (M0) |
| `argv` | not available | available |
| filesystem | not available | available (preopens) |
| `build` (glob, config) | impossible (esbuild ELF, `ENOEXEC`) | feasible |

Non-goal: feature parity with every Mitosis quirk on day one. The first target languages
are the ones the JS build could already handle: `react`, `svelte`, `vue`, `html`, `solid`.

## 2. Architecture

One binary crate, modules along the three compiler stages:

```
src/main.rs        entry point, delegates to cli
src/cli.rs         argv, stdin, files, --emit-ir, -t <target>
src/ir.rs          Mitosis IR as serde structs        <- the contract
src/parse.rs       oxc parser + AST helpers (M0 done)
src/builder/*.rs   AST -> IR  (props, state, control flow, styles)
src/gen/react.rs   IR -> code
src/gen/svelte.rs
src/gen/vue.rs
src/gen/html.rs
src/gen/solid.rs
testdata/golden/   test vectors (JSON + expected target code)
scripts/goldens.mjs generates the test vectors from the real Mitosis
```

## 3. The contract: the IR

The decisive point of the whole project. Mitosis' own `parseJsx` returns a JSON structure
(`MitosisComponent`). That structure **is the contract**, not a reinvention:

- The generators become portable 1:1, because their input stays the same.
- Every step becomes **measurable**: we generate the IR with the real Mitosis and diff
  ours against it. No "looks similar".

```ts
// this is how the goldens come about
import { parseJsx } from '@builder.io/mitosis';
parseJsx(source, { typescript: false })   // -> MitosisComponent
```

Normalisation for the diff: drop `node_id`/`span`-style fields, sort keys, ignore
whitespace. Everything else has to match exactly.

## 4. Milestones with acceptance criteria

| # | Scope | Acceptance (checkable) |
|---|---|---|
| **M0** ✅ | oxc parser, JSX tree walk | `mitosis-rs comp2.lite.tsx` prints the JSX tree correctly, including `Show`/`For` children inside arrow functions |
| **M1** | `ir.rs` + goldens | `--emit-ir` diffs clean against the golden JSON for 5 components |
| **M2** | IR builder: props, state, `Show`, `For`, `css` | IR diff green for the same 5, plus 2 new ones |
| **M3** | React generator | `-t react` emits code that is identical to the CLI output after normalisation |
| **M4** | Svelte + HTML | same for both |
| **M5** | `build`: glob, `mitosis.config.js`, several files | project with 3 components, 2 targets, one invocation |
| **M6** | release: size budget, `wasmer.toml`, package | `< 3 MB` wasm, `wasmer run` with the `-t` flag, package builds |

The order is deliberately contract-first: without M1 every later step is flying blind.

## 5. Parallelisation (herdr + opencode)

**Ground rule: one lane = one disjoint set of files.** Two agents in the same file create
merge conflicts that cost more than the parallelism buys. The contract (`src/ir.rs`) is
therefore fixed **serially** before the fan-out starts.

| Lane | Files | Depends on | Startable |
|---|---|---|---|
| **A — goldens** | `scripts/goldens.mjs`, `testdata/golden/**` | nothing (uses the real Mitosis) | **immediately** |
| **B — packaging** | `wasmer.toml`, `scripts/build-wasm.sh`, `.gitignore` additions | nothing | **immediately** |
| **C — IR builder** | `src/builder/**` | M1 (contract) | after M1 |
| **D — React gen** | `src/gen/react.rs` | M1 + fixtures | after M1 |
| **E — Svelte/Vue/HTML** | `src/gen/{svelte,vue,html}.rs` | M1 + fixtures | after M1 |
| **F — CLI/build** | `src/cli.rs`, `src/build.rs` | M0 (done) | after the structure split |

Procedure per lane:

```bash
herdr worktree create --cwd ~/workspace/projects/mitosis-rs \
  --branch feature/<lane> --base master --path ~/workspace/projects/mitosis-rs-<lane> \
  --label <lane> --no-focus
herdr pane run <pane_id> 'cd <worktree> && ~/.opencode/bin/opencode run --auto "$(cat <prompt>)" > agent.log 2>&1'
herdr agent list
```

**Merge gate (every time, not optional):**

```bash
git diff --stat master..feature/<lane>     # scratch files only => the lane delivered nothing
cargo test                                  # has to be green
diff <(target/debug/mitosis-rs --emit-ir x.lite.tsx) testdata/golden/x.json
```

## 6. Risks, named honestly

1. **The IR builder is the hard part**, not the parser. Mitosis' heuristics
   (`useState`, `useStore`, `onMount`/`onUpdate`, `bind:`, `refs`, `context`,
   `subComponents`, prop defaults, getters/setters, spread) grew over years. Hence the
   goldens first: they show immediately which field is missing.
2. **Prettier parity** is not byte-identical without Prettier. First stage: normalised
   diff (whitespace ignored). Later `dprint-plugin-typescript` as a crate, if the effort
   pays off.
3. **oxc API churn**: the version is pinned to `0.164`. Updates only deliberately, with a
   green test run before and after.
4. **Size budget**: in JS every generator dragged its own compiler along (Svelte 12 MB,
   Angular 22 MB). In Rust we emit strings — the 3 MB budget is realistic, but it has to
   be measured, not believed.

## 7. Open decisions (René)

- **Repository**: ✅ decided — `git@gitlab.com:rsx-gitlab/mitosis-rs.git`, private.
  All lanes push there (`git remote: gitlab`).
- **Licence**: MIT like Mitosis, or our own?
- **Scope**: the 5 target languages the JS build could handle, or all ~20 of Mitosis'
  targets (`angular`, `lit`, `qwik`, `stencil`, `marko`, `taro`, `swift` …)?

## 8. What M0 proved today

```
$ mitosis-rs comp2.lite.tsx
// comp2.lite.tsx — 6 JSX nodes
<div [css]>
  <Show [when]>
    <span>
  <button [onClick]>
  <For [each]>
    <p [key]>
```

Parsing, tree walking and the WASI target are in place. Everything else is translation
work.

## 9. Crate structure (the split)

The compiler is separated into three workspace crates:

```text
crates/
  core/    lib   parse.rs, ir.rs, builder/, codegen/   (the byte-exact chain)
  cli/     bin   mitosis-rs: -t, --emit-ir, stdin/file
  build/   bin   mitosis-rs-build: glob, config, project output; build.rs + transpile.rs
```

`crates/core` (`mitosis-rs-core`) contains no process or file logic; the public API is
small (`build`, `codegen::generate`, the `ir` types, `parse::outline`). The binaries stay
thin: arguments, file input/output, calls into `core`. No feature flags — the split is the
crate boundary. The distributable cli artefact stays
`target/wasm32-wasip1/release/mitosis-rs.wasm`; the project build lives in
`mitosis-rs-build` (`mitosis-rs-build.wasm`) and therefore outside the small compiler
binary.
