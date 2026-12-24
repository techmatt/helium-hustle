N=$1
B=6ebb4c4c321d0f5fe688904896d43d551a7d7105
Q="python -u out/484_overnight_sim_players_and_balance/q.py"
$Q $N 6897 48 f_new_full --axes n --player skilled,medium,casual
$Q $B 6897 48 f_base --axes n --player skilled,medium,casual
$Q $N 6897 48 f_new_full --axes h --player skilled,medium,casual
$Q $N 6897 48 f_new_full --axes r --player skilled,medium,casual
$Q $B 6897 48 f_base --axes hr --player skilled,medium,casual
$Q $N 6897 48 f_new_full --axes n --player simple
echo ALLDONE
