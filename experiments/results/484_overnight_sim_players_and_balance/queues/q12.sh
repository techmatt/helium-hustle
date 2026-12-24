S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q "g12y1=trial=128" --axes n
$Q g12 --player medium,casual,simple --axes n
$Q g12 --player medium,casual,simple --axes hr
echo ALLDONE
