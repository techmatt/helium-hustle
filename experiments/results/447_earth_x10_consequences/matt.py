"""447: Matt's own play under other Earth Tech rules, by arithmetic.

    python experiments/results/447_earth_x10_consequences/matt.py CSV [CSV ...] [--json OUT | --check [--passive 0.92]]

CSV: replay447.rs's dump of one play log on its own revision, a line a tick (what he had
sent, his ticks, Focus's two parts, gain multipliers, track points, projects). Each timeline's
calendar is played again day by day under a set of rules (RULES below): what he sent stays as
he sent it, everything Earth does follows the rules. `--check` plays each log under its own
revision's rules and prints the largest gap to the game's own points (`--passive`: the
log's own `passive_per_day`, 0.92 on revisions 126 and 136).

A timeline his log leaves unfinished is carried to the arrival (marked *) by repeating its
last whole run, gap included (the last timeline-1 run when it has none), then up to timeline 4 with
the log's last timeline's play. A record's base is his best earlier timeline's Earth Tech made
under the rules in force, × its wave bonus as logged; a carried timeline is taken to win what
his last whole one did.
"""
import csv
import json
import sys

DAYS, ARRIVAL = 365, 100 * 365
TRACKS = ["industry", "space", "society", "fringe"]
FRINGE_DAY = 40 * 365
NAMES = {"industry": "Ind", "space": "Aero", "society": "Soc", "fringe": "Fri"}

OLD = dict(passive=1, total=100_000, boost=(0, 0, 0), inst=1, fmax=1, frank=1, half=100_000,
           fringe=False, gap=False)
NOW = dict(passive=10, total=1_000_000, boost=(4, 3, 2), inst=10, fmax=1, frank=1, half=100_000,
           fringe=True, gap=True)


def arm(**kw):
    return dict(NOW, **kw)


RULES = {
    "old rules": OLD,
    "444": NOW,
    "A focus x1.5": arm(fmax=1.5, frank=1.5),
    "A focus x2": arm(fmax=2, frank=2),
    "A focus x3": arm(fmax=3, frank=3),
    "B tracks x0.7": arm(total=700_000),
    "B tracks x0.6": arm(total=600_000),
    "B tracks x0.5": arm(total=500_000),
    "C boosts x2": arm(boost=(8, 6, 4)),
    "D record half 50k": arm(half=50_000),
    "A x2 + B x0.7": arm(fmax=2, frank=2, total=700_000),
    "A x2 + B x0.6": arm(fmax=2, frank=2, total=600_000),
    "A x2 + B x0.5": arm(fmax=2, frank=2, total=500_000),
    "A x3 + B x0.7": arm(fmax=3, frank=3, total=700_000),
    "A x3 + B x0.6": arm(fmax=3, frank=3, total=600_000),
    "A x3 + B x0.5": arm(fmax=3, frank=3, total=500_000),
    "A x3 + B x0.6 + D": arm(fmax=3, frank=3, total=600_000, half=50_000),
    "A x3 + B x0.5 + D": arm(fmax=3, frank=3, total=500_000, half=50_000),
    "A x4 + B x0.6": arm(fmax=4, frank=4, total=600_000),
    "A x4 + B x0.6 + D": arm(fmax=4, frank=4, total=600_000, half=50_000),
    "A x4 + B x0.5": arm(fmax=4, frank=4, total=500_000),
    "A x4, ranks left + B x0.5": arm(fmax=4, total=500_000),
    "Most Focus 75%, half 50k, B x0.5": arm(fmax=3, half=50_000, total=500_000),
    "Most Focus 60%, half 25k, B x0.5": arm(fmax=2.4, half=25_000, total=500_000),
    "Most Focus 75%, half 25k, B x0.5": arm(fmax=3, half=25_000, total=500_000),
    "Most Focus 60%, half 15k, B x0.5": arm(fmax=2.4, half=15_000, total=500_000),
}


def load(path):
    """Each timeline's calendar days: a list of day dicts per timeline number."""
    tls = {}
    prev = None
    for r in csv.DictReader(open(path, encoding="utf-8")):
        n = int(r["tl"])
        d = dict(day=int(r["day"]), run=int(r["run"]), made=float(r["made"]), base=float(r["base"]),
                 rank=float(r["rank"]), ticked=[t for t in r["ticked"].split("+") if t],
                 gain=[float(r[f"g{i}"]) for i in range(4)], pts=[float(r[f"p{i}"]) for i in range(4)],
                 boost=(int(r["tel"]), int(r["ac"]), int(r["ul"])), inst=int(r["inst"]), pg=int(r["pg"]))
        if prev and prev[0] == n and d["day"] == prev[1]["day"]:
            tls[n][-1] = d
        else:
            tls.setdefault(n, []).append(d)
        prev = (n, d)
    return tls


def days(rows):
    """One entry a calendar day: (row in force, sent that day, in a gap)."""
    out = []
    for a, b in zip(rows, rows[1:]):
        out.append((a, b["made"] - a["made"], False))
        out += [(a, 0.0, True)] * (b["day"] - a["day"] - 1)
    return out


def base_for(rule, made):
    return 0.25 * rule["fmax"] * made / (made + rule["half"]) if made > 0 else 0.0


def play(seq, rule, number, start, record=None, first=(0, 0, 0, 0)):
    """Plays `seq` (days()) from calendar day `start`: points, Focus's and sending's part of
    each track, and the day each row was come to. `record`: (made, wave bonus) of each earlier
    timeline; None takes the log's own base, as it stood (`--check`)."""
    pts, foc, sent_t = list(first), [0.0] * 4, [0.0] * 4
    rows = [[] for _ in TRACKS]
    step = rule["total"] / 12
    for i, (d, sent, gap) in enumerate(seq):
        day = start + i
        is_open = [True, True, True, number > 1 or day >= FRINGE_DAY]
        tick = [t in d["ticked"] and is_open[k] for k, t in enumerate(TRACKS)]
        base = d["base"] if record is None else max((base_for(rule, m) * b for m, b in record), default=0.0)
        share = min(1.0, base + d["rank"] * rule["frank"])
        to = [k for k in range(4) if tick[k] and (k < 3 or rule["fringe"])]
        if gap and not rule["gap"] or not to:
            share = 0.0
        own = rule["passive"] + sum(b * h for b, h in zip(rule["boost"], d["boost"])) / 3
        targets = [k for k in range(4) if tick[k]] or [k for k in range(4) if is_open[k]]
        for k in range(4):
            v = own * (1 - share) if k < 3 else 0.0
            f = 3 * own * share / len(to) if k in to and share else 0.0
            inst = rule["inst"] * d["inst"] if k == 3 and is_open[3] else 0.0
            s = sent / len(targets) if k in targets else 0.0  # already times its gain
            pts[k] += (v + f + inst) * d["gain"][k] + s
            foc[k] += f * d["gain"][k]
            sent_t[k] += s
            while len(rows[k]) < 12 and pts[k] >= step * (len(rows[k]) + 1):
                rows[k].append(day)
    return dict(pts=pts, focus=foc, sent=sent_t, rows=rows, made=sum(s for _, s, _ in seq))


def last_run(rows):
    """The days of the last whole run and the gap after it, from the log's own rows."""
    starts = [0] + [i for i in range(1, len(rows)) if rows[i]["run"] != rows[i - 1]["run"]]
    return days(rows[starts[-2]:starts[-1] + 1]) if len(starts) >= 2 else None


def career(tls):
    """(label, number, first calendar day, days, projected?) of each timeline up to 4."""
    out = []
    pattern = None
    for n in sorted(tls):
        rows = tls[n]
        seq = days(rows)
        start = rows[0]["day"]
        pattern = last_run(rows) or pattern
        real = len(seq)
        short = ARRIVAL - start - len(seq)
        if short > 30 and pattern:
            while len(seq) < ARRIVAL - start:
                seq += [(dict(p, boost=tuple(max(x, y) for x, y in zip(p["boost"], rows[-1]["boost"])),
                              ticked=rows[-1]["ticked"]), s, g) for p, s, g in pattern]
        out.append((n, start, seq[:ARRIVAL - start], real if short > 30 else None))
    return out


def fmt(res):
    return " ".join(f"{NAMES[t]} {len(res['rows'][k]):2}" for k, t in enumerate(TRACKS))


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args or "--help" in sys.argv:
        sys.exit(__doc__)
    if "--json" in sys.argv:
        out_json = args.pop()
    passive = 1.0
    if "--passive" in sys.argv:
        passive = float(args.pop())
    result = {}
    for path in args:
        tls = load(path)
        if "--check" in sys.argv:
            for n, rows in sorted(tls.items()):
                r = play(days(rows), dict(OLD, passive=passive), n, rows[0]["day"], first=rows[0]["pts"])
                gap = max(abs(a - b) for a, b in zip(r["pts"], rows[-1]["pts"]))
                print(f"{path} timeline {n}: days {len(days(rows))}, game "
                      f"{[round(x) for x in rows[-1]['pts']]}, here {[round(x) for x in r['pts']]}, worst {gap:.1f}")
            continue
        print(f"\n## {path}")
        c = career(tls)
        last = c[-1]
        while last[0] < 4 and last[0] >= 2:
            last = (last[0] + 1, 0, last[2], 0)
            c.append(last)
        for name, rule in RULES.items():
            record, bonus = [], 1.0
            for n, start, seq, real in c:
                if real != 0 and n - 1 in tls:
                    # The timeline before, as he ended it, and the wave bonus its base was logged at.
                    m = tls[n - 1][-1]["made"]
                    bonus = round(tls[n][0]["base"] / base_for(OLD, m), 1)
                    record[-1:] = [(m, bonus)]
                r = play(seq, rule, n, start, record)
                mark = "" if real is None else f"* ({real} of {len(seq)} days his)"
                tick = max(range(4), key=lambda k: r["focus"][k] + r["sent"][k])
                nz = max(r["pts"][tick], 1)
                grow = sum(r["focus"]) + sum(r["sent"])
                print(f"{name:18} T{n} rows {fmt(r)}  most directed {NAMES[TRACKS[tick]]}: focus {r['focus'][tick] / nz:4.0%} "
                      f"sent {r['sent'][tick] / nz:4.0%}  of directed, focus {sum(r['focus']) / max(grow, 1):4.0%}  made {r['made']:8.0f} {mark}")
                result.setdefault(path, {}).setdefault(name, {})[n] = dict(
                    rows=[len(x) for x in r["rows"]], years=[[2100 + d // DAYS for d in x] for x in r["rows"]],
                    focus=r["focus"], sent=r["sent"], pts=r["pts"], made=r["made"], real_days=real)
                record.append((r["made"], bonus))
    if "--json" in sys.argv:
        json.dump(result, open(out_json, "w", encoding="utf-8"), indent=1)


if __name__ == "__main__":
    main()
