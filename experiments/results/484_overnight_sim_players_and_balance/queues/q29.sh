S=$1
O=out/484_overnight_sim_players_and_balance
Q="python -u $O/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
hf() { farm-seeds --at "$S" "$1" "$2" "$O/r/$3" handsfree --timelines 6 --json $4 2>&1 | tail -1 | cut -c1-150; echo "HF $3"; }
$Q x_sw44 --axes n --player medium --extra "--battle-config $F/battle_4_4.json"
hf 6945 24 hf_fresh.jsonl
hf 6945 24 hf_fresh_sw44.jsonl "--battle-config $F/battle_4_4.json"
hf 6945 24 hf_fresh_lean.jsonl "--programs configs/sim/achievements/lean_fleet"
$Q x_at0=appease=0 --axes n --player medium
$Q x_nopro=promote=0 --axes n --player medium
$Q x_tp200 --axes n --player medium --extra "--content-set research.trade_promotion.cost=200"
$Q x_atmax2 --axes n --extra "--set atlas.atlas_price_max=2"
$Q x_pg2=pg_run=2 --axes n
$Q x_pg8cheap=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.cost.credits=200 --content-set buildings.proving_grounds.upkeep.energy=1 --content-set buildings.proving_grounds.produces.earth_tech_points=8"
$Q x_onegood=steer=0 --axes n --player medium
$Q x_noeng=engines=0 --axes n --player medium
$Q x_at0=appease=0 --axes h
$Q x_cells=cells=1 --axes n
$Q x_cells30=cells=1 --axes n --extra "--content-set buildings.fuel_cell.produces.energy=30"
$Q x_sw66 --axes n --player medium --extra "--battle-config $F/battle_6_6.json"
hf 6945 24 hf_fresh_sw66.jsonl "--battle-config $F/battle_6_6.json"
echo ALLDONE
