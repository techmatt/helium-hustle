"""Writes 545's arms of configs/battle.json into farm/: b<scale>.json (waves.swarm_scale moved, strength_scale
refitted so that wave 1 at intel rank 0 still reads 100) and b<scale>h<times>.json (a heavy of <times> a light's
strength too, hull and fire alike).

    python arms.py SCALE [SCALE:TIMES ...]
"""
import json
import sys
from decimal import Decimal as D
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BASE_SCALE, BASE_SHOWN = D("4.8"), D("0.03978")  # 542's pair

for arg in sys.argv[1:]:
    scale, _, times = arg.partition(":")
    b = json.loads((ROOT / "configs/battle.json").read_text(encoding="utf-8"))
    b["waves"]["swarm_scale"] = scale
    b["waves"]["strength_scale"] = str((BASE_SHOWN * BASE_SCALE / D(scale)).quantize(D("0.000001")))
    if times:
        light, heavy = b["classes"]["light"], b["classes"]["heavy"]
        heavy["hull"] = str(int(D(light["hull"]) * D(times)))
        heavy["abilities"][0]["strength"] = str(int(D(light["abilities"][0]["strength"]) * D(times)))
    out = Path(__file__).parent / "farm" / f"b{scale}{'h' + times if times else ''}.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(b, indent=1), encoding="utf-8", newline="\n")
    print(out.name, b["waves"]["strength_scale"], b["classes"]["heavy"]["hull"], b["classes"]["heavy"]["abilities"][0]["strength"])
