"""283's fleet-gap table: per seed, timeline 2's fleet strength at the arrival for the
Nationalist- and Humanist-committed medium generalist, the gap and ratio, mean and SE.
python gap.py READ.json [READ.json ...] (fleet_read.py's output, out/283_ideology_rank_milestones/reads/)"""
import json, math, sys


def stats(xs):
    m = sum(xs) / len(xs)
    sd = math.sqrt(sum((x - m) ** 2 for x in xs) / (len(xs) - 1)) if len(xs) > 1 else 0.0
    return m, sd / math.sqrt(len(xs))


for path in sys.argv[1:]:
    rows = json.load(open(path))
    by = {}
    for r in rows:
        t2 = r["timelines"].get("2") or r["timelines"].get(2) or {}
        by.setdefault(r["seed"], {})[r["axis"]] = t2.get("strength")
    gaps, ratios = [], []
    for s in sorted(by):
        n, h = by[s].get("nationalist"), by[s].get("humanist")
        if n and h:
            gaps.append(n - h)
            ratios.append(n / h)
    nat = [by[s]["nationalist"] for s in by]
    hum = [by[s]["humanist"] for s in by]
    (mn, sn), (mh, sh), (mg, sg), (mr, sr) = stats(nat), stats(hum), stats(gaps), stats(ratios)
    print(f"| {path.split('/')[-1].split(chr(92))[-1][:-5]} | {mn:.0f} ± {sn:.0f} | {mh:.0f} ± {sh:.0f} | {mg:.0f} ± {sg:.0f} | {mr:.2f} ± {sr:.2f} |")
