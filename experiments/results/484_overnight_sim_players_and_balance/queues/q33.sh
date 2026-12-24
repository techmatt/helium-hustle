S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
X="--set atlas.atlas_grid_min=0.5 --set atlas.atlas_grid_max=0.9 --set atlas.atlas_frack_min=0.8 --set atlas.atlas_frack_max=1 --set atlas.atlas_land_rush_min=3 --set atlas.atlas_land_rush_max=9"
$Q x_atmax1 --axes n --extra "--set atlas.atlas_price_max=1"
$Q x_hard --axes n --extra "$X"
$Q x_hard0=appease=0 --axes n --extra "$X"
echo ALLDONE
