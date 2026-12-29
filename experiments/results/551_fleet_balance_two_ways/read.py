"""551's tables from farms of `timelines --json --stop-won` (a line a seed, the career under `career`).

    python read.py by NAME=FILE [...]                 each timeline's means over the careers not yet won before it
    python read.py win NAME=FILE [...]                the first win: its timeline and the fleet that won
    python read.py pair [-t N] BASE=FILE ARM=FILE ... each arm's paired difference, timeline by timeline

A career with no win counts as later than every timeline played ("never"). The fleet is the one wave 1 meets. The
player's own ships are those its projects built; Earth's are the rest, the bonus ship of 2.d A Ship of Your Own
included, as the game counts it. Strength is as shown (wave 1 reads 100).
"""
import json
import sys
from pathlib import Path
from statistics import mean, median, stdev

NEVER = 99
ARRIVAL = 2200


def careers(path):
    rows = [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]
    return {r["seed"]: r.get("career") or r for r in rows}


def total(m):
    return sum(float(n) for n in m.values()) if isinstance(m, dict) else float(m)


def read(f):
    fl, b, e = f["fleet"], f["battles"], f["end"]
    sf = f["ship_funding"]
    own = fl["own_ships"]
    day = (e["battles"][0].get("levers") or {}).get("day", {}) if e["battles"] else {}
    return {
        "credits k": float(e["credits_earned"]) / 1000,
        "commands k": total(f["market"]["command_credits"]) / 1000,
        "launches": float(e["launches"]),
        "bonus": float(fl["launch_bonus"]),
        "alert %": 100 * float(day.get("made", 0)) / (float(day.get("made_full", 0)) or 1),
        "copies": sum(d[0] == "project:orbital_drydock" and d[1] < ARRIVAL for d in f["done"]),
        "Earth's": len(e["fleet"]) - own,
        "own": own,
        "unfinished k": total(sf.get("left", {})) / 1000,
        "strength": float(b[0]["strength"]) if b else float(fl["strength"]),
        "waves": sum(x["outcome"] == "won" for x in b),
        "won": e["outcome"] == "won",
    }


def first_win(c):
    return next((f["end"]["number"] for f in c["falls"] if f["end"]["outcome"] == "won"), NEVER)


def at(c, t):
    return next((f for f in c["falls"] if f["end"]["number"] == t), None)


def middle(w):
    """The median; both middle careers where one won and the other never did."""
    lo, hi = w[(len(w) - 1) // 2], w[len(w) // 2]
    return show(median(w)) if hi < NEVER or lo == hi else f"{show(lo)} to never"


def show(n):
    return "never" if n >= NEVER else f"{n:g}"


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("by", "win", "pair"):
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    cmd, args, most = sys.argv[1], sys.argv[2:], 4
    if args[0] == "-t":
        most, args = int(args[1]), args[2:]
    sides = [(a.split("=", 1)[0], careers(a.split("=", 1)[1])) for a in args]
    if cmd == "by":
        head = None
        for name, cs in sides:
            for t in range(1, 1 + max(len(c["falls"]) for c in cs.values())):
                rows = [read(at(c, t)) for c in cs.values() if at(c, t) and first_win(c) >= t]
                if not rows:
                    continue
                if not head:
                    head = list(rows[0])
                    print("| Player | T | n | " + " | ".join(head) + " |\n|" + "---|" * (len(head) + 3))
                cells = [mean(float(r[k]) for r in rows) for k in head]
                print(f"| {name} | {t} | {len(rows)} | " + " | ".join(f"{x:,.0f}" if x >= 50 else f"{x:.2f}" for x in cells) + " |")
    elif cmd == "win":
        cols = ("Earth's", "own", "copies", "credits k", "strength")
        print("| Player | n | Median | 10th to 90th | Never | By timeline | " + " | ".join(cols) + " |\n|" + "---|" * (6 + len(cols)))
        for name, cs in sides:
            w = sorted(first_win(c) for c in cs.values())
            rows = [read(at(c, first_win(c))) for c in cs.values() if first_win(c) < NEVER]
            q = [show(w[min(len(w) - 1, int(p * len(w)))]) for p in (0.1, 0.9)]
            by = " ".join(f"{t}:{w.count(t)}" for t in sorted(set(w)) if t < NEVER)
            cells = [f"{mean(r[k] for r in rows):.1f}" if rows else "" for k in cols]
            print(f"| {name} | {len(w)} | {middle(w)} | {q[0]} to {q[1]} | {w.count(NEVER)} | {by} | " + " | ".join(cells) + " |")
    else:
        base = sides[0][1]
        keys = ("strength", "credits k", "Earth's", "own", "unfinished k")
        print("| Arm | T | n | " + " | ".join(keys) + " |\n|" + "---|" * (len(keys) + 3))
        for name, cs in sides[1:]:
            for t in range(1, most + 1):
                both = [(read(at(cs[s], t)), read(at(base[s], t))) for s in cs if s in base and at(cs[s], t) and at(base[s], t)]
                if len(both) < 2:
                    continue
                cells = []
                for k in keys:
                    d = [float(a[k]) - float(b[k]) for a, b in both]
                    cells.append(f"{mean(float(b[k]) for _, b in both):.1f} {mean(d):+.1f} ({stdev(d) / len(d) ** 0.5:.1f})")
                print(f"| {name} | {t} | {len(both)} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
