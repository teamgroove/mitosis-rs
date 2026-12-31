---
# mitosis-rs-w355
title: 'mitosis for Blood: C ABI, Blood package, one emitter spike'
status: in-progress
type: epic
priority: normal
created_at: 2026-12-31T19:45:07Z
updated_at: 2026-12-31T19:47:19Z
---

mitosis should be usable from Blood, the language blooddesign is written in, and through it from
any tool that holds a component tree instead of JSX text.

Three pieces, in this order, because each one is verifiable before the next starts:

  1. `mitosis-rs-capi` - a C ABI in Rust. Verifiable with our own gate.
  2. `mitosis-blood` - a Blood package over that ABI. Verifiable with `blood check`/`blood test`.
  3. A Blood emitter spike (Vue) - proves whether Blood can host compiler code at all.

Not a port. Measured 2026-12-31: 52 Rust files, 43 094 lines, of which the 21 codegens are
30 997 lines. A second full implementation means a third source of truth next to the JS original
and this Rust one, with no conformance harness that compares all three - the divergence failure
we argue against everywhere else.

Toolchain on this host: blood 0.0.28 at ~/.local/share/blood, symlinked into ~/.local/bin, the
official skill installed at ~/.config/opencode/skills/blood. Verified: `blood build`, `check`,
`lint` all report ok on a smoke program.
