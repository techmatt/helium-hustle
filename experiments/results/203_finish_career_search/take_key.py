"""Copies start KEY from strategies file SRC into DST (the learn branch's winner)."""
import json
import sys

src, dst, key = sys.argv[1], sys.argv[2], sys.argv[3]
a = json.load(open(src, encoding="utf-8"))
b = json.load(open(dst, encoding="utf-8"))
b["starts"][key] = a["starts"][key]
text = json.dumps(b, indent=2, ensure_ascii=False) + "\n"
with open(dst, "w", encoding="utf-8", newline="\n") as f:
    f.write(text)
print("took", key)
