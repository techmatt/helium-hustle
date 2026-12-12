"""337: each career's first mothership fall from farmed reads: the timeline, Earth's ships at
wave 1 and at wave 3 (the fight that falls the mothership), and the player's own ships.

    python falls.py FILE.jsonl [FILE2.jsonl ...]    # handsfree text records or timelines --json

Handsfree records: the fall line `tN won ... fleet N ships ... own P | w1 ... kept a/b, w2 ...,
w3 won ... kept c/d` (own only from 337's hh-sim on). Timelines --json records: each timeline's
`fleet` read (`ships`, `own_ships` from 337) and its end's outcome. Prints a row per seed and the
medians; `--json` prints the rows as JSON.
"""
import json
import re
import statistics as st
import sys


def hf_rows(rec):
    rows = []
    for line in rec['text'].split('\n'):
        m = re.match(r'^t(\d+)\s+(\w+) ', line)
        if not m or '| fleet ' not in line:
            continue
        tl, outcome = int(m.group(1)), m.group(2)
        f = re.search(r'fleet (\d+) ships str (\d+) intel (\d+) cost (\d+)(?: own (\d+))?', line)
        waves = {int(w): (o, int(a), int(b)) for w, o, a, b in re.findall(r'w(\d) (\w+) x[\d.]+ kept (\d+)/(\d+)', line)}
        rows.append(dict(tl=tl, outcome=outcome, ships=int(f.group(1)), strength=int(f.group(2)),
                         own=None if f.group(5) is None else int(f.group(5)), waves=waves))
    return rows


def first_fall(rows):
    for r in rows:
        if r['outcome'] == 'won':
            return r
    return None


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    out = []
    for path in args:
        for ln in open(path, encoding='utf-8'):
            rec = json.loads(ln)
            if rec.get('cmd') == 'handsfree':
                rows = hf_rows(rec)
            else:
                c = rec['career']
                rows = []
                for t in c['falls']:
                    fl = t.get('fleet') or {}
                    end = t['end']
                    waves = {b['wave']: (b['outcome'], b['ships_left'], len(b['start']['ships'])) for b in end['battles']}
                    rows.append(dict(tl=end['number'], outcome=end['outcome'], ships=fl.get('ships'),
                                     own=fl.get('own_ships'), strength=fl.get('strength'), waves=waves))
            f = first_fall(rows)
            w3 = f['waves'].get(3) if f else None
            out.append(dict(file=path, seed=rec['seed'], fall=f['tl'] if f else None,
                            ships_w1=f['ships'] if f else None, own=f['own'] if f else None,
                            ships_w3=w3[2] if w3 else None))
    if '--json' in sys.argv:
        print(json.dumps(out))
        return
    for r in out:
        print(r)
    fell = [r for r in out if r['fall']]
    print(f'falls {len(fell)}/{len(out)}; first fall median {st.median([r["fall"] if r["fall"] else 99 for r in out])}')
    if fell:
        print('ships at wave 1 of the fall: median', st.median(r['ships_w1'] for r in fell),
              '| at wave 3: median', st.median(r['ships_w3'] for r in fell if r['ships_w3'] is not None))
        own = [r for r in fell if r['own'] is not None]
        if own:
            share = [1 - r['own'] / r['ships_w1'] for r in own if r['ships_w1']]
            print('yards share at wave 1: median', round(st.median(share), 3), 'mean', round(st.mean(share), 3),
                  '| own ships median', st.median(r['own'] for r in own))


if __name__ == '__main__':
    main()
