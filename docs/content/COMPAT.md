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

## What the standard mode drops

The default mode keeps the measuring instrument without inheriting its quirks:

- `data-el` attributes in HTML **and** web component output are emitted as `data-bind`; the
  original's attribute name only exists to serve Builder's runtime. The placeholder comments inside
  `<template>` (`<!-- state.count -->`) are gone as well.
- Styled nodes get a scoped class derived from the component name (`counter-1`) instead of the
  original's bare element-name class (`class="div"`), which collided with author classes. Author
  classes are kept.
- React output no longer imports `valtio/utils` (`useLocalProxy`). State objects with getters,
  setters or methods get a self-contained `useLocalStore` helper — a proxy that re-renders on write
  and wraps nested objects through a cache, so `state.user.name = …` still updates the view.
- Svelte output does not import `on-change`; the original pulls it in to watch state.
- `transpile` keeps `export const …` instead of regrouping it into `const …;` plus an export list
  at the end of the file.

`--compat` keeps every one of these, byte for byte.
