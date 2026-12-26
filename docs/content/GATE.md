---
title: "Gate"
description: "90 recorded cases compared against the original compiler, byte for byte."
group: Reference
order: 2
---
# Gate

The gate runs with one command:

    scripts/gate.sh

It builds `target/debug/mitosis-rs`, checks the recording in `rust/app-cases` against
`testdata/gate/inputs.jsonl` and the current template, re-records missing or stale cases
with `scripts/orig.sh`, and then replays all cases with `scripts/mine.sh`. Results:
`testdata/gate/report.json` and `testdata/gate/REPORT.md`.

A green gate (exit 0) means: every recorded case — 30 inputs plus 60 generated semantic
traps — yields with the port exactly the same exit code, the same stdout, and the same
stderr as the current original. The comparison is byte-exact, without normalizing
whitespace or error messages.

A green gate does not mean: correctness outside the recorded cases, agreement with
static goldens, or Prettier-compliant formatting. Red runs end with exit 1 and the
deviations in the report; cases are not reduced in the process.
