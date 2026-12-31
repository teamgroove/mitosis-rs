---
# mitosis-rs-guab
title: 'Blood emitter spike: port the Vue emitter and compare bytes'
status: in-progress
type: task
priority: low
created_at: 2026-12-31T19:45:08Z
updated_at: 2026-12-31T19:47:19Z
parent: mitosis-rs-w355
---

The question this spike answers: can Blood host compiler code at all? One emitter, byte-compared
against the Rust one, is the cheapest honest answer.

## Scope

Port `crates/core/src/codegen/vue.rs` to Blood, nothing else - no parser, no IR, no other target.
Input is the IR JSON that `--emit-ir` prints; output is the Vue component.

## Acceptance

- For every Vue golden in the repository, the Blood emitter's output is byte-identical to the Rust
  emitter's. Count them and name the ones that differ; a partial result is a finding, not a failure.
- A short report: how much of the Rust file had to be reproduced, what Blood made easier, what it
  made harder, and whether a full port would be maintainable.
- No merge pressure: this is a measurement, and the outcome may well be "do not port".

## Why it is worth the time

If Blood can carry one emitter, the `mitosis-blood` package can later grow a native path for tools
written in Blood. If it cannot, we learn it for two weeks and keep the C ABI as the answer.
