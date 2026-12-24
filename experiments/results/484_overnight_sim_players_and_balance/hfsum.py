"""hfsum.py FILE... : the timeline each hands-free career first won, and the entries earned (handsfree --json's text)."""
import json
import re
import sys
from collections import Counter

for p in sys.argv[1:]:
    first, got = Counter(), {}
    for l in open(p, encoding="utf-8"):
        t = json.loads(l)["text"]
        won = [int(n) for n, o in re.findall(r"^t(\d+)\s+(\w+)", t, re.M) if o == "won"]
        first[min(won) if won else "never"] += 1
        a = re.search(r"achievements: (.*)", t)
        for name, tl in re.findall(r"(\w+) t(\d+) r", a.group(1) if a else ""):
            got.setdefault(name, []).append(int(tl))
    print(p.replace("\\", "/").split("/")[-1], "first won in timeline", dict(sorted(first.items(), key=str)))
    for k in ("full_roster", "iron_wall", "overwhelming_force", "lean_fleet"):
        print("   ", k, len(got.get(k, [])), dict(sorted(Counter(got.get(k, [])).items())))
