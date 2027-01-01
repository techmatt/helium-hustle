"""Plays changed copies of the hands-free program set beside the set itself, on the same seeds, and
prints them paired (docs/handsfree-improving.md, *Method*).

    python scripts/handsfree_arms.py ITEM ARMS.json --seed F [--games 8]
        [--timelines 8] [--threads 6]
        [--set configs/sim/handsfree]   the set every arm starts from
        [--exe PATH]                    the hh-sim that plays (default: the test lanes' build, built first)

ARMS.json is {"arm": [{"file": "earn.txt", "old": "a line", "new": "its replacement"}, ...], ...}: `old`
may be several lines and must stand exactly once in the file, its `@include`s written out; `new` may be empty. Every arm is checked
before any is written. Each arm's set goes to experiments/results/ITEM/farm/<arm>/ (commit the ones worth
keeping), its careers to out/ITEM/arms/<arm>.jsonl; `base` is the set unchanged. An arm already played on
these seeds with the same set, config and hh-sim is not played again. Seeds: docs/seeds.md.
"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

from simbuild import ROOT, build_sim, start


def changed(base, name, edits):
    """{file: text} of the set with an arm's edits."""
    files = dict(base)
    for e in edits:
        text = files.get(e["file"])
        if text is None:
            sys.exit(f"handsfree_arms: {name}: no {e['file']} in the set")
        n = text.count(e["old"])
        if n != 1:
            sys.exit(f"handsfree_arms: {name}: {e['file']} holds {e['old']!r} {n} times, not once")
        files[e["file"]] = text.replace(e["old"], e["new"])
    return files


def expanded(folder, text, depth=0):
    """A program's text with each `@include NAME` line replaced by NAME.txt's, as hh-sim reads it
    (crates/hh-sim/src/handsfree/set.rs): from the folder above the set, a nested one's beside its own file."""
    if depth > 4:
        sys.exit("handsfree_arms: includes nest more than 4 deep")
    out = []
    for line in text.splitlines():
        if line.startswith("@include "):
            path = folder / f"{line[len('@include '):].strip()}.txt"
            line = expanded(path.parent, path.read_text(encoding="utf-8"), depth + 1).rstrip("\n")
        out.append(line)
    return "\n".join(out) + "\n"


def write_set(folder, files):
    folder.mkdir(parents=True, exist_ok=True)
    if other := sorted(p.name for p in folder.iterdir() if p.name not in files):
        sys.exit(f"handsfree_arms: {folder} holds files of another set, which hh-sim would play too: {', '.join(other)}")
    for name, text in files.items():
        (folder / name).write_text(text, encoding="utf-8", newline="\n")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("item")
    ap.add_argument("arms")
    ap.add_argument("--seed", type=int, required=True)
    ap.add_argument("--games", type=int, default=8)
    ap.add_argument("--timelines", type=int, default=8)
    ap.add_argument("--threads", type=int, default=6)
    ap.add_argument("--set", default="configs/sim/handsfree")
    ap.add_argument("--exe")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if not re.fullmatch(r"\w+", args.item):
        sys.exit(f"handsfree_arms: {args.item!r} is not an item's name")

    home = (ROOT / args.set).resolve()
    base = {p.name: expanded(home.parent, p.read_text(encoding="utf-8")) for p in sorted(home.glob("*.txt"))}
    arms = {"base": base}
    for name, edits in json.loads(Path(args.arms).read_text(encoding="utf-8")).items():
        if name == "base" or not re.fullmatch(r"\w+", name):
            sys.exit(f"handsfree_arms: {name!r} can't be an arm's name")
        arms[name] = changed(base, name, edits)

    if args.exe:
        exe = Path(args.exe).resolve()
    else:
        exe, why = build_sim()
        if exe is None:
            sys.exit(f"handsfree_arms: the hh-sim build failed: {why}")
    build = hashlib.sha256(exe.read_bytes() + (ROOT / "configs" / "baseline.json").read_bytes()).hexdigest()
    out = ROOT / "out" / args.item / "arms"
    out.mkdir(parents=True, exist_ok=True)
    sides = []
    for name, files in arms.items():
        folder = f"experiments/results/{args.item}/farm/{name}"
        read = ["handsfree", "--programs", folder, "--timelines", str(args.timelines), "--json"]
        seeds = ["--seed", str(args.seed), "--games", str(args.games)]
        played, key = out / f"{name}.jsonl", out / f"{name}.key"
        now = hashlib.sha256(json.dumps([files, read, seeds, build]).encode()).hexdigest()
        if not (played.exists() and key.exists() and key.read_text() == now):
            key.unlink(missing_ok=True)
            write_set(ROOT / folder, files)
            print(f"playing {name}: seeds {args.seed}-{args.seed + args.games - 1}", flush=True)
            if start([str(exe), "farm", "--threads", str(args.threads), *read, *seeds, "--out", str(played)], cwd=ROOT).wait():
                sys.exit(f"handsfree_arms: {name} failed")
            key.write_text(now)
        sides.append(f"{name}={played}")
    pair = [sys.executable, str(ROOT / "scripts" / "farm_pair.py"), *sides, "--mean", f"1-{args.timelines}"]
    return subprocess.run(pair, cwd=ROOT).returncode


if __name__ == "__main__":
    sys.exit(main())
