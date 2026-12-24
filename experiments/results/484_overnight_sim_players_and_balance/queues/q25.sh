S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q v0 v2=trial=2 v4=trial=4 v8=trial=8 v16=trial=16 v32=trial=32 v_ch0=charter=0,charter_wait=0 v_nopro=promote=0 --axes n
$Q v0 v62=trial=62 --axes n --player medium
$Q v0 v62=trial=62 --axes hr
echo ALLDONE
