S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
P=logic-root+vigilance-footing+serenity-cap+rhetoric-income+rhetoric-prices
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
$Q xfull --axes n --player skilled,medium,casual,simple
$Q x_nopro=promote=0 x_noeng=engines=0 x_nocount=engines=0,promote=0 x_onegood=steer=0 --axes n --player skilled,medium
$Q x_nospec --axes n --player skilled,medium,casual,simple --extra "--set speculators.wave_min=1000000"
$Q x_sw33 --axes n --player skilled,medium,casual --extra "--battle-config $F/battle_3_3.json"
$Q x_sw44 --axes n --player skilled,medium --extra "--battle-config $F/battle_4_4.json"
$Q x_sw66 --axes n --extra "--battle-config $F/battle_6_6.json"
$Q x_car150 --axes n --extra "--content-set projects.ship_carrier.costs.credits=216000"
$Q x_car200 --axes n --extra "--content-set projects.ship_carrier.costs.credits=288000"
$Q x_day60 --axes n --player skilled,medium --extra "--set projects.credits_per_day=60"
$Q x_pg4=pg_run=4 x_pg8=pg_run=8 --axes n
$Q x_pg8x4=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=4"
$Q x_pg8x8=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=8"
$Q x_pg8t=pg_run=8,talents=$P+vigilance-nationalist+vigilance-attention+vigilance-profile+$L --axes n
$Q x_at0=appease=0 x_at50=appease=50 --axes n
$Q x_at0=appease=0 --axes h
$Q x_atmax16 --axes n --extra "--set atlas.atlas_price_max=16"
$Q x_atmax4 --axes n --extra "--set atlas.atlas_price_max=4"
$Q x_tnat=talents=$P+vigilance-nationalist+vigilance-attention+$L x_tnat1=talents=$P+vigilance-nationalist+$L --axes n
$Q x_tpro=talents=$P+rhetoric-promote+$L --axes n
$Q x_tpat=talents=$P+rhetoric-promote+vigilance-nationalist+vigilance-attention+vigilance-profile+bridge-rhetoric-vigilance+$L --axes n
$Q x_tatt=talents=$P+serenity-calm#0+serenity-attention+$L --axes n
$Q x_tnowf=talents=logic-root+serenity-cap+rhetoric-income+rhetoric-prices+$L --axes n
$Q x_eng60 --axes n --extra "--content-set buildings.arbitrage_engine.cost.credits=60"
$Q x_simple_eng=engines=1 x_simple_nopro=promote=0 --axes n --player simple
$Q x_casual_pro=promote=1 x_casual_eng=engines=1 x_casual_steer=steer=1 --axes n --player casual
$Q x_cells=cells=1 x_gr0=grant=0 x_pads2=pads=2 --axes n
echo ALLDONE
