"""Matt's run-1 curves from his play record beside the oracle's from its trace.

usage: python curves.py MATT.jsonl TRACE.txt [AT_PREFIX]
  MATT.jsonl  the play log (its `snapshot` lines: resources, buildings, credits earned)
  TRACE.txt   `hh-sim trace --agents oracle:profile=4 --first-seed 0 --retirements 1`
  AT_PREFIX   optional: `trace --at T` outputs named <AT_PREFIX>_<T>.txt (resources, buildings)
Prints markdown: first purchase of each building, buildings owned, and resources at days 200..1500.
"""
import json, re, sys, os

DAYS = [200, 400, 600, 800, 1000, 1200, 1400, 1500]
log, trace = sys.argv[1], sys.argv[2]
at_prefix = sys.argv[3] if len(sys.argv) > 3 else None

snaps, m_buys = [], {}
for line in open(log, encoding="utf-8"):
    d = json.loads(line)
    if d.get("run") != 1:
        continue
    if d["kind"] == "snapshot":
        snaps.append(d)
    elif d["kind"] == "action" and d["action"].get("type") == "buy":
        m_buys.setdefault(d["action"]["building"], []).append(d["tick"])

o_buys, o_credits = {}, []
act = re.compile(r"^\s*(\d+)\s+(\{.*\})\s*$")
note = re.compile(r"^\s*(\d+)\s+#.*credits (\d+)")
for line in open(trace, encoding="utf-8"):
    m = act.match(line)
    if m:
        a = json.loads(m.group(2))
        if a.get("type") == "buy":
            o_buys.setdefault(a["building"], []).append(int(m.group(1)))
        continue
    m = note.match(line)
    if m:
        o_credits.append((int(m.group(1)), int(m.group(2))))


def snap_at(day):
    best = None
    for s in snaps:
        if s["day"] <= day:
            best = s
    return best


def o_credits_at(day):
    best = None
    for t, c in o_credits:
        if t <= day:
            best = c
    return best


print(f"Matt: his play record as played ({os.path.basename(log)}); oracle: {os.path.basename(trace)}.\n")
print("## First purchase (run day) and count bought in run 1\n")
print("| Building | Matt first | Matt bought | Oracle first | Oracle bought |\n|---|---|---|---|---|")
for b in sorted(set(m_buys) | set(o_buys), key=lambda b: min((m_buys.get(b) or [9e9])[0], (o_buys.get(b) or [9e9])[0])):
    mb, ob = m_buys.get(b, []), o_buys.get(b, [])
    print(f"| {b} | {mb[0] if mb else '-'} | {len(mb)} | {ob[0] if ob else '-'} | {len(ob)} |")

print("\n## Matt's record by run day (credits held, credits earned this run, buildings owned)\n")
print("| Day | Credits | Earned | Science | Regolith | Titanium | He-3 | Buildings |\n|---|---|---|---|---|---|---|---|")
for day in DAYS + [snaps[-1]["day"]]:
    s = snap_at(day)
    r = s["resources"]
    owned = sum(s["buildings"].values())
    print(f"| {s['day']} | {r.get('credits', 0):.0f} | {s['earned']:.0f} | {r.get('science', 0):.0f} | {r.get('regolith', 0):.0f} "
          f"| {r.get('titanium', 0):.0f} | {r.get('he3', 0):.0f} | {owned} |")

print("\n## Oracle credits held at its looks, by run day\n")
print("| Day | " + " | ".join(str(d) for d in DAYS) + " |\n|---|" + "---|" * len(DAYS))
print("| Oracle credits | " + " | ".join(str(o_credits_at(d)) for d in DAYS) + " |")
print("| Matt credits | " + " | ".join(f"{snap_at(d)['resources'].get('credits', 0):.0f}" for d in DAYS) + " |")

if at_prefix:
    print("\n## Oracle state at a tick (`trace --at`)\n")
    print("| Tick | Credits | Science | Regolith | Titanium | He-3 | Buildings |\n|---|---|---|---|---|---|---|")
    base = os.path.basename(at_prefix)
    names = [f for f in os.listdir(os.path.dirname(at_prefix) or ".") if f.startswith(base + "_") and f.endswith(".txt")]
    for f in sorted(names, key=lambda f: int(f[len(base) + 1:-4])):
        res, owned, tick = {}, 0, f[len(base) + 1:-4]
        for line in open(os.path.join(os.path.dirname(at_prefix), f), encoding="utf-8"):
            m = re.match(r"^\s+(\w+)\s+(-?[\d.]+) cap", line)
            if m:
                res[m.group(1)] = float(m.group(2))
            m = re.match(r"^\s+\w+\s+owned\s+(\d+)", line)
            if m:
                owned += int(m.group(1))
        print(f"| {tick} | {res.get('credits', 0):.0f} | {res.get('science', 0):.0f} | {res.get('regolith', 0):.0f} "
              f"| {res.get('titanium', 0):.0f} | {res.get('he3', 0):.0f} | {owned} |")
