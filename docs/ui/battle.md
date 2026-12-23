# Space battle

Act 2's space battle. The model is in `hh-core` (`battle/`, config
[configs/battle.json](../../configs/battle.json)); the view (`web/src/ui/ArrivalBattle.tsx` drawn by
`flock/`, its readouts `BattleView.tsx`, names `battleData.ts`) runs it through wasm; `hh-sim battle arrival`
fights the arrival natively. The rules play it at Act 2's arrival, one wave a battle, and the view
replays each wave's record (*Integration*, below; [rules/arrival.md](../rules/arrival.md)). The
Space battle mock (208, from the Cheats menu) is deleted (Matt, 372: wired into nothing).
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
  build-up; humanity builds automatically, each ship drawn from the unlocked types (236).
- **Eight drawn ship types, 5 small and 3 big** (big AEGIS, 248: undrawn), each with a fixed
  armament; abilities have a kind, strength, target count and reach. Within a size the abilities sum to one budget.

## The model

A pure, seeded function of the starting fleet in `Fx` (`battle::new_battle`, `step` once a
tick, `play` to the end). The view draws its frames, so every loss shown is one computed.

- **The field** is a plane, Earth at the origin. The fleet starts in rings round Earth, big
  ships inside, small ones outside, slots on the golden angle, so a growing fleet never moves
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
  | repair | the K most damaged allies, never itself | a green thread |

- **Movement.** Humanity's ships close until an enemy is in their longest attack's reach,
  never past the leash, and go home when no enemy is left. **The battle line (319):** a ship
  advancing on its nearest enemy heads for a station `field.hold` of its longest reach short
  of it on the line from Earth, set `field.line` of its formation slot's offset across that
  line (at most its reach), so the fleet comes on abreast, short-reach ships in front and
  long-reach ones behind. The fleet advances together at its slowest ship's pace (235; 319
  measured the median ship's: the fleet came in piecemeal, about 25% weaker for its strength;
  `field.line_pace` `always`: 338's `until_contact`, every ship at its own speed from first
  contact, put the hands-free first fall about a timeline earlier, so it is only a variant);
  within `field.break_off` of its reach a ship leaves the line and closes straight in at its
  own speed. The enemy closes on the
  nearest ship to inside its own reach, each at its own offset so a swarm surrounds; a type
  with `orbit` (the Drone) circles what it attacks at that offset, `orbit` turns a second,
  never holding still.
- **Big ships screen the small (235).** The enemy reckons a big ship `field.screen` times
  nearer than it is, both in picking whom to close on and for its nearest-first fire (flak,
  laser); reach is the true distance. A one-size fleet plays as without it.
- **Counters (238).** Each ship type deals `counters.table[ship][enemy]` times its damage to
  each enemy type (a placeholder table: capitals lean toward the mothership and Lancers, small
  ships toward Drones, loosely, 337; roles: [rules/arrival-fleets.md](../rules/arrival-fleets.md)), and every
  attack takes the enemy types it counters most first, then its kind's own order. The
  swarm's fire has none.
- **Signature pairs (238; `pairs`, placeholders).** A `damage` pair multiplies a `to` ship's
  fire while a `from` ship is within the pair's reach (Carrier and small escorts: its craft
  fight beside them; a Ranger spotting for Hornets); a `repair` pair multiplies a `from`
  ship's repair of a `to` ship (a Tender mending big ships). Each pair counts once, however
  many `from` ships are near. With the screen, three ways a mix beats one type.
- **The end.** Humanity's ships all gone: lost (checked first). Otherwise the mothership
  destroyed: won. After it the frames play on: on a loss the swarm lands on Earth, on a win
  it scatters.
- **The result** (outcome, wave reached, ticks, ships left, a fingerprint) is the same
  natively and in wasm.

## The eight types

Small ships have hull 900, big ships 4,500 (239's 300 and 1,500 × 3 since 337: each stands for
three, [rules/arrival.md](../rules/arrival.md), *Scale*); costs differ by type, tracking each one's worth in
the arrival battle ([rules/arrival-fleets.md](../rules/arrival-fleets.md), *Ship costs*). Strength is a second's
damage over all its targets. Budget: 180 for a small ship, 900 for a big one, repair counted
double (it only restores what the enemy took, so at par a tender-only fleet won).

| Type | Size | Armament (strength, targets, reach) | Shape |
|---|---|---|---|
| Picket | small | flak 180 at 4, reach 120 | a cyan dart |
| Cutter | small | laser 180, reach 140 | a blue blade |
| Hornet | small | missiles 180 at 6, reach 330 | a yellow pod |
| Tender | small | repair 54 at 3 (150) + flak 72 at 2 (85) | a green cross |
| Ranger | small | railgun 180, reach 440 | a violet spike |
| Carrier | big | missiles 540 at 10 (380) + flak 360 at 6 (120) | a blue slab with lights |
| Dreadnought | big | laser 450 (230) + railgun 270 (500) + flak 180 at 4 (110) | a gray spine |
| Ark | big | repair 270 at 6 (230) + flak 360 at 5 (130) | a green ring and cross |

The enemy: **drones** (hull 36, a sting at 40), **lancers** (hull 270, a laser at 160) and
the **mothership** (hull 2,000, laser, flak at 6 and missiles at 8, reach to 420). Waves:
[rules/arrival.md](../rules/arrival.md), *Patterns*. **Scouts** (225) are enemy rows marked
`scout`, with no abilities (a check): the **Scout** (hull 400, speed 260, an amber open ring round an eye) and
the **Surveyor** (hull 800, speed 180, bigger, orange, a second ring). Waves 1 and 2 bring a scout, wave 3 a surveyor; on the calendar they come before the arrival ([rules/scouts.md](../rules/scouts.md)).

## The fleet function

`battle::fleet::build_fleet(cfg, {industry, combat_strength, days, unlocked, seed})`.

- **Points and yards** (250): industry `I` a day goes to the game's yards
  (`fleet::yard_day`, [rules/production.md](../rules/production.md)): each type takes
  its own `warships.build_days` (255), drawing its cost over that a day; a keel is laid while the unspent
  points cover the next ship's day's draw. More industry, more ships at once; no yard count.
- **Ships**: each drawn by production's draw (every multiplier 1 here), from `seed`'s
  `warships` stream; each joins the day it is paid in full. Ships are listed as they join, so
  a day's fleet is a prefix of the next day's: no ship's place, id or slot moves.
- **Closed form**: `N(D) ≈ I · (D − t) / c̄` ships by day `D`, `t` the build time and `c̄`
  the drawn ships' mean cost. Combat strength multiplies hull and ability strength.

One draw builds the game's fleet and `build_fleet`'s (236); `build_fleet` runs for
`hh-sim battle`'s fleets and hh-core's tests (the page no longer calls it: the mock that did is gone).

Bars (`the_bars_hold`, the three waves straight through with no repair): 1 of the start's ships falls in wave 1; 18 drawn from every type beat
the mothership on most seeds. The arrival's read (repair, production between waves):
[scaffold-battle.md](../scaffold-battle.md), *Arrival*.

## The view

The readouts, the arrival's picture, the Space screen and the battle summary: [battle-view.md](battle-view.md).

## Integration (Matt's to decide, but where 216 and 225 set it)

The rules fight each arrival wave ([rules/arrival.md](../rules/arrival.md)) with the
timeline's own warships (each at its hull) against the swarm at its intel's strength, plus
intel's extra units, and keep its start and result (`WaveFight`, `TimelineEnd.battles`;
`hh-sim timelines` reports them). Enemy hull and fire are multiplied by that strength;
`configs/battle.json`'s `warships` block sets combat strength, the start's types and the
production draw's placeholder weights.

- **What feeds the fleet**: shipyard output's ship points a year (its calendar curve times
  its level multipliers, [rules/production.md](../rules/production.md)) times the alert level's fill (226), from
  every timeline's first day (timeline 1's: the reveal; 325)
  ([rules/scouts.md](../rules/scouts.md)); each ship drawn from the open types, a track's
  own ships likelier as it advances.
- **What feeds combat strength**: the config's times Earth ship tech
  ([rules/production.md](../rules/production.md)).
- **What opens the battle**: each arrival wave, on the Space screen, joined
  at once, replaying the wave's record while the calendar runs on (338): a wave beaten,
  Continue, a newer wave or the run's end closes it; the fleet wiped out, on to the fall's scene and the timeline summary; the
  mothership destroyed, to the timeline summary.
- **What unlocks types**: Earth Tech's `ship` rows (232, [rules/earth_tech.md](../rules/earth_tech.md));
  Picket and Cutter from the start.
- **What a timeline keeps**: nothing; a fall wipes the fleet and intel
  ([rules/timeline.md](../rules/timeline.md)).
  The win ends the timeline too, the next in Act 3. How the opening year relates to the run: open.
