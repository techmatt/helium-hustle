"""A play log's runs, a row each: length, credits, Insight, processors, launches, research, ranks and buildings (601).

    python experiments/results/601_sim_players_insight_and_final_rules/playlog_runs.py LOG.jsonl
"""

import collections
import json
import sys


def main(path):
    runs = collections.defaultdict(lambda: {"snaps": [], "events": [], "end": None})
    for line in open(path, encoding="utf-8"):
        try:
            d = json.loads(line)
        except json.JSONDecodeError:
            continue
        r = runs[d.get("run")]
        if d.get("kind") == "snapshot":
            r["snaps"].append(d)
        elif d.get("kind") == "event":
            r["events"].append((d["day"], d["event"]))
        elif d.get("kind") == "run_end":
            r["end"] = d
    print("| Run | Days | Credits k | Launches | Research | Insight, start to end | A day, last 1,000 days | Processors at the end "
          "| Daydreaming researched | Boredom under 100 until day | Best rank | Buildings |")
    print("|---" * 12 + "|")
    for n in sorted(k for k in runs if k):
        r = runs[n]
        if not r["end"] or not r["snaps"]:
            continue
        s, end = r["snaps"], r["end"]
        insight = [(x["day"], float(x["resources"].get("insight") or 0)) for x in s]
        last, before = insight[-1], next((x for x in insight if x[0] >= insight[-1][0] - 1000), insight[0])
        rate = (last[1] - before[1]) / max(1, last[0] - before[0])
        dream = next((day for day, e in r["events"] if e == "research:dream_protocols"), "never")
        calm = max((x["day"] for x in s if float(x["boredom"]) < 100), default=0)
        axis, rank = max(s[-1]["ranks"].items(), key=lambda x: x[1])
        did = end["summary"]
        print(f"| {n} | {end['day']:,} | {end['earned'] / 1000:.0f} | {did['shipments']} | {did['research']} | {insight[0][1]:,.0f} to {last[1]:,.0f} "
              f"| {rate:.1f} | {s[-1]['resources'].get('processors')} | {dream} | {calm:,} | {axis} {rank} | {did['buildings_built']} |")


if __name__ == "__main__":
    main(sys.argv[1])
