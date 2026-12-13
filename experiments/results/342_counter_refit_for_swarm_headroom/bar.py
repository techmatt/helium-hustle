"""342: 238's mix bar (cycle.py's read: calib singles and mixes at rank 5, the best mix's B50
against the best single's) on battle configs as they stand, no worth fit.

    python bar.py CONFIG.json [CONFIG2.json ...] [--seeds 16 --first-seed 5027]

One margin line per config, also appended to out/342_.../bars.txt.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cycle import OUT, bar, opt  # noqa: E402


def main():
    a = sys.argv[1:]
    seeds, first = opt(a, '--seeds', '16'), opt(a, '--first-seed', '5027')
    skip = {seeds, first, '--seeds', '--first-seed'}
    for path in [x for x in a if x not in skip]:
        tag = 'bar_' + os.path.splitext(path.replace('\\', '/').split('farm/', 1)[-1])[0].replace('/', '_') + f'_{first}x{seeds}'
        line = f'{path} (seeds {first}+{seeds}): ' + bar(os.path.abspath(path), tag, seeds, first)
        print(line, flush=True)
        with open(os.path.join(OUT, 'bars.txt'), 'a', encoding='utf-8') as f:
            f.write(line + '\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
