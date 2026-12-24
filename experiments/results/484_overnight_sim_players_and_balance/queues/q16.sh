S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g16 g16gr0=grant=0 --axes n
$Q g16 --axes hr
echo ALLDONE
