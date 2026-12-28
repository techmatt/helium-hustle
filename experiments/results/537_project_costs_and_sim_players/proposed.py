"""The proposed costs tried in play (537): nothing shipped changes, each cost is a `--content-set`.

proposed.py each EXE PLAYER AXIS TL FIRST N PROJECT ...   each project at its proposed cost, bought from the start and
        from a third, against worth.py's `never` arm (its cost plays no part there)
proposed.py all EXE PLAYER AXIS TL FIRST N                the player's own play under today's costs and under the whole table
proposed.py table each|all PLAYER AXIS TL FIRST [PROJECT ...]
"""
import os
import sys
from statistics import mean

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms  # noqa: E402
import worth  # noqa: E402

# Only what differs from revision 232. The Grant's and Cartography's reward changes (README) need a build of their own.
COSTS = {
    "blueprint_archive": {"credits": 12000},
    "foundation_grant": {"credits": 40000},
    "ai_consciousness": {"circuits": 500},
    "research_archive": {"credits": 45000, "science": 2000},
    "speculator_dossier": {"credits": 20000},
    "broadcast_tower": {"credits": 80000, "energy": 8000},
    "fusion_accord": {"credits": 100000, "he3": 3000},
    "lunar_land_grant": {"credits": 12000},
}


def sets(projects):
    return [x for p in projects for r, n in COSTS[p].items() for x in ("--content-set", f"projects.{p}.costs.{r}={n}")]


def cells(base, arm, project=None):
    out = [f"{k} {m / (1000 if k == 'credits' else 1):+.0f} ({s / (1000 if k == 'credits' else 1):.0f})" for k in ("credits", "fleet", "insight", "tech") for m, s, _ in [arms.pair(base, arm, k)]]
    if project:
        years = [y for y in (worth.paid_year(f, project) for f in arm.values()) if y is not None]
        out.insert(0, f"done {len(years)}/{len(arm)} year {mean(years) if years else 0:.0f}")
        paid = mean(arms.paid(f, project).get("credits", 0) for f in arm.values())
        out.append(f"net {(arms.pair(base, arm, 'credits')[0] - paid) / 1000:+.0f}k")
    return " | ".join(out)


def main():
    a = sys.argv[1:]
    if a[0] == "table":
        mode, player, axis, tl, first = a[1], a[2], a[3], int(a[4]), int(a[5])
        at = lambda name: f"{arms.OUT}/arms/{player}.{axis}.t{tl}.{name}.{first}.jsonl"
        print(f"{player} {axis} timeline {tl}, proposed costs")
        if mode == "all":
            base, arm = arms.load(at("today")), arms.load(at("proposed"))
            print("  own play, proposed against today:", cells(base, arm))
            for name, x in (("today", base), ("proposed", arm)):
                done = {}
                for f in x.values():
                    for p in {q["id"] for q in f["end"]["chronicle"]["pins"] if q["kind"] == "project" and q["id"] in worth.OWN}:
                        done[p] = done.get(p, 0) + 1
                print(f"  {name}: {mean(arms.of(f, 'credits') for f in x.values()) / 1000:.0f}k, fleet {mean(arms.of(f, 'fleet') for f in x.values()):.0f}, {sum(done.values()) / len(x):.1f} projects:", ", ".join(f"{p} {n}" for p, n in sorted(done.items(), key=lambda t: -t[1])))
            return
        for p in a[6:] or [q for q in COSTS]:
            for name in (p, p + "@"):
                if not os.path.exists(at(f"{name}-new-start")):
                    continue
                never = arms.load(worth.path(player, axis, tl, name, "never", first))
                for arm in ("start", "third"):
                    print(f"  {name:28} {arm:5} {cells(never, arms.load(at(f'{name}-new-{arm}')), p)}")
        return
    exe, player, axis, tl, first, n = os.path.abspath(a[1]), a[2], a[3], int(a[4]), int(a[5]), int(a[6])
    arms.states(exe, player, axis, tl, first, n)
    if a[0] == "all":
        arms.run(exe, player, axis, tl, first, n, ["today=-"])
        arms.run(exe, player, axis, tl, first, n, ["proposed=-"], sets(COSTS))
        return
    for name in a[7:]:
        p = name.rstrip("@")
        row = ["--row", worth.ROWS[worth.OWN[p] - 1]["unlock"]["tech"]] if name.endswith("@") else []
        arms.run(exe, player, axis, tl, first, n, [f"{name}-new-{arm}={worth.knobs(name, arm)}" for arm in ("start", "third")], row + sets([p]))


if __name__ == "__main__":
    main()
