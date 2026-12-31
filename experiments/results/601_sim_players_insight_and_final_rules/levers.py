"""Writes the lever read's configs to `farm/`, each one number off the shipped config (601: a rough read for sizing).

    python experiments/results/601_sim_players_insight_and_final_rules/levers.py
"""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent / "farm"
OUT.mkdir(exist_ok=True)


def shipped(name):
    return json.loads((ROOT / "configs" / name).read_text(encoding="utf-8"))


def write(name, config):
    (OUT / f"{name}.json").write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8", newline="\n")


# Earth's yard output (both its base and its growth), times.
for times in (1.1, 1.25, 1.4, 1.6):
    c = shipped("baseline.json")
    p = c["modules"]["scouts"]["params"]
    p["production_base"] = str(round(float(p["production_base"]) * times, 3))
    p["production_growth"] = str(round(float(p["production_growth"]) * times, 3))
    write(f"yards{times:g}", c)

# The player's ships' price, times.
for times in (0.88, 0.7, 0.4):
    c = shipped("baseline.json")
    p = c["modules"]["projects"]["params"]
    p["ship_price_mult"] = str(round(float(p["ship_price_mult"]) * times, 4))
    write(f"price{times:g}", c)

# All three waves' strength, times (a battle config).
for times in (0.93, 0.85, 0.75, 0.65):
    b = shipped("battle.json")
    w = b["waves"]
    w["swarm_scale"] = str(round(float(w["swarm_scale"]) * times, 4))
    write(f"waves{times:g}", b)
