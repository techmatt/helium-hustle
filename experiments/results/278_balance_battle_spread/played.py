"""The ratios waves are actually fought at (278), from `hh-sim odds collect` JSON: per
timeline and wave, the fights, the median and range of the battle summary's strength ratio,
and the wins.

    python experiments/results/278_balance_battle_spread/played.py STARTS.json [--md]

The ratio is read from the summary itself (`hh-sim odds read --targets 0` replays the same
fights; this needs no replay): Earth's strength over the swarm's, as `odds read` computes it,
is in the CSV; here it is taken from that CSV when given as a second argument.
"""
import csv
import json
import sys


def main():
    data = json.load(open(sys.argv[1]))
    md = "--md" in sys.argv
    ratios = {}
    if len(sys.argv) > 2 and sys.argv[2].endswith(".csv"):
        for r in csv.DictReader(open(sys.argv[2], newline="")):
            ratios.setdefault((int(r["start"])), float(r["ratio"]))
    cells = {}
    for k, s in enumerate(data):
        f = s["fight"]
        key = (s["timeline"], f["wave"])
        cells.setdefault(key, []).append((ratios.get(k), f["outcome"] == "won"))
    if md:
        print("| timeline | wave | fights | won | ratio median | ratio range |")
        print("|---|---|---|---|---|---|")
    for (t, w) in sorted(cells):
        c = cells[(t, w)]
        rs = sorted(x for x, _ in c if x is not None)
        med = rs[len(rs) // 2] if rs else float("nan")
        rng = f"{rs[0]:.2f}-{rs[-1]:.2f}" if rs else "-"
        won = sum(1 for _, x in c if x)
        if md:
            print(f"| T{t} | {w} | {len(c)} | {won} | {med:.2f} | {rng} |")
        else:
            print(f"T{t} wave {w}: {len(c):>3} fights, {won:>3} won, ratio median {med:.2f} ({rng})")


if __name__ == "__main__":
    main()
