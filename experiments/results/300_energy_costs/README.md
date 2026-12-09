# 300: power as a price (2026-12-08)

Rules revision 110. Energy in the Smelter's (25), Superconductive Data Center's (100) and
Proving Grounds' (100) prices; `energy_per_day` 50 for projects; energy costs on the Lunar
Power Exchange, Lunar Laser Uplink, Broadcast Tower, Swarm Jammer and AEGIS; the Ships
group's prices ×3 (Carrier and Dreadnought ×2; amendment 10179). Matt's numbers throughout;
none moved on sim evidence.

## A set energy rate and upkeep (from source)

`Rules::tick`: buildings that take upkeep resolve at step 7, projects drain at step 8. A
set energy rate takes only what upkeep left today, so it never starves today's buildings;
but it empties the stock that would have carried the next day. On a day production falls
short of upkeep, the buildings then run partially where, without the rate, the carried
stock would have covered them. Excess sending (step 11, the clamp) takes only what is past
the cap. The test `tests::energy::a_set_energy_rate_takes_only_what_upkeep_left_but_empties_the_buffer`
pins both halves (30 Smelters on a short day: same output on day 1, less on day 2).

## The generalist

No change needed. `view::resolve` already sends a price past a cap to the cheapest store
(the Battery for energy), and `fund_project` funds energy like any resource from
`max_rates`.

Paired against main (`scripts/baseline.py 8a82749658`), tuning seeds 11-14,
`timelines --timelines 2` (Act 1 ticks; Proving Grounds peak; ships in timeline 2):

| seed | Act 1 ticks main / 300 | PG peak t1, t2 main / 300 | t2 ships main / 300 | t2 outcome main / 300 |
|---|---|---|---|---|
| 11 | 3265 / 3216 | 1, 3 / 1, 3 | 36 / 13 | fell / fell |
| 12 | 3242 / 3205 | 1, 3 / 1, 3 | 38 / 12 | won / fell |
| 13 | 3468 / 3430 | 1, 3 / 1, 3 | 31 / 14 | won / fell |
| 14 | 3504 / 3482 | 1, 3 / 1, 3 | 35 / 13 | won / fell |

The ships column moved with two changes at once (energy costs and ship prices), not
separated here; of the ship classes only AEGIS takes energy.

## Fresh read, seeds 4215-4218

`timelines --timelines 6` (each timeline about 9-10 runs). Ships built a timeline (a run),
Proving Grounds peak:

| seed | Act 1 ticks (main) | t1 | t2 | t3 | t4 | t5 | t6 | first mothership win |
|---|---|---|---|---|---|---|---|---|
| 4215 | 3494 (3298) | 1 (0.1) | 12 (1.2) | 19 (2.1) | 19 (2.1) | 19 (2.1), won | 20 (2.2) | timeline 5 |
| 4216 | 3267 (3328) | 0 | 13 (1.3) | 20 (2.2), won | 19 (1.9) | 11 (1.6) | 8 (1.3) | timeline 3 |
| 4217 | 3296 (3129) | 0 | 14 (1.4) | 19 (2.1) | 19 (2.1) | 19 (2.1) | 19 (2.1), won | timeline 6 |
| 4218 | 4334 (4377) | 0 | 10 (1.0) | 17 (1.7) | 18 (2.0) | 20 (2.2), won | 19 (2.1) | timeline 5 |

Proving Grounds peak: 1 in timeline 1 and 2-12 from timeline 2 on every seed. Timeline 2
builds 1.0-1.4 ships a run (299: about 3), so no common factor was applied. Later timelines
reach about 2 a run as Earth Tech and the credit record grow. The first win comes in
timeline 3-6 (mean 4.75), against 299's timeline 2.
