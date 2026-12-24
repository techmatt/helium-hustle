S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g14 --player skilled,casual --axes n
$Q g14 --player medium,simple --axes n
$Q g14 --player medium,casual,simple --axes hr
echo ALLDONE
