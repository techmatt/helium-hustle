"""559's played fights: even fleets against the three waves, beside the strength-left formula.

    python fights.py arm OUT.json BASE.json W2=monolith,lancer,drone[,threat] W3=...   a trial battle config: the counts of waves 2 and 3
    python fights.py even HH-SIM CONFIG.json    each wave's even point over its shown strength, by fleet, and the threat that puts it at 1
    python fights.py chain HH-SIM CONFIG.json   whole arrivals: the shown strength at which half (and 90%) beat waves 1, 1-2 and all three
    python fights.py replay HH-SIM CAREERS.jsonl CONFIG.json [...]   the fleets a farm's careers met wave 1 with (timelines 2 to 4), each through
                                                every config's three waves, ships at full hull, intel held and none built between
                                                waves: the share of fights that beat 1, 1-2 and all three. It compares configs;
                                                a career's own win rate is a farm's to tell

In `even` and `chain` every fleet holds the three colors evenly; its size is set by combat strength, so any strength can be tried. Rank 0.
"""
import json
import math
import os
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
L, H = ("tender", "hornet", "cutter"), ("dreadnought", "ranger", "carrier")
FLEETS = {"12 lights": dict.fromkeys(L, 4), "18 lights": dict.fromkeys(L, 6), "24 lights": dict.fromkeys(L, 8),
          "6 heavies": dict.fromkeys(H, 2), "9 lights, 3 heavies": {**dict.fromkeys(L, 3), **dict.fromkeys(H, 1)},
          "15 lights, 6 heavies": {**dict.fromkeys(L, 5), **dict.fromkeys(H, 2)}}
SEEDS = os.environ.get("SEEDS", "60")  # 20 for a first look
WORKERS = int(os.environ.get("WORKERS", "3"))


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def arm(out, base, *waves):
    b = load(base)
    for w in waves:
        n, _, row = w.partition("=")
        m, l, d, *threat = row.split(",")
        wave = b["waves"]["list"][int(n[1:]) - 1]
        for u in wave["units"]:
            u["count"] = int({"monolith": m, "lancer": l, "drone": d}.get(u["unit"], u["count"]))
        if threat:
            wave["threat"] = threat[0]
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text(json.dumps(b, indent=1), encoding="utf-8", newline="\n")
    print(out, [round(x, 1) for x in shown(b)])


def unit(b, u):
    fire = sum(float(a["strength"]) for a in u["abilities"] if a["kind"] != "repair")
    return (float(u["hull"]) * fire) ** 0.5 * float(b["waves"]["strength_scale"])


def shown(b):
    foe = {e["id"]: unit(b, e) for e in b["enemies"]}
    return [sum(foe[u["unit"]] * u["count"] for u in w["units"]) * float(w["threat"]) * float(b["waves"]["swarm_scale"])
            for w in b["waves"]["list"]]


def sim(exe, *args):
    run = subprocess.run([exe, "battle", *args, "--json", "--threads", "1"], capture_output=True, text=True, cwd=ROOT)
    if run.returncode:
        sys.exit(run.stderr)
    return json.loads(run.stdout)


def write(tmp, name, data):
    p = Path(tmp) / name
    p.write_text(json.dumps(data), encoding="utf-8")
    return str(p)


def even(exe, config):
    b = load(config)
    with tempfile.TemporaryDirectory(dir=ROOT / "out") as tmp, ThreadPoolExecutor(WORKERS) as pool:
        fleets = write(tmp, "f.json", [{"name": n, "fleet": f} for n, f in FLEETS.items()])
        config = str(Path(config).resolve())
        got = list(pool.map(lambda w: sim(exe, "even", "--fleets", fleets, "--config", config, "--wave", str(w), "--seeds", SEEDS), (1, 2, 3)))
    for w, rows in enumerate(got, 1):
        at = [r["even"] / r["wave"] for r in rows]
        mean = sum(at) / len(at)
        threat = float(b["waves"]["list"][w - 1]["threat"])
        print(f"wave {w} shows {rows[0]['wave']:.1f}; even at {mean:.3f} of it ({', '.join(f'{r['name']} {x:.2f}' for r, x in zip(rows, at))}); "
              f"threat {threat} -> {threat * mean:.4f}")


def chain(exe, config):
    b = load(config)
    ships = {s["id"]: unit(b, b["classes"][s["class"]]) for s in b["ships"]}
    w = shown(b)
    e = load(ROOT / "configs/baseline.json")["modules"]["arrival"]["params"]
    p, gap = float(e["left_power"]), float(e["wave_gap_repairs"])

    def survives(f, waves):
        for i, x in enumerate(waves):
            if f <= x:
                return False
            f = min((f ** p - x ** p) ** (1 / p) * (1 + gap / 2), f)
        return True

    formula = [next(s / 10 for s in range(500, 5000) if survives(s / 10, w[:n])) for n in (1, 2, 3)]
    grid = list(range(84, 300, 6))
    with tempfile.TemporaryDirectory(dir=ROOT / "out") as tmp, ThreadPoolExecutor(WORKERS) as pool:
        def one(job):
            name, s = job
            fleet = FLEETS[name]
            c = json.loads(json.dumps(b))
            c["warships"]["combat_strength"] = f"{s / sum(ships[k] * n for k, n in fleet.items()):.6f}"
            key = f"{list(FLEETS).index(name)}_{s}"
            r = sim(exe, "arrival", "--rank", "0", "--seeds", SEEDS, "--config", write(tmp, f"c{key}.json", c),
                    "--fleets", write(tmp, f"f{key}.json", [{"name": name, "fleet": fleet}]))[0]
            lost = [r["lost_on_wave"].get(str(i), 0) for i in (1, 2, 3)]
            return [1 - sum(lost[:i]) / r["seeds"] for i in (1, 2, 3)]
        jobs = [(n, s) for n in FLEETS for s in grid]
        got = dict(zip(jobs, pool.map(one, jobs)))

    def crossing(name, i, share):
        """The first strength from which the share beaten stays at `share` or more, between grid points by a straight line."""
        last = grid[-1]
        if got[name, last][i] < share or got[name, grid[0]][i] >= share:
            sys.exit(f"{name}, wave {i + 1}: the {share:.0%} point is off the grid {grid[0]}-{last}")
        for s in reversed(grid):
            if got[name, s][i] < share:
                lo, hi = got[name, s][i], got[name, last][i]
                return s + (last - s) * (share - lo) / (hi - lo) if hi > lo else last
            last = s
        return grid[0]

    print("shown", [round(x, 1) for x in w])
    print(f"{'fleet needed for':22}" + "".join(f"{x:>24}" for x in ("wave 1", "waves 1 and 2", "all three")))
    print(f"{'formula':22}" + "".join(f"{x:24.0f}" for x in formula))
    means = [[], [], []]
    for name in FLEETS:
        cells = [(crossing(name, i, 0.5), crossing(name, i, 0.9)) for i in range(3)]
        for i, c in enumerate(cells):
            means[i].append(c)
        print(f"{name:22}" + "".join(f"{f'{a:.0f} (90%: {z:.0f})':>24}" for a, z in cells))
    print(f"{'mean':22}" + "".join(f"{f'{sum(a for a, _ in m) / len(m):.0f} (90%: {sum(z for _, z in m) / len(m):.0f})':>24}" for m in means))


def replay(exe, careers, *configs):
    # The rank as wave 1 was met (the timeline's own is its end's), read off the swarm's strength.
    SWARM = float(load(configs[0])["waves"]["swarm_scale"])
    RANK_MULT = float(load(ROOT / "configs/baseline.json")["modules"]["scouts"]["params"]["intel_rank_mult"])
    groups = defaultdict(list)
    for line in Path(careers).read_text(encoding="utf-8").splitlines():
        c = json.loads(line)
        for f in (c.get("career") or c)["falls"]:
            if 2 <= f["end"]["number"] <= 4 and f["end"]["battles"]:
                s = f["end"]["battles"][0]["start"]
                rank = round(math.log(float(s["swarm_strength"]) / SWARM, RANK_MULT))
                groups[s["combat_strength"], str(rank)].append((f["end"]["number"], dict(Counter(s["ships"]))))
    with tempfile.TemporaryDirectory(dir=ROOT / "out") as tmp, ThreadPoolExecutor(WORKERS) as pool:
        def one(job):
            n, (cs, rank) = job
            b = load(configs[n])
            b["warships"]["combat_strength"] = cs
            key = f"{n}_{cs}_{rank}"
            fleets = [{"name": str(t), "fleet": f} for t, f in groups[cs, rank]]
            return n, sim(exe, "arrival", "--rank", rank, "--seeds", SEEDS, "--config", write(tmp, f"c{key}.json", b),
                          "--fleets", write(tmp, f"f{key}.json", fleets))
        rows = defaultdict(list)
        for n, got in pool.map(one, [(n, g) for n in range(len(configs)) for g in groups]):
            for r in got:
                lost = [r["lost_on_wave"].get(str(i), 0) for i in (1, 2, 3)]
                rows[n, r["name"]].append([1 - sum(lost[:i]) / r["seeds"] for i in (1, 2, 3)])
    for n, path in enumerate(configs):
        for t in ("2", "3", "4"):
            got = rows[n, t]
            if not got:
                continue
            print(f"{Path(path).name:14} timeline {t}: {len(got):3} fleets, beat wave 1 {{:.0%}}, waves 1-2 {{:.0%}}, all three {{:.1%}}".format(
                *(sum(x[i] for x in got) / len(got) for i in range(3))))


if __name__ == "__main__":
    if len(sys.argv) < 4 or sys.argv[1] not in ("arm", "even", "chain", "replay"):
        sys.exit(__doc__)
    {"arm": arm, "even": even, "chain": chain, "replay": replay}[sys.argv[1]](*sys.argv[2:])
