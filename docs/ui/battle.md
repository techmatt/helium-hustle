# Space battle

Act 2's space battle. The model is in `hh-core` (`battle/`, config
[configs/battle.json](../../configs/battle.json)); the view (`web/src/ui/ArrivalBattle.tsx` drawn by
`flock/`, its readouts `BattleView.tsx`, names `battleData.ts`) runs it through wasm; `hh-sim battle arrival`
fights the arrival natively. The rules play it at Act 2's arrival, one wave a battle, and the view
replays each wave's record (*Integration*, below; [rules/arrival.md](../rules/arrival.md)). 
A game's arrival plays in the Space tab's takeover (not a modal); to reach one: with
Cheats on, the Saves tab's *New game from… Act 2 start*, then in the Developer section (`?dev`)
the debug timeline's +40 warships and To the arrival, and play on. Rulings: [rulings/ui-views.md](../rulings/ui-views.md),
[rulings/battle.md](../rulings/battle.md).

## Matt's rulings (2026-12-02)

- Enemies come in **waves**; the **mothership comes in the last** (wave 3 since 232: was about
  wave 5; [rulings/battle.md](../rulings/battle.md)), and destroying it wins.
- **One loss condition: humanity's forces reach zero.** Earth falls as the consequence.
- A **forced takeover on its own clock**: about 10 ticks a second, about 5 s between waves;
  fast and deadly. The base is frozen while it plays (a fall's; a beaten wave since
  338: the game plays on beneath it, Matt, Dec 11).
- **The player does nothing once battle is joined.** What humanity built decides it.
- **The fleet comes from two factors**, industry a day and combat strength, over the
  build-up; humanity builds automatically, every open type level by ship points (542).
- **Three colors, light and heavy** (Matt, Dec 28; 542, in place of eight types each with its own
  armament): [rulings/battle-fleets.md](../rulings/battle-fleets.md).

## The model

A pure, seeded function of the starting fleet in `Fx` (`battle::new_battle`, `step` once a
tick, `play` to the end). The view draws its frames, so every loss shown is one computed.

- **The field** is a plane, Earth at the origin. The fleet starts in rings round Earth, heavy
  ships inside, light ones outside, slots on the golden angle, so a growing fleet never moves
  a ship already placed (`formation`).
- **Waves** enter at their pattern's entry points (232): `point` one, `vectors` 2 or 3,
  `spread` 8 or more, evenly round the edge from a seeded turn, each nudged by up to a quarter
  of the spacing, the units dealt round them in turn; round each, a disc that grows with its
  count, each enemy's start staggered. The next wave comes a short gap after the last is
  cleared, or after a cap (then it lands on top of the survivors). The last brings the
  mothership. An arrival battle (`BattleStart.wave`) is that one wave, won once it is
  cleared, its ships starting at their recorded hulls (`hull`) and intel's units added
  (`extra`).
- **Abilities** fire on their period; each target takes `strength × period / (10 × targets)`
  a shot (a ship's strength is damage a second, split over its targets), times combat
  strength for humanity (the swarm: its intel strength; no hidden fortune since 281). Damage is instant and simultaneous; no ability fires on a target
  already killed this tick. Targets in reach, by kind:

  | Kind | Picks | Drawn as |
  |---|---|---|
  | flak (burst) | the nearest K | tracers |
  | laser (beam) | the nearest one | a steady beam |
  | railgun | the toughest one | a slug and its trail |
  | missiles | the K weakest | missiles in flight (the damage is instant) |
  | repair (AEGIS alone) | the K most damaged allies, never itself | a green thread |

- **Movement.** Humanity's ships close until an enemy is in their longest attack's reach,
  never past the leash, and go home when no enemy is left. **The battle line (319):** a ship
  advancing on its nearest enemy heads for a station `field.hold` of its longest reach short
  of it on the line from Earth, set `field.line` of its formation slot's offset across that
  line (at most its reach), so the fleet comes on abreast. The fleet advances together at its slowest ship's pace (235; 319
  measured the median ship's: the fleet came in piecemeal, about 25% weaker for its strength).
  The enemy closes on the
  nearest ship to inside its own reach, each at its own offset so a swarm surrounds; a type
  with `orbit` (the Drone) circles what it attacks at that offset, `orbit` turns a second,
  never holding still.
- **Color (542).** A colored ship deals `colors.strong_damage` times its damage to the enemy type its
  color beats and `colors.weak_damage` to the one it is weak to, and every attack takes the
  enemies it deals most to first, then its kind's own order. Normal damage to the rest, and
  from Picket and AEGIS. The swarm's fire has no colors.
- **The end.** Humanity's ships all gone: lost (checked first). Otherwise the mothership
  destroyed: won. After it the frames play on: on a loss the swarm lands on Earth, on a win
  it scatters.
- **The result** (outcome, wave reached, ticks, ships left, a fingerprint) is the same
  natively and in wasm.

## The types

A ship is its class (`classes`: hull, speed, cost, build days, armament) and its color; the
table of colors, sizes and prices: [rules/arrival-fleets.md](../rules/arrival-fleets.md). A light and
the starter fire one beam, a heavy two, all reaching across the fight, so ships of one size
differ in nothing but what they beat. AEGIS keeps its own weapons,
hull and cost, its three attacks reaching as far as the rest (542).

The enemy (numbers: `configs/battle.json`, `enemies`): **drones** (small, a sting up close),
**lancers** (a mid-range laser), **Monoliths** (slow, a longer laser; name, look and size a
placeholder, 542) and the **mothership** (by far the biggest hull; a laser, flak and
long-reaching missiles). Waves:
[rules/arrival.md](../rules/arrival.md), *Patterns*. **Scouts** (225) are enemy rows marked
`scout`, with no abilities (a check): the **Scout** (fast, an amber open ring round an eye) and
the **Surveyor** (twice the hull, slower, bigger, orange, a second ring). Waves 1 and 2 bring a scout, wave 3 a surveyor; on the calendar they come before the arrival ([rules/scouts.md](../rules/scouts.md)).

## The fleet function

`battle::fleet::build_fleet(cfg, {industry, combat_strength, days, unlocked})`.

- **Points and yards** (250): industry `I` a day goes to the game's yards
  (`fleet::Yard::day`, [rules/production.md](../rules/production.md)): each ship takes
  its class's `build_days` (255), drawing its cost over that a day; a keel is laid while the unspent
  points cover the next ship's day's draw. More industry, more ships at once; no yard count.
- **Ships**: each keel the open type least spent on (`fleet::next_type`); each joins the day it is paid in full. Ships are listed as they join, so
  a day's fleet is a prefix of the next day's: no ship's place, id or slot moves.
- **Closed form**: `N(D) ≈ I · (D − t) / c̄` ships by day `D`, `t` the build time and `c̄`
  the mean cost of the ships built. Combat strength multiplies hull and ability strength.

One rule builds the game's fleet and `build_fleet`'s; `build_fleet` runs for
`hh-sim battle`'s fleets and hh-core's tests.

Bars (`the_bars_hold`, the three waves straight through with no repair): 1 of the start's ships falls in wave 1; 36 of the six colored types, at the
arrival's `swarm_scale`, beat the mothership on most seeds. The arrival's read (repair, production between waves):
[scaffold-battle.md](../scaffold-battle.md), *Arrival*.

## The view

The readouts, the arrival's picture, the Space screen and the battle summary: [battle-view.md](battle-view.md).

## Integration (Matt's to decide, but where 216 and 225 set it)

The rules fight each arrival wave ([rules/arrival.md](../rules/arrival.md)) with the
timeline's own warships (each at its hull) against the swarm at its intel's strength, plus
intel's extra units, and keep its start and result (`WaveFight`, `TimelineEnd.battles`;
`hh-sim timelines` reports them). Enemy hull and fire are multiplied by that strength;
`configs/battle.json`'s `warships` block sets combat strength and the start's type.

- **What feeds the fleet**: shipyard output's ship points a year (its calendar curve times
  its level multipliers, [rules/production.md](../rules/production.md)) times the alert level's fill (226), from
  every timeline's first day (timeline 1's: the reveal; 325)
  ([rules/scouts.md](../rules/scouts.md)); the open types level by ship points.
- **What feeds combat strength**: the config's times Earth ship tech
  ([rules/production.md](../rules/production.md)).
- **What opens the battle**: each arrival wave, on the Space screen, joined
  at once, replaying the wave's record while the calendar runs on (338): a wave beaten,
  Continue, a newer wave or the run's end closes it; the fleet wiped out, on to the fall's scene and the timeline summary; the
  mothership destroyed, to the timeline summary.
- **What unlocks types**: Earth Tech's `ship` rows (232, [rules/earth_tech.md](../rules/earth_tech.md));
  Picket from the start.
- **What a timeline keeps**: nothing; a fall wipes the fleet and intel
  ([rules/timeline.md](../rules/timeline.md)).
  The win ends the timeline too, the next in Act 3. How the opening year relates to the run: open.
