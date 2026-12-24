S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g17a=trial=1 g17b=trial=2 g17c=trial=4 --axes n
$Q g17a=trial=1 g17b=trial=2 --axes n --player medium
$Q g17a=trial=1 g17b=trial=2 --axes h
echo ALLDONE
