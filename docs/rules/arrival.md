# Arrival (module `arrival`, variant `waves`)

The battle at the swarm's arrival (232; Matt's rulings of 2026-12-03,
[../rulings/act2.md](../rulings/act2.md)): three waves, Earth's fleet against each, the
calendar's production and repair between them, the fall when the fleet is wiped out and the
timeline won with the mothership. **Every number is a placeholder**; the scaffold is the point.
The battle model and its screen: [../ui/battle.md](../ui/battle.md). Its pacing relations:
[../scaffold.md](../scaffold.md), *Arrival*.

## Rules

**When.** On `timeline.arrival_year`'s first day (2200), unless a draft victory or repel takes
the day ([timeline.md](timeline.md)), the swarm **arrives**: the career flag `swarm_arrived`
(2.3 Drones' condition, kept through falls) and the first wave, that same day. Every calendar
day from then on, after the scouts' day (`timeline::tick`): repair, then the wave due today.

**A wave** is one tick battle (`battle::play_out`, the rows of `configs/battle.json`) of the
battle config's next wave, joined at once, against Earth's warships as they stand: each ship's
type and hull ([scouts.md](scouts.md)), at `warships.combat_strength`. The swarm's strength
from intel ([scouts.md](scouts.md), *Intel*) multiplies its hull and fire, and each intel rank
adds `intel_extra` units of each named type to the wave, at most `intel_extra_cap` in all.
Its seed is drawn from the game's seed, the timeline's number and the wave's. The battle ends
when one side is wiped out (the mothership's fall ends its wave); one not over by the battle's
`max_ticks` (600 s) counts as lost. The survivors keep their hull; the dead leave the fleet.

**Patterns.** Each wave's units come in at evenly spaced entry points round the field's edge,
the first at a seeded angle and each nudged by up to a quarter of the spacing: `point` (one
entry), `vectors` (2 or 3) or `spread` (8 or more). Wave 1 comes at one point (a Scout, 30
Lancers, 90 Drones: the Scout since 236, so every wave fields three rows or more), wave 2 spread over 12 (a Scout, 60 Lancers, 180 Drones), wave 3 down 3 vectors (a
Surveyor, the mothership, 120 Lancers, 270 Drones).

**Earth falls** when its fleet is wiped out (an empty fleet loses at once) or a wave is
unfinished: the timeline ends
`fell` (the temporal reset, [timeline.md](timeline.md)).

**A wave beaten**: the calendar runs on. Production goes on as before the arrival, and every
day each warship mends `1 / repair_days` of its full hull (its row's), up to full, all at once
and at one rate. The next wave comes `wave_gap_repairs × repair_days` days later (rounded, at
least one): half a full repair, so a ship at half its hull or better is about whole again (the
daily share rounds down, so one at exactly half is a hair short) and a worse one isn't.

**The mothership destroyed** (the last wave beaten): the timeline ends `won` (Matt, message
7409: the Act 2 ending forces a temporal reset, as a fall does). The `battle_won` condition
holds from then on (2.4 Silenced, design beat 2.11, [events.md](events.md)), so the next
timeline starts in Act 3, from 2100.

**No retirement from the arrival** (design 2.7: a retired AI is brought back online).
`retire` is refused while the swarm is here; a forced retirement (boredom at its cap) still
starts a new run, with no gap: the calendar doesn't move ([career.md](career.md)).

**The record.** Each wave fought is kept (`Timeline.battle.fights`, then the timeline's
history entry, `battles`): its number, day, start (fleet, hulls, strengths, extra units,
seed), outcome, ships left, ticks and fingerprint. The view replays each from its start and
ends as the rules did.

## Ship costs (233; 236)

A ship's `cost` (production points, `configs/battle.json`) tracks its worth in the arrival
battle: each single-type fleet needs about the same points to beat the waves, but for the
start's pair, Picket and Cutter, a little worse value per point (Matt, 236: noticeably, not
dramatically, worse). Calibrated with `hh-sim battle arrival` (these waves and repair; intel
fixed, nothing built between waves) at intel rank 5, the median at a played timeline 1's
arrival, on 16 seeds. `n1`, `n2`, `n50`: the ships that beat wave 1, waves 1-2, all three on
half the seeds. A type's fair cost is 1500 × the Picket's geometric mean of the three over the
type's (the fair Picket 1500); Picket and Cutter cost their fair cost × 1.15 (a placeholder).
Fresh seeds (236):

| Type | Cost | n1 | n2 | n50 | Points to win (n50 × cost) |
|---|---|---|---|---|---|
| Picket | 1700 | 63 | 135 | 234 | 398k |
| Cutter | 2200 | 54 | 96 | 185 | 407k |
| Hornet | 2350 | 49 | 81 | 135 | 316k |
| Tender | 1400 | 80 | 135 | 224 | 314k |
| Ranger | 2200 | 49 | 82 | 153 | 337k |
| Carrier | 10200 | 10 | 17.5 | 36 | 367k |
| Dreadnought | 11550 | 10 | 15 | 29 | 331k |
| Ark | 6250 | 18 | 29 | 52 | 325k |

The counts sit on a grid about 18% a step, the seeds mostly agreeing, so a cost is good to
about ±10%. At ranks 3 and 7 (233's read) the points to win spread about ±12%.

**Mixes.** With big ships screening and the fleet closing at its slowest ship's pace (235),
an all-type mix needs about what a single type does (the bar, Matt's: within about 10% of
the best one). Production's own mix (each type's points share as the draw gives it, every
type open) needs 10-15% more than the best single type and 6-9% less than the start's pair
alone (236's reads), so unlocking pays only a little per point; wave 1's Scout moves neither. A mix of the
small types alone still needs clearly more. Figures: `experiments/results/235_formation_fix/`,
`experiments/results/236_fleet_production/`.

**Production** (236) draws each ship from the open types, cheap ones more often and a
track's own as it advances ([scouts.md](scouts.md), *Production*); the warships cheat draws
from every type. It replaced `warships.mix` and the mock's `fleet.stages`.

## Actions

None. The debug timeline's cheats ([README.md](README.md#cheats)): `warships {count}` and
`to_arrival`.

## Params

<!-- params:arrival -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `repair_days` | 730 | 1 to 100000 | Calendar days a warship takes to mend from no hull to full after an arrival wave (every ship at once). |
| `wave_gap_repairs` | 0.5 | 0 to 100 | The gap from one arrival wave to the next, in full repairs (repair_days): 0.5 is half a full repair, at least a day. |
| `intel_extra` | lancer 2 | 0 to 1000 | Units of each named enemy type each intel rank adds to every arrival wave. |
| `intel_extra_cap` | 12 | 0 to 100000 | The most units intel adds to one arrival wave. |
<!-- /params -->

## Content

`configs/battle.json`: the waves (`waves.list`, each a `pattern`, `entries` and units) and the
`warships` block. `content/events.json`: 2.3 Drones' `flag_set swarm_arrived`, 2.4 Silenced's
`battle_won`. Fixed in code (`arrival.rs`): the `swarm_arrived` flag.
