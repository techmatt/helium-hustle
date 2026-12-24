S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
P=logic-root+vigilance-footing+serenity-cap+rhetoric-income+rhetoric-prices
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
$Q yfull --axes nhr
$Q y_nopro=promote=0 y_noeng=engines=0 y_nocount=engines=0,promote=0 --axes n
$Q y_tsimple=simple_talents=1 y_tnowf=talents=logic-root+serenity-cap+rhetoric-income+rhetoric-prices+$L --axes n
$Q y_tnat=talents=$P+vigilance-nationalist+vigilance-attention+$L y_tpro=talents=$P+rhetoric-promote+$L --axes n
$Q y_tpads=talents=$P+logistics-steady+logistics-gather+logistics-pads+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x --axes n
# speculators
$Q y_nospec --axes n --player skilled,medium,casual,simple --extra "--set speculators.wave_min=1000000"
$Q y_onegood=steer=0 y_pads2=pads=2 --axes n
$Q y_eng60 --axes n --extra "--content-set buildings.arbitrage_engine.cost.credits=60"
$Q y_mednoeng=engines=0 y_mednopro=promote=0 y_mednocount=engines=0,promote=0 y_medone=steer=0 --axes n --player medium
$Q y_simple_eng=engines=1 y_simple_nopro=promote=0 --axes n --player simple
$Q y_casual_pro=promote=1 y_casual_eng=engines=1 y_casual_steer=steer=1 --axes n --player casual
# Proving Grounds
$Q y_pg4=pg_run=4 y_pg8=pg_run=8 y_pg8t=pg_run=8,talents=$P+vigilance-nationalist+vigilance-attention+vigilance-profile+$L --axes n
$Q y_pg8x4=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=4"
$Q y_pg8x8=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=8"
# ATLAS
$Q y_at0=appease=0 y_at50=appease=50 --axes n
$Q y_atmax16 --axes n --extra "--set atlas.atlas_price_max=16"
$Q y_atmax4 --axes n --extra "--set atlas.atlas_price_max=4"
# ships and projects
$Q y_sw33 --axes n --player skilled,medium,casual --extra "--battle-config $F/battle_3_3.json"
$Q y_sw44 --axes n --player skilled,medium,casual --extra "--battle-config $F/battle_4_4.json"
$Q y_car150 --axes n --extra "--content-set projects.ship_carrier.costs.credits=216000"
$Q y_car200 --axes n --extra "--content-set projects.ship_carrier.costs.credits=288000"
$Q y_day60 --axes n --extra "--set projects.credits_per_day=60"
# the other talents
$Q y_tpat=talents=$P+rhetoric-promote+vigilance-nationalist+vigilance-attention+vigilance-profile+bridge-rhetoric-vigilance+$L --axes n
$Q y_tatt=talents=$P+serenity-calm#0+serenity-attention+$L --axes n
$Q y_cells=cells=1 y_gr0=grant=0 --axes n
echo ALLDONE
