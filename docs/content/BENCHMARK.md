---
title: "Benchmark"
description: "Wall time, peak RSS and install size of mitosis-rs against the original @builder.io/mitosis-cli on one machine."
group: Reference
order: 3
---
# Benchmark

`mitosis-rs` is the Rust port of the original JavaScript Mitosis CLI
(`@builder.io/mitosis-cli` 0.14.4). This page compares the two compilers on the
same inputs on one machine, with `scripts/bench-compare.py`.

## What is measured, and what is not

Two compilers turn the same `.lite.tsx` input into the same target output. The
script runs both as separate processes on every component in
`testdata/components/*.lite.tsx` (6 components) × the targets `react`, `svelte`,
`vue`, `html`, `solid` (30 cases). Each side gets one untimed warm-up run and
then 15 timed warm runs per case; the reported time is the median wall-clock
invocation time. Peak RSS is the maximum `VmHWM` observed for the child in
`/proc/<pid>/status` while it runs (not `getrusage(RUSAGE_CHILDREN)`, which is a
running maximum over all reaped children). The script locates the Rust binary
through `cargo metadata` when `target/release/mitosis-rs` is not at the default
path (this run used `CARGO_TARGET_DIR`).

**A large part of the difference is process startup, not compilation.** The
original runs on Node with its toolchain loaded per invocation; `mitosis-rs` is a
single small static binary. The startup-only measurement (`--version`, same
warm-up and 15-run median) proves it:

| Startup only (`--version`) | Median | RSS |
|---|---:|---:|
| `mitosis-rs --version` | 1.15 ms | 2.73 MiB |
| `mitosis --version` | 1171.01 ms | 199.68 MiB |

The original's 1171.01 ms startup accounts for 88.5% of its 1323.31 ms per-case
median; the gap between the two medians is 1321.76 ms, of which 1169.86 ms
(88.5%) is already present before any component is compiled. These numbers
measure the compiler binaries as shipped, **not** the time spent parsing or
generating code.

## Mode of operation

Both sides produce byte-identical output in every case. `mitosis-rs` was invoked
with `--compat` (see [Two modes of operation](/docs/compat)), which reproduces
the original CLI's output byte for byte, including its extra trailing newline.
All 30/30 cases had identical stdout between `mitosis-rs --compat -t <target>
<file>` and `mitosis compile -t <target> <file>`.

## Results

Host: AMD EPYC-Genoa Processor, 8 cores, 15.6 GiB RAM (Linux x86_64, KVM).
Times are per-invocation medians over 15 warm runs after one untimed warm-up.

| Component | Target | Ours ms | Orig ms | Speedup | Ours RSS | Orig RSS |
|---|---|---:|---:|---:|---:|---:|
| button.lite.tsx | react | 1.56 | 1393.98 | 894.5× | 4.34 MiB | 205.72 MiB |
| button.lite.tsx | svelte | 1.40 | 1353.42 | 963.9× | 4.48 MiB | 204.62 MiB |
| button.lite.tsx | vue | 1.43 | 1298.61 | 905.2× | 4.39 MiB | 204.17 MiB |
| button.lite.tsx | html | 1.50 | 1271.97 | 847.4× | 4.50 MiB | 204.94 MiB |
| button.lite.tsx | solid | 1.48 | 1356.20 | 918.9× | 4.46 MiB | 205.75 MiB |
| counter.lite.tsx | react | 2.03 | 1355.76 | 666.5× | 4.57 MiB | 207.20 MiB |
| counter.lite.tsx | svelte | 1.52 | 1373.91 | 905.1× | 4.65 MiB | 207.66 MiB |
| counter.lite.tsx | vue | 1.63 | 1374.82 | 843.7× | 4.59 MiB | 206.94 MiB |
| counter.lite.tsx | html | 1.54 | 1380.79 | 898.1× | 4.57 MiB | 208.30 MiB |
| counter.lite.tsx | solid | 1.50 | 1400.34 | 934.8× | 4.61 MiB | 212.46 MiB |
| form.lite.tsx | react | 1.96 | 1351.72 | 689.2× | 4.49 MiB | 206.15 MiB |
| form.lite.tsx | svelte | 1.49 | 1258.97 | 845.6× | 4.51 MiB | 204.62 MiB |
| form.lite.tsx | vue | 1.63 | 1321.44 | 810.8× | 4.48 MiB | 204.55 MiB |
| form.lite.tsx | html | 1.47 | 1278.11 | 871.7× | 4.52 MiB | 204.38 MiB |
| form.lite.tsx | solid | 1.59 | 1328.50 | 836.6× | 4.57 MiB | 206.35 MiB |
| list.lite.tsx | react | 1.38 | 1385.65 | 1007.7× | 4.30 MiB | 205.93 MiB |
| list.lite.tsx | svelte | 1.37 | 1283.47 | 939.8× | 4.50 MiB | 204.72 MiB |
| list.lite.tsx | vue | 1.58 | 1287.74 | 813.6× | 4.55 MiB | 204.65 MiB |
| list.lite.tsx | html | 1.69 | 1287.90 | 761.9× | 4.51 MiB | 206.08 MiB |
| list.lite.tsx | solid | 1.59 | 1330.78 | 835.8× | 4.55 MiB | 206.80 MiB |
| repro.lite.tsx | react | 1.37 | 1337.62 | 976.5× | 4.37 MiB | 206.33 MiB |
| repro.lite.tsx | svelte | 1.42 | 1309.35 | 920.0× | 4.60 MiB | 205.57 MiB |
| repro.lite.tsx | vue | 1.74 | 1299.24 | 747.7× | 4.56 MiB | 205.51 MiB |
| repro.lite.tsx | html | 1.76 | 1296.38 | 736.1× | 4.52 MiB | 205.14 MiB |
| repro.lite.tsx | solid | 2.04 | 1355.23 | 664.5× | 4.48 MiB | 206.95 MiB |
| slots.lite.tsx | react | 1.56 | 1325.18 | 851.9× | 4.39 MiB | 204.81 MiB |
| slots.lite.tsx | svelte | 1.62 | 1248.14 | 771.0× | 4.50 MiB | 203.66 MiB |
| slots.lite.tsx | vue | 1.67 | 1293.17 | 775.8× | 4.46 MiB | 204.24 MiB |
| slots.lite.tsx | html | 1.31 | 1230.66 | 939.1× | 4.50 MiB | 203.13 MiB |
| slots.lite.tsx | solid | 1.39 | 1313.86 | 945.0× | 4.48 MiB | 204.80 MiB |

Summary (30/30 cases compiled, identical stdout in all 30):

| Measure | `mitosis-rs --compat` | Original CLI |
|---|---:|---:|
| Per-case median | 1.55 ms | 1323.31 ms |
| Median speedup across cases | 849.6× | — |
| Corpus batch total (sum of per-case medians) | 47.21 ms | 39682.90 ms |
| Batch speedup | 840.6× | — |
| Peak RSS, median across cases | 4.50 MiB | 205.54 MiB |
| Peak RSS, highest case | 4.65 MiB | 212.46 MiB |

### Install size

| Artifact | Size |
|---|---:|
| `mitosis-rs` release binary | 3.6 MiB (3,816,176 bytes) |
| Original's `node_modules` tree (`du -sh`) | 151M |
| Original `@builder.io/mitosis-cli` package alone | 7.7M |

## Honest caveats

- **One machine, one corpus of small components.** These components are a few
  dozen lines each. The measured per-invocation work is dominated by startup, so
  the ratio says little about the compilers' asymptotic throughput.
- **Warm filesystem cache.** Every run happens after a warm-up invocation on the
  same machine, with both binaries and Node's modules already in page cache.
- **Medians, not means.** The table reports median wall time and median peak RSS
  per case; outliers are not averaged in.
- **A huge single component would shift the ratio.** For a very large component,
  parsing and code generation grow while process startup stays roughly fixed, so
  the speedup should approach the compilers' own ratio rather than the ~800× seen
  on this toy corpus.
- **This page measures the CLI processes as invoked.** It does not measure a
  long-lived server, WASM host, or library call embedded in an application.
- **One mode.** `mitosis-rs` ran with `--compat` to match the original's output
  byte for byte; the default standard mode is not benchmarked separately here.

## Parity is not part of this benchmark

Speed is not correctness. Byte-exact parity against the original is verified
separately by [`scripts/gate.sh`](/docs/gate): 90 recorded cases (30 inputs plus
60 generated semantic traps), all byte-identical in `--compat` mode. This
benchmark only claims that both binaries were run on the same 30 cases and
produced the same stdout; it is not a substitute for the gate.

## Reproduce it

```bash
# 1. Build the release CLI (the script finds it via target/release or cargo metadata)
cargo build --release -p mitosis-rs-cli

# 2. Run the benchmark: 1 warm-up + 15 warm runs per case, 6 components x 5 targets
python3 scripts/bench-compare.py --quiet

# JSON is written to $TMPDIR/mitosis-bench-compare.json by default; override:
python3 scripts/bench-compare.py --quiet --runs 15 --json /tmp/bench.json
```

The original CLI is resolved in this order: `--orig PATH`, `MITOSIS_ORIG`,
`node_modules/.bin/mitosis` in the working directory (or at the repository root),
then `mitosis` on `PATH`. The Rust binary is found through `target/release` or
`cargo metadata`, or passed with `--ours PATH` / `MITOSIS_RS`. The script prints
the host (`nproc`-equivalent core count, CPU model, total RAM) at the top, reports
any component/target that fails instead of skipping it, and exits non-zero if
either binary is missing.
