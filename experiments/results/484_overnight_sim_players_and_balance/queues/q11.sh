S=44ec897fa5fc911fe4261ce4c68e84b60fbc5638
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
T=tracks=1
$Q "g10k1=$T" --axes hr
$Q "g11sp0=$T,spread=0" "g11sp70=$T,spread=70" "g11a0=$T,ahead=0" "g11s1=$T,steer=1" "g11t1=$T,trial=1" "g11t2=$T,trial=2" "g11t32=$T,trial=32" "g11sd0=$T,ship_day=0" "g11pg4=$T,pg_run=4" "g11e0=$T,engines=0" "g11p0=$T,promote=0" "g11cells=$T,cells=1" "g11bv600=$T,boredom_value=600" "g11de2=$T,dream_extra=2" "g11band95=$T,ship_band=95" "g11ap0=$T,appease=0" "g11fy0=$T,fringe_years=0" --axes n
echo ALLDONE
