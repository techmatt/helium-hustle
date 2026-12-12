"""Picks recorded arrival fights for the flock prototype page (336).

Reads a `timelines --json` farm (one career a line) and writes `web/src/flock/fights.json`:
a few falls whose arrival reached wave 3, every wave of each, as the record keeps them
(`Timeline.battle.fights`: start, outcome, ticks, fingerprint), with the rules revision
and commit the farm ran on. No rule is computed here; the page replays each start through
the engine and says whether it still matches.

    python experiments/results/336_flock_battle_prototype/pick_fights.py FARM.jsonl --revision R --commit C [--falls N]

336's fixture: 335's kept `335_farm/t6_final.jsonl` (`timelines --timelines 8 --json`,
seeds 4907-4930, the shipped skilled player at d1486d2, rules revision 126).
"""

import json
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]


def main() -> None:
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    farm = Path(args[0])
    want = int(args[args.index("--falls") + 1]) if "--falls" in args else 3
    if "--revision" not in args or "--commit" not in args:
        sys.exit("--revision and --commit are required: the page shows what the record was made on")
    revision = int(args[args.index("--revision") + 1])
    commit = args[args.index("--commit") + 1]
    cands = []
    for line in farm.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        career = row.get("career") or {}
        for fall in career.get("falls", []):
            end = fall["end"]
            battles = end.get("battles") or []
            if not any(b["wave"] == 3 for b in battles):
                continue
            w3 = next(b for b in battles if b["wave"] == 3)
            cands.append(
                {
                    "seed": row["seed"],
                    "timeline": end["number"],
                    "year": end["year"],
                    "fights": battles,
                    # A showcase: a big fleet and a long wave 3.
                    "score": len(w3["start"]["ships"]) + w3["ticks"] / 40,
                }
            )
    cands.sort(key=lambda c: -c["score"])
    # One fall a seed, the best first; then the one wave 3 Earth won, if any isn't in.
    picked, seeds = [], set()
    for c in cands:
        if c["seed"] in seeds:
            continue
        picked.append(c)
        seeds.add(c["seed"])
        if len(picked) == want:
            break
    won = [c for c in cands if any(b["wave"] == 3 and b["outcome"] == "won" for b in c["fights"])]
    if won and not any(c in picked for c in won):
        picked.append(won[0])
    out = [
        {
            "label": f"seed {c['seed']}, timeline {c['timeline']} ({c['year']})",
            "seed": c["seed"],
            "timeline": c["timeline"],
            "fights": c["fights"],
        }
        for c in picked
    ]
    for c in picked:
        print(c["seed"], c["timeline"], [(b["wave"], b["outcome"], len(b["start"]["ships"]), b["ticks"]) for b in c["fights"]])
    dest = REPO / "web" / "src" / "flock" / "fights.json"
    dest.parent.mkdir(parents=True, exist_ok=True)
    meta = {
        "source": f"hh-sim timelines --json farm ({farm.name}), {len(cands)} falls reached wave 3",
        "rules_revision": revision,
        "commit": commit,
        "falls": out,
    }
    dest.write_text(json.dumps(meta, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {dest} ({dest.stat().st_size} B)")


if __name__ == "__main__":
    main()
