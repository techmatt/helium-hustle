"""335: one markdown row per read. `timelines --json` records (skilled, medium) or `handsfree
--trace` farm records (the set, `hf:` before the path): careers that felled the mothership in 8
timelines, the median and mean first fall (never = 9), and medians over timelines 3-8 of every
career: Earth Tech made, credits earned, Total Mobilization's day as a share of the timeline
(120 when never; json only), fleet strength at wave 1, the timeline's launches (weighted by
fill, at its end) and the player's own ships (json only).

    python experiments/results/335_skilled_launches_and_fleet_funding/table.py A.jsonl hf:B.jsonl ...
"""
import json
import re
import statistics
import sys
from pathlib import Path

def m(xs):
    return statistics.median(xs) if xs else float('nan')


def json_read(path):
    firsts, et, cr, tm, st, la, sb = [], [], [], [], [], [], []
    for line in open(path, encoding='utf-8'):
        r = json.loads(line)
        first = 9
        for f in r['career']['falls']:
            e = f['end']
            if e['outcome'] == 'won' and first == 9:
                first = e['number']
            if e['number'] < 3:
                continue
            et.append(float(e['earth_tech_made']))
            cr.append(float(e['credits_earned']))
            pins = [x['at']['day'] for x in e['chronicle']['pins'] if x['kind'] == 'earth_tech' and x['id'] == 'total_mobilization']
            tm.append(100 * pins[0] / e['days'] if pins else 120)
            st.append(float(e['fleet_strength']))
            la.append(float(f['launches'][-1][1]) if f['launches'] else 0.0)
            b = f.get('ships_built')
            sb.append(sum(b.values()) if isinstance(b, dict) else float(b or 0))
        firsts.append(first)
    return firsts, et, cr, tm, st, la, sb


TL = re.compile(r'^t(\d+) .*?ET made (\d+)')


def hf_read(path):
    """The set's farm records: each seed's text (`handsfree --trace`)."""
    firsts, et, st, la = [], [], [], []
    for line in open(path, encoding='utf-8'):
        r = json.loads(line)
        text = r['text']
        score = r['score']
        firsts.append(score if score <= 8 else 9)
        last_run = {}
        for ln in text.splitlines():
            mm = re.match(r'^\s+t(\d+) run \d+ day \d+ .*?ET made (\d+).*?launches (\d+)', ln)
            if mm and not ln.startswith('    '):
                last_run[int(mm.group(1))] = (float(mm.group(2)), float(mm.group(3)))
            mt = re.match(r'^t(\d+) .*?\| fleet \d+ ships str (\d+)', ln)
            if mt and int(mt.group(1)) >= 3:
                st.append(float(mt.group(2)))
        for t, (e, l) in last_run.items():
            if t >= 3:
                la.append(l)
        # Earth Tech made a timeline: the run lines' running total (per timeline) at its end.
        for t, (e, _) in last_run.items():
            if t >= 3:
                et.append(e)
    return firsts, et, st, la


print('| Read | Fell | Median | Mean | ET made | Credits | TM % | Strength | Launches | Own ships |')
print('|---|---|---|---|---|---|---|---|---|---|')
for arg in sys.argv[1:]:
    if arg.startswith('hf:'):
        path = arg[3:]
        firsts, et, st, la = hf_read(path)
        fell = sum(f < 9 for f in firsts)
        print(f"| {Path(path).stem} | {fell}/{len(firsts)} | {m(firsts):.1f} | {statistics.mean(firsts):.2f} | {m(et):,.0f} "
              f"| | | {m(st):.0f} | {m(la):.0f} | |")
        continue
    firsts, et, cr, tm, st, la, sb = json_read(arg)
    fell = sum(f < 9 for f in firsts)
    print(f"| {Path(arg).stem} | {fell}/{len(firsts)} | {m(firsts):.1f} | {statistics.mean(firsts):.2f} | {m(et):,.0f} "
          f"| {m(cr):,.0f} | {m(tm):.0f} | {m(st):.0f} | {m(la):.0f} | {statistics.mean(sb):.1f} |")
