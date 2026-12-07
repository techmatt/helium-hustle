"""Drop the removed `fortune` field from 278's kept odds starts so 281's hh-sim reads them.
    python strip.py IN.json OUT.json"""
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
n = 0
for s in data:
    st = s["fight"]["start"]
    if "fortune" in st:
        del st["fortune"]
        n += 1
open(sys.argv[2], "w", encoding="utf-8", newline="\n").write(json.dumps(data))
print(f"{len(data)} starts, {n} stripped")
