# 327: the arrival waves' strength, Earth's share of the fleet, Nationalist Alert

Revision 122. Matt (Dec 10): the waves were too easy for strong play. Amendments #11574 and
#11590 widened the item: Earth's yards build most of the fleet, filling Alert is critical,
playing for Nationalist rank must pay, and then the scale is set against the best play.

What ships, against main (revision 121):

| Param | Main | 327 |
|---|---|---|
| `waves.swarm_scale` (new, `configs/battle.json`) | none (1) | 1.9 |
| `projects.ship_price_mult` (new) | none (1) | 2 |
| `scouts.production_base` / `production_growth` | 300 / 12 | 600 / 24 |
| `scouts.concern_per_rank` (Nationalist) | 0.05 | 0.49 |
| skilled's `ACT2_RANK` (sim strategy) | 5 | 3 |
| Iron Wall / Overwhelming Force / Lean Fleet / Full Roster | no ship lost / 2.5 / 135,000 / every class Earth builds (≥ 3) | 95% kept / 2.45 / 220,000 / any 3 classes |

## The knob

`waves.strength_scale` is display only (the battle never reads it), so the prompt's knob
could not move a fight. `waves.swarm_scale` is new: the swarm's own side strength, the way
`warships.combat_strength` is Earth's. The arrival's `BattleStart::swarm_strength` is
`swarm_scale × intel_rank_mult^rank` (`scouts::arrival_strength`), so every wave's hull and
fire scale together. The shown wave strength (`scouts::wave_strength`) and the battle
summary's strength factor carry it, so the odds still read the ratio. Calendar scouts keep
fighting at intel's strength alone. Wave 1 now shows about 190 at rank 0 (100 × 1.9).

## Tuning reads (spent seeds 4819-4842, 24 careers × 8 timelines)

`mean` counts never as 9. Paired differences carry their SE. Scripts: `firsts.py`,
`share.py` (Earth's share of the fleet's strength as it met wave 1, and the player's ships
built, timelines 2-5), `arms.py`, `roster.py`. Configs: `farm/configs/`.

**First bracket** (prices and Alert as main, skilled rank 0 unless named):

| Scale | Arm | Fell | Median | Mean | vs 1.6 rank 0 |
|---|---|---|---|---|---|
| main | rank 5 (`p10_def`, 326's kept read) | 24 | 3.5 | 3.67 | |
| 1.5 | rank 0 | 22 | 3.5 | 4.50 | −1.21 (0.36) |
| 1.55 | rank 0 | 22 | 4.0 | 4.83 | −0.88 (0.37) |
| 1.6 | rank 0 | 20 | 5.5 | 5.71 | 0 |
| 1.6 | rank 3 / rank 5 | 1 / 0 | 9 / 9 | 8.79 / 9.00 | +3.08 (0.54) / +3.29 (0.43) |
| 1.6 | rank 5, Nationalist 0.3 / 1.0 | 2 / 1 | 9 / 9 | 8.71 / 8.92 | +3.00 (0.47) / +3.21 (0.42) |

Raising Alert alone could not make rank play pay. At 20 times the rate, Earth's yards made
up the fleet's size (23 ships against rank 0's 22.8), but rank play halved a timeline's
credits (355k against 766k). The player then built 3.5 ships a timeline against 9.1, and
the full bar could not replace them (`arms.py`).

**Step 1: who builds the fleet** (rank 0, scale 1.6, 12 careers × 5 timelines, timelines 2-5):

| Price × / production × | Built a timeline | Earth's share | Fleet strength |
|---|---|---|---|
| main (1 / 1), 24 × 8 | 11.0 | 0.40 | 3263 |
| 2 / 1.5 | 5.6 | 0.67 | 3138 |
| 3 / 1.5 | 3.4 | 0.81 | 2604 |
| 3 / 2 | 3.4 | 0.84 | 3232 |
| 4 / 2 | 2.1 | 0.91 | 3137 |

**Steps 2-3: Nationalist Alert** (price 3, production ×2, scale 1.6). The rate 0.49 is closed
form: rank 5 beside the Telescope fills the bar in about 10 years,
`(concern_max / (10 × 365) − telescope_concern_per_day) / 5`.

| Arm | Fell | Median | Mean | vs rank 0 |
|---|---|---|---|---|
| rank 0 | 16 | 8 | 6.83 | 0 |
| rank 5, 0.05 | 14 | 8 | 7.12 | +0.29 (0.61) |
| rank 5, 0.49 | 23 | 3 | 3.38 | −3.46 (0.47) |
| rank 3, 0.49 | 24 | 2 | 2.58 | −4.25 (0.49) |

Rank play built 0.7-1.2 ships a timeline at price 3, under step 1's 2-4. At price 2 (scale
2.0), rank 3 built 2.1 with Earth at 93% and fell no later: −0.25 (0.64) against price 3.

**Step 4: the scale** (price 2, production ×2, Nationalist 0.49):

| Scale | Arm | Fell | Median | Mean | Built | Earth's share |
|---|---|---|---|---|---|---|
| 1.8 | rank 3 | 23 | 3.5 | 3.79 | 2.1 | 0.92 |
| 1.8 | rank 5 | 22 | 4.5 | 4.58 | 1.6 | 0.94 |
| 1.8 | rank 0 | 18 | 3.0 | 5.21 | 5.3 | 0.71 |
| **1.9** | **rank 3** | **20** | **5.0** | **5.38** | **2.1** | **0.93** |
| 1.9 | rank 5 | 22 | 4.0 | 4.71 | 1.6 | 0.94 |
| 1.9 | rank 0 | 11 | 9 | 7.00 | 5.6 | 0.73 |
| 2.0 | rank 3 | 17 | 6.5 | 6.17 | 2.1 | 0.93 |

At 1.9, rank 5 against rank 0 is −2.29 (0.50): step 3's bar holds. Rank 3 against rank 5
is +0.67 (0.69), and it was −0.79 (0.55) at 1.8: a tie. Rank 3 ships because it alone keeps
skilled in step 1's band of 2-4 ships a timeline.

**Step 5: the battle entries** (the 1.9 rank 3 read; 321's targets). Iron Wall, wave 2
kept ≥ 95%: 6 careers by timeline 6 (p75), 2 by timeline 3 (p92); kept whole, 3 and 1.
Overwhelming Force at 2.45: 5 by timeline 6 (p79), none by timeline 3. Lean Fleet at
220,000: 3 of the 20 wave-3 winners' cheapest fleets (196,550-264,550; p15). Full Roster:
skilled builds at most 2-3 classes a timeline while the yards build 4-6, so "every class"
was earned by 0 of 24. Any 3 classes: 13 of 24 (design question 3's default).

## Fresh read (seeds 4867-4890, 24 careers × 8 timelines, revision 122 against main at 25df4a736f)

`fresh_table.py` (timelines reads) and `handsfree_firsts.py` (the hands-free text; a fall is
a `w3 won`). Never counts as 9. The differences are paired on the same seeds, with SE.

| Player | Fell | Median | Median (fallers) | Mean | vs main, same player | Built (t2-5) | Earth's share |
|---|---|---|---|---|---|---|---|
| **skilled, rank 3 (shipped)** | **20** | **5.0** | 5.0 | 5.58 | **+1.38 (0.51)** | 2.1 | 0.93 |
| skilled, rank 5 | 12 | 8.0 | 5.0 | 6.92 | +2.71 (0.64) | 1.7 | 0.94 |
| skilled, rank 0 | 9 | 9 | 7 | 7.92 | +3.71 (0.46) | 5.6 | 0.74 |
| main skilled (rank 5) | 24 | 4.0 | 4.0 | 4.21 | | 4.5 | 0.62 |
| medium (follows `ACT2_RANK`) | 20 | 5.5 | 5.0 | 5.46 | −0.58 (0.73), main 17 / 6.0 | 2.0 | 0.93 |
| hands-free | 0 | 9 | | 9.00 | +2.71 (0.40), main 18 / 6.0 | | |
| casual, expert, hands-off | 0 | 9 | | 9.00 | none fall on main either (326's read) | 0 | |

The done-when bar holds: the shipped play's median first fall is timeline 5.0, and no career
won timeline 1's wave 1. Rank 3 beats rank 5 by −1.33 (0.72) and rank 0 by −2.33 (0.58).
Rank 5 against rank 0 is −1.00 (0.65): the same direction as the tuning read (−2.29 (0.50)),
within 1.5 SE of a tie. Rank 5 swung most between the two seed sets (22 falls against 12).

Hands-free no longer falls the mothership in 8 timelines. It plays rank 0 and builds a fleet
about as strong as on main (str 200-320), but the ×1.9 swarm leaves wave 2 a coin flip (21
won, 104 lost) and wave 3 out of reach (its 21 fights at 0.09-0.62 of even, median 0.32). Its decision is Matt's (report).
