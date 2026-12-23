"""mitosis-rs from the command line: compile every .lite.tsx in a directory.

    python compile_dir.py testdata/components out -t svelte

Uses the Python adapter around the WebAssembly component — no Node, no
JavaScript. Prints one line per component and a summary, and exits non-zero
if any component failed.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import mitosis_rs

# Output file extension per target, matching the component's project build.
EXTENSIONS = {
    "react": ".jsx",
    "solid": ".jsx",
    "svelte": ".svelte",
    "vue": ".vue",
    "html": ".html",
}


def output_extension(target: str) -> str:
    return EXTENSIONS.get(target, ".js")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Compile every *.lite.tsx below a directory with mitosis-rs."
    )
    parser.add_argument("source", type=Path, help="directory to search recursively")
    parser.add_argument("output", type=Path, help="directory for generated files")
    parser.add_argument(
        "-t", "--target", default="react", help="target, e.g. svelte, vue, react"
    )
    args = parser.parse_args(argv)

    if not args.source.is_dir():
        parser.error(f"source directory not found: {args.source}")

    known = mitosis_rs.targets()
    if args.target not in known:
        parser.error(
            f"unknown target: {args.target} (known: {', '.join(known)})"
        )

    sources = sorted(args.source.rglob("*.lite.tsx"))
    extension = output_extension(args.target)
    compiled = 0
    failed = 0
    total_bytes = 0

    width = max((len(path.stem) for path in sources), default=0)

    for source_path in sources:
        relative = source_path.relative_to(args.source).as_posix()
        name = relative[: -len(".lite.tsx")]
        out_path = args.output / f"{name}{extension}"

        try:
            source = source_path.read_text(encoding="utf-8")
            code = mitosis_rs.compile(source, args.target, relative)
        except (mitosis_rs.MitosisError, OSError, UnicodeError) as error:
            failed += 1
            print(f"error: {source_path}: {error}", file=sys.stderr)
            continue

        data = code.encode("utf-8")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_bytes(data)

        compiled += 1
        total_bytes += len(data)
        print(f"{name:<{width}}  {args.target:<8}  {len(data):>6} bytes  -> {out_path}")

    print(
        f"{compiled} compiled, {failed} failed, "
        f"{len(sources)} total, {total_bytes} bytes"
    )
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
