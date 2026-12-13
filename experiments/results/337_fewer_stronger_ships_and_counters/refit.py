"""337: new worths into a battle config, each ship's cost moved with its worth (319's rule:
cost tracks worth x sqrt(hull x fire), so at an unchanged hull and fire the cost goes as the
worth; the start's pair keeps its 1.15 because it moves in proportion), rounded to 50.

    python refit.py IN.json OUT.json picket=0.6,cutter=1.2,...
"""
import json
import sys

sys.path.insert(0, __file__.rsplit('\\', 1)[0].rsplit('/', 1)[0])
from rescale import dump, fmt  # noqa: E402

cfg = json.load(open(sys.argv[1], encoding='utf-8'))
new = {k: float(v) for k, v in (kv.split('=') for kv in sys.argv[3].split(','))}
for s in cfg['ships']:
    if s['id'] in new:
        # 342: the stored (rounded) worth, so cost over shown strength stays equal across types.
        w0, w1 = float(s['worth']), round(new[s['id']], 2)
        s['cost'] = fmt(round(float(s['cost']) * w1 / w0 / 50) * 50)
        s['worth'] = fmt(round(w1, 2))
open(sys.argv[2], 'w', encoding='utf-8', newline='\n').write(dump(cfg))
for s in cfg['ships']:
    print(f"{s['id']:12s} worth {s['worth']:>5} cost {s['cost']:>7}")
