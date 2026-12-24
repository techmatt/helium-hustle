S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
$Q g13 g13g100=grow=100 g13t1024=trial=1024 --axes n
$Q g13 --axes hr
$Q g13t32=trial=32 g13t64=trial=64,cells=1 g13t16=trial=16 g13sd0=ship_day=0,rush_day=0 g13pg4=pg_run=4 g13e0=engines=0 g13p0=promote=0 g13bv600=boredom_value=600 g13de2=dream_extra=2 g13band95=ship_band=95 g13ap0=appease=0 g13fy0=fringe_years=0 --axes n
echo ALLDONE
