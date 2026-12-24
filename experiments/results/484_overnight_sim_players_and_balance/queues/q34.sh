S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
$Q x_at50p=appease=50 --axes n --player skilled
$Q x_nospec --axes n --player skilled,casual --extra "--set speculators.wave_min=1000000"
$Q xfull --axes n --player casual
$Q x_onegood=steer=0 --axes n --player skilled
$Q x_tnowf=talents=logic-root+serenity-cap+rhetoric-income+rhetoric-prices+$L --axes n
echo ALLDONE
