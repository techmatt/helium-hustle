# 385 tables

Arm names: `pe` Lunar Power Exchange, `fc` Fuel Cells, `dn` Dreadnought, `hum`/`rat` the
Humanist/Rationalist runs, `ae`/`el`/`re` the lean arms; `_050`, `_075`, `_025` a cost
multiplier, `u` one on the upkeep; `f_` fresh seeds 5967-6014; `_no`, rank 5 without the project.
Knobs per arm: README's table. Columns: viab.py (paired by seed, shared seeds only).

## Tuning seeds 5711-5758, Nationalist, against the generalist

| arm | careers | timelines won | vs base | diff a career (SE) | used a timeline |
|---|---|---|---|---|---|
| base | 48 | 64 of 336 | 1.00 | +0.00 (0.00) | arbitrage_engine 0.01, electrolysis 0.01, mass_driver 0.01, regolith_electrolysis 0.04, ship_cutter 2.29, ship_hornet 0.08, ship_picket 0.64, ship_tender 0.04 |
| base | 48 | 64 of 336 | 1.00 | +0.00 (0.00) | arbitrage_engine 0.01, electrolysis 0.01, mass_driver 0.01, regolith_electrolysis 0.04, ship_cutter 2.29, ship_hornet 0.08, ship_picket 0.64, ship_tender 0.04 |
| pe_a | 48 | 52 of 336 | 0.81 | -0.25 (0.12) | electrolysis 0.00, mass_driver 0.01, regolith_electrolysis 0.05, power_exchange 1.00, ship_cutter 2.26, ship_dreadnought 0.01, ship_hornet 0.11, ship_picket 0.81, ship_tender 0.14 |
| pe_force | 48 | 44 of 336 | 0.69 | -0.42 (0.12) | mass_driver 0.01, regolith_electrolysis 0.04, power_exchange 1.00, ship_cutter 2.34, ship_hornet 0.10, ship_picket 0.78, ship_tender 0.13 |
| fc | 48 | 25 of 336 | 0.39 | -0.81 (0.11) | arbitrage_engine 0.17, electrolysis 4.72, fuel_cell 8.19, mass_driver 0.00, regolith_electrolysis 1.21, ship_cutter 1.72, ship_hornet 0.07, ship_picket 0.65, ship_tender 0.46 |
| fc_n3 | 48 | 31 of 336 | 0.48 | -0.69 (0.13) | arbitrage_engine 0.25, electrolysis 4.58, fuel_cell 8.11, regolith_electrolysis 1.28, ship_cutter 1.75, ship_hornet 0.07, ship_picket 0.56, ship_tender 0.43 |
| fc_n1 | 48 | 40 of 336 | 0.62 | -0.50 (0.10) | arbitrage_engine 0.25, electrolysis 4.91, fuel_cell 8.06, mass_driver 0.03, regolith_electrolysis 1.23, ship_cutter 1.87, ship_hornet 0.08, ship_picket 0.51, ship_tender 0.37 |
| fc_n3_050 | 48 | 23 of 336 | 0.36 | -0.85 (0.13) | arbitrage_engine 0.76, electrolysis 7.38, fuel_cell 12.25, regolith_electrolysis 1.67, ship_cutter 1.61, ship_hornet 0.02, ship_picket 0.49, ship_tender 0.62 |
| fc_n3_u050 | 48 | 56 of 336 | 0.88 | -0.17 (0.12) | arbitrage_engine 0.93, electrolysis 3.67, fuel_cell 8.15, mass_driver 0.00, regolith_electrolysis 0.78, ship_cutter 2.09, ship_hornet 0.12, ship_picket 0.76, ship_tender 0.16 |
| fc_n1_u075 | 48 | 59 of 336 | 0.92 | -0.10 (0.12) | arbitrage_engine 0.49, electrolysis 5.52, fuel_cell 8.11, mass_driver 0.01, regolith_electrolysis 1.04, ship_cutter 2.04, ship_hornet 0.08, ship_picket 0.73, ship_tender 0.41 |
| dn | 48 | 8 of 336 | 0.12 | -1.17 (0.12) | arbitrage_engine 0.01, mass_driver 0.00, regolith_electrolysis 0.21, ship_dreadnought 0.02 |
| dn_pref | 48 | 26 of 336 | 0.41 | -0.79 (0.11) | arbitrage_engine 0.02, electrolysis 0.03, mass_driver 0.00, regolith_electrolysis 0.05, ship_cutter 1.18, ship_dreadnought 0.03, ship_picket 0.11 |
| dn_pref075 | 48 | 65 of 336 | 1.02 | +0.02 (0.12) | arbitrage_engine 0.03, electrolysis 0.03, mass_driver 0.01, regolith_electrolysis 0.04, ship_cutter 1.22, ship_dreadnought 0.19, ship_picket 0.13 |
| dn_pref050 | 48 | 88 of 336 | 1.38 | +0.50 (0.11) | arbitrage_engine 0.00, electrolysis 0.01, mass_driver 0.00, regolith_electrolysis 0.04, ship_cutter 1.25, ship_dreadnought 0.34, ship_picket 0.15 |
| ae | 48 | 64 of 336 | 1.00 | +0.00 (0.08) | arbitrage_engine 0.05, electrolysis 0.01, regolith_electrolysis 0.04, ship_cutter 2.39, ship_dreadnought 0.00, ship_hornet 0.10, ship_picket 0.59, ship_tender 0.05 |
| el | 48 | 63 of 336 | 0.98 | -0.02 (0.06) | arbitrage_engine 0.01, electrolysis 0.03, mass_driver 0.01, regolith_electrolysis 0.05, ship_cutter 2.33, ship_hornet 0.08, ship_picket 0.62, ship_tender 0.06 |
| re | 48 | 63 of 336 | 0.98 | -0.02 (0.04) | arbitrage_engine 0.01, electrolysis 0.01, regolith_electrolysis 0.09, ship_cutter 2.29, ship_hornet 0.08, ship_picket 0.65, ship_tender 0.04 |
| rg | 48 | 49 of 336 | 0.77 | -0.31 (0.14) | mass_driver 0.01, regolith_electrolysis 0.09, ship_cutter 2.34, ship_hornet 0.04, ship_picket 0.27 |
| ark | 48 | 46 of 336 | 0.72 | -0.38 (0.12) | arbitrage_engine 0.00, electrolysis 0.00, mass_driver 0.01, regolith_electrolysis 0.07, ship_cutter 2.35, ship_hornet 0.15, ship_picket 0.35 |
| car | 48 | 40 of 336 | 0.62 | -0.50 (0.12) | mass_driver 0.01, regolith_electrolysis 0.07, ship_cutter 2.08, ship_hornet 0.06, ship_picket 0.26 |

## Fresh seeds 5967-6014, Nationalist

| arm | careers | timelines won | vs base | diff a career (SE) | used a timeline |
|---|---|---|---|---|---|
| f_base | 48 | 62 of 336 | 1.00 | +0.00 (0.00) | mass_driver 0.00, regolith_electrolysis 0.03, ship_cutter 2.31, ship_hornet 0.11, ship_picket 0.62, ship_tender 0.04 |
| f_base | 48 | 62 of 336 | 1.00 | +0.00 (0.00) | mass_driver 0.00, regolith_electrolysis 0.03, ship_cutter 2.31, ship_hornet 0.11, ship_picket 0.62, ship_tender 0.04 |
| f_pe | 48 | 49 of 336 | 0.79 | -0.27 (0.11) | electrolysis 0.00, mass_driver 0.00, regolith_electrolysis 0.02, power_exchange 1.00, ship_cutter 2.29, ship_dreadnought 0.01, ship_hornet 0.14, ship_picket 0.87, ship_tender 0.15 |
| f_dn075 | 48 | 61 of 336 | 0.98 | -0.02 (0.11) | arbitrage_engine 0.04, electrolysis 0.04, mass_driver 0.00, regolith_electrolysis 0.06, ship_cutter 1.21, ship_dreadnought 0.19, ship_picket 0.12 |
| f_fc_n1 | 48 | 30 of 336 | 0.48 | -0.67 (0.12) | arbitrage_engine 0.25, electrolysis 4.78, fuel_cell 8.16, mass_driver 0.01, regolith_electrolysis 1.31, ship_cutter 1.85, ship_hornet 0.07, ship_picket 0.57, ship_tender 0.39 |
| f_fc_u050 | 48 | 54 of 336 | 0.87 | -0.17 (0.12) | arbitrage_engine 1.03, electrolysis 3.85, fuel_cell 8.21, mass_driver 0.00, regolith_electrolysis 0.69, ship_cutter 2.10, ship_hornet 0.11, ship_picket 0.79, ship_tender 0.13 |
| f_fc_u075 | 48 | 49 of 336 | 0.79 | -0.27 (0.10) | arbitrage_engine 0.67, electrolysis 5.83, fuel_cell 8.59, mass_driver 0.01, regolith_electrolysis 1.07, ship_cutter 2.06, ship_hornet 0.08, ship_picket 0.74, ship_tender 0.43 |

## Rank-5 projects with and without (rank-5 runs, seeds 5711-5734)

| arm | careers | timelines won | vs base | diff a career (SE) | used a timeline |
|---|---|---|---|---|---|
| pe_no | 24 | 18 of 168 | 1.00 | +0.00 (0.00) | mass_driver 0.01, regolith_electrolysis 0.04, ship_cutter 2.30, ship_dreadnought 0.01, ship_hornet 0.07, ship_picket 0.84, ship_tender 0.12 |
| pe_no | 24 | 18 of 168 | 1.00 | +0.00 (0.00) | mass_driver 0.01, regolith_electrolysis 0.04, ship_cutter 2.30, ship_dreadnought 0.01, ship_hornet 0.07, ship_picket 0.84, ship_tender 0.12 |
| pe_a | 24 | 26 of 168 | 1.44 | +0.33 (0.21) | mass_driver 0.01, regolith_electrolysis 0.05, power_exchange 1.00, ship_cutter 2.33, ship_dreadnought 0.01, ship_hornet 0.12, ship_picket 0.71, ship_tender 0.13 |
| pe_force | 24 | 21 of 168 | 1.17 | +0.12 (0.16) | mass_driver 0.01, regolith_electrolysis 0.04, power_exchange 1.00, ship_cutter 2.24, ship_hornet 0.10, ship_picket 0.81, ship_tender 0.14 |
| pe050 | 24 | 23 of 168 | 1.28 | +0.21 (0.16) | regolith_electrolysis 0.04, power_exchange 1.00, ship_cutter 2.15, ship_dreadnought 0.01, ship_hornet 0.08, ship_picket 1.05, ship_tender 0.13 |

 arm | timelines won | waves/tl | ET/tl (k) | runs/tl | run days | won vs base | waves vs base | ET vs base | run days vs base 
---|---|---|---|---|---|---|---|---|---
 hum_no | 0 of 168 | 0.70 | 109 | 6.4 | 3503 | - | - | - | - 
 hum_force | 0 of 336 | 0.20 | 92 | 6.7 | 3119 | +0.00 (0.00) | -0.51 (0.08) | -18 (3) | -408 (48) 
 hum_a5 | 0 of 168 | 0.25 | 93 | 6.7 | 3141 | +0.00 (0.00) | -0.45 (0.08) | -16 (3) | -364 (49) 
 hum_base | 0 of 336 | 1.41 | 156 | 6.4 | 3624 | +0.00 (0.00) | +0.71 (0.11) | +47 (3) | +171 (60) 

 arm | timelines won | waves/tl | ET/tl (k) | runs/tl | run days | won vs base | waves vs base | ET vs base | run days vs base 
---|---|---|---|---|---|---|---|---|---
 rat_no | 0 of 168 | 0.10 | 96 | 7.1 | 2611 | - | - | - | - 
 rat_force | 0 of 336 | 0.00 | 89 | 7.1 | 2523 | +0.00 (0.00) | -0.10 (0.03) | -6 (1) | -89 (5) 
 rat_a5 | 0 of 168 | 0.00 | 89 | 7.1 | 2520 | +0.00 (0.00) | -0.10 (0.03) | -7 (1) | -91 (6) 
 rat_force050 | 0 of 168 | 0.31 | 88 | 7.0 | 2695 | +0.00 (0.00) | +0.21 (0.04) | -8 (1) | +84 (6) 
 rat_force025 | 0 of 168 | 0.78 | 93 | 7.0 | 2847 | +0.00 (0.00) | +0.68 (0.07) | -3 (1) | +236 (13) 
 rat_base | 0 of 336 | 1.09 | 130 | 7.0 | 3023 | +0.00 (0.00) | +0.96 (0.07) | +34 (2) | +415 (6) 

## Full columns, Nationalist tuning arms (370's tab.py)

| arm | n | timelines won | felling | first fall | waves/tl | ET/tl (k) | runs/tl | run days | longest | tls of ≤2 runs | Domes | Gardens | won vs base | waves vs base | ET vs base | run days vs base |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 48 | 64 of 336 | 45 | t4 | 1.57 | 126 | 6.0 | 3361 | 5333 | 0 | 17.3 | 0.0 | - | - | - | - |
| pe_a | 48 | 52 of 336 | 40 | t4 | 1.54 | 110 | 6.3 | 3257 | 5475 | 0 | 20.5 | 0.0 | -0.25 (0.12) | -0.02 (0.06) | -16 (2) | -112 (25) |
| pe_force | 48 | 44 of 336 | 37 | t4 | 1.60 | 113 | 6.3 | 3287 | 5198 | 0 | 20.8 | 0.0 | -0.42 (0.12) | +0.03 (0.06) | -12 (2) | -77 (32) |
| fc | 48 | 25 of 336 | 21 | t5 | 1.56 | 124 | 6.7 | 3094 | 5316 | 0 | 13.2 | 0.0 | -0.81 (0.11) | -0.01 (0.07) | -2 (2) | -273 (29) |
| fc_n3 | 48 | 31 of 336 | 29 | t5 | 1.52 | 123 | 6.6 | 3099 | 5262 | 0 | 12.8 | 0.0 | -0.69 (0.13) | -0.05 (0.07) | -2 (2) | -271 (24) |
| fc_n1 | 48 | 40 of 336 | 35 | t5 | 1.62 | 126 | 6.5 | 3171 | 5123 | 0 | 13.0 | 0.0 | -0.50 (0.10) | +0.05 (0.08) | +0 (3) | -195 (31) |
| fc_n3_050 | 48 | 23 of 336 | 19 | t6 | 1.59 | 122 | 7.0 | 2978 | 5231 | 0 | 11.3 | 0.0 | -0.85 (0.13) | +0.02 (0.07) | -4 (2) | -389 (29) |
| fc_n3_u050 | 48 | 56 of 336 | 43 | t5 | 1.62 | 129 | 6.4 | 3191 | 5349 | 0 | 14.0 | 0.0 | -0.17 (0.12) | +0.05 (0.06) | +3 (2) | -173 (31) |
| fc_n1_u075 | 48 | 59 of 336 | 44 | t4 | 1.55 | 125 | 6.2 | 3250 | 5332 | 0 | 14.3 | 0.0 | -0.10 (0.12) | -0.02 (0.06) | -0 (2) | -118 (28) |
| dn | 48 | 8 of 336 | 7 | t6 | 1.15 | 101 | 7.4 | 2806 | 4964 | 0 | 16.8 | 0.0 | -1.17 (0.12) | -0.42 (0.07) | -25 (2) | -561 (25) |
| dn_pref | 48 | 26 of 336 | 25 | t5 | 1.57 | 119 | 7.2 | 2799 | 5065 | 0 | 13.2 | 0.0 | -0.79 (0.11) | +0.01 (0.06) | -6 (2) | -567 (25) |
| dn_pref075 | 48 | 65 of 336 | 46 | t4 | 1.19 | 105 | 6.4 | 2849 | 5093 | 0 | 12.5 | 0.0 | +0.02 (0.12) | -0.38 (0.07) | -21 (2) | -515 (26) |
| dn_pref050 | 48 | 88 of 336 | 48 | t3 | 1.20 | 101 | 6.2 | 2856 | 5031 | 0 | 12.8 | 0.0 | +0.50 (0.11) | -0.37 (0.05) | -25 (2) | -510 (28) |
| ae | 48 | 64 of 336 | 46 | t4 | 1.55 | 125 | 6.0 | 3372 | 5189 | 0 | 17.4 | 0.0 | +0.00 (0.08) | -0.02 (0.06) | -0 (2) | +10 (28) |
| el | 48 | 63 of 336 | 45 | t4 | 1.60 | 127 | 6.0 | 3381 | 5289 | 0 | 17.5 | 0.0 | -0.02 (0.06) | +0.03 (0.03) | +2 (1) | +19 (15) |
| re | 48 | 63 of 336 | 45 | t4 | 1.59 | 127 | 6.1 | 3356 | 5333 | 0 | 17.1 | 0.0 | -0.02 (0.04) | +0.02 (0.01) | +1 (1) | -6 (11) |
