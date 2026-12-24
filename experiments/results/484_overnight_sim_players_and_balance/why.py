"""why.py FILE... : a line a timeline: fleet, its ships, Earth Tech, credits, ranks, runs, projects done"""
import json, sys
from collections import Counter

for p in sys.argv[1:]:
    T = {}
    for l in open(p, encoding="utf-8"):
        c = json.loads(l)
        c = c.get("career", c)
        for x in c["falls"]:
            e, a = x["end"], T.setdefault(x["end"]["number"], Counter())
            a["n"] += 1
            a["fleet"] += float(e["fleet_strength"])
            a["cr_k"] += float(e["credits_earned"]) / 1000
            a["yard"] += float(x["fleet"]["units_yard"])
            a["own"] += float(x["fleet"]["units_player"])
            a["tech"] += float(x["fleet"]["ship_tech"])
            a["et_k"] += float(e["earth_tech_made"] or 0) / 1000
            a["mult"] += float(x["credit_mult"])
            a["rank"] += sum(x["ranks"].values())
            a["runs"] += x["runs"] if not isinstance(x["runs"], list) else len(x["runs"])
            for s in e["fleet"]:
                a[s] += 1
            for d in x["done"]:
                if d[0].startswith("project:"):
                    a["P_" + d[0][8:20]] += 1
    print(p.replace("\\", "/").split("/")[-1])
    for t, a in sorted(T.items()):
        print("  t%d" % t, " ".join("%s %s" % (k, round(v / a["n"], 2 if v / a["n"] < 20 else 0)) for k, v in a.items() if k != "n"))
