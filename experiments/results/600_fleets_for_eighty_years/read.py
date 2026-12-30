"""600's tables that scripts/farm_pair.py doesn't print, from farmed `timelines --json` files.

    python read.py DIR SIDE,SIDE,...      # DIR/SIDE.TIER.jsonl

A markdown table a tier (a row a side and timeline), then for each side its first wins, timeline 1 against
wave 1, the scouts, the quests' timelines and the achievements.

The split by builder comes from the ships that met wave 1 (`battles[0].start.ships`), not from the
`fleet` record: before 600 that record held a career that beat wave 1 at what the wave left of its fleet.
The player's ships are the Ships-group completions, so one finished in the year or two after wave 1 counts too.
"""
import json
import sys
from math import sqrt
from pathlib import Path
from statistics import mean, median

QUESTS = {"qearths_armada": "Busy Skies", "qship_of_your_own": "A Ship of Your Own"}
# (Timeline Tycoon is counted from the credits: the arms played with its old 850,000.)
EARNED = ["full_roster", "iron_wall", "overwhelming_force", "perpetual_motion"]
CONFIG = json.loads((Path(__file__).resolve().parents[3] / "configs" / "battle.json").read_text(encoding="utf-8"))


def unit(ship):
    """One ship's strength before ship tech and the color mix, on the shown scale."""
    cls = CONFIG["classes"][next(s["class"] for s in CONFIG["ships"] if s["id"] == ship)]
    fire = sum(float(a["strength"]) for a in cls["abilities"])
    return sqrt(float(cls["hull"]) * fire) * float(CONFIG["waves"]["strength_scale"])


UNIT = {s["id"]: unit(s["id"]) for s in CONFIG["ships"]}


def careers(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line)["career"] for line in f if line.strip()]


def split(f):
    """(Earth's ships, the player's, Earth's strength, the player's): the shown strength shared by the ships' own."""
    met = f["end"]["battles"][0]["start"]["ships"]
    own = {k.removeprefix("ship_"): n for k, n in f["ship_funding"]["built"].items()}
    mine = sum(UNIT[k] * min(n, met.count(k)) for k, n in own.items() if k in UNIT)
    count = sum(min(n, met.count(k)) for k, n in own.items() if k in UNIT)
    share = mine / sum(UNIT[k] for k in met) if met else 0
    total = float(f["end"]["fleet_strength"])
    return len(met) - count, count, total * (1 - share), total * share


def m(xs, digits=1):
    xs = list(xs)
    return f"{mean(xs):.{digits}f}" if xs else "-"


def quest_at(c, quest):
    """The timeline the career first finished `quest` in, or None."""
    for x in c["falls"]:
        if any(p["kind"] == "quest" and p["id"] == quest for p in x["end"]["chronicle"]["pins"]):
            return x["end"]["number"]
    return None


def by_timeline(xs):
    xs = [x for x in xs if x]
    return f"{len(xs)} (" + ", ".join(f"t{t}: {xs.count(t)}" for t in sorted(set(xs))) + ")" if xs else "0"


def main():
    root, sides = Path(sys.argv[1]), sys.argv[2].split(",")
    for tier in ("skilled", "medium", "casual"):
        read = {s: careers(p) for s in sides if (p := root / f"{s}.{tier}.jsonl").exists()}
        if not read:
            continue
        print(f"\n## {tier}\n\n| Side | Timeline | Careers | Beat wave 1 / 2 / 3 | Strength | Earth's + the player's part | Ships, Earth's + the player's | Credits k |")
        print("|---|---|---|---|---|---|---|---|")
        for side, cs in read.items():
            for t in range(1, max(len(c["falls"]) for c in cs) + 1):
                fs = [f for c in cs for f in c["falls"] if f["end"]["number"] == t and f["end"]["battles"]]
                waves = [sum(b["outcome"] == "won" for b in f["end"]["battles"]) for f in fs]
                sp = [split(f) for f in fs]
                print(
                    f"| {side} | {t} | {len(fs)} | {' / '.join(str(sum(w >= k for w in waves)) for k in (1, 2, 3))}"
                    f" | {m((float(f['end']['fleet_strength']) for f in fs), 0)} | {m((s[2] for s in sp), 0)} + {m((s[3] for s in sp), 0)}"
                    f" | {m(s[0] for s in sp)} + {m(s[1] for s in sp)} | {m((float(f['end']['credits_earned']) / 1000 for f in fs), 0)} |"
                )
        for side, cs in read.items():
            print(f"\n**{side}**")
            won = [f for c in cs if (f := next((f for f in c["falls"] if f["end"]["outcome"] == "won"), None))]
            sp = [split(f) for f in won]
            print(f"- first wins: {by_timeline(f['end']['number'] for f in won)}" + (f"; {m(s[0] for s in sp)} + {m(s[1] for s in sp)} ships, strength {m((float(f['end']['fleet_strength']) for f in won), 0)}" if won else ""))
            firsts = [c["falls"][0]["battles"][0] for c in cs]
            ratios = [float(b["ratio"]) for b in firsts]
            print(
                f"- timeline 1 against wave 1: fleet {m((float(b['strength']) for b in firsts), 0)}, wave {m((float(b['strength']) / float(b['ratio']) for b in firsts), 0)},"
                f" median ratio {median(ratios):.2f}, most {max(ratios):.2f}; reads higher in {sum(r > 1 for r in ratios)} of {len(cs)}; won {sum(b['outcome'] == 'won' for b in firsts)}"
            )
            for t in (1, 2):
                out = []
                scouts = [s for c in cs for f in c["falls"] if f["end"]["number"] == t for s in f["end"]["scouts"]]
                for w in range(1, 5):
                    of = [s for s in scouts if s["wave"] == w]
                    dead = [s for s in of if s["outcome"] == "destroyed"]
                    if of:
                        out.append(f"flight {w} {len(dead)}/{len(of)} in {m((s['left'] - s['arrived']) / 365 for s in dead)}")
                print(f"- scouts destroyed, timeline {t} (mean years): " + ", ".join(out))
            print("- " + "; ".join(f"{name}: {by_timeline(quest_at(c, q) for c in cs)}" for q, name in QUESTS.items()))
            for goal in (600_000, 850_000):
                print(f"- {goal:,} credits in a timeline: " + by_timeline(next((f["end"]["number"] for f in c["falls"] if float(f["end"]["credits_earned"]) >= goal), None) for c in cs))
            print("- " + "; ".join(f"{a}: " + by_timeline(next((e["timeline"] for e in c["achievements"] if e["id"] == a), None) for c in cs) for a in EARNED))


if __name__ == "__main__":
    main()
