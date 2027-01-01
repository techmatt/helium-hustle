"""The commands of a rules change (docs/rules-changes.md) in order, stopping at the first failure:
the quick ones, about a minute once hh-sim is built, before the full tests.

    python scripts/rules_change.py             regenerate, `cargo fmt`, static checks, clippy,
                                               the debug checkpoints if stale, `cargo test-all`
    python scripts/rules_change.py --pins      from red pins on: set_pins.py, clippy, hh-sim's tests
    [-j N]                                     cargo's jobs (default 6; 3 beside another item)
    [--dry-run]                                print the commands, run nothing

Run it after the edit, the `RULES_REVISION` bump and its docs/rules-history.md row: it writes neither.
The static warning checks print their lines and never stop it. Red tests are listed by name; it never
sets a pin on its own, since first you say why each game moved. If anything but the pins was red, fix that and run it
without `--pins` again. It ends with `git status --short`, what there is to commit (checkpoints included).
It runs for minutes: start it in the background.
"""

import argparse
import os
import re
import subprocess
import sys

from simbuild import ROOT, build_sim, start

PY = [sys.executable]


def run(cmd, dry):
    """Runs `cmd` from the root, its output shown as it comes: (exit code, the output's lines)."""
    print("\n> " + " ".join("python" if a == sys.executable else str(a) for a in cmd), flush=True)
    if dry:
        return 0, []
    p = start(cmd, cwd=ROOT, env=dict(os.environ, PYTHONIOENCODING="utf-8"), stdout=subprocess.PIPE,
              stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    lines = []
    for line in p.stdout:
        print(line, end="", flush=True)
        lines.append(line.rstrip())
    return p.wait(), lines


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pins", action="store_true")
    ap.add_argument("-j", type=int, default=6, metavar="N")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")

    def step(*cmd):
        code, lines = run(cmd, args.dry_run)
        if code:
            red = sorted({m.group(1) for line in lines if (m := re.match(r"test (\S+).* \.\.\. FAILED", line))})
            print("".join(f"\nred: {name}" for name in red))
            if red and not args.pins:
                print("If only pins are red, say why each game moved, then run this with --pins (docs/rules-changes.md).")
            sys.exit(f"rules_change: stopped at `{' '.join(map(str, cmd[1:] if cmd[0] == sys.executable else cmd))}` (exit {code})")
        return lines

    jobs = ["-j", str(args.j)]

    def clippy():
        # Before the long tests, so a warning costs no second run of them. (Clippy exits 0 on a warning.)
        if any(line.startswith("warning") for line in step("cargo", "clippy", "--workspace", "--all-targets", *jobs)):
            sys.exit("rules_change: stopped at clippy's warnings")

    def built():
        exe, why = ("hh-sim", "") if args.dry_run else build_sim()
        if exe is None:
            sys.exit(f"rules_change: the hh-sim build failed: {why}")
        return exe

    if args.pins:
        step(*PY, "scripts/set_pins.py")
        clippy()
        step("cargo", "test-all", *jobs, "-p", "hh-sim")
    else:
        step(*PY, "scripts/set_golden.py")
        exe = built()
        step(exe, "params", "--write")
        step(*PY, "scripts/design_tables.py")
        step(*PY, "scripts/prose.py", "export")
        step("cargo", "fmt", "--all")
        step(*PY, "scripts/warning_checks.py", "--no-parity", "--no-balance", "--no-effects")
        clippy()
        # Before the full tests: those that load a checkpoint are red on one whose state changed, and a
        # career that fits no more shows here in minutes (634, 625). Built again: fmt may have moved the code.
        exe = built()
        if step(exe, "checkpoints", "stale") != ["current"]:
            step(exe, "checkpoints", "make")
        step("cargo", "test-all", *jobs)
    step("git", "status", "--short")


if __name__ == "__main__":
    main()
