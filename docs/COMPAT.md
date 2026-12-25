---
title: "Two modes of operation"
description: "The switch between 'like the original' and 'with the fixes'."
group: Guide
order: 4
---
# Two Modes of Operation

Since 2026-12-22, `mitosis-rs` has two modes. The decision: **cleaned up is the default,
byte-exact is compatibility mode.** This keeps the measuring instrument without letting
its quirks define the product.

## Standard (without a flag)

- **One** trailing newline after the output, no blank line.
- Usage errors end with **exit 2** (Unix convention: 1 = processing error, 2 = invocation).
- This is the version a user gets.

## `--compat`

Reproduces the original CLI byte-exactly, including its quirks:

- appends an **additional** newline (the original does that via its `print` path),
- answers usage errors with **exit 1**.

This mode is the basis of `scripts/gate.sh` (90 recorded cases, byte-exact),
`scripts/compare.py`, and `scripts/challenges.py`. All three invoke the binary with
`--compat` — they check compatibility, not the standard.

## Why Not Simply "Only Better"

A port that "improves" during porting can no longer distinguish errors from intent.
The byte-exact mode is the only state in which it is proven that the translation is
correct. It therefore remains a regression net — not a product.

Evidence of its value: the Vue generator lost a blank line after `Show` blocks during
the merge of the Props lane. The rate in the challenge corpus remained unchanged
(whitespace is normalized there), `check.sh` was green — **only the byte gate found
it.**

## What Still Needs Cleaning Up (Ordered by Visibility)

1. **Builder.io remnants in HTML**: `data-el="…"` attributes and `<!-- state.count -->`
   comments are runtime artifacts of the Builder platform. They are meaningless in
   standalone HTML.
2. **CSS class names in Vue output**: `class="div"` comes from the original's CSS
   namespace logic and collides with real class names.
3. **Hidden runtime dependencies**: React output pulls `valtio/utils` (`useLocalProxy`),
   Svelte output `on-change`. Neither is declared anywhere; anyone embedding the output
   gets a runtime error.
4. **Babel legacy baggage in transpile**: `export const x` is regrouped into `const x;`
   + `export { x }`.

Items 1–3 are in the generator and will be addressed after the Context lane (the same
files). Item 4 is in transpile and is independent.
