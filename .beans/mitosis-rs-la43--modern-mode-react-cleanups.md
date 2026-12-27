---
# mitosis-rs-la43
title: 'modern mode: react cleanups'
status: completed
type: task
priority: high
tags:
    - codegen
    - modern
created_at: 2026-12-25T16:08:46Z
updated_at: 2026-12-27T02:19:04Z
---

Repo: a mitosis-rs worktree (branch `feature/modern-react-state`).
`mitosis-rs` compiles Mitosis `.lite.tsx` components to 21 targets. Generators have two modes:
`--compat` reproduces the original Mitosis output byte for byte (gate: 90/90 via `scripts/gate.sh`),
the default "modern" mode drops the original's quirks.

YOUR FILE SET (only these):
- `crates/core/src/codegen/react.rs`
- `crates/core/tests/modern_react.rs` (new)

TASK — a hidden runtime dependency in the generated React code.

For a component whose state is an object with getters, setters or methods (a `useStore({...})` with
`get`/`set`, or a plain state object), the modern output starts with:

```
import { useLocalProxy } from "valtio/utils";
…
const state = useLocalProxy({ … });
```

`valtio` is nowhere declared in that output, so anyone who copies the generated component gets a
module-not-found error at runtime. That is the bug.

Fix it in **modern mode only** by emitting a self-contained local proxy store instead of the import:

- A small factory (≈15–25 lines) in the generated file that returns a proxy over the state object.
- Reading `state.x` returns the value; writing `state.x = v` must trigger a re-render of the
  component; getters/methods in the state object must keep working (`this`/`state` references as the
  current generator already produces them).
- No new npm dependency in the output. No import that is not already used by the generated file.
- Keep the generated code readable — this is output a human will read.
- If a faithful implementation is not achievable (e.g. getters that rely on valtio internals), do
  **not** silently keep the import: stop and report the concrete blocker, plus what you tried.

`--compat` output must stay byte-identical — the gate covers it.

VERIFY (paste the numbers)
- `cargo test -p mitosis-rs-core`
- `bash scripts/gate.sh` → `gate: green (90/90)`
- Build the CLI and run a fixture with a store that has a getter:
  `./target/debug/mitosis-rs -t react /tmp/v.lite.tsx` must contain **no** `valtio` and no
  `useLocalProxy`, and must still render the getter.
  Fixture content:
  ```tsx
  import { useState, useStore } from '@builder.io/mitosis';
  export default function Form(props) {
    const state = useStore({
      name: 'a',
      get upper() { return state.name.toUpperCase(); },
    });
    return <input value={state.name} onChange={(e) => (state.name = e.target.value)} />;
  }
  ```
- `./target/debug/mitosis-rs --compat -t react /tmp/v.lite.tsx` must still contain the valtio import.

Tests in `crates/core/tests/modern_react.rs`: modern output has no `valtio`/`useLocalProxy` and
contains the proxy helper; compat output still imports valtio.

- Do not merge into `main`. Commit in English, `git push -u github HEAD`.

ANSWER ONLY WITH (no prose):
adapter: react-state
valtio-in-modern: <none | still present>
reactivity-preserved: <yes|no|unknown>
gate: <90/90 | other>
compat-unchanged: <yes|no>
head: <git rev-parse --short HEAD>

## Summary of Changes

Bereinigt 2026-12-27: modern-mode React uses the self-contained useLocalStore proxy helper with no valtio import/useLocalProxy; crates/core/tests/modern_react.rs covers modern no-valtio, nested/getter stores and compat still using valtio useLocalProxy; gate on main green (160+ tests, clippy 0 warnings, 36/36 goldens). Bean was still todo though work is already on main.
