#!/usr/bin/env python3
"""Merge gate: compares mitosis-rs against the goldens (testdata/golden/).

    scripts/compare.py            # all components, all targets
    scripts/compare.py react      # only one target
    scripts/compare.py -v         # print deviations

Comparison is whitespace-independent (Prettier formatting is not expected).
Exit 0 only if everything matches — otherwise the lane is not done.
"""
import json
import re
import subprocess
import sys
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "debug" / "mitosis-rs"
GOLD = ROOT / "testdata" / "golden"
COMP = ROOT / "testdata" / "components"
TARGETS = ["react", "svelte", "vue", "html", "solid"]


def norm(s: str) -> str:
    return re.sub(r"\s+", " ", s).strip()


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("-")]
    verbose = "-v" in sys.argv[1:]
    targets = args if args else TARGETS

    if not BIN.exists():
        print(f"missing: {BIN} — run `cargo build` first", file=sys.stderr)
        return 2

    components = sorted(p.name[: -len(".lite.tsx")] for p in COMP.glob("*.lite.tsx"))
    if not components:
        print("no components under testdata/components/", file=sys.stderr)
        return 2

    failures = 0

    # 1) IR against Mitosis' own output
    print("IR:")
    for c in components:
        golden = json.loads((GOLD / f"{c}.ir.json").read_text())
        out = subprocess.run([BIN, "--compat", "--emit-ir", COMP / f"{c}.lite.tsx"],
                             capture_output=True, text=True)
        try:
            mine = json.loads(out.stdout)
        except json.JSONDecodeError:
            print(f"  {c:12} ERROR: no JSON ({out.stderr.strip()[:60]})")
            failures += 1
            continue
        if mine == golden:
            print(f"  {c:12} ok")
        else:
            failures += 1
            print(f"  {c:12} MISMATCH")
            if verbose:
                for k in sorted(set(golden) | set(mine)):
                    if golden.get(k) != mine.get(k):
                        print(f"      {k}: golden={str(golden.get(k))[:60]} mine={str(mine.get(k))[:60]}")

    # 2) target code against the goldens
    for t in targets:
        print(f"{t}:")
        for c in components:
            p = GOLD / f"{c}.{t}.txt"
            if not p.exists():
                print(f"  {c:12} no golden")
                continue
            out = subprocess.run([BIN, "--compat", "-t", t, COMP / f"{c}.lite.tsx"],
                                 capture_output=True, text=True)
            if out.returncode != 0:
                print(f"  {c:12} ERROR: {out.stderr.strip()[:60]}")
                failures += 1
                continue
            if norm(out.stdout) == norm(p.read_text()):
                print(f"  {c:12} ok")
            else:
                failures += 1
                print(f"  {c:12} MISMATCH")
                if verbose:
                    import difflib
                    d = difflib.unified_diff(norm(p.read_text()).split(" "),
                                             norm(out.stdout).split(" "),
                                             "golden", "mine", lineterm="", n=2)
                    print("      " + "\n      ".join(list(d)[:12]))

    print()
    print("GREEN" if failures == 0 else f"{failures} mismatch(es)")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
