"""read.py FILE ... [--items] [--t]: a farm read (or one `timelines --json` career) as one line a file: means over
timelines 2-4. --t: a line a timeline too. --items: research bought, per item the share of runs that buy it
and the mean run day (files farmed without --lean)."""
import json
import sys


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return 0.0


def careers(p):
    text = open(p, encoding="utf-8").read()
    try:
        d = json.loads(text)
        d = d if isinstance(d, list) else [d]
    except json.JSONDecodeError:
        d = [json.loads(l) for l in text.splitlines() if l.strip()]
    return [r.get("career", r) for r in d]


def line(name, fs):
    k = len(fs)
    if not k:
        return
    runs = sum(x["runs"] for x in fs)
    m = lambda f: sum(f(x) for x in fs) / k
    a = lambda f: sum(f(x) for x in fs) / runs
    days = [d["days"] for x in fs for d in x["end"].get("chronicle", {}).get("runs", [])[:-1]]
    s = lambda key: a(lambda x: num(x.get("science", {}).get(key, 0)))
    print(f"{name:44} n{k:<4} fleet {m(lambda x: num(x['end']['fleet_strength'])):6.0f} won {m(lambda x: x['end']['outcome'] == 'won'):4.2f} "
          f"cr {m(lambda x: num(x['end']['credits_earned'])) / 1000:6.0f}k runs {runs / k:4.1f} run days {sum(days) / max(len(days), 1):5.0f} "
          f"own ships {m(lambda x: num(x['fleet'].get('own_ships', 0))):5.1f} | a run: cr {a(lambda x: num(x['end']['credits_earned'])) / 1000:5.0f}k "
          f"launch {a(lambda x: num(x['end']['launches'])):5.1f} sci labs {s('labs'):6.0f} theorize {s('theorized'):6.0f} bought {s('bought'):6.0f} other {s('other'):5.0f} sent {s('sent'):6.0f} research {s('researched'):6.0f}")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    for p in args:
        cs = careers(p)
        name = p.replace("\\", "/").split("/")[-1].removesuffix(".jsonl")
        falls = [x for c in cs for x in c["falls"]]
        by = lambda f: [x for x in falls if f(x["end"].get("number", 0))]
        line(name, by(lambda n: 2 <= n <= 4))
        if "--t" in sys.argv:
            for t in range(1, 5):
                line(f"   timeline {t}", by(lambda n: n == t))
        if "--items" in sys.argv:
            fs = by(lambda n: 2 <= n <= 4)
            runs, items = sum(x["runs"] for x in fs), {}
            for x in fs:
                for i, (n, d) in x.get("science", {}).get("items", {}).items():
                    e = items.setdefault(i, [0, 0])
                    e[0] += n
                    e[1] += d
            row = sorted(items.items(), key=lambda e: -e[1][0])
            print("     " + ", ".join(f"{i} {100 * n / runs:.0f}%@{d / n:.0f}" for i, (n, d) in row))


main()
