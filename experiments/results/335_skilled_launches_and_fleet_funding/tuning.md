# 335's skilled tuning reads

Seeds 4907-4930 (spent), `timelines --timelines 8 --json`, scale 3.0, 24 careers. `table.py`'s
columns: careers felling the mothership in 8 timelines, the median and mean first fall (never
= 9), and medians over timelines 3-8 of every career: Earth Tech made, credits earned, Total
Mobilization's day as % of the timeline (120 when never), fleet strength at wave 1, the
timeline's launches (weighted by fill) and the player's own ships a timeline (mean).

`main_tune` is 332's kept read of main's skilled on these seeds (332's defaults). Each other
row is a commit's defaults with the knobs named:

| Row | Commit | Knobs on the commit's defaults |
|---|---|---|
| t1_a | 4050a89 | `earn_to=3000` (with `charter_wait`) |
| t2_f | ed4e95a | `charter_wait` alone (`shipper=0,ship_finish=0`) |
| t2_a | ed4e95a | `shipper` (pad first, no wait for the Smelter), `ship_finish`, `charter_wait` |
| t2_b | ed4e95a | `shipper` alone |
| t2_c | ed4e95a | t2_a with `idle_ships=0` |
| t3_a | 65d0abc | `shipper` (waits for the pad's materials' makers), `ship_finish`, `energy_hold`, `charter_wait` |
| t3_b | 65d0abc | t3_a less `energy_hold` |
| t3_c | 65d0abc | t3_a less `shipper` |
| t3_d | 65d0abc | t3_a with `idle_ships=0` |
| t3_e | 65d0abc | t3_a less `ship_finish` |
| t4_a | 5e352a9 | t3_a with an energy floor (hold under 10 energy with any target) and Fund paused while saving for the export line (backed out) |
| t4_b | 5e352a9 | t4_a without the floor (Fund pause alone; backed out) |
| t5_a, t5_b | ddfa115 | t3_a with `earn_to=3000`, `earn_to=1000` |
| t5_c | ddfa115 | t3_a with `pg_run=8` |
| t6_final | d1486d2 | the shipped defaults (t5_c and the diff review's fixes) |
| t7_a, t7_b, t7_c | d1486d2 | the shipped defaults with `pg_run=10`, `funnel_day=400`, `vigil=1` |

| Read | Fell | Median | Mean | ET made | Credits | TM % | Strength | Launches | Own ships |
|---|---|---|---|---|---|---|---|---|---|
| main_tune | 5/24 | 9.0 | 8.17 | 126,357 | 321,256 | 59 | 563 | 98 | 0.2 |
| t1_a | 0/24 | 9.0 | 9.00 | 119,851 | 426,958 | 65 | 550 | 95 | 0.8 |
| t2_f | 0/24 | 9.0 | 9.00 | 128,309 | 319,387 | 59 | 563 | 97 | 0.1 |
| t2_a | 0/24 | 9.0 | 9.00 | 94,413 | 672,237 | 79 | 530 | 150 | 3.6 |
| t2_b | 0/24 | 9.0 | 9.00 | 92,373 | 672,864 | 79 | 508 | 154 | 2.7 |
| t2_c | 0/24 | 9.0 | 9.00 | 98,741 | 642,310 | 73 | 536 | 143 | 2.9 |
| t3_a | 9/24 | 9.0 | 7.92 | 125,797 | 324,790 | 58 | 594 | 90 | 1.4 |
| t3_b | 8/24 | 9.0 | 7.62 | 127,190 | 342,680 | 58 | 591 | 95 | 1.4 |
| t3_c | 6/24 | 9.0 | 8.38 | 128,699 | 309,059 | 57 | 598 | 89 | 1.1 |
| t3_d | 7/24 | 9.0 | 8.17 | 124,503 | 333,692 | 58 | 593 | 92 | 1.4 |
| t3_e | 6/24 | 9.0 | 8.25 | 124,231 | 342,034 | 60 | 567 | 94 | 0.5 |
| t4_a | 1/24 | 9.0 | 8.83 | 106,465 | 330,702 | 70 | 531 | 83 | 1.5 |
| t4_b | 0/24 | 9.0 | 9.00 | 115,784 | 379,285 | 62 | 564 | 84 | 1.7 |
| t5_a | 2/24 | 9.0 | 8.58 | 113,112 | 408,876 | 68 | 547 | 86 | 1.9 |
| t5_b | 0/24 | 9.0 | 9.00 | 111,312 | 413,122 | 68 | 557 | 88 | 1.9 |
| t5_c | 13/24 | 8.0 | 7.71 | 126,645 | 326,295 | 57 | 601 | 88 | 1.3 |
| t6_final | 6/24 | 9.0 | 8.33 | 136,714 | 339,130 | 56 | 604 | 99 | 1.4 |
| t7_a | 9/24 | 9.0 | 7.96 | 135,876 | 338,669 | 57 | 600 | 98 | 1.3 |
| t7_b | 10/24 | 9.0 | 7.75 | 142,155 | 313,235 | 53 | 605 | 97 | 1.2 |
| t7_c | 9/24 | 9.0 | 7.88 | 131,778 | 338,816 | 58 | 603 | 100 | 1.5 |

Round 6, paired against t6_final (`paired.py`, first fall then wave-1 strength): `pg_run=10`
-0.38 (SE 0.44), -5.3 (SE 12.3); `funnel_day=400` -0.58 (SE 0.48), -27.0 (SE 24.9); `vigil=1`
-0.46 (SE 0.43), -18.1 (SE 14.6). More falls, no more strength: none adopted.

Round 7 (fd93b00, reverted): `shipper=2`, the export line first without the wait for the pad's
materials' makers but with `energy_hold` (t2_a had no hold). 0/24 falls, Earth Tech 91,995,
credits 532,473, TM 80%, strength 518, launches 133, own ships 3.4; paired against t6_final
+0.67 (SE 0.29), -83.4 (SE 9.7). The hold doesn't rescue the pad-first economy: launches and
credits rise, Earth Tech and strength fall, so energy was not the only cost.

The falls move on noise at this strength: t2_f's strength is main's to the unit, with 0 falls
against 5, and t6_final's is t5_c's with 6 against 13. Judge by strength (CLAUDE.md's handsfree
lesson: the fleet, not the ratio).
