#!/usr/bin/env python3
"""A single case side by side: original vs. our port.

    python3 scripts/case.py angular counter
    python3 scripts/case.py angular counter --ir      # also the IR
    python3 scripts/case.py angular counter --full    # no line limit

Why this exists: `challenges.py` only reports "MISMATCH". Whoever then looks for the cause
reads the original and the output in full and compares mentally — and that is exactly where
context is lost. This tool shows the difference, not both whole outputs.
"""
from __future__ import annotations

import argparse
import difflib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target/debug/mitosis-rs"
ORIGINAL = Path("/home/agents/workspace/projects/mitosis-wasm/node_modules/.bin/mitosis")
DIRS = [ROOT / "testdata/challenges", ROOT / "testdata/components"]


def find(name: str) -> Path:
    for d in DIRS:
        for cand in (d / f"{name}.lite.tsx", d / name):
            if cand.is_file():
                return cand
    sys.exit(f"component not found: {name} (searched in {', '.join(str(d) for d in DIRS)})")


def run(cmd: list[str]) -> tuple[int, str]:
    p = subprocess.run(cmd, capture_output=True, text=True)
    return p.returncode, (p.stdout if p.returncode == 0 else p.stderr)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("target")
    ap.add_argument("component")
    ap.add_argument("--ir", action="store_true", help="also print the component IR")
    ap.add_argument("--full", action="store_true", help="diff without line limit")
    ap.add_argument("--modern", action="store_true", help="check our standard mode instead of --compat")
    args = ap.parse_args()

    comp = find(args.component)

    code_o, out_o = run([str(ORIGINAL), "compile", "-t", args.target, str(comp)])
    if code_o != 0:
        print(f"original fails for {args.target}:\n{out_o[:1500]}")
        return 2

    mode = [] if args.modern else ["--compat"]
    code_m, out_m = run([str(BIN), *mode, "-t", args.target, str(comp)])
    if code_m != 0:
        print(f"our port fails:\n{out_m[:800]}")
        # Still show the original — that is the desired state.
        print(f"\n=== expected (original, {len(out_o.splitlines())} lines) ===")
        print(out_o[:4000])
        return 1

    if out_o == out_m and not args.modern:
        print(f"identical ({len(out_o.splitlines())} lines) — nothing to do")
        return 0

    diff = list(
        difflib.unified_diff(
            out_o.splitlines(),
            out_m.splitlines(),
            fromfile="expected (original)",
            tofile=f"our port{' (modern)' if args.modern else ' (--compat)'}",
            lineterm="",
            n=3,
        )
    )
    if not args.full:
        diff = diff[:120]
    print("\n".join(diff))
    if not args.full and len(diff) >= 120:
        print("… (truncated; --full shows everything)")

    if args.ir:
        code_i, out_i = run([str(BIN), "--emit-ir", str(comp)])
        if code_i == 0:
            print("\n=== IR (truncated to 60 lines) ===")
            print("\n".join(out_i.splitlines()[:60]))

    return 0 if not diff else 1


if __name__ == "__main__":
    raise SystemExit(main())
