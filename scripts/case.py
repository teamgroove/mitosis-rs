#!/usr/bin/env python3
"""Ein einzelner Fall, gegenübergestellt: Original vs. unser Port.

    python3 scripts/case.py angular counter
    python3 scripts/case.py angular counter --ir      # zusätzlich das IR
    python3 scripts/case.py angular counter --full    # ohne Zeilenbegrenzung

Warum es das gibt: `challenges.py` meldet nur "ABWEICHUNG". Wer dann die Ursache sucht,
liest Original und Ausgabe vollständig und vergleicht im Kopf — genau dabei geht der Kontext
verloren. Dieses Werkzeug zeigt den Unterschied, nicht die beiden Ganzen.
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
    sys.exit(f"Komponente nicht gefunden: {name} (gesucht in {', '.join(str(d) for d in DIRS)})")


def run(cmd: list[str]) -> tuple[int, str]:
    p = subprocess.run(cmd, capture_output=True, text=True)
    return p.returncode, (p.stdout if p.returncode == 0 else p.stderr)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("target")
    ap.add_argument("component")
    ap.add_argument("--ir", action="store_true", help="IR der Komponente mit ausgeben")
    ap.add_argument("--full", action="store_true", help="Diff ohne Zeilenbegrenzung")
    ap.add_argument("--modern", action="store_true", help="unseren Standardmodus statt --compat prüfen")
    args = ap.parse_args()

    comp = find(args.component)

    code_o, out_o = run([str(ORIGINAL), "compile", "-t", args.target, str(comp)])
    if code_o != 0:
        print(f"Original scheitert für {args.target}:\n{out_o[:1500]}")
        return 2

    mode = [] if args.modern else ["--compat"]
    code_m, out_m = run([str(BIN), *mode, "-t", args.target, str(comp)])
    if code_m != 0:
        print(f"Unser Port scheitert:\n{out_m[:800]}")
        # Trotzdem das Original zeigen — das ist der Zielzustand.
        print(f"\n=== erwartet (Original, {len(out_o.splitlines())} Zeilen) ===")
        print(out_o[:4000])
        return 1

    if out_o == out_m and not args.modern:
        print(f"identisch ({len(out_o.splitlines())} Zeilen) — nichts zu tun")
        return 0

    diff = list(
        difflib.unified_diff(
            out_o.splitlines(),
            out_m.splitlines(),
            fromfile="erwartet (Original)",
            tofile=f"unser Port{' (modern)' if args.modern else ' (--compat)'}",
            lineterm="",
            n=3,
        )
    )
    if not args.full:
        diff = diff[:120]
    print("\n".join(diff))
    if not args.full and len(diff) >= 120:
        print("… (gekürzt; --full zeigt alles)")

    if args.ir:
        code_i, out_i = run([str(BIN), "--emit-ir", str(comp)])
        if code_i == 0:
            print("\n=== IR (gekürzt auf 60 Zeilen) ===")
            print("\n".join(out_i.splitlines()[:60]))

    return 0 if not diff else 1


if __name__ == "__main__":
    raise SystemExit(main())
