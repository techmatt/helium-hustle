"""332: one markdown row per `timelines --json` read: careers that felled the mothership in 8
timelines, the mean first fall (never = 9), and medians over timelines 3-8 of every career:
Earth Tech made, credits earned, Total Mobilization's day as a share of the timeline (120 when
never), fleet strength and ship tech at wave 1, and the mean wave-3 ratio where fought (the
fleet's strength over the wave's, as 330's fleets.py reads it).

    python experiments/results/332_skilled_earth_tech_and_set_rebase/table.py A.jsonl ...
"""
import json
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / '330_skilled_learns_from_handsfree'))
import fleets  # noqa: E402  (330's reader: per career {timeline: (ships, strength, {wave: (ratio, won)})})

print('| Read | Fell | Mean | ET made | Credits | TM % | Strength | Tech | w3 ratio |')
print('|---|---|---|---|---|---|---|---|---|')
for path in sys.argv[1:]:
    fell, firsts = 0, []
    et, cr, tm, st, te = [], [], [], [], []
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
            if e['battles']:
                te.append(float(e['battles'][0]['levers']['ship_tech']))
        firsts.append(first)
        fell += first < 9
    w3 = [w[3][0] for career in fleets.rows(path) for t, (_, _, w) in career.items() if t >= 3 and 3 in w]
    m = statistics.median
    print(f"| {Path(path).stem} | {fell}/{len(firsts)} | {statistics.mean(firsts):.2f} | {m(et):,.0f} | {m(cr):,.0f} "
          f"| {m(tm):.0f} | {m(st):.0f} | {m(te):.2f} | {statistics.mean(w3) if w3 else float('nan'):.2f} |")
