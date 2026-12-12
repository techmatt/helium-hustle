"""337 (319's, fleets a third the size after the k = 3 rescale: 4 to 14 ships). Random mixed fleets as `hh-sim odds read` starts: each a subset of the eight drawn types
with random count shares (some one-type-heavy, some even), intel rank 0-4, combat strength
1.0-1.2, at full hull, for every wave (odds read --waves all re-waves them).

usage: python gen_mixes.py N SEED OUT.json [LO HI]
"""
import json, random, sys

TYPES = ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"]
BIG = {"carrier", "dreadnought", "ark"}
n, seed, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
lo, hi = (int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) > 5 else (4, 14)
rng = random.Random(seed)
starts = []
for i in range(n):
    k = rng.choice([1, 2, 2, 3, 3, 4, 5, 8])
    types = rng.sample(TYPES, k)
    w = [rng.random() ** 2 + 0.05 for _ in types]
    size = rng.randint(lo, hi)
    ships = []
    for _ in range(size):
        t = rng.choices(types, w)[0]
        ships.append(t)
    rng.shuffle(ships)
    rank = rng.randint(0, 4)
    start = {
        "ships": ships,
        "hull": [],
        "combat_strength": "%.6f" % (1 + rng.choice([0, 0.06, 0.1, 0.16, 0.2])),
        "swarm_strength": "%.6f" % (1.1 ** rank),
        "seed": rng.randrange(1, 2**31),
        "wave": 1,
        "extra": ([{"unit": "lancer", "count": min(4, rank)}] if rank else []),
    }
    fight = {"wave": 1, "day": 0, "start": start, "outcome": "lost", "ships_left": 0, "ticks": 0, "fingerprint": "0"}
    starts.append({"seed": seed, "timeline": i, "fight": fight})
json.dump(starts, open(out, "w"))
print(len(starts))
