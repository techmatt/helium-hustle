S=44ec897fa5fc911fe4261ce4c68e84b60fbc5638
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q "g10" "g10k1=tracks=1" "g10k1s=tracks=1,save=1" "g10k2s=tracks=2,save=1" "g10k2=tracks=2" "g10k3=tracks=3" "g10k4s=tracks=4,save=1" "g10k5s=tracks=5,save=1" --axes n
$Q "g10k2s=tracks=2,save=1" --axes hr
$Q "g10" --axes hr
echo ALLDONE
