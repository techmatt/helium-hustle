"""447: how near each arm with tracks at 500,000 comes to the game before 444, timeline by timeline.

    python experiments/results/447_earth_x10_consequences/near.py FOLDER OLD ARM [ARM ...]

FOLDER holds `read.py`'s farm files as NAME.jsonl; OLD is the pre-444 one (tracks 100,000). For
each arm: the mean over timelines 2-4 of the fleet's gap from OLD either way; the mean gap in the
median year a row is reached (a row half the seeds miss counts as 2200; rows both miss are left
out); Focus's part of the track with the most points, by timeline, beside the most sending can be
of it (all that was sent, on that one track). Then each arm's paired fleet less the first arm's.
"""
import math
import os
import statistics as st
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import read as R  # noqa: E402

if len(sys.argv) < 4:
    sys.exit(__doc__)
folder, old_name, *names = sys.argv[1:]
TLS = (2, 3, 4)
old = R.load(f"{folder}/{old_name}.jsonl", 100_000)
arms = {a: R.load(f"{folder}/{a}.jsonl", 500_000) for a in names}
seeds = sorted(set(old).intersection(*arms.values()))


def less(a, b, tls):
    x = [st.mean(a[s][n]["fleet"] - b[s][n]["fleet"] for n in tls) for s in seeds]
    return f"{st.mean(x):+5.1f} ({R.se(x):.1f})"


for k, a in arms.items():
    gap = st.mean(abs(st.mean(a[s][n]["fleet"] - old[s][n]["fleet"] for s in seeds)) for n in TLS)
    years = []
    for n in TLS:
        for row in set(R.ROWS.values()):
            y = [min(st.median(x[s][n]["years"].get(row, math.inf) for s in seeds), 2200) for x in (a, old)]
            if min(y) < 2200:
                years.append(abs(y[0] - y[1]))
    foc = " / ".join(f"{st.mean(a[s][n]['top'] for s in seeds):.0%}" for n in TLS)
    sent = " / ".join(f"{st.mean(a[s][n]['made'] for s in seeds) / 500_000:.0%}" for n in TLS)
    print(f"{k:10} fleet gap {gap:4.1f}  row-year gap {st.mean(years):4.1f}  Focus {foc}  sent at most {sent}")
for k in names[1:]:
    print(f"{k:10} less {names[0]}: T2-4 {less(arms[k], arms[names[0]], TLS)}  "
          + "  ".join(f"T{n} {less(arms[k], arms[names[0]], (n,))}" for n in TLS))
