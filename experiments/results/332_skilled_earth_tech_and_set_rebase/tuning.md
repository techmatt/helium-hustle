# 332's skilled tuning reads

Seeds 4907-4930 (spent), `timelines --timelines 8 --json`, scale 3.0, 24 careers
(`tune_skilled_s30`: 331's kept read of shipped skilled, 48 careers on 4907-4954). `table.py`'s
columns: careers felling the mothership, the mean first fall (never = 9), medians over
timelines 3-8 (Earth Tech made, credits, Total Mobilization's day as % of the timeline,
strength and ship tech at wave 1) and the mean wave-3 ratio where fought. `sk_*` rows are the
knobs named on main's defaults; `sk6_*` and `sk7_charter` are on 332's shipped defaults
(`pg_run=6`, `funnel_day=600`, `fallback`, `idle_ships`), so their base is the
`..._idle_ships_1` row (`sk7_charter`: the funnel waiting for the Charter, backed out).

| Read | Fell | Mean | ET made | Credits | TM % | Strength | Tech | w3 ratio |
|---|---|---|---|---|---|---|---|---|
| tune_skilled_s30 | 0/48 | 9.00 | 83,753 | 552,073 | 86 | 463 | 1.08 | 0.40 |
| sk_fallback_1 | 0/24 | 9.00 | 81,597 | 545,578 | 87 | 467 | 1.10 | 0.42 |
| sk_pg_run_6 | 0/24 | 9.00 | 89,435 | 400,881 | 82 | 457 | 1.08 | 0.38 |
| sk_pg_run_10 | 0/24 | 9.00 | 98,519 | 401,984 | 76 | 479 | 1.08 | 0.45 |
| sk_pg_run_6_fallback_1 | 0/24 | 9.00 | 93,359 | 402,761 | 81 | 480 | 1.10 | 0.43 |
| sk_pg_run_6_funnel_day_800 | 0/24 | 9.00 | 116,142 | 346,583 | 67 | 513 | 1.08 | 0.47 |
| sk_funnel_day_800_fallback_1 | 0/24 | 9.00 | 95,014 | 418,783 | 76 | 503 | 1.10 | 0.44 |
| sk_pg_run_6_funnel_day_800_fallback_1 | 0/24 | 9.00 | 113,550 | 343,466 | 68 | 547 | 1.14 | 0.53 |
| sk_pg_run_4_funnel_day_800_fallback_1 | 1/24 | 8.88 | 118,291 | 375,974 | 63 | 557 | 1.16 | 0.55 |
| sk_pg_run_8_funnel_day_800_fallback_1 | 2/24 | 8.67 | 117,147 | 333,500 | 67 | 548 | 1.14 | 0.53 |
| sk_funnel_day_600_fallback_1 | 0/24 | 9.00 | 107,024 | 360,061 | 69 | 520 | 1.12 | 0.49 |
| sk_pg_run_6_funnel_day_600_fallback_1 | 2/24 | 8.75 | 126,851 | 324,201 | 59 | 560 | 1.16 | 0.58 |
| sk_pg_run_6_funnel_day_400_fallback_1 | 1/24 | 8.79 | 133,220 | 296,641 | 58 | 566 | 1.16 | 0.54 |
| sk_pg_run_6_funnel_day_400_fallback_1_idle_ships_1 | 2/24 | 8.83 | 133,888 | 296,501 | 58 | 563 | 1.16 | 0.54 |
| sk_pg_run_6_funnel_day_600_fallback_1_idle_ships_1 | 5/24 | 8.17 | 126,357 | 321,256 | 59 | 563 | 1.16 | 0.56 |
| sk_pg_run_4_funnel_day_600_fallback_1_idle_ships_1 | 1/24 | 8.96 | 122,509 | 337,693 | 61 | 548 | 1.16 | 0.52 |
| sk_pg_run_6_funnel_day_600_fallback_1_idle_ships_1_telescope_0 | 2/24 | 8.67 | 121,227 | 314,914 | 61 | 562 | 1.16 | 0.58 |
| sk_pg_run_6_funnel_day_600_fallback_1_idle_ships_1_ship_share_30 | 3/24 | 8.79 | 131,008 | 334,860 | 58 | 571 | 1.16 | 0.57 |
| sk_pg_run_6_funnel_day_800_fallback_1_vigil_2 | 0/24 | 9.00 | 115,172 | 315,232 | 68 | 544 | 1.14 | 0.51 |
| sk_vigil_2 | 0/24 | 9.00 | 82,053 | 542,676 | 88 | 452 | 1.08 | 0.40 |
| sk6_act2_rank_5 | 0/24 | 9.00 | 104,671 | 279,003 | 74 | 490 | 1.12 | 0.45 |
| sk6_vigil_1 | 2/24 | 8.71 | 123,986 | 301,329 | 60 | 554 | 1.16 | 0.54 |
| sk6_industry_1 | 3/24 | 8.75 | 127,655 | 323,046 | 59 | 566 | 1.16 | 0.58 |
| tune_sk7_charter | 0/24 | 9.00 | 128,309 | 319,387 | 59 | 563 | 1.16 | 0.54 |
