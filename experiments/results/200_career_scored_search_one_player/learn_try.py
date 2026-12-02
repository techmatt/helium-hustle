"""Prints run R's stored strategy of start KEY with learn on, as one JSON line (for --try)."""
import json
import sys

path, key, run = sys.argv[1], sys.argv[2], sys.argv[3]
f = json.load(open(path, encoding="utf-8"))
s = dict(f["starts"][key]["runs"][run])
s["learn"] = True
print(json.dumps(s, separators=(",", ":")))
