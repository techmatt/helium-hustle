# 339: the player's ship price, damage that carries, battle achievements

Goal (Matt, Dec 12): skilled builds ships of its own again at 337's ×3 scale (Matt's option b:
the player's price lowered, the yards' output kept); every arrival wave costs something that
carries forward (amendment #12531); Iron Wall and Full Roster about as hard as before 337.
Rules revision 128.

## What shipped

| | main (127) | 339 (128) |
|---|---|---|
| `projects.ship_price_mult` | 2 | **0.7** (Matt #12549; the yards' 600 + 24/yr kept) |
| between-wave repair | half a hull (`repair_days` 730 × 0.5) | **10%** (`repair_days` 3650 × `wave_gap_repairs` 0.1; the gap still a year) |
| `waves.swarm_scale` | 3.0 | **3.3** |
| Iron Wall | wave 2 won keeping 92% | wave 2 won **losing no ship** |
| Full Roster | 3 classes | 3 classes (kept) |

No lethality change and no Tender change: see *Damage that carries*.

## The player's price (tuning seeds 5003-5026, 24 careers × 8 timelines)

Own ships finished a timeline (the player's ships in the fleet as it meets wave 1, every
timeline): old repair, swarm 3.0 unless marked. Full output: [tuning.txt](tuning.txt).

| mult | skilled mean (median) | hands-free mean | hands-free first fall median (mean), in t2 |
|---|---|---|---|
| 2 (main) | 0.00 (0) | 0.75 | t4 (4.58), 0 |
| 1.3 | 0.36 (0) | 0.98 | t3 (3.71), 0 |
| 1.15 | 0.62 (1) | 1.21 | t3 (3.71), 0 |
| 1.0 | 0.72 (1) | 1.39 | t3 (3.54), 1 |
| 0.7 (repair 15%) | 1.08 (1) | 2.01 | t3 (3.25), 1 |
| 0.5 (repair 15%) | 1.73 (2) | 3.06 | t3 (2.96), 4 |

Skilled's knobs at 1.0 change nothing: `ship_share` 75 / 100 give 0.88 / 0.88, `fund_share=25`
0.62, `act2_rank=0` 0.68, `fleet=0` 0.72 (and the higher shares cost it falls). A traced career
(seed 5004, a debug print reverted) shows why: the Ships group opens in run 1-2 of each
timeline, but credits on hand sit near 0, so the project drain gets what the main program's
buys leave (about 40% of credits): a 72,000-credit Cutter takes about 5 runs. Matt (#12549):
weak play, not a price problem; the ruling restated in strength terms (2-4 pre-337 ships is
about 0.7-1.3 ships at ×3), so 0.7's 1.08 meets it. Not chased here.

## Damage that carries (amendment #12531)

The gap's repair was half a hull, so a fleet that beat wave 1 met wave 2 nearly whole. Cut to a
small share with the gap kept a year (`repair_days` raised with it). At 15%, a wave 1 won at ×2
(the usual win) loses about 13% of its strength as spread hull damage, which the gap mended
almost whole; 10% shipped. Measure (`waves.py`): Earth's strength as wave 2 began over its
strength as wave 1 began, the handsfree line's new `str` (hull-aware, `battle_summary`), in
every timeline that won wave 1. The gap's new ships (a year of yards and the player's) count
in wave 2's side, so the ratio is what the player meets, not the survivors alone.

| arm (mult 0.7, repair 10%) | E2/E1 median (p25-p75) | timelines E2 < E1 | under 0.95 |
|---|---|---|---|
| swarm 3.0 | 0.96 (0.93-0.99) | 89% | 35% |
| **swarm 3.2** | 0.95 (0.92-0.98) | 86% | 49% |
| swarm 3.4 | 0.94 (0.90-0.98) | 84% | 58% |

Lethality: ships are already usually lost in a wave unless the win is overwhelming. Wave-1
wins at ratio 1.6-2 lost a ship in 15 of 18, at ×2 and over in 35 of 46 (b6 arm, 0.5 / 10% /
3.4); every wave-2 win under ×1.6 lost one. So no lethality change: the main lever, repair,
carries it. The Tender: 238's read at 10% repair has the lone Tender fleet the best or second
single type (616k, beside the Ranger's 617k at swarm 3.0; 650k to 626k at 3.2), so its
in-fight repair still matters; not raised.

## swarm_scale (mult 0.7, repair 10%, tuning seeds)

| swarm_scale | first fall median (mean) | in t2 | never | ships at the fall | yards (count) | 238's margin |
|---|---|---|---|---|---|---|
| 3.0 | t3 (3.38) | 1 | 0 | 18 | 82% | +13.3% (repair 10%, mult n/a) |
| 3.2 | t4 (4.25) | 0 | 1 | 18 | 82% | +12.1% |
| **3.3** (fresh reads 1-2's 48 seeds) | **t4 (4.06)** | **0** | 0 | **23** | **87%** | **+14.6%** |
| 3.4 | t5 (5.50) | 0 | 5 | 18 | 82% | +5.9% |
| 3.6 (on mult 0.5) | t4 (4.33) | 0 | 0 | 22 | 77% | +5.0% |

3.2 shipped first; the two fresh reads at 3.2 (48 careers, below) put the first fall at
median t3 (mean 3.77, 2 in t2), so 3.3 was read on those spent seeds and shipped (paired
+0.29 timelines, SE 0.12, against 3.2). 238's bar (best mix at least 10% fewer points than
the best single, rank 5, battle seeds 5027-5042, `bar238.sh`) is not monotone in the scale and
falls below 10% at 3.4: the lone Ranger scales better than mixes against bigger waves, so 3.3
is the most the bar allows without re-fitting the counter table.

## Battle achievements (Matt #12525: low priority, err toward easy, a quick check)

Same seeds, each set before 337's rescale (a22bd2b) against the shipped rules:

| entry | set | before 337 | main (127) | 339 |
|---|---|---|---|---|
| Iron Wall (92% → no ship lost) | `iron_wall` | 7 / 24 | 20 / 24 at 92% | **12 / 24** |
| Iron Wall | shipped hands-free | 5 / 24 (13, 7, 11 on 337's other seeds) | 20 / 24 | 9 / 24 |
| Full Roster (3 classes) | `full_roster` | 24 / 24 | 0 / 24 | **24 / 24** |

The prompt's premise was reversed for Iron Wall: at 337's scale a third as many, three times
as tough ships kept 92% far more easily (a wave-2 win with no loss in about 11 of 24 careers).
Back to no ship lost, any loss fails it (the unit test). Full Roster needed no change once the
player's price came down. Not asked, seen: Overwhelming Force (×2.35) is now earned by the
shipped set in 24 of 24 careers (9 of 24 before 337).

## Fresh reads (the branch against main 5e8225db0a, paired seeds, 8 timelines)

Read 3 is the untuned read of the shipped rules (seeds 5171-5194). Reads 1-2 (5123-5170) were
at swarm 3.2 and then tuned on (3.3 chosen there), so they stand as history. Own ships: the
player's ships in the fleet as it meets wave 1, every timeline. Ships at the fall: Earth's
whole fleet as the fall's wave 1 began.

| read | player | own ships / timeline mean (median) | first fall median (mean), in t2, never | ships at the fall | yards' share |
|---|---|---|---|---|---|
| 3 (3.3) | skilled, main | 0.00 (0) | t8 (7.42), 0, 10 | 15 | 100% |
| 3 (3.3) | **skilled, 339** | **1.10 (1)**, 88% of timelines | t9 (8.67), 0, 21 | 22 | 92% (strength 90%) |
| 3 (3.3) | hands-free, main | 0.73 (1) | t3 (4.42), 0, 1 | 20 | 95% |
| 3 (3.3) | **hands-free, 339** | **2.19 (3)** | **t3 (3.58), 0, 0** | **22** | **86%** |
| 1-2 (3.2) | skilled, 339 / main | 1.13 (1) / 0 | | 14 | strength 90% |
| 1-2 (3.2) | hands-free, 339 / main | 2.25 / 0.71 | t3 (3.77), 2 / t4 (4.10), 3 | 23 / 18 | 87% / 95% |
| 1-3 (3.3), 72 | hands-free, 339 / main | 2.27 / 0.72 | **t3.5 (3.90), 0** / t4 (4.21), 3 | 23 / 20 | 87% / 95% |

Read 3's hands-free first falls: 16 careers in t3, 6 in t4, 2 in t7 (main: 13, 4, then 7 later
or never). Paired against main: hands-free −0.83 timelines (SE 0.42), skilled +1.25 (SE 0.42):
the repair cut costs skilled, whose fleet meets the waves near even, far more than the set's.
The bar "about t4, none in t2" holds as none in t2 and a mean of 3.6-3.9; the median sits on
the t3/t4 edge, where main also sits on these seeds. 3.4 would push it to t4-t5 but breaks
238's bar (above).

Wave 2 weaker than wave 1 (#12531's bar, hands-free, timelines that won wave 1): read 3, E2/E1
median 0.94 (p25-p75 0.91-0.98), under 1 in 90% of timelines, under 0.95 in 56%; in 14 of 24
careers the first such timeline is under 0.95. Pooled 72: 0.95, 86%, 53%, 42 of 72.

Achievement entries on read 3 (hands-free set): Iron Wall 9 of 24 (main 19 at 92%), Full Roster
0, as on main (the shipped set is not built for it; the `full_roster` set earns it, above), Overwhelming Force 17 of
24 (main 2).

## Files

- `summ.py BASE ARM...`: own ships a timeline, first falls, ships at the fall, the yards'
  share by count and (timelines) by strength, Iron Wall's best share, paired first fall.
- `waves.py FILE...`: E2/E1 at wave 2 from the handsfree line's `str`.
- `bar238.sh TAG [BATTLE_CONFIG]`: 238's mix bar on 337's battle seeds.
- `check.mjs`: P1's browser check (338's, its own out folder): the follow camera.
- `farm/`: the arm configs farmed (`p*`, `r_p*`: price arms of the baseline at the time; `s*`:
  swarm arms of the battle config at the time).
- [tuning.txt](tuning.txt): every tuning read's summary.
