"""A trial battle config for calib.py's `--config` (238's trial.py): configs/battle.json with
the counter table rebuilt from roles at a strong and a weak multiplier, the pairs' factors
set, and optionally new costs.

    python scripts/shipcal/trial.py OUT.json [--strong S] [--weak W] [--split]
        [--pair ID=FACTOR ...] [--costs FILE] [--roles JSON]

Roles: each ship type's strong enemy groups (`swarm`: Drone; `line`: Lancer; `heavy`:
the mothership, Scout and Surveyor; with `--split`, Matt's message 7719, Scout and Surveyor
are their own `fast` group); every other group takes `weak`. Rows the table doesn't name
(AEGIS, 248) keep the config's.
"""

import argparse
import json
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GROUPS = {"swarm": ["drone"], "line": ["lancer"], "heavy": ["mothership", "scout", "surveyor"]}
SPLIT = {"swarm": ["drone"], "line": ["lancer"], "heavy": ["mothership"], "fast": ["scout", "surveyor"]}
ROLES = {
    "picket": ["swarm"],
    "cutter": ["line"],
    "hornet": ["line", "heavy"],
    "tender": ["swarm"],
    "ranger": ["heavy"],
    "carrier": ["swarm"],
    "dreadnought": ["line", "heavy"],
    "ark": ["swarm"],
}


def table(roles, strong, weak, groups=GROUPS):
    out = {}
    for ship, mine in roles.items():
        row = {}
        for g, enemies in groups.items():
            for e in enemies:
                row[e] = strong if g in mine else weak
        out[ship] = row
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("out")
    p.add_argument("--strong", default="1.6")
    p.add_argument("--weak", default="0.6")
    p.add_argument("--pair", action="append", default=[])
    p.add_argument("--costs")
    p.add_argument("--roles")
    p.add_argument("--split", action="store_true", help="Scout and Surveyor as their own `fast` role")
    a = p.parse_args()
    with open(os.path.join(ROOT, "configs", "battle.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    roles = json.loads(a.roles) if a.roles else ROLES
    cfg["counters"]["table"].update(table(roles, a.strong, a.weak, SPLIT if a.split else GROUPS))
    for spec in a.pair:
        k, v = spec.split("=")
        hit = [q for q in cfg["pairs"]["list"] if q["id"] == k]
        if not hit:
            raise SystemExit(f"no pair {k}")
        hit[0]["factor"] = v
    if a.costs:
        with open(a.costs, encoding="utf-8") as f:
            costs = json.load(f)
        for s in cfg["ships"]:
            if s["id"] in costs:
                s["cost"] = str(costs[s["id"]])
    with open(a.out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(cfg, f, indent=1)


if __name__ == "__main__":
    main()
