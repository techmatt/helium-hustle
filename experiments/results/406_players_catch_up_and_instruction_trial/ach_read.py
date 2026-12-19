"""406: an achievement set's entries before and after (old file first): per entry, careers that
earned it and the mean timeline and run it came in.

    python experiments/results/406_players_catch_up_and_instruction_trial/ach_read.py OLD.jsonl NEW.jsonl
"""

import json
import re
import sys


def read(path):
    got = {}
    n = 0
    for line in open(path, encoding="utf-8"):
        d = json.loads(line)
        n += 1
        m = re.search(r"achievements: (.*)", d["text"])
        if not m:
            continue
        for item in m.group(1).split(", "):
            p = re.match(r"(\S+) t(\d+) r(\d+) d(\d+)", item.strip())
            if p:
                got.setdefault(p.group(1), []).append((int(p.group(2)), int(p.group(3))))
    return n, got


def main(old, new):
    (n0, a), (n1, b) = read(old), read(new)
    for k in sorted(set(a) | set(b)):
        cell = []
        for n, g in ((n0, a), (n1, b)):
            xs = g.get(k, [])
            tl = sum(t for t, _ in xs) / len(xs) if xs else 0
            run = sum(r for _, r in xs) / len(xs) if xs else 0
            cell.append(f"{len(xs)}/{n} t{tl:.1f} r{run:.1f}")
        print(f"{k:22} {cell[0]:>14} {cell[1]:>14}")


if __name__ == "__main__":
    main(*sys.argv[1:])
