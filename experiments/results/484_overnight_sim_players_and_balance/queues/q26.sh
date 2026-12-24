S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q w0 w64=trial=64 w128=trial=128 w192=trial=192 w_nopro=promote=0 --axes n
$Q w0 w64=trial=64 w192=trial=192 --axes n --player medium
$Q w0 w64=trial=64 --axes h
echo ALLDONE
