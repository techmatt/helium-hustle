# 619: the hands-free set retuned, and program leftovers

Rules 278. The browser check: `check.mjs` (its header says how to run it).

## The hands-free set

Three numbers changed in `configs/sim/handsfree/`: `ENERGY_FLOOR` 30 → 0 and `RICH` 8000 → 4000 (`earn.txt`), and the
Refineries' `up to` 8 → 3 (`economy.txt`).

**The fresh read.** Main 09986b0b (rules 277, the old set) against ba197eb8 (rules 278, the new set), seeds 8783-8830, not
tuned on. Each career's mean, the difference with its SE in brackets.

    farm-seeds --at SHA 8783 48 OUT handsfree --timelines 8 --json
    python scripts/farm_pair.py before=OUT after=OUT --mean 1-8      # -t 1-1 for timeline 1

| Measure | Timelines 1-8 | Timeline 1 alone |
|---|---|---|
| **credits k** | 270 **+89.6** (3.88) | 185 **+90.4** (11.0) |
| **fleet strength** | 81.3 **+12.0** (1.55) | 74.5 **+5.84** (1.28) |
| strength: own ships | 6.03 **+8.41** (0.35) | 0 (it builds none) |
| strength: Earth's yards | 57.1 +0.19 (0.44) | 60.3 +1.23 (0.65) |
| strength: launches and Drydocks | 18.2 **+3.40** (0.82) | 14.2 **+4.61** (0.70) |
| own ships | 0.72 **+1.02** (0.04) | 0 |
| Earth's ships | 10.1 **+0.77** (0.15) | 9.52 **+0.33** (0.09) |
| unfinished ships k | 33.7 **-7.06** (0.79) | 0 |
| wave 1 ratio | 0.54 **+0.15** (0.02) | 0.52 **+0.05** (0.01) |
| net credits k | 203 **+78.9** (2.94) | 150 **+80.1** (9.21) |
| command credits k | 9.24 **+6.10** (0.22) | 11.2 **+3.90** (0.24) |
| launches | 243 **+34.5** (3.57) | 164 **+54.5** (10.2) |
| launch bonus | 1.25 **+0.10** (0.02) | 1.18 **+0.09** (0.02) |
| first launch day | 675 **-373** (12.0) | 1,130 0 |
| runs | 6.27 **-0.16** (0.05) | 6.75 +0.12 (0.08) |
| mix % | 85.0 **-0.63** (0.11) | 88.3 **+2.52** (0.41) |
| alert % | 73.0 **+3.42** (0.45) | 74.4 **+1.23** (0.18) |
| intel rank | 3.27 **-0.95** (0.11) | 2.75 -0.10 (0.14) |
| Earth Tech made | 14,027 **+11,668** (428) | 19,828 **+21,687** (1,431) |
| rows: Industry | 4.02 **+0.10** (0.01) | 4.17 **+0.81** (0.06) |
| rows: Aerospace | 3.30 **-0.17** (0.05) | 4.00 0 |
| science made k | 20.8 **+2.25** (0.20) | 18.5 **+1.86** (0.23) |
| science sent to Earth k | 11.5 **+1.01** (0.22) | 8.39 **+1.68** (0.22) |
| science on research k | 7.96 **+1.23** (0.04) | 7.79 -0.23 (0.17) |
| research done | 52.3 **+5.23** (0.26) | 63.9 -0.42 (0.77) |
| projects completed | 0.95 **+1.05** (0.05) | 1.79 **+0.21** (0.06) |
| Insight kept | 2,645 **+3,043** (27.1) | 3,358 **+3,656** (118) |
| Insight made | 2,675 **+3,014** (28.9) | 3,421 **+3,593** (118) |
| Insight to ATLAS | 29.8 **-29.8** (9.83) | 63.2 -63.2 (29.1) |
| Introspect processors | 0.21 **+0.23** (0.00) | 0.28 **+0.25** (0.01) |
| talent points at the peak | 3.90 **+1.27** (0.07) | 4.15 **+1.62** (0.12) |
| days a building was short | 5,281 **-2,003** (74.3) | 4,630 **-2,063** (278) |
| days a Data Center was short | 18.7 **-9.72** (1.01) | 2.60 **+1.83** (0.51) |

Bold is past 3 SE. No career beat a wave or won a timeline on either side.

**The rules alone moved nothing** (622): main's old set on rules 279 plays the first 12 of these seeds, 8 timelines each, the
same as on 277 in every field of the read. So the difference is the set's three numbers.

**Beside the earlier reads** (their seeds, so a comparison of levels only):

| | Credits k, timelines 1-8 | Strength, timelines 1-8 | Strength, timelines 2 on |
|---|---|---|---|
| before 604 | 334 | | 92.2 |
| after 604 | 321 | | 85.7 |
| 614's *Before* | 320 | 85.3 | |
| main before this item | 270 | 81.3 | 82.3 |
| the new set | 360 | 93.3 | 95.2 |

All of 604's loss is back and more. Not all by undoing what 604 did: 8.4 of the 12.0 points are the set's own ships.

## The arms

Seeds 8831-8854 (tuning), main's build, timelines 1-8. Each row changes one thing from the arm it names.

| Arm | Against | Credits k | Strength | Earth Tech made | Days a building was short |
|---|---|---|---|---|---|
| `ENERGY_FLOOR` 0 | main's set | 268 +54.0 (6.34) | 79.2 +6.33 (2.55) | +3,439 (395) | +927 (108) |
| `RICH` 4000 | floor 0 | 322 -4.17 (2.14) | 85.6 +5.20 (1.03) | -1,162 (441) | +86 (60) |
| `RICH` 2000 | floor 0 | 322 -65.8 (5.00) | 85.6 -3.65 (0.99) | -2,225 (484) | +754 (78) |
| batteries up to 4 | floor 0, `RICH` 4000 | 317 -3.85 (2.78) | 90.8 +1.11 (0.91) | +2,289 (658) | -262 (89) |
| gate at `energy > 20%`, not 60% | the same | 317 -1.71 (2.10) | 90.8 +0.35 (0.77) | -40 (547) | +510 (55) |
| sell compute under 6,000 credits, not 3,000 | the same | 317 -5.61 (3.20) | 90.8 +1.14 (0.89) | -2,088 (609) | +27 (65) |
| Refineries up to 5 | the same | 317 +16.5 (1.66) | 90.8 +2.89 (0.82) | -365 (425) | -948 (58) |
| Refineries up to 4 | up to 5 | 334 +12.3 (2.00) | 93.7 +0.88 (0.45) | +2,629 (308) | -1,460 (62) |
| **Refineries up to 3** | up to 5 | 334 **+27.6** (2.02) | 93.7 -0.31 (0.37) | +10,415 (494) | -2,069 (56) |
| Refineries up to 2 | up to 3 | 361 -5.29 (1.47) | 93.3 +0.51 (0.20) | +2,107 (594) | -622 (62) |
| batteries up to 4 | Refineries up to 5 | 334 -3.15 (2.45) | 93.7 0.00 (0.56) | +1,937 (321) | -105 (124) |

From floor 0 alone: `SPARE` 16 gave credits +1.6
(2.7) and strength +0.27 (1.06); Introspect only above 50 energy, -35.6 and -0.81 (0.75); no Arbitrage Engines, -41.5 and
-5.34 (0.87); the gate at 20%, -5.5 (2.2) and +2.10 (0.88).

**What the pay order asks.** A shortage pays Smelters and Refineries before Research Labs, Arbitrage Engines and Proving
Grounds (`content/upkeep_order.json`). Fewer Refineries alone raised credits, launches and Earth Tech and cut the days a
building was short. That fits the last rows going unpaid, though no arm changed the order itself.
The set switches no building off and buys no energy, and still doesn't: that would be new strategy.

`RICH` brings the set's own ships: at 4000, their strength rose from 7.1 to 12.2 in its arm, and at 5 Refineries to 14.2.
