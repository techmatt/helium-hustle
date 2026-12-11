"""326's read of `hh-sim timelines --json` farms: first mothership fall, waves, fleet, the
player's ship mix (project completions from each fall's chronicle), the Telescope's rebuild.

usage: python ana.py FILE [FILE...]   (--short: one line a file)
"""
import collections
import json
import re
import statistics
import sys

PROJ = re.compile(r'\{"at": \{"day": (\d+)\}, "kind": "project", "id": "([a-z_0-9]+)"\}')


def med(xs):
    return statistics.median(xs) if xs else None


def read(path):
    rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
    out = {"n": len(rows), "agent": rows[0]["career"]["agent"] if rows else "?"}
    first = []
    per_tl = collections.defaultdict(list)
    tel = collections.defaultdict(list)
    mix = collections.Counter()
    mix_tl = collections.defaultdict(collections.Counter)
    ach = collections.Counter()
    for r in rows:
        c = r["career"]
        for a in c.get("achievements", []):
            ach[a["id"]] += 1
        fb = None
        for f in c["falls"]:
            e = f["end"]
            n = e["number"]
            won = [b["wave"] for b in e["battles"] if b["outcome"] == "won"]
            best = max(won) if won else 0
            if e["outcome"] == "won" and fb is None:
                fb = n
            per_tl[n].append((best, float(e["fleet_strength"]), e["outcome"], f.get("ships_built", 0),
                              float(e["credits_earned"]), float(e["earth_tech_made"])))
            done = set(PROJ.findall(json.dumps(f)))
            for day, pid in done:
                if pid.startswith("ship_"):
                    mix[pid[5:]] += 1
                    mix_tl[n][pid[5:]] += 1
            ys = sorted(int(d) for d, pid in done if pid == "deep_space_telescope")
            if n > 1:
                tel[n].append(ys[0] / 365 + 2100 if ys else None)
        first.append(fb)
    out["first"] = first
    out["fallers"] = sum(1 for x in first if x is not None)
    out["med_fallers"] = med([x for x in first if x is not None])
    out["med_all"] = med([x if x is not None else 99 for x in first])
    out["per_tl"] = per_tl
    out["tel"] = tel
    out["mix"] = mix
    out["mix_tl"] = mix_tl
    out["ach"] = ach
    return out


def show(path, short=False):
    o = read(path)
    tb = sum(1 for n, ys in o["tel"].items() for y in ys if y is not None)
    tn = sum(len(ys) for ys in o["tel"].values())
    line = (f"{path.split('/')[-1]:24s} n={o['n']:2d} fell {o['fallers']:2d}/{o['n']} med(fallers) {o['med_fallers']}"
            f" med(never=99) {o['med_all']}  telescope rebuilt {tb}/{tn} tl  mix {dict(o['mix'].most_common())}")
    print(line)
    if short:
        return
    print("  first falls:", o["first"])
    print("  tl  n  w1  w2  w3 won  strength  ships  credits   ET     telescope built/n med_year")
    for n in sorted(o["per_tl"]):
        v = o["per_tl"][n]
        k = len(v)
        w = [sum(1 for x in v if x[0] >= i) for i in (1, 2, 3)]
        ys = [y for y in o["tel"].get(n, []) if y is not None]
        print(f"  {n:2d} {k:2d} {w[0]:3d} {w[1]:3d} {w[2]:3d} {sum(1 for x in v if x[2]=='won'):3d} {sum(x[1] for x in v)/k:8.1f}"
              f" {sum(x[3] for x in v)/k:6.1f} {sum(x[4] for x in v)/k/1000:7.0f}k {sum(x[5] for x in v)/k/1000:5.1f}k"
              f"  {len(ys):2d}/{len(o['tel'].get(n, []))} {med(ys) and round(med(ys))}  {dict(o['mix_tl'][n].most_common())}")
    print("  achievements (careers):", dict(sorted(o["ach"].items())))


if __name__ == "__main__":
    short = "--short" in sys.argv
    for p in [a for a in sys.argv[1:] if not a.startswith("--")]:
        show(p.replace("\\", "/"), short)
