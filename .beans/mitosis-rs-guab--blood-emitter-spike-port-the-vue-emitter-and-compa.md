---
# mitosis-rs-guab
title: 'Blood emitter spike: port the Vue emitter and compare bytes'
status: completed
type: task
priority: low
created_at: 2026-12-31T19:45:08Z
updated_at: 2026-12-31T20:13:59Z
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

## Summary of Changes

Closed in lane vue-emitter-spike-guab (merged into main as 226d00b; verdict pass in reviews/guab-vue-emitter-spike-guab.md; gate green). Blood 0.0.28 package blood/vue-emitter ports codegen/vue.rs (emitter/css/json/main, 3476 Blood lines), blood check/lint clean 0 findings, blood test 3/3, compare.sh standard stdout 6/6 and compat 6/6 byte-identical to Rust CLI and 6/6 compat to checked-in goldens; REPORT.md documents unported typed props/context modules/pre-dispatch transforms and maintainable-conditional verdict. No Rust/docs/scripts changes.
