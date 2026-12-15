"""Copy 366's checkpoints into out/367_dream_and_theorems_boost/ck/ with 367's config change
(Dream relief 4): `--from` plays a state's own saved config, not --config."""
import json
import os

SRC = 'C:/Code/helium-hustle-control/.conductor/kept/helium-hustle/366_winning_generalist/checkpoints'
DST = 'out/367_dream_and_theorems_boost/ck'
os.makedirs(DST, exist_ok=True)
for f in sorted(os.listdir(SRC)):
    j = json.load(open(os.path.join(SRC, f)))
    p = j['config']['modules']['dream']['params']
    assert p['relief'] == '1.000000', p
    p['relief'] = '4.000000'
    json.dump(j, open(os.path.join(DST, f), 'w'))
print('ok', len(os.listdir(DST)))
