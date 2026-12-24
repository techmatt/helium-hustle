S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
F=experiments/results/484_overnight_sim_players_and_balance/farm
P=logic-root+vigilance-footing+serenity-cap+rhetoric-income+rhetoric-prices
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
$Q x_sw44 --axes n --extra "--battle-config $F/battle_4_4.json"
$Q x_car200 --axes n --extra "--content-set projects.ship_carrier.costs.credits=288000"
$Q x_pg8=pg_run=8 --axes n
$Q x_pg8x8=pg_run=8 --axes n --extra "--content-set buildings.proving_grounds.produces.earth_tech_points=8"
$Q x_at0=appease=0 --axes n
$Q x_prom3 --axes n --extra "--set demand.promote_gap_share=0.03"
$Q x_noeng=engines=0 --axes n
$Q x_tnat=talents=$P+vigilance-nationalist+vigilance-attention+$L --axes n
$Q xfull --axes n --player medium
$Q x_sw33 --axes n --player medium --extra "--battle-config $F/battle_3_3.json"
$Q x_at50=appease=50 --axes n
$Q x_day60 --axes n --extra "--set projects.credits_per_day=60"
$Q x_car150 --axes n --extra "--content-set projects.ship_carrier.costs.credits=216000"
$Q x_tpat=talents=$P+rhetoric-promote+vigilance-nationalist+vigilance-attention+vigilance-profile+bridge-rhetoric-vigilance+$L --axes n
$Q x_sw66 --axes n --extra "--battle-config $F/battle_6_6.json"
$Q x_tatt=talents=$P+serenity-calm#0+serenity-attention+$L --axes n
$Q x_atmax4 --axes n --extra "--set atlas.atlas_price_max=4"
echo ALLDONE
