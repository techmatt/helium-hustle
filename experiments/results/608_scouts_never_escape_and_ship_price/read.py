"""608's tables from the farmed `timelines --json` files, as Markdown.

    python experiments/results/608_scouts_never_escape_and_ship_price/read.py DIR SIDE,SIDE,... [PART ...]

DIR holds SIDE.TIER.jsonl, the first side the base every other is compared with, seed by seed. PART: main (fleet, waves,
credits), wins, flights, contact (First Contact and The First Kill), quests, moved (every measure of
scripts/farm_pair.py past 3 SE); all of them when none is named.
"""

import json
import sys
from pathlib import Path
from statistics import mean, median, stdev

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from farm_pair import MEASURES, moved, number  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
TIERS = ["skilled", "medium", "casual"]
PER_SCOUT = 0.2  # Scout Study's science a day for each scout here, before science bonuses
QUESTS = {"qearths_armada": "Busy Skies", "qfirst_encounter": "First Encounter", "qship_of_your_own": "A Ship of Your Own"}
ACHIEVEMENTS = {"full_roster": "Full Roster", "iron_wall": "Iron Wall", "overwhelming_force": "Overwhelming Force"}


def careers(folder, side, tier):
    lines = (Path(folder) / f"{side}.{tier}.jsonl").read_text(encoding="utf-8").splitlines()
    out = {}
    for x in map(json.loads, (x for x in lines if x.startswith("{"))):
        c = x.get("career") or x
        out[x["seed"]] = c
    return out


def upto(c):
    """A career's timelines up to its second win (later acts cut the calendar short after it)."""
    out, won = [], 0
    for f in c["falls"]:
        out.append(f)
        won += f["end"]["outcome"] == "won"
        if won == 2:
            break
    return out


def arrival(f):
    return f["end"]["battles"][0]["day"]


def lives(f):
    """Each scout's flight, the days it was here before the arrival, and whether it was destroyed."""
    a = arrival(f)
    return [(s["wave"], s["arrived"], min(s["left"], a), s["outcome"] == "destroyed" and s["left"] < a) for s in f["end"]["scouts"]]


def here(f):
    """The scouts here each day from the first's coming to the arrival, as (day, change) steps."""
    steps = sorted([(b, 1) for _, b, _, _ in lives(f)] + [(e, -1) for _, _, e, _ in lives(f)])
    return steps


def days_at(f, most=4):
    n, last, total = 0, None, 0
    for day, change in here(f):
        if last is not None and n >= most:
            total += day - last
        n, last = n + change, day
    return total


def scout_science(f):
    """What Scout Study would make if held all timeline: its rate times the days of play each scout was here (k). No sim player
    takes the row, so nothing is made in the reads."""
    total = 0
    for r in f["end"]["chronicle"]["runs"]:
        if r["start"].get("act1"):
            continue
        a, b = r["start"]["day"], r["end"]["day"]
        total += sum(max(0, min(b, e) - max(a, s)) for _, s, e, _ in lives(f))
    return PER_SCOUT * total / 1000


def gap_at(f, day):
    """Whether `day` was in a retirement's gap, and the day the next run began (else `day`)."""
    runs = [r for r in f["end"]["chronicle"]["runs"] if not r["start"].get("act1")]
    if any(r["start"]["day"] <= day <= r["end"]["day"] for r in runs):
        return False, day
    after = [r["start"]["day"] for r in runs if r["start"]["day"] >= day]
    return True, min(after, default=arrival(f))


def table(head, rows):
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for r in rows:
        print("| " + " | ".join(map(str, r)) + " |")
    print()


def cell(base, arms):
    """base's mean, then each arm's paired difference and its SE; bold past 3 SE."""
    out = [number(mean(base[0].values()))] if base[0] else ["-"]
    for a in arms:
        seeds = sorted(set(base[0]) & set(a))
        pairs = [(base[0][s], a[s]) for s in seeds]
        if len(pairs) < 2:
            out.append("-")
            continue
        d = [y - x for x, y in pairs]
        t = f"{'+' if mean(d) >= 0 else ''}{number(mean(d))} ({number(stdev(d) / len(d) ** 0.5)})"
        out.append(f"**{t}**" if moved(pairs) else t)
    return "; ".join(out)


MAIN = {
    "Waves won": MEASURES["waves won"],
    "Fleet at wave 1": MEASURES["strength"],
    "Own ships": MEASURES["strength: own ships"],
    "Earth's yards": MEASURES["strength: Earth's yards"],
    "Launches and Drydocks": MEASURES["strength: launches and Drydocks"],
    "Intel rank": MEASURES["intel rank"],
    "Days at 4": days_at,
    "Credits k": MEASURES["credits k"],
    "Insight made": MEASURES["Insight made"],
    "Earth Tech made": MEASURES["Earth Tech made"],
    "Scout Study k, if held": scout_science,
}


def per_seed(cs, t, get):
    """{seed: the measure in timeline t} over the careers that count it."""
    out = {}
    for s, c in cs.items():
        fs = upto(c)
        if len(fs) >= t:
            v = get(fs[t - 1])
            if v is not None:
                out[s] = float(v)
    return out


def part_main(d, sides):
    rows = []
    for tier in TIERS:
        for t in range(1, 1 + max(len(c["falls"]) for c in d[sides[0], tier].values())):
            col = [cell([per_seed(d[sides[0], tier], t, g)], [per_seed(d[s, tier], t, g) for s in sides[1:]]) for g in MAIN.values()]
            rows.append([tier, t, *col])
    table(["Tier", "T.", *MAIN], rows)


def first_win(c):
    return next((n for n, f in enumerate(c["falls"], 1) if f["end"]["outcome"] == "won"), None)


def part_wins(d, sides):
    rows = []
    for tier in TIERS:
        for s in sides:
            ws = [first_win(c) for c in d[s, tier].values()]
            last = max(len(c["falls"]) for c in d[s, tier].values())
            by = [sum(w is not None and w <= t for w in ws) for t in range(1, last + 1)]
            half = next((t for t, n in enumerate(by, 1) if 2 * n >= len(ws)), None)
            rows.append([tier, s, ", ".join(f"{n} by {t}" for t, n in enumerate(by, 1) if t > 1), half or f"past {last}", len(ws)])
    table(["Tier", "Side", "First won", "Half have won by", "Careers"], rows)


def part_flights(d, sides):
    rows = []
    for tier in TIERS:
        for t in (1, 2, 4):
            for s in sides:
                fs = [upto(c)[t - 1] for c in d[s, tier].values() if len(upto(c)) >= t]
                if not fs:
                    continue
                out = []
                for w in range(1, 7):
                    xs = [(e - b, dead) for f in fs for (n, b, e, dead) in lives(f) if n == w]
                    out.append(f"{mean(x for x, _ in xs) / 365:.1f} ({100 * mean(z for _, z in xs):.0f}%)" if xs else "-")
                came = mean(len(lives(f)) for f in fs)
                dead = mean(sum(x[3] for x in lives(f)) for f in fs)
                rows.append([tier, t, s, *out, f"{came:.1f}, {dead:.1f}", f"{100 * mean(days_at(f) / (arrival(f) - 21900) for f in fs):.1f}%"])
    table(["Tier", "T.", "Side", *(f"Flight {w}" for w in range(1, 7)), "Came, destroyed", "Days at 4 or more"], rows)


def part_contact(d, sides):
    rows = []
    for tier in TIERS:
        for s in sides:
            fs = [c["falls"][0] for c in d[s, tier].values()]
            gaps, seen, kills, both, second = 0, [], [], 0, 0
            for f in fs:
                ls = lives(f)
                came = min(b for _, b, _, _ in ls)
                in_gap, day = gap_at(f, came)
                gaps += in_gap
                dead = [e for _, _, e, x in ls if x]
                seen.append(day)
                if dead:
                    # A kill in a gap is told as the next run opens.
                    told = gap_at(f, min(dead))[1]
                    kills.append(told)
                    both += told <= day
                second += in_gap and any(w == 2 and b <= day for w, b, _, _ in ls)
            year = lambda x: 2100 + x / 365
            q = sorted(kills)
            rows.append([tier, s, f"{gaps} of {len(fs)}", both, second, f"{year(median(seen)):.1f}",
                         f"{len(kills)}: {year(q[0]):.1f} / {year(median(q)):.1f} / {year(q[int(0.9 * len(q))]):.1f} / {year(q[-1]):.1f}" if q else "none"])
    table(["Tier", "Side", "First scout came in a gap", "First Kill told with First Contact", "Flight 2 in that gap", "First Contact (median)",
           "The First Kill in timeline 1: careers, first / median / 90% / last"], rows)


def part_quests(d, sides):
    rows = []
    for tier in TIERS:
        for s in sides:
            cs = list(d[s, tier].values())
            row = [tier, s]
            for q in QUESTS:
                at = [next((n for n, f in enumerate(c["falls"], 1) if any(x[0] == q for x in f["done"])), None) for c in cs]
                got = [x for x in at if x]
                row.append(f"{len(got)}" + (f", mean timeline {mean(got):.2f}" if got else ""))
            for a in ACHIEVEMENTS:
                got = [x["timeline"] for c in cs for x in c["achievements"] if x["id"] == a]
                row.append(f"{len(got)}" + (f", mean timeline {mean(got):.2f}" if got else ""))
            rows.append(row)
    table(["Tier", "Side", *QUESTS.values(), *ACHIEVEMENTS.values()], rows)


def part_moved(d, sides):
    rows = []
    for tier in TIERS:
        for s in sides[1:]:
            for t in range(1, 1 + max(len(c["falls"]) for c in d[sides[0], tier].values())):
                out = []
                for name, get in MEASURES.items():
                    if name in ("strength", "intel rank", "credits k", "waves won", "Insight made", "Earth Tech made") or name.startswith("strength:"):
                        continue
                    a, b = per_seed(d[sides[0], tier], t, get), per_seed(d[s, tier], t, get)
                    pairs = [(a[x], b[x]) for x in sorted(set(a) & set(b))]
                    if moved(pairs) and any(x != y for x, y in pairs):
                        out.append(f"{name} {number(mean(x for x, _ in pairs))} → {number(mean(y for _, y in pairs))}")
                if out:
                    rows.append([tier, t, s, "; ".join(out)])
    table(["Tier", "T.", "Side", "Moved past 3 SE"], rows)


def main():
    folder, sides = sys.argv[1], sys.argv[2].split(",")
    parts = {"main": part_main, "wins": part_wins, "flights": part_flights, "contact": part_contact, "quests": part_quests, "moved": part_moved}
    global TIERS
    TIERS = [t for t in TIERS if all((Path(folder) / f"{s}.{t}.jsonl").exists() for s in sides)]
    d = {(s, t): careers(folder, s, t) for s in sides for t in TIERS}
    for p in sys.argv[3:] or parts:
        print(f"### {p}\n")
        parts[p](d, sides)


main()
