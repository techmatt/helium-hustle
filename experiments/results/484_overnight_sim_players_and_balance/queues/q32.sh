S=$1
O=out/484_overnight_sim_players_and_balance
F=experiments/results/484_overnight_sim_players_and_balance/farm
Q="python -u $O/q.py $S 6657 24"
$Q x_price14sw44 --axes n --player skilled --extra "--set projects.ship_price_mult=1.4 --battle-config $F/battle_4_4.json"
$Q x_sw33 --axes n --player casual,simple --extra "--battle-config $F/battle_3_3.json"
$Q x_price14 --axes n --player casual --extra "--set projects.ship_price_mult=1.4"
Q="python -u $O/q.py $S 6681 24"
$Q x_cells30=cells=1 --axes n --extra "--content-set buildings.fuel_cell.produces.energy=30"
$Q x_car150 --axes n --extra "--content-set projects.ship_carrier.costs.credits=216000"
$Q x_price14 --axes n --player skilled,medium --extra "--set projects.ship_price_mult=1.4"
$Q x_sw44 --axes n --player skilled,medium --extra "--battle-config $F/battle_4_4.json"
$Q x_sw66 --axes n --player skilled --extra "--battle-config $F/battle_6_6.json"
echo ALLDONE
