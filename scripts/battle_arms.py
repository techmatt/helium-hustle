"""Arms of configs/battle.json for a read of the swarm's strength (`--battle-config F`).

    python scripts/battle_arms.py experiments/results/<item>/farm SCALE[:TIMES] ...

Writes one file an arm into the folder given: b<SCALE>.json is today's config with `waves.swarm_scale` at
SCALE and `waves.strength_scale` refitted, so that wave 1 at intel rank 0 still reads what it reads today.
With :TIMES (b<SCALE>h<TIMES>.json) a heavy ship also has TIMES a light one's hull and fire (545). How long
such a read takes: docs/experiments-costs-battle.md.
"""

import json
import sys
from decimal import Decimal as D
from pathlib import Path

from simbuild import ROOT


def main():
    if len(sys.argv) < 3 or sys.argv[1] in ("-h", "--help"):
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    text = (ROOT / "configs/battle.json").read_text(encoding="utf-8")
    for arm in sys.argv[2:]:
        scale, _, times = arm.partition(":")
        b = json.loads(text)
        w = b["waves"]
        w["strength_scale"] = str((D(w["strength_scale"]) * D(w["swarm_scale"]) / D(scale)).quantize(D("0.000001")))
        w["swarm_scale"] = scale
        if times:
            light, heavy = b["classes"]["light"], b["classes"]["heavy"]
            heavy["hull"] = str(int(D(light["hull"]) * D(times)))
            heavy["abilities"][0]["strength"] = str(int(D(light["abilities"][0]["strength"]) * D(times)))
        path = out / f"b{scale}{'h' + times if times else ''}.json"
        path.write_text(json.dumps(b, indent=1), encoding="utf-8", newline="\n")
        print(path, "strength_scale", w["strength_scale"])


if __name__ == "__main__":
    main()
