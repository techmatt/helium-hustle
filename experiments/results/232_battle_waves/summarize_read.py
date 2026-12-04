import re, sys, collections
rows = collections.OrderedDict()
types = None
for line in open(sys.argv[1], encoding='utf-8'):
    m = re.match(r'== TYPES=(\w+)', line)
    if m:
        types = m.group(1); continue
    m = re.match(r'\s*(\d+) ships seed (\d+): (.*)', line)
    cal = re.match(r'calendar-only timeline 1 seed (\d+): fleet (\d+) rank (\d+): (.*)', line)
    if m:
        key = (types, m.group(1)); body = m.group(3)
    elif cal:
        key = (types, 'calendar-only (fleet %s)' % cal.group(2)); body = cal.group(4)
    else:
        continue
    fights = re.findall(r'w(\d) (won|lost|unfinished) ships (\d+)->(\d+)', body)
    last = fights[-1]
    end = 'won' if last[0] == '3' and last[1] == 'won' else 'fell w' + last[0]
    left = last[3] if end == 'won' else '-'
    rows.setdefault(key, []).append((end, left))
print('| Fleet | Types | Seeds | Outcomes | Ships left after wave 3 (wins) |')
print('|---|---|---|---|---|')
for (t, size), r in rows.items():
    c = collections.Counter(e for e, _ in r)
    outs = ', '.join(f'{k} {v}' for k, v in sorted(c.items()))
    lefts = [int(l) for _, l in r if l != '-']
    lf = f'{min(lefts)}-{max(lefts)}' if lefts else '-'
    print(f'| {size} | {t} | {len(r)} | {outs} | {lf} |')
