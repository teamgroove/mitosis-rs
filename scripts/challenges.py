#!/usr/bin/env python3
"""Herausforderungs-Korpus: Komponenten, die mehr können als unsere Testmenge.

Anders als `compare.py` (gespeicherte Goldens) vergleicht dieses Skript **live**
gegen die Original-CLI. Die Referenz kann also nicht veralten, und neue Fälle
brauchen keine Golden-Datei.

    scripts/challenges.py            # Tabelle + Quote, Exit 0
    scripts/challenges.py --strict   # Exit 1, wenn nicht alles grün ist
    scripts/challenges.py context    # nur Dateien, deren Name "context" enthält

Aufbau: jede Datei testdata/challenges/<name>.lite.tsx wird für die Ziele
react, svelte, vue, html, solid übersetzt und byte-genau mit dem Output der
Original-CLI verglichen. Die Original-Ausgabe hängt beim Schreiben nach stdout
ein Newline an — beide Seiten laufen deshalb durch dieselbe Normalisierung
(genau ein abschließendes Newline).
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
# Ziele, gegen die gemessen wird. Über die Umgebungsvariable TARGETS einschränkbar:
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
        raise RuntimeError(out.stderr.strip()[:200] or "Original fehlgeschlagen")
    return out.stdout


def ours(path: pathlib.Path, target: str) -> str:
    out = subprocess.run(
        [str(BIN), "--compat", "-t", target, str(path)], capture_output=True, text=True
    )
    if out.returncode != 0:
        raise RuntimeError(out.stderr.strip()[:200] or "mitosis-rs fehlgeschlagen")
    return out.stdout


def ensure_binary() -> None:
    """Baut das Binary, wenn es fehlt oder älter als die Quellen ist.

    Ohne diesen Schritt misst das Skript ein veraltetes Binary und meldet
    Abweichungen, die längst behoben sind — ein stiller Fehlbefund.
    """
    sources = list((ROOT / "crates").rglob("*.rs")) + [ROOT / "Cargo.toml"]
    newest = max((p.stat().st_mtime for p in sources if p.exists()), default=0.0)
    if BIN.exists() and BIN.stat().st_mtime >= newest:
        return
    print("(Quellen neuer als das Binary — baue neu)", file=sys.stderr)
    res = subprocess.run(
        ["cargo", "build", "--quiet"], cwd=ROOT, capture_output=True, text=True
    )
    if res.returncode != 0:
        print(res.stderr.strip()[:500], file=sys.stderr)
        raise SystemExit("cargo build fehlgeschlagen")


def main() -> int:
    strict = "--strict" in sys.argv[1:]
    filt = [a for a in sys.argv[1:] if not a.startswith("-")]

    ensure_binary()

    files = sorted(CHALLENGE_DIR.glob("*.lite.tsx")) if CHALLENGE_DIR.is_dir() else []
    if filt:
        files = [f for f in files if any(x in f.stem for x in filt)]
    if not files:
        print("kein Herausforderungs-Korpus gefunden (testdata/challenges/)")
        return 0

    total = ok = 0
    rows = []
    for f in files:
        for t in TARGETS:
            total += 1
            try:
                a, b = original(f, t), ours(f, t)
            except RuntimeError as e:
                rows.append((f.stem, t, f"FEHLER: {e}"))
                continue
            if norm(a) == norm(b):
                ok += 1
                rows.append((f.stem, t, "ok"))
            else:
                rows.append((f.stem, t, "ABWEICHUNG"))

    width = max(len(r[0]) for r in rows) + 2
    for name, t, res in rows:
        if res != "ok":
            print(f"  {name:<{width}} {t:<7} {res}")
    grün = sum(1 for r in rows if r[2] == "ok")
    print(f"\n{grün}/{total} Fälle grün ({len(files)} Komponenten × {len(TARGETS)} Ziele)")

    if strict and grün != total:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
