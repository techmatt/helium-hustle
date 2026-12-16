#!/bin/sh
# 385: every table of the write-up from the farmed arms in out/385_mechanic_viability_pass/
# (kept at the conductor's kept folder). Usage: sh tables.sh > tables.md
O=${O:-out/385_mechanic_viability_pass}
R=experiments/results/385_mechanic_viability_pass
T=experiments/results/378_stronger_parameterized_generalist/tab.py
have() { for a in "$@"; do [ -s "$O/$a.jsonl" ] && printf '%s ' "$O/$a.jsonl"; done; }
cut5() { cut -d'|' -f2,4,7,8,9,10,15,16,17,18; }
echo "# 385 tables"
echo
echo "Arm names: \`pe\` Lunar Power Exchange, \`fc\` Fuel Cells, \`dn\` Dreadnought, \`hum\`/\`rat\` the"
echo "Humanist/Rationalist runs, \`ae\`/\`el\`/\`re\` the lean arms; \`_050\`, \`_075\`, \`_025\` a cost"
echo "multiplier, \`u\` one on the upkeep; \`f_\` fresh seeds 5967-6014; \`_no\`, rank 5 without the project."
echo "Knobs per arm: README's table. Columns: viab.py (paired by seed, shared seeds only)."
echo
echo "## Tuning seeds 5711-5758, Nationalist, against the generalist"
echo
python $R/viab.py $O/base.jsonl $(have base pe_a pe_force fc fc_n3 fc_n1 fc_n3_050 fc_n3_u050 fc_n1_u075 dn dn_pref dn_pref075 dn_pref050 ae el re rg ark car) | grep -v 'seeds differ'
echo
echo "## Fresh seeds 5967-6014, Nationalist"
echo
python $R/viab.py $O/f_base.jsonl $(have f_base f_pe f_dn075 f_fc_n1 f_fc_u050 f_fc_u075)
echo
echo "## Rank-5 projects with and without (rank-5 runs, seeds 5711-5734)"
echo
python $R/viab.py $O/pe_no.jsonl $(have pe_no pe_a pe_force pe050) | grep -v 'seeds differ'
echo
python $T careers $O/hum_no.jsonl $(have hum_force hum_a5 hum_base) | cut5
echo
python $T careers $O/rat_no.jsonl $(have rat_force rat_a5 rat_force050 rat_force025 rat_base) | cut5
echo
echo "## Full columns, Nationalist tuning arms (370's tab.py)"
echo
python $T careers $O/base.jsonl $(have pe_a pe_force fc fc_n3 fc_n1 fc_n3_050 fc_n3_u050 fc_n1_u075 dn dn_pref dn_pref075 dn_pref050 ae el re)
