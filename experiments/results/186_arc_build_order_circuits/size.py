"""185's re-size rule on an `axes --last-run 3 --bank` table: net run-3 funding = the
Telescope's paid (bank) less run 2's post-rank-5 tail made; per axis the 2nd lowest of 8
seeds x 0.85; the cost the least across axes, two significant figures."""
import math
import sys

RES = ["credits", "titanium", "circuits", "science"]
text = open(sys.argv[1], encoding="utf-8").read()
sec = lambda title: text.split(title, 1)[1].split("\n## ", 1)[0]
tail = {}
for line in sec("## After rank 5").splitlines():
    c = [x.strip() for x in line.strip("|").split("|")]
    if len(c) > 10 and c[0] == "skilled":
        tail[(c[1], c[2])] = dict(zip(RES, map(float, c[7:11])))
paid = {}
for line in sec("paid at the case's end").splitlines():
    c = [x.strip() for x in line.strip("|").split("|")]
    if len(c) > 5 and c[0] == "skilled":
        d = {}
        for part in c[5].split(","):
            k, v = part.split()
            d[k] = float(v)
        paid[(c[1], c[2])] = d


def sig2(x):
    if x <= 0:
        return 0
    e = 10 ** (int(math.floor(math.log10(x))) - 1)
    return int(round(x / e) * e)


axes = sorted({k[0] for k in paid})
out = {}
for r in RES:
    row = []
    for a in axes:
        nets = sorted(paid[k].get(r, 0) - tail.get(k, {}).get(r, 0) for k in paid if k[0] == a)
        lq = nets[1]
        row.append((a, lq, lq * 0.85, nets))
    least = min(x[2] for x in row)
    out[r] = sig2(least)
    print(r, "cost", out[r], " | ".join(f"{a}: lq {lq:.0f} x0.85 {v:.0f} (seeds {[round(n) for n in nets]})" for a, lq, v, nets in row))
