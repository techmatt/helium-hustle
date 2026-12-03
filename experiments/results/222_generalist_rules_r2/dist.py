import re, sys, collections

tier = None
d = collections.defaultdict(lambda: {"voice": collections.Counter(), "tel": collections.Counter(), "full": collections.Counter(), "trade": collections.Counter(), "rank5": collections.Counter()})
for line in open(sys.argv[1]):
    m = re.match(r"(\w+): ", line)
    if m and not line.startswith(" "):
        tier = m.group(1)
        continue
    m = re.match(r"\s+(\d{4})\s+(.*)\(runs", line)
    if not m:
        continue
    cells = m.group(2).split()
    names = ["power", "ship", "full", "trade", "voice", "tel"]
    for n, c in zip(names, cells):
        if n in ("voice", "tel", "full", "trade"):
            d[tier][n][c.split(":")[0]] += 1
    ranks = re.search(r"best rank by run \[([^\]]*)\]", line).group(1).split(", ")
    first5 = next((i + 1 for i, r in enumerate(ranks) if int(r) >= 5), None)
    d[tier]["rank5"][f"r{first5}" if first5 else "-"] += 1
for t, v in d.items():
    print(t)
    for k, c in v.items():
        print(f"  {k}: " + ", ".join(f"{a} {b}" for a, b in sorted(c.items())))
