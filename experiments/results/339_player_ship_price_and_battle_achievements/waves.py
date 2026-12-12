"""339: does damage carry from wave 1 into wave 2? For each handsfree read, every timeline that won
wave 1 and fought wave 2: Earth's strength as wave 2 began over its strength as wave 1 began
(the handsfree line's `str`, 339 on), and the share of careers whose first such timeline (and
whose first-fall timeline) enters wave 2 weaker than wave 1.

    python waves.py FILE.jsonl [FILE2.jsonl ...]
"""
import json
import re
import statistics as st
import sys


def main():
    for path in sys.argv[1:]:
        ratios, weaker_fall, weaker_first, careers = [], 0, 0, 0
        for ln in open(path, encoding='utf-8'):
            rec = json.loads(ln)
            rows = []
            for line in rec['text'].split('\n'):
                m = re.match(r'^t(\d+)\s+(\w+) ', line)
                if not m:
                    continue
                w = {int(k): (o, int(s)) for k, o, s in re.findall(r'w(\d) (\w+) x[\d.]+ kept \d+/\d+ str (\d+)', line)}
                if 1 in w and 2 in w and w[1][0] == 'won':
                    rows.append((int(m.group(1)), m.group(2), w[2][1] / max(1, w[1][1])))
            if not rows:
                continue
            careers += 1
            ratios += [r for _, _, r in rows]
            weaker_first += rows[0][2] < 0.95
            fall = [r for r in rows if r[1] == 'won']
            weaker_fall += bool(fall) and fall[0][2] < 0.95
        if not ratios:
            print(path, 'no wave-2 fights with str (pre-339 records?)')
            continue
        print(f"{path}: {len(ratios)} timelines won wave 1 and met wave 2 ({careers} careers); E2/E1 median {st.median(ratios):.2f}, "
              f"p25 {sorted(ratios)[len(ratios) // 4]:.2f}, p75 {sorted(ratios)[3 * len(ratios) // 4]:.2f}; "
              f"under 1 in {sum(r < 1 for r in ratios) / len(ratios):.0%}, under 0.95 in {sum(r < 0.95 for r in ratios) / len(ratios):.0%} of timelines; careers' first such timeline under 0.95: "
              f"{weaker_first}/{careers}; at the first fall: {weaker_fall}")


if __name__ == '__main__':
    main()
