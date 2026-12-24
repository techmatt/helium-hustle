S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q s133=trial=133 s134=trial=134 s135=trial=135 s183=trial=183 --axes n
$Q th1000=theorem_max=1000 th2500=theorem_max=2500 th0=theorems=0 --axes n
$Q rd800=rush_day=800 sd600=ship_day=600 pat80=patience=80 --axes n
echo ALLDONE
