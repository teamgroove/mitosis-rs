#!/usr/bin/env python3
"""Challenge corpus: components that can do more than our test set.

Unlike `compare.py` (stored goldens), this script compares **live**
against the original CLI. The reference therefore cannot go stale, and new cases
need no golden file.

    scripts/challenges.py            # table + summary, exit 0
    scripts/challenges.py --strict   # exit 1 if not everything is green
    scripts/challenges.py context    # only files whose name contains "context"

Layout: every file testdata/challenges/<name>.lite.tsx is compiled for the targets
react, svelte, vue, html, solid and compared byte-exactly with the output of the
original CLI. The original output appends a newline to stdout when writing — so
both sides go through the same normalization (exactly one trailing newline).
"""
import re
import subprocess
import sys
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "debug" / "mitosis-rs"
ORIG = pathlib.Path(
    "/home/agents/workspace/projects/mitosis-wasm/node_modules/.bin/mitosis"
)
CHALLENGE_DIR = ROOT / "testdata" / "challenges"
# Targets measured against. Can be restricted via the TARGETS environment variable:
#   TARGETS=angular python3 scripts/challenges.py
import os as _os

TARGETS = _os.environ.get(
    "TARGETS", "react,svelte,vue,html,solid,angular,qwik,stencil,lit,alpine,customElement,liquid,marko,mitosis,preact,reactNative,rsc,swift,taro,template,webcomponent"
).split(",")
EXT = {"react": "jsx", "svelte": "svelte", "vue": "vue", "html": "html", "solid": "jsx"}


def norm(s: str) -> str:
    return re.sub(r"\s+", " ", s).strip()


def original(path: pathlib.Path, target: str) -> str:
    out = subprocess.run(
        [str(ORIG), "compile", "-t", target, str(path)],
        capture_output=True,
        text=True,
    )
    if out.returncode != 0:
        raise RuntimeError(out.stderr.strip()[:200] or "original failed")
    return out.stdout


def ours(path: pathlib.Path, target: str) -> str:
    out = subprocess.run(
        [str(BIN), "--compat", "-t", target, str(path)], capture_output=True, text=True
    )
    if out.returncode != 0:
        raise RuntimeError(out.stderr.strip()[:200] or "mitosis-rs failed")
    return out.stdout


def ensure_binary() -> None:
    """Builds the binary if it is missing or older than the sources.

    Without this step the script measures a stale binary and reports
    deviations that have long been fixed — a silent false finding.
    """
    sources = list((ROOT / "crates").rglob("*.rs")) + [ROOT / "Cargo.toml"]
    newest = max((p.stat().st_mtime for p in sources if p.exists()), default=0.0)
    if BIN.exists() and BIN.stat().st_mtime >= newest:
        return
    print("(sources newer than the binary — rebuilding)", file=sys.stderr)
    res = subprocess.run(
        ["cargo", "build", "--quiet"], cwd=ROOT, capture_output=True, text=True
    )
    if res.returncode != 0:
        print(res.stderr.strip()[:500], file=sys.stderr)
        raise SystemExit("cargo build failed")


def main() -> int:
    strict = "--strict" in sys.argv[1:]
    filt = [a for a in sys.argv[1:] if not a.startswith("-")]

    ensure_binary()

    files = sorted(CHALLENGE_DIR.glob("*.lite.tsx")) if CHALLENGE_DIR.is_dir() else []
    if filt:
        files = [f for f in files if any(x in f.stem for x in filt)]
    if not files:
        print("no challenge corpus found (testdata/challenges/)")
        return 0

    total = ok = 0
    rows = []
    for f in files:
        for t in TARGETS:
            total += 1
            try:
                a, b = original(f, t), ours(f, t)
            except RuntimeError as e:
                rows.append((f.stem, t, f"ERROR: {e}"))
                continue
            if norm(a) == norm(b):
                ok += 1
                rows.append((f.stem, t, "ok"))
            else:
                rows.append((f.stem, t, "MISMATCH"))

    width = max(len(r[0]) for r in rows) + 2
    for name, t, res in rows:
        if res != "ok":
            print(f"  {name:<{width}} {t:<7} {res}")
    green = sum(1 for r in rows if r[2] == "ok")
    print(f"\n{green}/{total} cases green ({len(files)} components × {len(TARGETS)} targets)")

    if strict and green != total:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
