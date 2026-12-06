"""The mothership read (278): from `hh-sim odds collect` JSON (every arrival wave fought,
per seed and timeline), the first timeline each seed beat wave 3 (the mothership), and each
timeline's waves.

    python experiments/results/278_balance_battle_spread/mothership.py STARTS.json [--md]

Prints a row per seed: each timeline's waves (W won, L lost, - not fought), the first
timeline the mothership fell, then the tally against the calibration (timeline 4 on 6 of
8 or more; before timeline 3 on 2 of 8 or fewer).
"""
import json
import sys


def main():
    data = json.load(open(sys.argv[1]))
    md = "--md" in sys.argv
    seeds = {}
    for s in data:
        f = s["fight"]
        seeds.setdefault(s["seed"], {}).setdefault(s["timeline"], {})[f["wave"]] = f["outcome"]
    tls = sorted({t for d in seeds.values() for t in d})
    first = {}
    if md:
        print("| seed | " + " | ".join("T%d" % t for t in tls) + " | mothership |")
        print("|---|" + "---|" * (len(tls) + 1))
    for seed in sorted(seeds):
        d = seeds[seed]
        cells = []
        for t in tls:
            w = d.get(t, {})
            cells.append("".join(("W" if w.get(i) == "won" else "L" if i in w else "-") for i in (1, 2, 3)))
            if w.get(3) == "won" and seed not in first:
                first[seed] = t
        m = "T%d" % first[seed] if seed in first else "none"
        if md:
            print("| %d | %s | %s |" % (seed, " | ".join(cells), m))
        else:
            print("seed %-6d %s  mothership %s" % (seed, "  ".join(cells), m))
    n = len(seeds)
    by4 = sum(1 for s in seeds if first.get(s, 99) <= 4)
    before3 = sum(1 for s in seeds if first.get(s, 99) < 3)
    print("\nmothership by timeline 4: %d of %d (calibration: 6 of 8 or more); before timeline 3: %d of %d (2 of 8 or fewer)" % (by4, n, before3, n))


if __name__ == "__main__":
    main()
