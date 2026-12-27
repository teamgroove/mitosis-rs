#!/usr/bin/env python3
"""Benchmark mitosis-rs against the original @builder.io/mitosis-cli.

Measures every component in testdata/components/*.lite.tsx against the five
common targets. Both sides are invoked as separate processes with output
discarded, one untimed warm-up run, then N timed warm runs per case.

Peak RSS is the maximum VmHWM observed for the child in /proc/<pid>/status
while it runs (polled until wait4 reaps it). getrusage(RUSAGE_CHILDREN) is
not used: it reports a running maximum over all previously reaped children,
not the peak of one invocation.

Only the Python 3 standard library is used.
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGETS = ["react", "svelte", "vue", "html", "solid"]


def resolve_orig(explicit: str | None) -> str | None:
    """Where the original CLI lives: --orig, then MITOSIS_ORIG, then ./node_modules, then $PATH.

    Never a hardcoded absolute path. A default like /home/<someone>/... is one machine's
    layout; it ends up in the report, from there in the docs, and then the next reader
    cannot run the benchmark at all.
    """
    if explicit:
        return explicit
    if os.environ.get("MITOSIS_ORIG"):
        return os.environ["MITOSIS_ORIG"]
    for candidate in (
        os.path.join("node_modules", ".bin", "mitosis"),
        os.path.join(ROOT, "node_modules", ".bin", "mitosis"),
    ):
        if os.path.isfile(candidate):
            return candidate
    return shutil.which("mitosis")


def eprint(*args):
    print(*args, file=sys.stderr)


def read_cpu_model():
    try:
        with open("/proc/cpuinfo", encoding="utf-8", errors="replace") as f:
            for line in f:
                if line.lower().startswith("model name"):
                    return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor() or platform.machine() or "unknown"


def read_total_ram():
    try:
        with open("/proc/meminfo", encoding="utf-8") as f:
            for line in f:
                if line.startswith("MemTotal:"):
                    return int(line.split()[1]) * 1024
    except OSError:
        pass
    try:
        return os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES")
    except (ValueError, OSError):
        return 0


def human_bytes(n):
    if n is None:
        return "n/a"
    value = float(n)
    for unit in ("B", "KiB", "MiB", "GiB"):
        if value < 1024 or unit == "GiB":
            if unit == "B":
                return f"{int(value)} B"
            return f"{value:.1f} {unit}"
        value /= 1024
    return f"{value:.1f} GiB"


def find_rust_binary():
    env = os.environ.get("MITOSIS_RS")
    if env:
        return os.path.abspath(env)
    primary = os.path.join(ROOT, "target", "release", "mitosis-rs")
    if os.path.isfile(primary) and os.access(primary, os.X_OK):
        return primary
    try:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        target_dir = json.loads(out)["target_directory"]
        candidate = os.path.join(target_dir, "release", "mitosis-rs")
        if os.path.isfile(candidate) and os.access(candidate, os.X_OK):
            return candidate
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError):
        pass
    return primary


def find_node_modules(orig_bin):
    try:
        real = os.path.realpath(orig_bin)
    except OSError:
        real = orig_bin
    cur = os.path.dirname(real)
    while True:
        if os.path.basename(cur) == "node_modules":
            return cur
        parent = os.path.dirname(cur)
        if parent == cur:
            return None
        cur = parent


def dir_size_bytes(path):
    if not path or not os.path.exists(path):
        return None, None
    stderr = None
    try:
        out = subprocess.run(
            ["du", "-sh", path], capture_output=True, text=True, check=True
        ).stdout.strip()
        human = out.split("\t", 1)[0]
    except (OSError, subprocess.CalledProcessError) as exc:
        human = None
        stderr = str(exc)
    try:
        out = subprocess.run(
            ["du", "-sk", path], capture_output=True, text=True, check=True
        ).stdout.strip()
        kib = int(out.split("\t", 1)[0])
        size = kib * 1024
    except (OSError, subprocess.CalledProcessError, ValueError):
        size = None
    return size, human or stderr


def peak_rss_kib(pid):
    try:
        with open(f"/proc/{pid}/status", encoding="utf-8", errors="replace") as f:
            for line in f:
                if line.startswith("VmHWM:"):
                    return int(line.split()[1])
    except (OSError, ValueError):
        return None
    return None


def invoke(cmd):
    """Run one command; return (wall_ms, peak_rss_mib, exit_code)."""
    t0 = time.perf_counter()
    proc = subprocess.Popen(
        cmd,
        cwd=ROOT,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    peak_kib = 0
    status = None
    while True:
        sample = peak_rss_kib(proc.pid)
        if sample and sample > peak_kib:
            peak_kib = sample
        pid, status, _rusage = os.wait4(proc.pid, os.WNOHANG)
        if pid:
            break
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    proc.returncode = os.waitstatus_to_exitcode(status)
    return elapsed_ms, peak_kib / 1024.0, proc.returncode


def capture(cmd):
    """Run one command and capture stdout/stderr (warm-up and parity check)."""
    proc = subprocess.run(
        cmd,
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        errors="replace",
    )
    return proc.returncode, proc.stdout, proc.stderr


def summarize(samples):
    walls = [s[0] for s in samples]
    rss = sorted(s[1] for s in samples)
    return {
        "runs": len(samples),
        "median_ms": statistics.median(walls),
        "min_ms": min(walls),
        "max_ms": max(walls),
        "median_rss_mib": statistics.median(rss),
        "max_rss_mib": max(rss),
    }


def measure_side(cmd, runs, label):
    warm = capture(cmd)
    if warm[0] != 0:
        return {"status": "failed", "error": warm[2].strip()[:200]}, warm
    samples = []
    for _ in range(runs):
        wall, rss, code = invoke(cmd)
        if code != 0:
            return {"status": "failed", "error": f"exit {code} on timed run"}, warm
        samples.append((wall, rss))
    result = {"status": "ok"}
    result.update(summarize(samples))
    return result, warm


def fmt(value, digits=2):
    if value is None:
        return "n/a"
    return f"{value:.{digits}f}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runs", type=int, default=15, help="timed warm runs per case (min 15)")
    parser.add_argument("--json", dest="json_path", default=None, help="path to write JSON results")
    parser.add_argument("--orig", default=None,
                        help="path to the original mitosis CLI (or MITOSIS_ORIG; "
                             "default: ./node_modules/.bin/mitosis, then mitosis on PATH)")
    parser.add_argument("--ours", default=None, help="path to mitosis-rs (or MITOSIS_RS)")
    parser.add_argument("--quiet", action="store_true", help="suppress progress, still print tables")
    args = parser.parse_args()

    if args.runs < 15:
        parser.error("--runs must be at least 15")

    def log(*parts):
        if not args.quiet:
            eprint(*parts)

    ours_bin = args.ours or find_rust_binary()
    orig_bin = resolve_orig(args.orig)
    if not (os.path.isfile(ours_bin) and os.access(ours_bin, os.X_OK)):
        eprint(f"error: mitosis-rs not found/executable at {ours_bin}")
        eprint("build it with: cargo build --release -p mitosis-rs-cli")
        return 2
    if not orig_bin:
        eprint("error: original mitosis CLI not found.")
        eprint("install it (npm i @builder.io/mitosis-cli) and run from that directory,")
        eprint("or pass --orig PATH / set MITOSIS_ORIG.")
        return 2
    if not (os.path.isfile(orig_bin) and os.access(orig_bin, os.X_OK)):
        eprint(f"error: original mitosis CLI not found/executable at {orig_bin}")
        return 2

    components = sorted(glob.glob(os.path.join(ROOT, "testdata", "components", "*.lite.tsx")))
    if not components:
        eprint("error: no testdata/components/*.lite.tsx inputs found")
        return 2

    host = {
        "cpu": read_cpu_model(),
        "cores": os.cpu_count() or 0,
        "ram_bytes": read_total_ram(),
        "platform": platform.platform(),
        "kernel": platform.release(),
    }

    log(f"[bench] host: {host['cpu']} | {host['cores']} cores | {human_bytes(host['ram_bytes'])} RAM")
    log(f"[bench] ours: {ours_bin}")
    log(f"[bench] orig: {orig_bin}")
    log(f"[bench] {len(components)} components x {len(TARGETS)} targets, "
        f"{args.runs} warm runs + 1 warm-up per side")

    cases = []
    for comp in components:
        name = os.path.basename(comp)
        for target in TARGETS:
            ours_cmd = [ours_bin, "--compat", "-t", target, comp]
            orig_cmd = [orig_bin, "compile", "-t", target, comp]
            log(f"[bench] {name} -> {target}")
            ours, ours_warm = measure_side(ours_cmd, args.runs, "ours")
            orig, orig_warm = measure_side(orig_cmd, args.runs, "orig")
            same = None
            if ours["status"] == "ok" and orig["status"] == "ok":
                same = (ours_warm[0] == orig_warm[0] and ours_warm[1] == orig_warm[1])
            case = {
                "component": name,
                "target": target,
                "ours": ours,
                "orig": orig,
                "same_stdout_compat": same,
            }
            if ours["status"] == "ok" and orig["status"] == "ok" and orig["median_ms"] > 0:
                case["speedup"] = orig["median_ms"] / ours["median_ms"]
            else:
                case["speedup"] = None
            cases.append(case)

    startup = {}
    for side, cmd in (
        ("ours", [ours_bin, "--version"]),
        ("orig", [orig_bin, "--version"]),
    ):
        log(f"[bench] startup only: {side} --version")
        result, _ = measure_side(cmd, args.runs, side)
        startup[side] = result

    ok_cases = [c for c in cases if c["ours"]["status"] == "ok" and c["orig"]["status"] == "ok"]
    failed_cases = [c for c in cases if c not in ok_cases]

    total_ours = sum(c["ours"]["median_ms"] for c in ok_cases) if ok_cases else None
    total_orig = sum(c["orig"]["median_ms"] for c in ok_cases) if ok_cases else None
    batch_speedup = (total_orig / total_ours) if total_ours else None

    all_ours_rss = [c["ours"]["median_rss_mib"] for c in ok_cases]
    all_orig_rss = [c["orig"]["median_rss_mib"] for c in ok_cases]
    rss_ours_median = statistics.median(all_ours_rss) if all_ours_rss else None
    rss_orig_median = statistics.median(all_orig_rss) if all_orig_rss else None

    try:
        ours_size = os.path.getsize(ours_bin)
        ours_real = os.path.realpath(ours_bin)
        ours_size_real = os.path.getsize(ours_real)
    except OSError:
        ours_size = None
        ours_real = ours_bin
        ours_size_real = None
    node_modules = find_node_modules(orig_bin)
    nm_size, nm_human = dir_size_bytes(node_modules)
    orig_pkg_size, orig_pkg_human = dir_size_bytes(
        os.path.dirname(os.path.dirname(os.path.realpath(orig_bin)))
    )

    result = {
        "host": host,
        "config": {
            "runs": args.runs,
            "warmup_runs": 1,
            "targets": TARGETS,
            "components": [os.path.basename(c) for c in components],
            "ours_bin": ours_bin,
            "orig_bin": orig_bin,
            "ours_invocation": "[ours] --compat -t <target> <component>",
            "orig_invocation": "[orig] compile -t <target> <component>",
            "rss_method": "max VmHWM in /proc/<pid>/status polled until wait4 reaped the child",
            "wall_method": "perf_counter around Popen -> wait4",
        },
        "cases": cases,
        "summary": {
            "cases_total": len(cases),
            "cases_ok": len(ok_cases),
            "cases_failed": len(failed_cases),
            "components": len(components),
            "targets": len(TARGETS),
            "corpus": f"{len(components)} components x {len(TARGETS)} targets = {len(cases)} cases",
            "ours_median_ms": statistics.median([c["ours"]["median_ms"] for c in ok_cases]) if ok_cases else None,
            "orig_median_ms": statistics.median([c["orig"]["median_ms"] for c in ok_cases]) if ok_cases else None,
            "case_median_speedup": statistics.median([c["speedup"] for c in ok_cases]) if ok_cases else None,
            "batch_total_ours_ms": total_ours,
            "batch_total_orig_ms": total_orig,
            "batch_speedup": batch_speedup,
            "rss_ours_median_mib": rss_ours_median,
            "rss_orig_median_mib": rss_orig_median,
            "rss_ours_max_mib": max(c["ours"]["max_rss_mib"] for c in ok_cases) if ok_cases else None,
            "rss_orig_max_mib": max(c["orig"]["max_rss_mib"] for c in ok_cases) if ok_cases else None,
            "same_stdout_cases": sum(1 for c in ok_cases if c["same_stdout_compat"]),
        },
        "startup": startup,
        "install_size": {
            "ours_binary_path": ours_bin,
            "ours_binary_realpath": ours_real,
            "ours_binary_bytes": ours_size,
            "ours_binary_realpath_bytes": ours_size_real,
            "orig_node_modules_path": node_modules,
            "orig_node_modules_bytes": nm_size,
            "orig_node_modules_du_human": nm_human,
            "orig_package_dir": os.path.dirname(os.path.dirname(os.path.realpath(orig_bin))),
            "orig_package_bytes": orig_pkg_size,
            "orig_package_du_human": orig_pkg_human,
        },
    }

    if args.json_path:
        json_path = args.json_path
    else:
        json_path = os.path.join(tempfile.gettempdir(), "mitosis-bench-compare.json")
    os.makedirs(os.path.dirname(os.path.abspath(json_path)), exist_ok=True)
    with open(json_path, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=2, sort_keys=True)
        f.write("\n")

    # ---- output table ----
    print(f"Host: {host['cpu']}, {host['cores']} cores, {human_bytes(host['ram_bytes'])} RAM")
    print(f"Method: {args.runs} warm runs + 1 untimed warm-up per side; "
          f"wall = perf_counter around spawn+wait; peak RSS = max /proc/<pid>/status VmHWM")
    print("Modes: ours = `mitosis-rs --compat`, original = `mitosis compile` (same output target)")
    print()
    print(f"{'component':<20} {'target':<7} {'ours ms':>9} {'orig ms':>9} {'speedup':>8} "
          f"{'ours RSS':>9} {'orig RSS':>9} {'same':>5}")
    print("-" * 86)
    for c in cases:
        o = c["ours"]
        g = c["orig"]
        if o["status"] != "ok" or g["status"] != "ok":
            detail = o.get("error") if o["status"] != "ok" else g.get("error")
            who = "ours" if o["status"] != "ok" else "orig"
            print(f"{c['component']:<20} {c['target']:<7} FAILED ({who}): {detail}")
            continue
        same = "yes" if c["same_stdout_compat"] else "no"
        print(f"{c['component']:<20} {c['target']:<7} {o['median_ms']:>9.2f} {g['median_ms']:>9.2f} "
              f"{c['speedup']:>7.1f}x {o['median_rss_mib']:>7.2f}MB {g['median_rss_mib']:>7.2f}MB {same:>5}")
    print("-" * 86)
    s = result["summary"]
    print(f"Cases: {s['cases_ok']}/{s['cases_total']} ok; "
          f"identical stdout in --compat: {s['same_stdout_cases']}/{s['cases_ok']}")
    if total_ours:
        print(f"Corpus batch total (sum of per-case medians): ours {total_ours:.2f} ms, "
              f"orig {total_orig:.2f} ms, {batch_speedup:.1f}x")
    print(f"Per-case median: ours {fmt(s['ours_median_ms'])} ms, orig {fmt(s['orig_median_ms'])} ms, "
          f"median speedup {fmt(s['case_median_speedup'], 1)}x")
    print(f"Peak RSS (median across cases): ours {fmt(s['rss_ours_median_mib'])} MiB, "
          f"orig {fmt(s['rss_orig_median_mib'])} MiB")
    if failed_cases:
        print("Failed cases (not skipped silently):")
        for c in failed_cases:
            print(f"  {c['component']} -> {c['target']}: ours={c['ours']} orig={c['orig']}")
    print()
    print("Startup only (`--version`, same run count/method):")
    for side in ("ours", "orig"):
        st = startup[side]
        label = "mitosis-rs" if side == "ours" else "original"
        if st["status"] == "ok":
            print(f"  {label:<12} median {st['median_ms']:.2f} ms  RSS {st['median_rss_mib']:.2f} MiB")
        else:
            print(f"  {label:<12} FAILED: {st.get('error')}")
    print()
    print("Install size:")
    print(f"  mitosis-rs release binary: {human_bytes(ours_size)} ({ours_size} bytes)")
    if nm_human:
        print(f"  original node_modules tree: {nm_human} ({nm_size} bytes) {node_modules}")
    if orig_pkg_human:
        print(f"  original @builder.io/mitosis-cli package alone: {orig_pkg_human} ({orig_pkg_size} bytes)")
    print()
    print(f"JSON: {json_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
