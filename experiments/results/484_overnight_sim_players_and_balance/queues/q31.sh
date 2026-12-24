S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q xfull --axes hr --player skilled
$Q x_at0=appease=0 --axes r --player skilled
$Q x_cells30=cells=1 --axes h --extra "--content-set buildings.fuel_cell.produces.energy=30"
echo ALLDONE
