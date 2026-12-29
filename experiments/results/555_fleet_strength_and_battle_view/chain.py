"""The battle view's words against whole arrivals played out: fleets of several sizes and mixes, each
wave's word (the estimate carried from wave to wave) beside the share of seeds that beat it.

    python experiments/results/555_fleet_strength_and_battle_view/chain.py <hh-sim> <scratch dir> [intel rank, default 0]

The strengths and the carry restate `battle::Mix`, `arrival::strength_left`, `strength_mended` and
`looks` from the configs' numbers, so a change to one of those is copied here by hand."""
import json, subprocess, sys
from collections import defaultdict
from pathlib import Path

exe, out = str(Path(sys.argv[1]).resolve()), Path(sys.argv[2])
rank = int(sys.argv[3]) if len(sys.argv) > 3 else 0
battle = json.load(open("configs/battle.json"))
arrival = json.load(open("configs/baseline.json"))["modules"]["arrival"]["params"]
power, neutral = float(battle["colors"]["mix_power"]), float(battle["colors"]["neutral_strength"])
scale = float(battle["waves"]["strength_scale"])
fire = lambda u: sum(float(a["strength"]) for a in u["abilities"] if a["kind"] != "repair")
unit = lambda u: (float(u["hull"]) * fire(u)) ** .5 * scale
ships = {s["id"]: (s["color"], unit(battle["classes"][s["class"]])) for s in battle["ships"]}
foes = {e["id"]: unit(e) for e in battle["enemies"]}
more = min(rank, arrival["intel_extra_ranks"])
extra = sum(foes[unit_id] * int(float(per) * more + .5) for unit_id, per in arrival["intel_extra"].items())
swarm = float(battle["waves"]["swarm_scale"]) * float(json.load(open("configs/baseline.json"))["modules"]["scouts"]["params"]["intel_rank_mult"]) ** rank
waves = [(sum(foes[u["unit"]] * u["count"] for u in w["units"]) + extra) * float(w["threat"]) * swarm for w in battle["waves"]["list"]]
left_power, clear, lost = (float(arrival[k]) for k in ("left_power", "looks_clear", "looks_lost"))
gap = float(arrival["wave_gap_repairs"])


def strength(fleet):
    colors = {c["id"]: 0.0 for c in battle["colors"]["list"]}
    plain = 0.0
    for kind, n in fleet.items():
        color, s = ships[kind]
        if color:
            colors[color] += n * s
        else:
            plain += n * s
    each = [3 * c + neutral * plain for c in colors.values()]
    return (sum(x ** power for x in each) / 3) ** (1 / power)


def words(f):
    """Each wave's word, and the strength expected after it (None: it wouldn't get this far)."""
    rows = []
    for w in waves:
        if f is None:
            rows.append((None, None))
            continue
        left = 0 if f <= w else (f ** left_power - w ** left_power) ** (1 / left_power)
        rows.append(("clear" if f >= clear * w else "close" if f >= lost * w else "lost", left))
        f = min(left * (1 + gap / 2), f) if left > 0 else None
    return rows


L = ["tender", "hornet", "cutter"]
mixes = {"even": dict.fromkeys(L, 1), "6-4-2": dict(zip(L, (3, 2, 1))), "2-6-4": dict(zip(L, (1, 3, 2))),
         "4-2-6": dict(zip(L, (2, 1, 3))), "Industry+Aerospace": {"tender": 1, "hornet": 1},
         "Industry+Society": {"tender": 1, "cutter": 1}, "Aerospace+Society": {"hornet": 1, "cutter": 1},
         "Industry": {"tender": 1}, "Aerospace": {"hornet": 1}, "Society": {"cutter": 1}, "Pickets": {"picket": 1},
         "Dreadnoughts": {"dreadnought": 1}, "even heavies": {"dreadnought": 1, "ranger": 1, "carrier": 1},
         "Pickets and even": {"picket": 3, "tender": 1, "hornet": 1, "cutter": 1}}
fleets = []
for name, m in mixes.items():
    for k in range(1, 61):
        fleet = {t: n * k for t, n in m.items()}
        s = strength(fleet)
        if .85 * waves[0] <= s <= 4.2 * waves[0]:
            fleets.append({"name": f"{name} x{k}", "fleet": fleet})
path = out / "chain_fleets.json"
path.write_text(json.dumps(fleets))
run = [exe, "battle", "arrival", "--fleets", str(path), "--rank", str(rank), "--seeds", "16", "--json", "--threads", "6"]
played = json.loads(subprocess.run(run, capture_output=True, text=True, check=True).stdout)
tally, worst, best = defaultdict(list), [], []
for r in played:
    beaten = [r["seeds"]]
    for w in ("1", "2", "3"):
        beaten.append(beaten[-1] - r["lost_on_wave"].get(w, 0))
    s = strength(r["fleet"])
    for i, (word, left) in enumerate(words(s)):
        if word is None:
            word = "not reached"
        share = beaten[i + 1] / r["seeds"]
        lop = "even" if r["name"].startswith("even") else "uneven"
        tally[(lop, i + 1, word)].append(share)
        if word == "clear" and share < .9:
            worst.append((share, r["name"], round(s), i + 1))
        if word == "lost" and share > .5:
            best.append(r["name"])
print(f"rank {rank}, waves {[round(w) for w in waves]}: {len(fleets)} fleets, 16 seeds each; share of seeds that beat the wave (all the ones before it too)")
for (lop, w, word), v in sorted(tally.items()):
    print(f"{lop:7} wave {w} {word:12} fleets {len(v):3}  mean {sum(v) / len(v):4.0%}  least {min(v):4.0%}  most {max(v):4.0%}")
print("clear but under 90%:", sorted(worst)[:12] or "none")
print("lost but over half:", sorted(set(best)) or "none")
