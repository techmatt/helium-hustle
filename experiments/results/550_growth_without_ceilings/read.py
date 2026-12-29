"""550's tables from `timelines --json` farms (a line a seed, the career under `career`).

    python read.py by NAME=FILE [NAME=FILE ...]      each timeline's means over the careers
    python read.py first NAME=FILE [NAME=FILE ...]   the timeline of each career's first win

Reads a farm's JSON lines, or the pretty JSON `hh-sim timelines --json` prints for one career.
Ships are counted as they met the arrival: the player's own are those its projects built and the one bonus
ship of 2.d A Ship of Your Own, Earth's the rest.
"""
import json
import sys
from pathlib import Path
from statistics import mean, median

NEVER = 99
BONUS_QUEST = "qship_of_your_own"


def careers(path):
    text = Path(path).read_text(encoding="utf-8")
    try:
        rows = [json.loads(text)]
    except json.JSONDecodeError:
        rows = [json.loads(line) for line in text.splitlines() if line.strip()]
    return {r.get("seed", i): r.get("career") or r for i, r in enumerate(rows)}


def read(f):
    fl, b = f["fleet"], f["battles"]
    day = (f["end"]["battles"][0].get("levers") or {}).get("day", {}) if f["end"]["battles"] else {}
    own = sum(f["ship_funding"].get("built", {}).values()) + sum(d[0] == BONUS_QUEST for d in f["done"])
    copies = sum(d[0] == "project:orbital_drydock" for d in f["done"])
    return {
        "credits k": float(f["end"]["credits_earned"]) / 1000,
        "from commands k": sum(float(n) for n in f["market"]["command_credits"].values()) / 1000
        if isinstance(f["market"]["command_credits"], dict)
        else float(f["market"]["command_credits"]) / 1000,
        "record after": float(f["credit_mult"]),
        "launches": float(f["end"]["launches"]),
        "launch factor": float(fl["launch_bonus"]),
        "copies": copies,
        "Earth's ships": len(f["end"]["fleet"]) - own,
        "player's ships": own,
        "ship points k": float(day.get("made", 0)) / 1000,
        "strength": float(b[0]["strength"]) if b else float(fl["strength"]),
        "waves won": sum(x["outcome"] == "won" for x in b),
        "beat it": f["end"]["outcome"] == "won",
        "unfinished ships k": sum(float(n) for n in f["ship_funding"].get("left", {}).values()) / 1000,
    }


def first_win(c):
    return next((f["end"]["number"] for f in c["falls"] if f["end"]["outcome"] == "won"), NEVER)


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("by", "first"):
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    sides = [(a.split("=", 1)[0], careers(a.split("=", 1)[1])) for a in sys.argv[2:]]
    if sys.argv[1] == "first":
        print("| Side | Careers | First win: median | Each timeline's | Never |\n|---|---|---|---|---|")
        for name, cs in sides:
            w = sorted(first_win(c) for c in cs.values())
            by = " ".join(f"{t}:{w.count(t)}" for t in sorted(set(w)) if t < NEVER)
            m = median(w)
            print(f"| {name} | {len(w)} | {'never' if m >= NEVER else f'{m:g}'} | {by} | {w.count(NEVER)} |")
        return
    head = None
    for name, cs in sides:
        for t in range(1, 1 + max(len(c["falls"]) for c in cs.values())):
            rows = [read(f) for c in cs.values() for f in c["falls"] if f["end"]["number"] == t]
            if not head:
                head = list(rows[0])
                print("| Side | Timeline | n | " + " | ".join(head) + " |\n|" + "---|" * (len(head) + 3))
            cells = [mean(float(r[k]) for r in rows) for k in head]
            print(f"| {name} | {t} | {len(rows)} | " + " | ".join(f"{x:,.0f}" if x >= 100 else f"{x:.2f}" for x in cells) + " |")


if __name__ == "__main__":
    main()
