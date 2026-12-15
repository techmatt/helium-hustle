# 371: boredom back-off and boredom resistance (rules 139)

Matt's Dec 15 rulings, applied: Dream's relief 4 → 1 (cost unchanged), Meditation Gardens
+1 → +0.5 a Dream (amendment #14102, not the prompt's +1.25), the Abstract Theorems' growth
cut ×0.7 → ×0.85 a tier, and boredom resistance in place of resilience: the career's longest
run (kept through falls; a run the fall cuts short counts too) cuts boredom growth, base and
commands', linearly from 0% at an idle run (1,670 days on the baseline, closed form) to 20%
at the whole timeline (36,500 days). `swarm_scale` unchanged.

## Fresh read (seeds 5855-5902, 48 Nationalist careers, paired)

`timelines --timelines 8 --json --player strong --ideology nationalist`, timelines 2-8; main
(352f5a4c, rules 138) farmed with `farm-seeds --at`. Table: `tab.py` from 370
(`experiments/results/370_break_boredom_tools_overnight/tab.py careers main_strong.jsonl
new_strong.jsonl --base main_strong`).

| arm | n | timelines won | felling | first fall | waves/tl | ET/tl (k) | runs/tl | run days | longest | won vs main | waves vs main | ET vs main | run days vs main |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| main (rules 138) | 48 | 52 of 336 | 39 | t4 | 1.65 | 144 | 6.1 | 3601 | 7003 | - | - | - | - |
| **rules 139** | 48 | **13 of 336** | 11 | **t6** | 1.88 | 120 | 7.5 | 2752 | 3824 | -0.81 (0.13) | +0.24 (0.06) | -24 (2) | -861 (34) |

"first fall" is the median over the careers that fell the mothership. Over all 48 careers,
37 never fell it in 8 timelines on rules 139 (9 on main), so the all-career median first fall
is past timeline 8.

**Against 370's numbers** (the same player on rules 138, its fresh seeds 5759-5806): shipped
56 of 336, first fall t4; 370's measured back-off "relief 2 and Theorems ×0.85" 26 of 336,
t6. Rules 139 (relief 1, gardens +0.5, Theorems ×0.85, resistance) lands at 13: below 370's
back-off arm, between it and 370's no-tool arm (5 of 336 on the tuning seeds).

## Boredom resistance in play

`resist.py` (the cut from each career's longest run, as rules 139 computes it):

| careers | longest run at the end (median, max days) | cut at the end (median, max) | mean cut at the start of t2 / t4 / t6 / t8 |
|---|---|---|---|
| main (rules 138; the cut is hypothetical there) | 6554, 7024 | 2.8%, 3.1% | 1.4% / 2.5% / 2.8% / 2.8% |
| rules 139 | 3495, 5814 | 1.0%, 2.4% | 1.2% / 1.2% / 1.2% / 1.2% |

The strong player's runs (~7.5 years) sit far below the 100-year end of the scale, so the
cut stays around 1%. Rules 138's resilience (0.995 per 400 days of the timeline's best run)
gave that player's best runs of 3,600-7,000 days a 4-8% cut.

## The player re-tune check

See [retune.md](retune.md).
