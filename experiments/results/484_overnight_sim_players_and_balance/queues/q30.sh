S=$1
O=out/484_overnight_sim_players_and_balance
Q="python -u $O/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
hf() { farm-seeds --at "$S" "$1" "$2" "$O/r/$3" handsfree --timelines 6 --json $4 2>&1 | tail -1 | cut -c1-150; echo "HF $3"; }
hf 6945 24 hf_fresh_sw33.jsonl "--battle-config $F/battle_3_3.json"
$Q x_price14 --axes n --player skilled,medium --extra "--set projects.ship_price_mult=1.4"
hf 6945 24 hf_fresh_price14.jsonl "--set projects.ship_price_mult=1.4"
$Q x_price14sw33 --axes n --player skilled,medium --extra "--set projects.ship_price_mult=1.4 --battle-config $F/battle_3_3.json"
$Q x_at0=appease=0 --axes n --player simple
$Q xfull --axes n --player simple
# the leads' arms again on 24 more seeds, for the errors
Q="python -u $O/q.py $S 6681 24"
$Q xfull --axes n --player skilled,medium
$Q x_at0=appease=0 --axes n --player skilled,medium
$Q x_nopro=promote=0 --axes n --player medium
$Q x_tp200 --axes n --player medium --extra "--content-set research.trade_promotion.cost=200"
echo ALLDONE
