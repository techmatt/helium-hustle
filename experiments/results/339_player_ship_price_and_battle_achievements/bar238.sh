#!/bin/sh
# 339: 238's mix bar (best mix at least 10% fewer points than the best single) on the battle
# seeds 337 read it on (5027-5042, rank 5), under the game config on disk (its repair) and the
# battle config named (default configs/battle.json). Prints singles, mixes and the margin line.
#   sh experiments/results/339_player_ship_price_and_battle_achievements/bar238.sh TAG [BATTLE_CONFIG]
TAG=$1
CFG=${2:-configs/battle.json}
O=out/339_player_ship_price_and_battle_achievements/cal
mkdir -p $O
C="--config $CFG --rank 5 --seeds 16 --first-seed 5027 --out $O --tag $TAG"
THREADS=${THREADS:-3} nice -n 10 python scripts/shipcal/calib.py singles $C > $O/$TAG.singles.txt
THREADS=${THREADS:-3} nice -n 10 python scripts/shipcal/calib.py mixes $C --no-loo --budgets 200,1200,18 \
  --mix ranger_dread=ranger=2,dreadnought=1 --mix ranger_tender=ranger=2,tender=1 \
  --mix ranger_capitals=ranger=2,tender=1,dreadnought=1 --mix ranger_carrier=ranger=2,carrier=1 \
  --mix small_capital=picket=1,ranger=1,dreadnought=1,tender=1 --mix hornet_ranger_tender=hornet=1,ranger=1,tender=1 \
  > $O/$TAG.mixes.txt
python - $O/$TAG.singles.txt $O/$TAG.mixes.txt $TAG <<'PY'
import json, sys
s = json.loads(open(sys.argv[1]).read().split('JSON ', 1)[1])
m = json.loads(open(sys.argv[2]).read().split('JSON ', 1)[1])
singles = sorted((r['B50'], r['type']) for r in s if r['B50'])
mixes = sorted((r['B50'], r['mix']) for r in m if r['B50'])
bs, bm = singles[0], mixes[0]
print(f"{sys.argv[3]}: best single {bs[1]} {bs[0]/1000:.0f}k, best mix {bm[1]} {bm[0]/1000:.0f}k, margin {1 - bm[0]/bs[0]:+.1%}; singles "
      + ' '.join(f'{t} {b/1000:.0f}k' for b, t in singles) + '; mixes ' + ' '.join(f'{t} {b/1000:.0f}k' for b, t in mixes[:5]))
PY
