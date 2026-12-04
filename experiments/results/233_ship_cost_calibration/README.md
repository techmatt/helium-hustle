# 233: ship cost calibration

Rules revision 71 → 72. Each warship's production cost now tracks its worth in the arrival
battle (232's three waves). The rules page: [docs/rules/arrival.md](../../../docs/rules/arrival.md),
*Ship costs*.

| Type | Was | Now |
|---|---|---|
| Picket | 1500 | 1500 (the anchor, amendment 7404) |
| Cutter | 1500 | 1900 |
| Hornet | 1500 | 2500 |
| Tender | 1500 | 1400 |
| Ranger | 1500 | 2150 |
| Carrier | 6000 | 9850 |
| Dreadnought | 6000 | 11200 |
| Ark | 6000 | 6200 |

## Method

- **The mock**: `hh-sim battle arrival` (new) plays a fleet through the three arrival waves by
  `modules::arrival`'s rules: the same wave seeds (timeline 1), hulls kept, repair over the
  gap (`arrival::mended`, `arrival::wave_seed`, shared with the game). Unlike the game, intel
  is fixed for all three waves and nothing is built between them.
- **The typical arrival**: intel rank 5. A played timeline 1 (`hh-sim timelines`, the skilled
  generalist, seeds 1-8) reaches it at rank 5, 5, 4, 6, 5, 4, 5, 6, with 31 ships (old costs).
  232's calendar-only read (no runs played) had a median of 4.
- **Usefulness** (amendment 7404): n1, n2, n50 are the ships of one type that beat wave 1,
  waves 1-2, all three on half of 16 seeds. A type's cost is 1500 × (the Picket's geometric
  mean of the three) / (its own), so every type needs about the same points.
- **Pass 1, single types** ([calib.py](calib.py) `singles`): 8 types × 22-26 fleet sizes × 16
  seeds, about 3,000 arrivals; **one pass took 66 s on 6 threads** (another item was likely running beside it, so this is an upper bound). The counts don't
  depend on cost, so the costs come from one pass, with no iteration.
- **Pass 2, mixes** (`mixes`): 12 mixes and every leave-one-out variant (the type's points
  spread over the rest in proportion), 14 budgets from 50k to 800k × 16 seeds, about 10,000
  arrivals, **about 5 min on 3 threads** with another item beside it. Budgets past ~1M make
  1,000-ship battles and take many times longer.
- Tuning seeds 1-16; fresh read on seeds 3807-3822 (singles and 8 mixes), the tables below.

## Single types (fresh seeds, final costs)

[fresh_singles_r5.txt](fresh_singles_r5.txt); tuning seeds: [singles_r5.txt](singles_r5.txt).
Points to win: 314k (Tender) to 355k (Carrier), mean 334k, all within ±7%. The fleet grids step
about 18% (small) and 20% (big), and the seeds mostly agree (the win share jumps from 0 to
16/16 within a step), so each cost is good to about ±10%, no finer. At intel rank 3 the points
to win run 230k-294k, at rank 7 377k-468k ([singles_r3.txt](singles_r3.txt),
[singles_r7.txt](singles_r7.txt)): about ±12% around each rank's mean. Dreadnought and Ranger
gain a little at higher ranks, Picket and Hornet lose a little.

Weak and plentiful against strong and rare: 234 Pickets or 28 Dreadnoughts win.

## Mixes and leave-one-out (fresh seeds)

[fresh_mixes_r5.txt](fresh_mixes_r5.txt); every mix on tuning seeds: [mixes_r5.txt](mixes_r5.txt).
B50: the points to win on half the seeds; dB50: the change with one type left out.

| Mix | B50 | Leave-one-out dB50 |
|---|---|---|
| game's `warships.mix` (all 8) | 480k | each type −3% to −1% |
| even shares, all 8 (tuning) | 478k | −3% to −1% |
| all 6 but the healers | 472k | −6% to +1% |
| small types | 381k | −2% to 0% |
| big types | 351k | Carrier +8%, Dreadnought +1%, Ark −13% |
| Picket + Cutter (start) | 311k | without Cutter +23%, without Picket +1% |
| Cutter + Tender | 307k | without Tender +2%, without Cutter +1% |
| Carrier + Ark | 356k | without Ark +8%, without Carrier −14% |
| Hornet + Ranger + Dreadnought | 382k | without Dreadnought −17% |

- **No type is mandatory, healing included.** In every all-type mix, leaving any one type out
  moves the points to win by 3% or less (under one grid step). The biggest rises anywhere are
  +23% (the start pair without the Cutter, which is Pickets alone) and +8% (the Ark's pair
  without the Ark). Tender out: +2% at most; Ark out: +8% at most.
- **Somewhat stronger combinations exist, not designed**: Cutter + Tender (307k) and Picket +
  Cutter (311k) beat every single type (best 314k) by a little.
- **Mixed sizes are weak**: the all-type mixes need 25-35% more points than the one-size
  mixes (381k, 351k) and about 50% more than the best single type; the two-to-three-type
  mixes of both sizes (Hornet + Carrier 377k, Hornet + Ranger + Dreadnought 382k, Picket +
  Cutter + Dreadnought 418k) sit between. A half-small, half-big fleet at 400k loses wave 3 on 16/16 seeds where
  each half alone wins 16/16. Per-wave survivors: the small ships (outer rings) take wave 2's
  spread losses (Tenders 30 → 1, Pickets 22 → 4) while the big ships are untouched. Wave 3
  then meets a fleet with half its hull in a few big ships. The driver is the formation and
  engagement (`battle::formation`, movement), not cost: no set of costs makes a small-and-big
  mix match a one-size fleet. Leaving the Dreadnought out of a small-ship mix helps by
  17-25% for the same reason.
- **The default mix was not refit** (amendment 7404's default: refit only if clearly below the
  best mixes). It is clearly below (480k against ~310k), but `warships.mix` must weight every
  type, and every all-type count mix tried at trial costs needed 412k-454k (big ships doubled
  412k, small ships tripled 454k). A refit within the rule's reach gains under one grid step;
  the gap is the size-mixing effect above.

## What it means for play

A round of the game's mix (2 of each small but Ranger, 1 Ranger, 1 of each big) cost 36,000
points and now costs 44,000, so the same production builds about 18% fewer ships (estimated
from the costs, not re-read: timeline 1's 31 ships at the arrival would be about 25). Timeline
1 already fell in wave 1 (232); its fall comes no later.

## Limits

- The measure's "mixed fleets at least as good as the best single type" is met by one-size
  pairs and not by any mix of sizes (above). The goal ("a diverse fleet able to win") holds:
  every all-type mix wins, at about 1.45× a single type's points.
- Intel fixed per mock; in the game, scouts still here raise it between waves.
- The mock deals each fleet as if every type were open from the start; the game's formation
  also follows when each type opened.
