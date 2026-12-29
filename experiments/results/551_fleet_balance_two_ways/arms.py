"""Writes 551's arms of configs/battle.json into farm/: b<scale>.json, `waves.swarm_scale` moved and `strength_scale`
refitted so that wave 1 at intel rank 0 still reads 100.

    python arms.py SCALE [SCALE ...]
"""
import json
import sys
from decimal import Decimal as D
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BASE_SCALE, BASE_SHOWN = D("7"), D("0.027278")  # 550's pair

for scale in sys.argv[1:]:
    b = json.loads((ROOT / "configs/battle.json").read_text(encoding="utf-8"))
    b["waves"]["swarm_scale"] = scale
    b["waves"]["strength_scale"] = str((BASE_SHOWN * BASE_SCALE / D(scale)).quantize(D("0.000001")))
    out = Path(__file__).parent / "farm" / f"b{scale}.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(b, indent=1), encoding="utf-8", newline="\n")
    print(out.name, b["waves"]["strength_scale"])
