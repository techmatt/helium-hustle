"""317: old vs new for a `timelines --json` player (the generalist, the expert).

    python experiments/results/317_sim_player_update/bars.py OLD.jsonl NEW.jsonl [NAME ...]

Each file is a farm output (`farm-seeds ... timelines --timelines 8 --json`), one career a
seed. Several NEW files may be given (arms), each read against OLD on the seeds both have.

Measures, per seed, over its timelines up to its first win in either side (307's convention,
paired), then the mean over seeds with its SE (sd / sqrt(n)):
- score: timelines to the first win (N + 1 for none in N), lower better;
- wave-1 ratio (the main measure while nothing wins: 1.0 an even fight), higher better;
- the player's fleet (`fleet.player_made`), credits earned a timeline;
- program length: the mean program entries held over the timelines' ticks (`program_len`).
The paired difference (new - old) has its own SE.
"""
import json
import math
import sys


def load(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            r = json.loads(line)
            if r.get("career"):
                out[r["seed"]] = r["career"]
    return out


def first_win(career):
    for i, f in enumerate(career["falls"]):
        if f["end"]["outcome"] == "won":
            return i
    return None


def num(x):
    return float(x) if x is not None else float("nan")


def per_seed(career, cut):
    falls = career["falls"][:cut]
    n = len(career["falls"])
    w = first_win(career)
    score = (w + 1) if w is not None else n + 1
    ratios = [num(f["battles"][0]["ratio"]) for f in falls if f["battles"]]
    fleet = [num(f["fleet"]["player_made"]) for f in falls]
    credits = [num(f["end"]["credits_earned"]) for f in falls]
    plen = [num(f["program_len"]) for f in falls]
    m = lambda xs: sum(xs) / len(xs) if xs else float("nan")
    return {"score": score, "ratio": m(ratios), "fleet": m(fleet), "credits": m(credits), "len": m(plen)}


def mean_se(xs):
    xs = [x for x in xs if not math.isnan(x)]
    if not xs:
        return float("nan"), float("nan")
    mu = sum(xs) / len(xs)
    if len(xs) < 2:
        return mu, float("nan")
    sd = math.sqrt(sum((x - mu) ** 2 for x in xs) / (len(xs) - 1))
    return mu, sd / math.sqrt(len(xs))


def compare(old, new):
    seeds = sorted(set(old) & set(new))
    rows = {"old": [], "new": []}
    for s in seeds:
        wo, wn = first_win(old[s]), first_win(new[s])
        cut = min([w + 1 for w in (wo, wn) if w is not None], default=None)
        rows["old"].append(per_seed(old[s], cut))
        rows["new"].append(per_seed(new[s], cut))
    return seeds, rows


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return
    old = load(sys.argv[1])
    for path in sys.argv[2:]:
        new = load(path)
        seeds, rows = compare(old, new)
        print(f"## {path} against {sys.argv[1]}: {len(seeds)} seeds ({seeds[0]}-{seeds[-1]})" if seeds else "no seeds")
        print("| measure | old (SE) | new (SE) | new - old (SE) |")
        print("|---|---|---|---|")
        for k, fmt in [("score", "{:.2f}"), ("ratio", "{:.3f}"), ("fleet", "{:.1f}"), ("credits", "{:,.0f}"), ("len", "{:.1f}")]:
            o = [r[k] for r in rows["old"]]
            n = [r[k] for r in rows["new"]]
            mo, so = mean_se(o)
            mn, sn = mean_se(n)
            md, sd = mean_se([b - a for a, b in zip(o, n)])
            f = lambda x: fmt.format(x)
            print(f"| {k} | {f(mo)} ({f(so)}) | {f(mn)} ({f(sn)}) | {f(md)} ({f(sd)}) |")
        print()


if __name__ == "__main__":
    main()
