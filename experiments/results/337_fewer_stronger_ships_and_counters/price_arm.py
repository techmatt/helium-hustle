"""337: a copy of configs/baseline.json with the player's ship price (`projects.ship_price_mult`)
and any other `module.key` set, for a `--config` arm.

    python price_arm.py OUT.json projects.ship_price_mult=6 [module.key=value ...]
"""
import re
import sys

src = open('configs/baseline.json', encoding='utf-8').read()
for kv in sys.argv[2:]:
    path, value = kv.split('=', 1)
    module, key = path.split('.', 1)
    m = re.search(r'"' + re.escape(module) + r'": \{', src)
    if not m:
        raise SystemExit(f'no module {module}')
    pat = re.compile(r'("' + re.escape(key) + r'": )("[^"]*"|[0-9.]+)')
    m2 = pat.search(src, m.end())
    if not m2:
        raise SystemExit(f'no {key} in {module}')
    quoted = m2.group(2).startswith('"')
    src = src[:m2.start(2)] + (f'"{value}"' if quoted else value) + src[m2.end(2):]
open(sys.argv[1], 'w', encoding='utf-8', newline='\n').write(src)
