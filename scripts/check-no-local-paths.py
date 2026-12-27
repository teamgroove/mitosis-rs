#!/usr/bin/env python3
"""Fail when a machine-local absolute path leaks into published docs or the site.

Why this exists: a benchmark script once carried a hardcoded default such as
/home/<user>/projects/.../node_modules/.bin/mitosis. That path travelled from the
script into the report, from the report into BENCHMARK.md, and from there onto the
public site - where it is useless to every reader, discloses the author's home
directory, and cannot even be corrected by the next person who runs the benchmark.

Machine paths have no place in prose. Use a repository-relative path, a placeholder
(<repo>, $TMPDIR, <path-to-binary>) or a description of how a path is resolved.

Run: python3 scripts/check-no-local-paths.py
Escapes a single line: append `docs-path-ok` to that line, with a reason in the text.
"""

from __future__ import annotations

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Directories whose contents are published or shipped. Everything else (testdata
# fixtures, .beans notes, build output) may legitimately mention any path.
SCAN_DIRS = ["docs/content", "docs/src", "docs/public"]
SCAN_FILES = ["README.md", "CONTRIBUTING.md", "PLAN.md"]
SUFFIXES = {".md", ".mdx", ".astro", ".ts", ".tsx", ".js", ".mjs", ".css", ".json", ".svg"}

SKIP_DIRS = {"node_modules", "dist", ".git", ".astro", "target", "vendor"}

PATTERNS = [
    (re.compile(r"/(?:home|Users)/[A-Za-z0-9._-]+/"), "absolute home directory"),
    (re.compile(r"(?<![\w/])/root/"), "absolute /root path"),
    (re.compile(r"(?<![\w/])/mnt/[A-Za-z0-9._-]+/"), "mounted volume path"),
    (re.compile(r"(?<![\w])/var/folders/"), "macOS temp path"),
    (re.compile(r"\b[A-Za-z]:\\\\[A-Za-z0-9._-]+"), "Windows drive path"),
]

ALLOW_MARKER = "docs-path-ok"


def iter_files():
    for name in SCAN_FILES:
        path = os.path.join(ROOT, name)
        if os.path.isfile(path):
            yield path
    for scan_dir in SCAN_DIRS:
        base = os.path.join(ROOT, scan_dir)
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
            for filename in filenames:
                if os.path.splitext(filename)[1] in SUFFIXES:
                    yield os.path.join(dirpath, filename)


def main() -> int:
    findings = []
    for path in iter_files():
        rel = os.path.relpath(path, ROOT)
        try:
            with open(path, encoding="utf-8") as handle:
                for lineno, line in enumerate(handle, 1):
                    if ALLOW_MARKER in line:
                        continue
                    for pattern, label in PATTERNS:
                        match = pattern.search(line)
                        if match:
                            findings.append((rel, lineno, label, match.group(0), line.strip()))
                            break
        except (UnicodeDecodeError, OSError):
            continue

    if not findings:
        print(f"ok: no machine-local absolute paths in {len(list(iter_files()))} published files")
        return 0

    print("error: machine-local absolute path in published content\n")
    for rel, lineno, label, hit, line in findings:
        print(f"  {rel}:{lineno}  [{label}]  {hit}")
        print(f"    {line[:160]}")
    print(
        "\nUse a repository-relative path, a placeholder (<repo>, $TMPDIR, <path-to-binary>),\n"
        "or describe how the path is resolved. A path from one machine is wrong on every\n"
        "other machine and discloses the author's home directory.\n"
        "If the line is genuinely portable, append `docs-path-ok` with the reason."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
