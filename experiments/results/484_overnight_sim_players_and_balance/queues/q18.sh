S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g17b=trial=2 g17a=trial=1 g17c=trial=4 g17d=trial=5 --axes r
$Q g17b=trial=2 --axes n --player casual,simple
$Q g17d=trial=5 --axes n
echo ALLDONE
