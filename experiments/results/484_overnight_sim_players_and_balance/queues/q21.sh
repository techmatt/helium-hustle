S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q e3=early=3 e25=early=25 --axes n
$Q e3=early=3 e25=early=25 --axes n --player medium,simple
$Q e3=early=3 --axes hr
echo ALLDONE
