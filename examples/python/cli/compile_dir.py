"""mitosis-rs from the command line: compile every .lite.tsx in a directory.

    python compile_dir.py testdata/components -t svelte [-o out]

Uses the Python adapter around the WebAssembly component — no Node, no
JavaScript. With -o, writes one file per component and prints a line per
component and a summary; without -o, prints the generated code to stdout.
Exits non-zero if any component failed.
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

USAGE = "%(prog)s <input> -t <target> [-o <outdir>]"


def output_extension(target: str) -> str:
    return EXTENSIONS.get(target, ".js")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        usage=USAGE,
        description="Compile every *.lite.tsx below a directory with mitosis-rs.",
    )
    parser.add_argument("input", type=Path, help="directory to search recursively")
    parser.add_argument(
        "-t",
        "--target",
        "--to",
        dest="target",
        required=True,
        help="target, e.g. svelte, vue, react",
    )
    parser.add_argument(
        "-o",
        "--out-dir",
        dest="out_dir",
        type=Path,
        default=None,
        help="directory for generated files (default: print to stdout)",
    )
    args = parser.parse_args(argv)

    if not args.input.is_dir():
        parser.error(f"source directory not found: {args.input}")

    known = mitosis_rs.targets()
    if args.target not in known:
        parser.error(
            f"unknown target: {args.target} (known: {', '.join(known)})"
        )

    sources = sorted(args.input.rglob("*.lite.tsx"))
    extension = output_extension(args.target)
    compiled = 0
    failed = 0
    total_bytes = 0

    width = max((len(path.stem) for path in sources), default=0)

    for source_path in sources:
        relative = source_path.relative_to(args.input).as_posix()
        name = relative[: -len(".lite.tsx")]

        try:
            source = source_path.read_text(encoding="utf-8")
            code = mitosis_rs.compile(source, args.target, relative)
        except (mitosis_rs.MitosisError, OSError, UnicodeError) as error:
            failed += 1
            print(f"error: {source_path}: {error}", file=sys.stderr)
            continue

        data = code.encode("utf-8")
        if args.out_dir is not None:
            out_path = args.out_dir / f"{name}{extension}"
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_bytes(data)
            print(
                f"{name:<{width}}  {args.target:<8}  {len(data):>6} bytes"
                f"  -> {out_path}"
            )
        else:
            sys.stdout.write(code)
            if not code.endswith("\n"):
                sys.stdout.write("\n")

        compiled += 1
        total_bytes += len(data)

    if args.out_dir is not None:
        print(
            f"{compiled} compiled, {failed} failed, "
            f"{len(sources)} total, {total_bytes} bytes"
        )
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
