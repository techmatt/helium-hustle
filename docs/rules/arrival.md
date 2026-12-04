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
entry), `vectors` (2 or 3) or `spread` (8 or more). Wave 1 comes at one point (30 Lancers, 90
Drones), wave 2 spread over 12 (a Scout, 60 Lancers, 180 Drones), wave 3 down 3 vectors (a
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
