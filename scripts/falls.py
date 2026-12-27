"""The shared reader of farmed careers: each read's mothership falls, ships at the first fall and
the player's own ships, and each arm's paired first fall against the first file.

    python scripts/falls.py BASE.jsonl [ARM.jsonl ...] [--never N] [--upto T] [--json]

A career that ran out of ticks before the timelines asked for (513) is counted under its file and
listed with the timeline, day and quest it stopped at (`stopped`, in either record).

Reads both record shapes a farm writes (docs/farming.md), one career a line:

- `handsfree` records (`cmd` `handsfree`): the text's timeline lines, `tN OUTCOME ... | fleet N
  ships str S intel I cost C own P | w1 OUTCOME xR kept a/b ...` (`own` from 337's hh-sim on).
- `timelines --json` records (a `career`): each timeline's `fleet` (`ships`, `own_ships`) and its
  `end` (`number`, `outcome`, `battles`).

A fall is a timeline whose outcome is `won` (Earth's fleet beat wave 3), as 337's `falls.py` and
339's `summ.py` count it. 340's `summ.py` counted the first outcome that is not `fell`, which also
counts `super` and `victory` endings; this reader does not.

Per file: careers that fell the mothership (fell n/N), the first fall's median and mean (a career
with no fall counts as `--never`, default 9), how many first fell at timeline 2, Earth's ships and
the player's own ships at the first fall (the fleet as it met wave 1), the yards' share there
(1 - own/ships), and own ships a timeline over every timeline read. Per arm after the first file:
the paired first-fall mean difference and its SE on the seeds both files hold. `--upto T` reads
only timelines 1-T (a first fall past T counts as never). `--json` prints one row per career.

Standard library only. Replaces the per-item readers (326 ana.py, 330/337 falls.py, 339/340
summ.py and the like), which stay with their write-ups; 339's `summ.py` also reads the battle
achievements' bests. `first_fall` is the one first-fall rule: `scripts/tab.py` and
`scripts/shipcal/bars.py` import it.
"""
import argparse
import json
import math
import os
import re
import statistics as st
import sys

TL_LINE = re.compile(r'^t(\d+)\s+(\w+) ')
FLEET = re.compile(r'fleet (\d+) ships str (\d+) intel (\d+) cost (\d+)(?: own (\d+))?')
WAVE = re.compile(r'w(\d) (\w+) x[\d.]+ kept (\d+)/(\d+)')


def first_fall(timelines):
    """The first fall: the tag of the first `(tag, outcome)` pair whose outcome is `won`, else
    None. The tag is the caller's: a timeline number, a count from `--from`, or the timeline
    itself."""
    return next((tag for tag, outcome in timelines if outcome == 'won'), None)


def hf_timelines(rec):
    """A handsfree record's timelines, from its text."""
    out = []
    for line in rec['text'].split('\n'):
        m = TL_LINE.match(line)
        if not m or '| fleet ' not in line:
            continue
        f = FLEET.search(line)
        waves = {int(w): (o, int(a), int(b)) for w, o, a, b in WAVE.findall(line)}
        out.append(dict(n=int(m.group(1)), outcome=m.group(2), ships=int(f.group(1)),
                        strength=int(f.group(2)), own=None if f.group(5) is None else int(f.group(5)),
                        waves=waves))
    return out


def tl_timelines(rec):
    """A timelines --json record's timelines, from its career."""
    out = []
    for t in rec['career']['falls']:
        fl = t.get('fleet') or {}
        end = t['end']
        waves = {b['wave']: (b['outcome'], b['ships_left'], len(b['start']['ships']))
                 for b in end.get('battles') or []}
        out.append(dict(n=end['number'], outcome=end['outcome'], ships=fl.get('ships'),
                        strength=fl.get('strength'), own=fl.get('own_ships'), waves=waves))
    return out


def careers(path, upto=None):
    """One row per career in a farm file: its timelines and its first fall."""
    rows = []
    with open(path, encoding='utf-8') as fh:
        for ln in fh:
            if not ln.strip():
                continue
            rec = json.loads(ln)
            if rec.get('cmd') == 'handsfree':
                tls = hf_timelines(rec)
            elif 'career' in rec:
                tls = tl_timelines(rec)
            else:
                sys.exit(f'{path}: seed {rec.get("seed")}: neither a handsfree nor a timelines --json record')
            if upto is not None:
                tls = [t for t in tls if t['n'] <= upto]
            first = first_fall((t, t['outcome']) for t in tls)
            w3 = first['waves'].get(3) if first else None
            rows.append(dict(file=path, seed=rec['seed'], cmd=rec.get('cmd'),
                             fall=first['n'] if first else None,
                             ships=first['ships'] if first else None,
                             own=first['own'] if first else None,
                             ships_w3=w3[2] if w3 else None,
                             own_per_timeline=[t['own'] for t in tls if t['own'] is not None],
                             timelines=len(tls),
                             stopped=rec.get('stopped') or (rec.get('career') or {}).get('stopped')))
    return rows


def fmt(x, nd=2):
    return '-' if x is None else (f'{x:.{nd}f}' if isinstance(x, float) else str(x))


def short(rows):
    """The careers that fell short of the timelines asked for: how many, then each one's place."""
    out = [r for r in rows if r['stopped']]
    if not out:
        return []
    lines = [f'    fell short of the asked timelines: {len(out)}/{len(rows)}']
    for r in out:
        s = r['stopped']
        where = f"timeline {s['timeline']}" if s['timeline'] else 'Act 1'
        lines.append(f"      seed {r['seed']}: {s['ended']} of {s['want']}, stopped in {where}, run {s['run']}, "
                     f"career day {s['day']:,}, at {s['quest'] or 'no quest'}")
    return lines


def summary(name, rows, never):
    fl = [r['fall'] or never for r in rows]
    fell = [r for r in rows if r['fall']]
    ships = [r['ships'] for r in fell if r['ships'] is not None]
    w3 = [r['ships_w3'] for r in fell if r['ships_w3'] is not None]
    own_fall = [r['own'] for r in fell if r['own'] is not None]
    share = [1 - r['own'] / r['ships'] for r in fell if r['own'] is not None and r['ships']]
    own = [o for r in rows for o in r['own_per_timeline']]
    print(f'{name}: fell {len(fell)}/{len(rows)}; first fall median t{fmt(st.median(fl) if fl else None)} '
          f'mean {fmt(st.mean(fl) if fl else None)} (never = {never}), t2 {fl.count(2)}')
    print(f'    at the first fall: ships median {fmt(st.median(ships) if ships else None)}, '
          f'own median {fmt(st.median(own_fall) if own_fall else None)}, ships met wave 3 median '
          f'{fmt(st.median(w3) if w3 else None)}; yards share median '
          f'{fmt(st.median(share) if share else None, 3)} mean {fmt(st.mean(share) if share else None, 3)}')
    if own:
        print(f'    own ships a timeline: mean {st.mean(own):.2f} median {st.median(own)} '
              f'(n {len(own)}, timelines with one {sum(1 for o in own if o) / len(own):.0%})')
    for ln in short(rows):
        print(ln)


def paired(base, arm, never):
    """The arm's first fall less the base's on shared seeds: (mean, SE, n)."""
    b = {r['seed']: r['fall'] or never for r in base}
    d = [(r['fall'] or never) - b[r['seed']] for r in arm if r['seed'] in b]
    if len(d) < 2:
        return None, None, len(d)
    return st.mean(d), st.stdev(d) / math.sqrt(len(d)), len(d)


def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8')
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('files', nargs='+', metavar='FILE.jsonl', help='the base first, then the arms')
    ap.add_argument('--never', type=int, default=9, help='the first fall a career with none counts as (default 9)')
    ap.add_argument('--upto', type=int, metavar='T', help='read only timelines 1-T')
    ap.add_argument('--json', action='store_true', help='print one JSON row per career')
    a = ap.parse_args()
    reads = [(p, careers(p, a.upto)) for p in a.files]
    if a.json:
        base = {r['seed']: r['fall'] or a.never for r in reads[0][1]}
        out = []
        for i, (_, rows) in enumerate(reads):
            for r in rows:
                r = dict(r)
                if i and r['seed'] in base:
                    r['paired'] = (r['fall'] or a.never) - base[r['seed']]
                out.append(r)
        print(json.dumps(out))
        return
    base_name = os.path.basename(reads[0][0])
    for i, (p, rows) in enumerate(reads):
        summary(os.path.basename(p), rows, a.never)
        if i:
            m, se, n = paired(reads[0][1], rows, a.never)
            if m is not None:
                print(f'    paired first fall vs {base_name}: {m:+.2f} (SE {se:.2f}, n {n})')
            else:
                print(f'    paired first fall vs {base_name}: - (n {n} shared seeds)')


if __name__ == '__main__':
    main()
