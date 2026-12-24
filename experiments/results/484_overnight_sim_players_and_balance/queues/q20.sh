S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
P=logic-root+vigilance-footing+serenity-cap+rhetoric-income+rhetoric-prices
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
# the settled players, with the market's numbers
$Q zfull --axes nhr
$Q zfull --axes nhr --player medium,casual,simple
# speculators
$Q z_noeng=engines=0 z_nopro=promote=0 z_nocount=engines=0,promote=0 z_onegood=steer=0 z_pads2=pads=2 --axes n
$Q z_nospec --axes n --extra "--set speculators.wave_min=1000000"
$Q z_nospec --axes n --player medium,casual,simple --extra "--set speculators.wave_min=1000000"
$Q z_eng60 --axes n --extra "--content-set buildings.arbitrage_engine.cost.credits=60"
$Q z_simple_eng=engines=1 z_simple_nopro=promote=0 --axes n --player simple
$Q z_casual_pro=promote=1 z_casual_eng=engines=1 --axes n --player casual
# talents
$Q z_tnat=talents=$P+vigilance-nationalist+vigilance-attention+$L z_tpro=talents=$P+rhetoric-promote+$L --axes n
$Q z_tpat=talents=$P+rhetoric-promote+vigilance-nationalist+vigilance-attention+vigilance-profile+bridge-rhetoric-vigilance+$L --axes n
$Q z_tatt=talents=$P+serenity-calm#0+serenity-attention+$L z_tpads=talents=$P+logistics-steady+logistics-gather+logistics-pads+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x --axes n
$Q z_tsimple=simple_talents=1 z_tnowf=talents=logic-root+serenity-cap+rhetoric-income+rhetoric-prices+$L --axes n
# Proving Grounds
$Q z_pg4=pg_run=4 z_pg8=pg_run=8 z_pg8t=pg_run=8,talents=$P+vigilance-nationalist+vigilance-attention+vigilance-profile+$L --axes n
$Q z_pg8x4=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=4"
$Q z_pg8x8=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=8"
# ATLAS
$Q z_at0=appease=0 z_at50=appease=50 --axes n
$Q z_atmax16 --axes n --extra "--set atlas.atlas_price_max=16"
$Q z_atmax4 --axes n --extra "--set atlas.atlas_price_max=4"
# ships and projects
$Q z_car150 --axes n --extra "--content-set projects.ship_carrier.costs.credits=216000"
$Q z_car200 --axes n --extra "--content-set projects.ship_carrier.costs.credits=288000"
$Q z_day60 --axes n --extra "--set projects.credits_per_day=60"
$Q z_sw33 --axes n --extra "--battle-config $F/battle_3_3.json"
$Q z_sw44 --axes n --extra "--battle-config $F/battle_4_4.json"
$Q z_sw33 --axes n --player medium,casual --extra "--battle-config $F/battle_3_3.json"
$Q z_sw44 --axes n --player medium,casual --extra "--battle-config $F/battle_4_4.json"
$Q z_cells=cells=1 z_gr0=grant=0 --axes n
echo ALLDONE
