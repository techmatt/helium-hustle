"""277's balance read: `hh-sim timelines --timelines 3 --json` for a binary over seeds, then
the three bars on timeline 2.

    python experiments/results/277_balance_economy_dec5_content/read.py BIN TAG SEEDS [--knobs K] [--jobs J] [--player P]
    python experiments/results/277_balance_economy_dec5_content/read.py --table TAG [BASE_TAG]

SEEDS: 1-8 or 4067,4068. Output: out/277_balance_economy_dec5_content/reads/TAG/<seed>.json.
The table: per building, copies bought and the share of spending in timeline 2 (credits alone
and every cost at buy prices, `Fall::spent`), how many seeds bought it in any timeline; the
Act 2 beats' median day on timeline 2 (Earth Tech rows and quests, `chronicle.pins`); waves won,
timeline-2 credits and fleet strength. With BASE_TAG, the beats beside the base's (+-15% bar).
"""
import json
import os
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
OUT = os.path.join(ROOT, "out", "277_balance_economy_dec5_content", "reads")

# The beats on timeline 2 the bar reads: rows the base reaches on most seeds, and the quest.
BEATS = [
    "proving_grounds_charter", "fringe_first", "lava_tube_vaults", "artificial_cognition_tech",
    "price_growth_cut", "mass_driver_tech", "regolith_electrolysis_tech", "broadcast_tower_tech",
    "space_launch", "qearths_armada",
]
DEC5 = ["lava_tube_vault", "mass_driver", "regolith_electrolysis", "superconductive_data_center",
        "fusion_plant", "fuel_cell", "meditation_garden", "proving_grounds"]


def seeds_of(s):
    out = []
    for part in s.split(","):
        if "-" in part:
            a, b = part.split("-")
            out += list(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return out


def run(binary, tag, seeds, knobs, jobs, player):
    d = os.path.join(OUT, tag)
    os.makedirs(d, exist_ok=True)

    def one(seed):
        cmd = [binary, "timelines", "--timelines", "3", "--seed", str(seed), "--player", player, "--json"]
        if knobs:
            cmd += ["--knobs", knobs]
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
        with open(os.path.join(d, f"{seed}.json"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(r.stdout if r.returncode == 0 else json.dumps({"error": r.stderr + r.stdout}))
        return seed, r.returncode

    with ThreadPoolExecutor(jobs) as ex:
        for seed, rc in ex.map(one, seeds):
            if rc:
                print("seed", seed, "failed", file=sys.stderr)


def load(tag):
    d = os.path.join(OUT, tag)
    out = {}
    for f in sorted(os.listdir(d)):
        if f.endswith(".json") and f[:-5].isdigit():
            with open(os.path.join(d, f), encoding="utf-8") as fh:
                c = json.load(fh)
            if "error" not in c:
                out[int(f[:-5])] = c
    return out


def fx(v):
    return float(v) if v is not None else 0.0


def summary(tag):
    cs = load(tag)
    spend = {}  # building -> list of (copies, credit share, worth share) per seed, t2
    bought_any = {}
    beats = {b: [] for b in BEATS}
    t2cr, waves, strength = [], [], []
    for seed, c in cs.items():
        falls = c["falls"]
        for f in falls:
            for b, s in f.get("spent", {}).items():
                if s["copies"] > 0:
                    bought_any.setdefault(b, set()).add(seed)
        waves.append(sum(1 for f in falls for b in f["battles"] if b["outcome"] in ("won", "win", "held")))
        if len(falls) < 2:
            continue
        f = falls[1]
        tc = sum(fx(s["credits"]) for s in f["spent"].values()) or 1
        tw = sum(fx(s["worth"]) for s in f["spent"].values()) or 1
        for b, s in f["spent"].items():
            spend.setdefault(b, []).append((s["copies"], fx(s["credits"]) / tc, fx(s["worth"]) / tw))
        t2cr.append(fx(f["end"]["credits_earned"]))
        strength.append(fx(f["end"]["fleet_strength"]))
        pins = {}
        for p in f["end"]["chronicle"]["pins"]:
            pins.setdefault(p["id"], p["at"]["day"])
        for b in BEATS:
            beats[b].append(pins.get(b))
    n = len(cs)
    return {"n": n, "spend": spend, "bought_any": {k: len(v) for k, v in bought_any.items()}, "beats": beats,
            "t2_credits": t2cr, "waves": waves, "strength": strength}


def med(xs):
    xs = [x for x in xs if x is not None]
    return statistics.median(xs) if xs else None


def table(tag, base=None):
    s = summary(tag)
    b = summary(base) if base else None
    n = s["n"]
    print(f"## {tag} ({n} seeds)" + (f" against {base}" if base else ""))
    print()
    print("| Building | copies t2 (mean) | credits share t2 (mean, max) | all-costs share t2 (mean, max) | seeds buying (any timeline) |")
    print("|---|---|---|---|---|")
    rows = sorted(s["spend"].items(), key=lambda kv: -statistics.mean(x[1] for x in kv[1]))
    seen = set()
    for bld, xs in rows:
        seen.add(bld)
        pad = [x for x in xs] + [(0, 0.0, 0.0)] * (n - len(xs))
        mark = " **(Dec 5)**" if bld in DEC5 else ""
        print(f"| {bld}{mark} | {statistics.mean(x[0] for x in pad):.1f} | {100 * statistics.mean(x[1] for x in pad):.1f}%, "
              f"{100 * max(x[1] for x in pad):.1f}% | {100 * statistics.mean(x[2] for x in pad):.1f}%, "
              f"{100 * max(x[2] for x in pad):.1f}% | {s['bought_any'].get(bld, 0)} |")
    for bld in DEC5:
        if bld not in seen:
            print(f"| {bld} **(Dec 5)** | 0 | 0 | 0 | {s['bought_any'].get(bld, 0)} |")
    print()
    print("| Beat (t2) | median day | seeds reached |" + (" base median | change |" if b else ""))
    print("|---|---|---|" + ("---|---|" if b else ""))
    for k in BEATS:
        m = med(s["beats"][k])
        reached = sum(1 for x in s["beats"][k] if x is not None)
        line = f"| {k} | {m} | {reached} |"
        if b:
            bm = med(b["beats"][k])
            ch = f"{100 * (m - bm) / bm:+.0f}%" if (m is not None and bm) else "-"
            line += f" {bm} | {ch} |"
        print(line)
    print()
    mc = statistics.mean(s["t2_credits"]) if s["t2_credits"] else 0
    print(f"t2 credits mean {mc:,.0f}" + (f" (base {statistics.mean(b['t2_credits']):,.0f}, {100 * (mc / statistics.mean(b['t2_credits']) - 1):+.1f}%)" if b else ""))
    print(f"waves won (3 timelines, summed) {sum(s['waves'])}" + (f" (base {sum(b['waves'])})" if b else ""))
    print(f"t2 fleet strength mean {statistics.mean(s['strength']):,.0f}" + (f" (base {statistics.mean(b['strength']):,.0f})" if b else ""))


def main():
    a = sys.argv[1:]
    if a[0] == "--table":
        table(a[1], a[2] if len(a) > 2 else None)
        return
    binary, tag, seeds = os.path.abspath(a[0]), a[1], seeds_of(a[2])
    knobs = a[a.index("--knobs") + 1] if "--knobs" in a else None
    jobs = int(a[a.index("--jobs") + 1]) if "--jobs" in a else 4
    player = a[a.index("--player") + 1] if "--player" in a else "skilled"
    run(binary, tag, seeds, knobs, jobs, player)


if __name__ == "__main__":
    main()
