"""Random mixed fleets as `hh-sim odds read` starts, the worth fit's start set (337's
gen_mixes.py, from 319's; experiments/results/337_fewer_stronger_ships_and_counters/): each a
subset of the eight drawn types with random count shares (some one-type-heavy, some even),
intel rank 0-4, combat strength 1.0-1.2, at full hull, for every wave (`odds read --waves all`
re-waves them).

    python scripts/shipcal/mixes.py N SEED OUT.json [--sizes LO,HI]

--sizes: each fleet's ship count, drawn evenly from LO-HI (default 4,14: fleets a third the
size of 319's 12-40 after 337's k = 3 rescale). The same N, SEED and sizes give the same file;
cycle.py's pinned set is `2800 342` at the default sizes.
"""
import argparse
import json
import random

TYPES = ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"]
SIZES = (4, 14)


def starts(n, seed, lo=SIZES[0], hi=SIZES[1]):
    rng = random.Random(seed)
    out = []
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
        out.append({"seed": seed, "timeline": i, "fight": fight})
    return out


def write(n, seed, path, lo=SIZES[0], hi=SIZES[1]):
    s = starts(n, seed, lo, hi)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(s, f)
    return len(s)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("n", type=int, metavar="N")
    ap.add_argument("seed", type=int, metavar="SEED")
    ap.add_argument("out", metavar="OUT.json")
    ap.add_argument("--sizes", default=f"{SIZES[0]},{SIZES[1]}", help="LO,HI ships a fleet (default 4,14)")
    a = ap.parse_args()
    lo, hi = (int(x) for x in a.sizes.split(","))
    print(write(a.n, a.seed, a.out, lo, hi))


if __name__ == "__main__":
    main()
