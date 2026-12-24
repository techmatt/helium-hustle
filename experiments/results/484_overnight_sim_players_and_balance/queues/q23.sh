S=$1
Q="python -u out/484_overnight_sim_players_and_balance/q.py $S 6657 24"
P=logic-root+vigilance-footing+serenity-cap+rhetoric-income+rhetoric-prices
L=logistics-steady+logistics-cold+logistics-power#0+logistics-stock#0+logistics-exchange+logistics-x
$Q u0 u1=trial=1 u2=trial=2 u3=trial=3 u1s=trial=1,ship_share=80 --axes n
$Q u_rd800=rush_day=800 u_th1000=theorem_max=1000 u_th0=theorems=0 --axes n
$Q u_tsimple=simple_talents=1 u_tnowf=talents=logic-root+serenity-cap+rhetoric-income+rhetoric-prices+$L --axes n
$Q u_tnat=talents=$P+vigilance-nationalist+vigilance-attention+$L --axes n
echo ALLDONE
