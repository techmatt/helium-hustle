# Arrival (module `arrival`, variant `waves`)

The battle at the swarm's arrival (232; Matt's rulings of 2026-12-03,
[../rulings/battle.md](../rulings/battle.md)): three waves, Earth's fleet against each, the
calendar's production and repair between them, the fall when the fleet is wiped out and the
timeline won with the mothership. **Every number is a placeholder**; the scaffold is the point.
The battle model and its screen: [../ui/battle.md](../ui/battle.md). Its pacing relations:
[../scaffold-battle.md](../scaffold-battle.md), *Arrival*.

## Rules

**When.** On `timeline.arrival_year`'s first day (2200), unless a draft victory or repel takes
the day ([timeline.md](timeline.md)), the swarm **arrives**: the career flag `swarm_arrived`
(kept through falls) and the first wave, that same day. Every calendar
day from then on, after the scouts' day (`timeline::tick`): repair, then the wave due today.

**A wave** is one tick battle (`battle::play_out`, the rows of `configs/battle.json`) of the
battle config's next wave, joined at once, against Earth's warships as they stand: each ship's
type and hull ([scouts.md](scouts.md)), at Earth's combat strength: `warships.combat_strength`
times ship tech ([production.md](production.md), *Earth ship tech*; each hull goes in times it and
comes back divided by it). The swarm's strength
from intel ([scouts.md](scouts.md), *Intel*) multiplies its hull and fire, and each intel rank
adds `intel_extra` units of each named type to the wave, at most `intel_extra_cap` in all.
Its seed is drawn from the game's seed, the timeline's number and the wave's (no hidden
fortune since 281: *Odds*, below). The battle ends
when one side is wiped out (the mothership's fall ends its wave); one not over by the battle's
`max_ticks` (600 s) counts as lost. The survivors keep their hull; the dead leave the fleet.

**Patterns.** Each wave's units come in at evenly spaced entry points round the field's edge,
the first at a seeded angle and each nudged by up to a quarter of the spacing: `point` (one
entry), `vectors` (2 or 3) or `spread` (8 or more). Wave 1 comes at one point (a Scout,
10 Lancers and 30 Drones: the Scout since 236, so every wave fields three rows or more), wave 2
spread over 12 (a Scout and twice wave 1's Lancers and Drones), wave 3 down 3 vectors (a
Surveyor, the mothership, 30 Lancers and 70 Drones; 40 and 90 before 278, cut so a
ship-focused timeline 4 beats it on most seeds: *Odds*).

**Scale (239).** Matt's budget ([../rulings/battle.md](../rulings/battle.md), *Scale*): about
40 Earth ships and 150 swarm units a battle at most. Each ship and each Drone and Lancer stands
for three of 238's: three times the hull and fire, a third as many (the one-off mothership,
Scout and Surveyor as they were), and each pair's reach × √3 so a ship covers as many partners.
Intel's extra Lancers are whole units: 1 a rank, at most 4 (a third of 238's 2 and 12, rounded
up, so ranks 1 to 5 add a little more than 238's did).

**Earth falls** when its fleet is wiped out (an empty fleet loses at once) or a wave is
unfinished: the timeline ends
`fell` (the temporal reset, [timeline.md](timeline.md)).
**Timeline 1's loss is certain** (Matt, 299): in timeline 1 only, wave 1 never ends while
Earth has a ship: each time its field is cleared, it spawns again after the wave gap
(`BattleStart.endless`, `battle::step_by`), until Earth's fleet is gone. The repeats are not
in the wave's displayed strength, the odds or Armada's `fleet_share`, and never come in a later
timeline; the replay rebuilds them from the same `BattleStart`.

**A wave beaten**: the calendar runs on. Production goes on as before the arrival (ships
under construction keep building; 250's build time is longer than the gap), and every
day each warship mends `1 / repair_days` of its full hull (its row's), up to full, all at once
and at one rate. The next wave comes `wave_gap_repairs × repair_days` days later (rounded, at
least one): half a full repair, so a ship at half its hull or better is about whole again (the
daily share rounds down, so one at exactly half is a hair short) and a worse one isn't.

**The mothership destroyed** (the last wave beaten): the timeline ends `won` (Matt, message
7409: the Act 2 ending forces a temporal reset, as a fall does). The `battle_won` condition
holds from then on (2.6 Silence the Resonator, [events.md](events.md)), so the next
timeline starts in Act 3, from 2100.

**No retirement from the arrival** (a retired AI is brought back online).

**Fleet strength** (258, an estimate shown to the player and read by 2.4 Earth's Armada's
`fleet_share`): a unit's is `√(hull × fire)`, fire its attacks' whole strength a second
(278: every target an attack can take, as against a swarm; 258 divided each by its targets;
`battle::unit_strength`; repair none; counters, pairs and reach ignored), times one display
scale, `waves.strength_scale` in `configs/battle.json` (281, Matt: small numbers, wave 1
about 100; it moves no ratio, odds or outcome; estimates are kept unrounded), times its side's
strength: Earth's combat strength (ship tech included) or the swarm's at its intel rank. A
side's is its units' summed: Earth's fleet now (`scouts::fleet_strength`), a wave's its
units plus intel's extra ones at today's rank, times the wave's **threat**
(`scouts::wave_strength`; 278, each wave row's `threat`: how it comes in and its numbers'
worth past its units' strength, calibrated on played fights so an even ratio is an even
fight: 0.78, 0.66 and 0.65; the battle never reads it). 2.5 First Encounter's `wave_won` reads the
battle record: wave 1 beaten in this timeline or an ended one (met with Armada
unfinished, it skips Armada silently: [events.md](events.md)). A wave's first win in any
timeline earns its wave achievement ([achievements.md](achievements.md)). The timeline's end keeps
the fleet's strength as it met wave 1 (`TimelineEnd.fleet_strength`).
`retire` is refused while the swarm is here; a forced retirement (boredom at its cap) still
starts a new run, with no gap: the calendar doesn't move ([career.md](career.md)).

**The record.** Each wave fought is kept (`Timeline.battle.fights`, then the timeline's
history entry, `battles`): its number, day, start (fleet, hulls, strengths, extra units,
seed), outcome, ships left, ticks, fingerprint and (278) Earth's production-side
levers that day (`FightLevers`: the alert level's fill, shipyard output's level multiplier
and ship tech, each with the most the timeline could still reach: `scouts::levers`). The
view replays each from its start and ends as the rules did.

## Odds (278, 281)

Matt's ruling ([../rulings/battle.md](../rulings/battle.md), *Odds*): an even fight (the
battle summary's ratio, Earth's strength over the wave's, 1.0) is about a coin flip and the
odds rise smoothly with the ratio; nothing wins by hidden luck (281: the spread is the
battle's own). `ratio_for_90` is the ratio the battle itself wins about 9 in 10, measured
and set to match, so the summary's odds are true: `arrival::win_odds(r) = r^k / (1 + r^k)`,
`k = ln 9 / ln ratio_for_90`. The odds are display only; no rule reads them.

**Why the battle spreads at all.** A fight is decided by its start (fleet, hulls, seed), but
the estimate is not exact: across real starts the summary's ratio misses the fight by fleet
mix (Pickets and Tenders fight a little under their estimate, Rangers, Dreadnoughts and Arks
over it), by fleet size (a few ships against a big wave do a little better than estimated)
and by the battle seed's formation and targeting. That error is the whole spread.

**Measured** (`hh-sim odds`, starts from skilled careers each scaled to a range of ratios;
281's read: [results](../../experiments/results/281_battle_fortune_removal_and_fixes/README.md)):
on fresh seeds even at ratio 1.0, won about 89% at 1.21, each wave within a few points of
it; the fitted curve follows the measured one to within a few points everywhere.

## Mixed fleets: counters and pairs (238)

Matt's ruling ([../rulings/battle.md](../rulings/battle.md), *Mixed fleets*): a mix beats
single types. The battle's rules: [../ui/battle.md](../ui/battle.md), *Counters* and
*Signature pairs*; both tables are placeholders in `configs/battle.json`.

**Counters.** Each ship type does `counters.table[ship][enemy]` times its damage to each swarm
type, and its attacks take the types it counters most first. The swarm's types fall in four
roles (Matt, 238): swarm (Drone), line (Lancer), heavy (the mothership) and fast (the
weaponless Scout and Surveyor). Each ship type is high on one or two roles and low on the rest;
the fast role goes to light, quick types, not a big hull:

| High on | Ship types |
|---|---|
| swarm | Picket, Tender, Carrier, Ark |
| line | Cutter |
| line and fast | Hornet |
| line and heavy | Dreadnought, AEGIS (248) |
| heavy and fast | Ranger |

Every wave fields swarm, line and fast (a Scout or Surveyor in each since 236), wave 3 heavy
too, so every single type meets a role it is low on in every wave.

**Signature pairs** (`pairs`): a Carrier boosts the fire of small ships near it (its craft fight
beside them), a Ranger the Hornets near it, and a Tender mends big ships near it faster. Big
ships still screen the small (235).

## Ship costs (233; 236; 238; 239)

A ship's `cost` (production points, `configs/battle.json`) tracks its worth in the arrival
battle: each single-type fleet needs about the same points to beat the waves, but for the
start's pair, Picket and Cutter, worse value per point (Matt, 236 and 238: noticeably worse,
a dramatic change fine). Calibrated with `hh-sim battle arrival` (these waves and repair; intel
fixed, nothing built between waves) at intel rank 5 on 16 seeds. `n1`, `n2`, `n50`: the ships
that beat wave 1, waves 1-2, all three on half the seeds. A type's fair cost is the anchor ×
the Picket's geometric mean of the three over the type's; Picket and Cutter cost their fair
cost × 1.15 (a placeholder). The anchor (the fair Picket) is 3600 since 239: 1500 × 2.4, not
× 3, since the ×3 rescale isn't exact (fewer, stronger swarm units hit the start's pair
hardest) and 2.4 holds Earth's strength per point (the drawn mix's points to win, and later
timelines' wave 1 wins, as in 238). Single-type fleets here are a measuring tool, not held to
the 40-ship budget (message 7750). The fit is on tuning seeds 1-16; fresh seeds 3923-3938
(239's waves: 278's smaller wave 3 lowers `n50`, not re-read):

| Type | Cost | n1 | n2 | n50 | Points to win (n50 × cost) |
|---|---|---|---|---|---|
| Picket | 4150 | 32.8 | 71 | 123 | 510k |
| Cutter | 7900 | 20.9 | 35 | 60.1 | 475k |
| Hornet | 8700 | 14.8 | 27.7 | 48.8 | 425k |
| Tender | 4200 | 31.5 | 60.4 | 91.3 | 384k |
| Ranger | 7200 | 21.5 | 36.5 | 46.2 | 333k |
| Carrier | 24250 | 5.5 | 9.5 | 17.5 | 424k |
| Dreadnought | 45500 | 2.9 | 5 | 8.5 | 385k |
| Ark | 16700 | 8.3 | 14.9 | 23.2 | 387k |

Picket and Cutter need about 31% and 22% more points than the unlocked types' mean (390k).
The Ranger is the fit's outlier: dear on wave 1, cheap on wave 3.

**Mixes.** Production's own mix (each type's points share as the draw gives it, every type
open) needs 265k with every multiplier 1 and 264k at timeline 1's arrival multipliers (track
types at 2.5): 20-21% fewer points than the best single type (Ranger), about 30 ships; the
start's pair alone needs 364k. Figures: `experiments/results/239_fewer_stronger_ships/`
(earlier: `238_mixed_fleets/`, `236_fleet_production/`).

**Production** (236) draws each ship from the open types, cheap ones more often and a
track's own as it advances ([production.md](production.md)); the warships cheat draws
from every type. It replaced `warships.mix` and the mock's `fleet.stages`.

## Actions

None. The debug timeline's cheats ([cheats.md](cheats.md)): `warships {count}` and
`to_arrival`.

## Params

<!-- params:arrival -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `repair_days` | 730 | 1 to 100000 | Calendar days a warship takes to mend from no hull to full after an arrival wave (every ship at once). |
| `wave_gap_repairs` | 0.5 | 0 to 100 | The gap from one arrival wave to the next, in full repairs (repair_days): 0.5 is half a full repair, at least a day. |
| `intel_extra` | lancer 1 | 0 to 1000 | Units of each named enemy type each intel rank adds to every arrival wave. |
| `intel_extra_cap` | 4 | 0 to 100000 | The most units intel adds to one arrival wave. |
| `ratio_for_90` | 1.21 | 1.01 to 10 | The strength ratio (the battle summary's, Earth's over the wave's) an arrival wave is won at about 9 times in 10, as the battle measures on its own (no hidden luck; 281's read); ratio 1 is a coin flip. |
<!-- /params -->

## Content

`configs/battle.json`: the waves (`waves.list`, each a `pattern`, `entries`, units and `threat`) and the
`warships` block. `content/events.json`: 2.4 Earth's Armada's `fleet_share` (1: an even fight, 281), 2.5 First
Encounter's `wave_won` (1), 2.6 Silence the Resonator's `battle_won`. Fixed in code (`arrival.rs`): the `swarm_arrived` flag.

**Tests pinned to battle numbers** (a rescale or cost refit checks these first, 233 and 239
found them only in the full lane): `tests/battle.rs` (equal ability budget and hull within a
size, five small and three big types drawn, the fleet's closed form and build time),
`tests/arrival.rs` (`STRONG` warships beat all three waves from timeline 2, 4 fall in wave 1;
timeline 1 falls even with `STRONG`) and
`tests/scouts.rs` (unlocks draw fewer starter ships; the scout-fight timing).
