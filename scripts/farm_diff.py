"""Where two reads of the same careers differ: farmed `timelines --json` or `handsfree --json` lines
(or `handsfree --json`'s own output), paired by seed.

    python scripts/farm_diff.py A B            two files, or two folders of them paired by file name
    python scripts/farm_diff.py A B --paths N  the N most frequent paths a file (default 12)

A file whose careers all match prints nothing; the last line counts the careers that match. Under a file
that differs: its seeds that do, then each differing field's path with its list places folded
(`/falls[*]/end/launches`) and how many times it differs. Wall times and the version stamps are left out,
and `text` (the printout) beside `falls`, which say the same in fields. Two lists of different lengths
count once, at the list's own path: nothing below it is compared. Exits 1 when anything differs.
"""

import argparse
import json
import re
import sys
from collections import Counter
from pathlib import Path

from checkpoint_diff import diff


def careers(path):
    """A file's records by seed; a file holding one JSON value is that one record."""
    text = path.read_text(encoding="utf-8")
    try:
        whole = json.loads(text)
        records = whole if isinstance(whole, list) else [whole]
    except json.JSONDecodeError:
        records = [json.loads(line) for line in text.splitlines() if line.strip()]
    out = {}
    for r in records:
        if not isinstance(r, dict) or "seed" not in r:
            sys.exit(f"{path}: a record with no `seed`: not a farmed or --json read")
        if r["seed"] in out:
            sys.exit(f"{path}: seed {r['seed']} twice")
        if "falls" in r:
            r.pop("text", None)
        out[r["seed"]] = r
    return out


def pairs(a, b):
    """The files to compare: (name, path or None, path or None)."""
    if a.is_dir() != b.is_dir():
        sys.exit("give two files or two folders")
    if not a.is_dir():
        return [(b.name, a, b)]
    sides = [{p.name: p for p in d.iterdir() if p.suffix in (".jsonl", ".json")} for d in (a, b)]
    return [(n, sides[0].get(n), sides[1].get(n)) for n in sorted(set(sides[0]) | set(sides[1]))]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("a", type=Path)
    ap.add_argument("b", type=Path)
    ap.add_argument("--paths", type=int, default=12)
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    same = total = 0
    odd = False
    for name, pa, pb in pairs(args.a, args.b):
        if pa is None or pb is None:
            print(f"{name}: only in {args.b if pa is None else args.a}")
            odd = True
            continue
        x, y = careers(pa), careers(pb)
        found, seeds = Counter(), []
        for seed in sorted(set(x) & set(y)):
            paths = [p for p in diff(x[seed], y[seed]) if not re.search(r"/wall_s$", p)]
            total += 1
            if paths:
                seeds.append(seed)
                found.update(re.sub(r"\[\d+\]", "[*]", p) for p in paths)
            else:
                same += 1
        for seeds_of, side in ((set(x) - set(y), pa), (set(y) - set(x), pb)):
            if seeds_of:
                print(f"{name}: seeds only in {side}: {', '.join(map(str, sorted(seeds_of)))}")
                odd = True
        if seeds:
            print(f"{name}: seeds {', '.join(map(str, seeds))} differ")
            for path, n in found.most_common(args.paths):
                print(f"  {n:5} {path}")
            if len(found) > args.paths:
                print(f"  and {len(found) - args.paths} more paths")
    print(f"{same} of {total} careers the same")
    if odd or same < total or not total:
        sys.exit(1)


if __name__ == "__main__":
    main()
