"""Fleet composition per timeline in an hh-sim timelines jsonl: each type's share of ships at
the first wave (the fight's start), summed over careers.

usage: python fleetmix.py FILE [FILE...]
"""
import json, sys, collections

for path in sys.argv[1:]:
    per = collections.defaultdict(collections.Counter)
    for line in open(path):
        if not line.strip():
            continue
        c = json.loads(line)['career']
        for f in c['falls']:
            e = f['end']
            b = [x for x in e['battles'] if x['wave'] == 1]
            if not b:
                continue
            per[e['number']].update(b[0]['start']['ships'])
    print('==', path)
    for tl in sorted(per):
        tot = sum(per[tl].values())
        print(tl, tot, ' '.join(f"{k}:{100 * v / tot:.0f}%" for k, v in per[tl].most_common()))
