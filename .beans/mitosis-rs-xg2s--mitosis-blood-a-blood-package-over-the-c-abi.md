---
# mitosis-rs-xg2s
title: 'mitosis-blood: a Blood package over the C ABI'
status: completed
type: task
priority: normal
created_at: 2026-12-31T19:45:08Z
updated_at: 2026-12-31T20:26:50Z
parent: mitosis-rs-w355
---

An idiomatic Blood package on top of `mitosis-rs-capi`, so a Blood program can compile a component
without spawning a process and without knowing a C ABI.

Blood has the seam already: `extern service C { @c_symbol("name") fn ...; }` resolves at link time
(their own `pkg_manifest_tests.blood` asserts this), and `docs/targets.md` names `cdylib` as a
target. The skill at ~/.config/opencode/skills/blood documents the syntax that applies.

## Scope

```
Package { name: "mitosis" }

pub fn mitosis.compile(lite: str, target: str) -> Result<str, mitosis.Error>
pub fn mitosis.compile_ir(ir_json: str, target: str) -> Result<str, mitosis.Error>
pub fn mitosis.targets() -> Result<Vec<str>, mitosis.Error>
pub fn mitosis.version() -> str
```

- Wrap the raw pointers once, in one module; nothing above it sees a `CPtr`.
- Every allocation freed exactly once, including on the error path.
- The error carries the message from `mitosis_rs_last_error`, not a generic string.

## Acceptance

- A Blood program compiles `testdata/typed/card.lite.tsx` to `vue` and `svelte`; both outputs are
  byte-identical to the CLI's output for the same input (compared in the test, not by eye).
- A test asserts a bad target yields an error naming the target, and that the process does not
  abort.
- `blood check` and `blood lint` are clean; `blood test` passes.
- The package documents which Blood version it was built against (0.0.28 today) and refuses
  nothing silently.

## Summary of Changes

Closed in lane blood-package-xg2s (merged into main as 5613d66; verdict pass in reviews/xg2s-blood-package-xg2s.md; gate 8/8 green, 281 tests). Added blood/mitosis Blood 0.0.28 package over mitosis-rs-capi: raw pointers confined to ffi.blood with single free paths incl last_error/static version rules, public compile/compile_ir/targets/version with Error carrying C ABI message, staticlib link via vendor/lib, test.sh builds capi+cli and runs blood check (ok), blood lint (0 findings), blood test 5/5 covering card.lite.tsx vue/svelte and IR byte-identical to CLI, bad target message + continued execution, 21 targets, version 0.0.6; README documents 0.0.28, linking, API, errors.
