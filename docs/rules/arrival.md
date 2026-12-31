# Arrival (module `arrival`, variant `waves`)

The battle at the swarm's arrival (232; Matt's rulings of 2026-12-03,
[../rulings/battle.md](../rulings/battle.md)): three waves, Earth's fleet against each, the
calendar's production and repair between them, the fall when the fleet is wiped out and the
timeline won with the mothership. **Every number is a placeholder**; the scaffold is the point.
The battle model and its screen: [../ui/battle.md](../ui/battle.md). Its pacing relations:
[../scaffold-battle.md](../scaffold-battle.md), *Arrival*.

## Rules

**When.** On `timeline.arrival_year`'s first day (2200; [timeline.md](timeline.md)),
the swarm **arrives**: the career flag `swarm_arrived`
(kept through falls) and the first wave, that same day. Every calendar
day from then on, after the scouts' day (`timeline::tick`): repair, then the wave due today.

**A wave** is one tick battle (`battle::play_out`, the rows of `configs/battle.json`) of the
battle config's next wave, joined at once, against Earth's warships as they stand: each ship's
type and hull ([scouts.md](scouts.md)), at Earth's combat strength: `warships.combat_strength`
times ship tech ([production.md](production.md), *Earth ship tech*; each hull goes in times it and
comes back divided by it). The swarm's strength
from intel ([scouts.md](scouts.md), *Intel*) times its own, `waves.swarm_scale` (327: one
knob for every wave's difficulty, as `warships.combat_strength` is Earth's; the scouts on the
calendar untouched), multiplies its hull and fire. That is all intel does to a wave: it brings the same
units at every rank (Matt, 599).
Its seed is drawn from the game's seed, the timeline's number and the wave's (no hidden
fortune since 281: [arrival-fleets.md](arrival-fleets.md), *Strength left after a wave*). The battle ends
when one side is wiped out (the mothership's fall ends its wave), and never by a clock (Matt, 612).
`max_ticks` in `configs/battle.json` (60,000, 6,000 s; the longest fight seen is under 250 s) only keeps
a simulation from hanging: a battle that reaches it is a bug, and the engine stops with an error
(`battle::ended`) instead of a result; the page pauses on the last day it showed and says why. The survivors keep their hull; the dead leave the fleet.

**Patterns.** Each wave's units come in at evenly spaced entry points round the field's edge,
the first at a seeded angle and each nudged by up to a quarter of the spacing: `point` (one
entry), `vectors` (2 or 3) or `spread` (8 or more). Each wave is about a third Shards, a third
Lancers, and a third Monoliths by strength (Matt, 542), with one neutral ship or two beside them: wave 1 at one
point with a Scout, wave 2 spread over 12 with a Scout, wave 3 down 3 vectors with a Surveyor and the
mothership. How many of each: `waves.list` in `configs/battle.json`; how strong each wave is and the fleet it takes:
[../scaffold-battle.md](../scaffold-battle.md), *The three waves*. Winning a wave costs a fleet
strength ([arrival-fleets.md](arrival-fleets.md), *Strength left after a wave*), so the fleet that beats waves 1 and 2 must
still have the mothership's measure. **The Monolith** (542), the swarm's heavy, is a placeholder in name, look and size
(`placeholder: true` on its row).

**Scale (239).** Matt's budget ([../rulings/battle-fleets.md](../rulings/battle-fleets.md), *Scale*): about
40 Earth ships and 150 swarm units a battle at most. Each ship and each Shard and Lancer stands
for three of 238's: three times the hull and fire, a third as many (the one-off mothership,
Scout and Surveyor as they were).
**Fewer, stronger ships (337;** [../rulings/battle-fleets.md](../rulings/battle-fleets.md), *Scale*): Earth's
side alone again by k = 3, the hands-free set's median ships at wave 3 of its first fall on 336's
rules (45) over Matt's 15: each ship's hull, fire and `cost` × 3, and the Ships projects' prices × 3. The battle draws most types as flocks of craft (338).

**Earth falls** when its fleet is wiped out (an empty fleet loses at once): the timeline ends
`fell` (the temporal reset, [timeline.md](timeline.md)).
**Timeline 1's loss is certain** (Matt, 299), to wave 2 (625; `arrival::ENDLESS_WAVE`). Wave 1 there is an ordinary fight: beaten, the
calendar runs on to wave 2, and the win counts as in any timeline. Wave 2, in timeline 1 only, never ends while
Earth has a ship: each time its field is cleared, it spawns again after the battle's own gap (`gap_ticks`;
`BattleStart.endless`, `battle::step_by`), until Earth's fleet is gone. So the mothership is never met before timeline 2. **Each group is
`waves.again_growth` (1.25) times as strong as the one before it** (Matt, 612): the same units, their
hull and fire multiplied together, as intel does it (`battle::group_growth`). So any fleet falls in the
end, however strong. The later groups are not
in the wave's displayed strength before the fight, and never come in a later
timeline; the replay rebuilds them from the same `BattleStart`. The card beside the fight shows
each group's strength once it is there ([ui/space.md](../ui/space.md), *The arrival*). The fight records how
many came (`WaveFight.came_again`, 605), and the battle summary adds up their strengths, as
Reinforcements ([ui/battle-summary.md](../ui/battle-summary.md)).

**A wave beaten**: the calendar runs on. Production goes on as before the arrival (ships
under construction keep building; 250's build time is longer than the gap), and every
day each warship mends `1 / repair_days` of its full hull (its row's), up to full, all at once
and at one rate. The next wave comes `wave_gap_repairs × repair_days` days later (rounded, at
least one): a small share of a full repair (339, Matt: every wave costs something that
carries forward), so a ship mends that share of its hull by the next wave, whole again only
if it lost no more, and a wave's damage mostly meets the next one. Only AEGIS mends ships in a fight.

**The mothership destroyed** (the last wave beaten): the timeline ends `won` (Matt, message
7409: the Act 2 ending forces a temporal reset, as a fall does). The `battle_won` condition
holds from then on (Silence the Resonator, [events.md](events.md)), which ends
the main story; the next timeline plays as any other.

**No retirement from the arrival** (a retired AI is brought back online).

**A wave's strength is unknown until met** (555, 602): the view gives none for a wave no timeline of the career has
fought (`arrival::met`), wave 1 included, nor its makeup. It shows from the day the wave comes. Five places show it, so a
change to it looks at each: Space's matchup and wave cards (`battle.makeup`, `view/swarm.rs`), the battle ahead
(`view/battle_ahead.rs`), the battle's summary (`view/battle_summary.rs`), and the quest bar of a `fleet_share` quest
(`view/quests.rs`, `Condition::FleetShare`).

**Fleet strength** (258, an estimate shown to the player and read by Busy Skies'
`fleet_share`): a unit's is `√(hull × fire)`, fire its attacks' whole strength a second
(278: every target an attack can take, as against a swarm; 258 divided each by its targets;
`battle::unit_strength`; repair none; colors and reach ignored), times one display
scale, `waves.strength_scale` in `configs/battle.json` (281, Matt: small numbers; set in 355 so that wave 1's
base strength, at intel rank 0, read 100, and kept when wave 1 alone grew to 1.3 times that, so it reads 130 (Matt, 625); rising intel shows above that, beside how:
"(130 × 1.14 from intel)", 599; it is refit when `swarm_scale` moves, and moves no ratio or
outcome; estimates are kept unrounded), times its side's strength: Earth's combat strength
(ship tech included) or the swarm's at its intel rank (`swarm_scale` times intel's,
`scouts::arrival_strength`). A
side's is its units' summed: Earth's fleet now (`scouts::fleet_strength`, one estimate for
the rules and the Space screen since 348: each ship weighed by √ of its hull share now, as the
battle summary weighs each by the share it began the wave with), combined over its three colors
([arrival-fleets.md](arrival-fleets.md), *Strength by color*; 542, 555), a wave's its
units at the swarm's strength today, times the wave's **threat**
(`scouts::wave_strength`; 278, each wave row's `threat`: how it comes in and its numbers'
worth past its units' strength, calibrated on played fights so an even ratio is an even
fight for an evenly mixed fleet: refit in 542, waves 2 and 3 again in 559,
wave 1's left a little low by Matt: [arrival-fleets.md](arrival-fleets.md), *Strength left after a wave*; the battle never reads it). First
Encounter's `wave_won` reads the battle record: wave 1 beaten in this timeline or an ended one (met with Busy Skies
or an earlier one unfinished, or not open yet, it skips the ones left before it: [events.md](events.md)). A wave's first win in any
timeline earns its wave achievement ([achievements.md](achievements.md)). The timeline's end keeps
the fleet's strength as it met wave 1 (`TimelineEnd.fleet_strength`).
`retire` is refused while the swarm is here; a forced retirement (boredom at its cap) still
starts a new run, with no gap: the calendar doesn't move ([career.md](career.md)).

**The record.** Each wave fought is kept (`Timeline.battle.fights`, then the timeline's
history entry, `battles`): its number, day, start (fleet, hulls, strengths,
seed), outcome, ships left, ticks, fingerprint and (278) Earth's production-side
levers that day (`FightLevers`: the alert level's fill, shipyard output's level multiplier
and ship tech, each with the most the timeline could still reach: `scouts::levers`). The
view replays each from its start and ends as the rules did.

## Colors, strength left and ship costs

The three colors, how they combine, the strength left after a wave and what a ship costs: [arrival-fleets.md](arrival-fleets.md).

## Actions

None. The debug timeline's cheats ([cheats.md](cheats.md)): `warships {count}` and
`to_arrival`.

## Params

<!-- params:arrival -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `repair_days` | 3650 | 1 to 100000 | Calendar days a warship takes to mend from no hull to full after an arrival wave (every ship at once). |
| `wave_gap_repairs` | 0.1 | 0 to 100 | The gap from one arrival wave to the next, in full repairs (repair_days): 0.1 mends a tenth of a hull by the next wave, at least a day. |
| `left_power` | 2.4 | 1 to 10 | The power of the estimate of a fleet's strength left after an arrival wave: (fleet^power - wave^power)^(1/power); display only, the battle never reads it. |
| `looks_clear` | 1.25 | 1 to 10 | A wave shows as a clear win from this many times its strength up. |
| `looks_lost` | 0.95 | 0 to 1 | A wave shows as likely lost below this many times its strength. |
<!-- /params -->

## Content

`configs/battle.json`: the waves (`waves.list`, each a `pattern`, `entries`, units and `threat`) and the
`warships` block. `content/events.json`: Busy Skies' `fleet_share` (1: an even fight, 281), First
Encounter's `wave_won` (1), Silence the Resonator's `battle_won`. Fixed in code (`arrival.rs`): the `swarm_arrived` flag.

**Resizing a wave.** The waves' strengths, even points and needed fleets are restated in one place,
[../scaffold-battle.md](../scaffold-battle.md), *The three waves*. In `configs/battle.json` a size is the wave's
`units` counts in `waves.list`, with its `threat` refit; `waves.swarm_scale` sizes every wave. If
`swarm_scale` moves, `waves.strength_scale` is refit so every wave reads what it did; one wave's own size moves only its number (625). A resize also makes the
wave achievements easier or harder (Iron Wall: [achievements.md](achievements.md) and its set in
`configs/sim/achievements/`), can move the Resonator's first fall ([../rulings/battle.md](../rulings/battle.md)),
and is a rules change ([../rules-changes.md](../rules-changes.md)). Then the tests below.

**Tests pinned to battle numbers** (a rescale or cost refit checks these first, 233 and 239
found them only in the full lane): `tests/battle.rs` (ships of a size equal, the combined strength against played
fights, every wave a third of each type, the fleet's closed form and build time),
`tests/arrival.rs` (`STRONG` warships beat all three waves from timeline 2, 4 fall in wave 1;
timeline 1 falls to wave 2 even with `STRONG`),
`tests/battle_summary.rs` (the ships more a loss would have needed) and
`tests/scouts.rs` (what Earth builds with one track open and with two; the scout-fight timing).
