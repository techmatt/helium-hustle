S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g15 --axes n
$Q g15 --player medium,casual,simple --axes n
$Q g15 --axes hr
echo ALLDONE
