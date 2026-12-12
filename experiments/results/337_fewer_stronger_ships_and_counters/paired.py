"""337: first mothership falls, ships at the fall and the yards' share, per read and paired by
seed against a base read (falls.py's rows; a career with no fall counts as timeline 9).

    python paired.py BASE.jsonl ARM.jsonl [ARM2.jsonl ...]
"""
import collections
import json
import math
import statistics as st
import subprocess
import sys
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def rows(path):
    out = subprocess.run([sys.executable, os.path.join(HERE, 'falls.py'), path, '--json'], capture_output=True, text=True, check=True).stdout
    return {r['seed']: r for r in json.loads(out)}


def summary(name, rs):
    falls = [r['fall'] or 9 for r in rs.values()]
    fell = [r for r in rs.values() if r['fall']]
    dist = dict(sorted(collections.Counter(r['fall'] or 'never' for r in rs.values()).items(), key=lambda kv: str(kv[0])))
    w1 = [r['ships_w1'] for r in fell]
    w3 = [r['ships_w3'] for r in fell if r['ships_w3'] is not None]
    share = [1 - r['own'] / r['ships_w1'] for r in fell if r['own'] is not None and r['ships_w1']]
    print(f"{name}: fell {len(fell)}/{len(rs)}, first fall median {st.median(falls)} mean {st.mean(falls):.2f}, "
          f"t2 {sum(1 for f in falls if f == 2)}; {dist}; ships w1 median {st.median(w1) if w1 else '-'}, "
          f"w3 median {st.median(w3) if w3 else '-'}; yards share median {st.median(share) if share else '-':.3f}")


def main():
    base = rows(sys.argv[1])
    summary(os.path.basename(sys.argv[1]), base)
    for p in sys.argv[2:]:
        arm = rows(p)
        summary(os.path.basename(p), arm)
        d = [(arm[s]['fall'] or 9) - (base[s]['fall'] or 9) for s in base if s in arm]
        se = st.stdev(d) / math.sqrt(len(d)) if len(d) > 1 else float('nan')
        print(f"  paired first fall {st.mean(d):+.2f} (SE {se:.2f}, n {len(d)})")


if __name__ == '__main__':
    main()
