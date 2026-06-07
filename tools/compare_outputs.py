#!/usr/bin/env python3
import argparse
import difflib
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PY_ROOT = ROOT.parent / "rich-rst"


def run_cmd(cmd, cwd=None, env=None):
    proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    return proc.returncode, proc.stdout, proc.stderr


def render_python(rst_path: Path) -> str:
    cmd = ["python3", "-m", "rich_rst", str(rst_path)]
    code, out, err = run_cmd(cmd, cwd=PY_ROOT)
    if code != 0:
        raise RuntimeError(f"python rich_rst failed for {rst_path}: {err.strip()}")
    return out


def render_rust(rst_path: Path, render_bin: Path) -> str:
    cmd = [str(render_bin), str(rst_path)]
    code, out, err = run_cmd(cmd, cwd=ROOT)
    if code != 0:
        raise RuntimeError(f"rust render failed for {rst_path}: {err.strip()}")
    return out


def summarize_diff(a: str, b: str, context: int = 3, max_hunks: int = 5):
    a_lines = a.splitlines(keepends=True)
    b_lines = b.splitlines(keepends=True)
    diff = list(difflib.unified_diff(a_lines, b_lines, lineterm=""))
    if not diff:
        return 0, []
    hunks = []
    current = []
    hunk_count = 0
    for line in diff:
        if line.startswith("@@"):
            if current:
                hunks.append(current)
                if len(hunks) >= max_hunks:
                    break
            current = [line]
            hunk_count += 1
        elif current is not None:
            current.append(line)
    if current and len(hunks) < max_hunks:
        hunks.append(current)
    return hunk_count, hunks


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fixtures", default=str(ROOT / "tests" / "fixtures"))
    ap.add_argument("--render-bin", default=str(ROOT / "target" / "debug" / "render"))
    ap.add_argument("--max-hunks", type=int, default=3)
    ap.add_argument("--show", action="store_true")
    args = ap.parse_args()

    fixtures_dir = Path(args.fixtures)
    render_bin = Path(args.render_bin)
    if not render_bin.exists():
        print(f"render binary not found: {render_bin}", file=sys.stderr)
        sys.exit(1)

    rst_files = sorted(fixtures_dir.glob("*.rst"))
    if not rst_files:
        print("no fixtures found", file=sys.stderr)
        sys.exit(1)

    failures = 0
    summary = []
    for rst in rst_files:
        try:
            py_out = render_python(rst)
            rs_out = render_rust(rst, render_bin)
        except RuntimeError as e:
            print(str(e), file=sys.stderr)
            failures += 1
            continue
        hunk_count, hunks = summarize_diff(py_out, rs_out, max_hunks=args.max_hunks)
        summary.append((rst.name, hunk_count, hunks))

    for name, hunk_count, hunks in summary:
        status = "OK" if hunk_count == 0 else f"DIFF({hunk_count})"
        print(f"{name}: {status}")
        if args.show and hunks:
            for h in hunks:
                for line in h:
                    print(line)
                print()

    if failures:
        sys.exit(2)


if __name__ == "__main__":
    main()
