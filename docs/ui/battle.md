# Space battle (mock)

Act 2's space battle. The model is in `hh-core` (`battle/`, config
[configs/battle.json](../../configs/battle.json)); the views (`web/src/ui/BattleView.tsx`, `ArrivalBattle.tsx`,
drawing `battleDraw.ts`, names `battleData.ts`) runs it through wasm; `hh-sim battle` plays
and sweeps it natively. The rules play it at Act 2's arrival, one wave a battle, and the view
replays each wave's record (*Integration*, below; [rules/arrival.md](../rules/arrival.md)). Options → Debug → Cheats → **Space battle** opens
the mock. Rulings: [rulings/ui-views.md](../rulings/ui-views.md),
[rulings/battle.md](../rulings/battle.md).

## Matt's rulings (2026-12-02)

- Enemies come in **waves**; the **mothership comes in the last** (wave 3 since 232: was about
  wave 5; [rulings/battle.md](../rulings/battle.md)), and destroying it wins.
- **One loss condition: humanity's forces reach zero.** Earth falls as the consequence.
- A **forced takeover on its own clock**: about 10 ticks a second, about 5 s between waves;
  fast and deadly. The base is frozen while it plays.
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
  strength for humanity (the swarm: its strength over the fight's fortune, 278). Damage is instant and simultaneous; no ability fires on a target
  already killed this tick. Targets in reach, by kind:

  | Kind | Picks | Drawn as |
  |---|---|---|
  | flak (burst) | the nearest K | tracers |
  | laser (beam) | the nearest one | a steady beam |
  | railgun | the toughest one | a slug and its trail |
  | missiles | the K weakest | missiles in flight (the damage is instant) |
  | repair | the K most damaged allies, never itself | a green thread |

- **Movement.** Humanity's ships close until an enemy is in their longest attack's reach,
  never past the leash, and go home when no enemy is left. They close together, at the pace
  of the fleet's slowest ship (235), so fast ships don't meet the swarm alone. The enemy
  closes on the nearest ship to inside its own reach, each at its own offset so a swarm
  surrounds.
- **Big ships screen the small (235).** The enemy reckons a big ship `field.screen` times
  nearer than it is, both in picking whom to close on and for its nearest-first fire (flak,
  laser); reach is the true distance. A one-size fleet plays as without it.
- **Counters (238).** Each ship type deals `counters.table[ship][enemy]` times its damage to
  each enemy type (a placeholder table: one or two roles high, the rest low; roles: [rules/arrival.md](../rules/arrival.md)), and every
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

Small ships have hull 300, big ships 1,500 (239); costs differ by type, tracking each one's worth in
the arrival battle ([rules/arrival.md](../rules/arrival.md), *Ship costs*). Strength is a second's
damage over all its targets. Budget: 60 for a small ship, 300 for a big one, repair counted
double (it only restores what the enemy took, so at par a tender-only fleet won).

| Type | Size | Armament (strength, targets, reach) | Shape |
|---|---|---|---|
| Picket | small | flak 60 at 4, reach 120 | a cyan dart |
| Cutter | small | laser 60, reach 140 | a blue blade |
| Hornet | small | missiles 60 at 6, reach 330 | a yellow pod |
| Tender | small | repair 18 at 3 (150) + flak 24 at 2 (85) | a green cross |
| Ranger | small | railgun 60, reach 440 | a violet spike |
| Carrier | big | missiles 180 at 10 (380) + flak 120 at 6 (120) | a blue slab with lights |
| Dreadnought | big | laser 150 (230) + railgun 90 (500) + flak 60 at 4 (110) | a gray spine |
| Ark | big | repair 90 at 6 (230) + flak 120 at 5 (130) | a green ring and cross |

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

One draw builds the game's fleet, the mock's and the sweeps' (236; `hh-sim battle sweep
--mixes` sets the draw's weights).

Bars (`the_bars_hold`, the three waves straight through with no repair): 3 of the start's ships fall in wave 1; 54 drawn from every type beat
the mothership on most seeds. The arrival's read (repair, production between waves):
[scaffold-battle.md](../scaffold-battle.md), *Arrival*.

## The view

- **Build-up** (the panel opens on it; the game runs on behind). The fleet grows in place
  round Earth as the date runs from the opening year to the arrival (about 2200, [storyline.md](../storyline.md)), a year or five
  a second; ships join with a flash. Readouts: the date,
  the countdown, the fleet by type with what each does, the next ship. At the
  arrival "They are here", and battle is joined.
- **Mock controls** (`BattleView.tsx`): presets, industry, combat strength, the opening
  year, the seed, the unlocked types, the build-up's speed, and **Join battle**, which
  expands the panel to the takeover and freezes the game.
- **Battle**: one frame held from start to end, the field to just past the fleet's leash, a
  wave entering from beyond its edge (Matt, 213: the ships move, the frame doesn't), the
  ships drawn bigger than the build-up's least sizes (Matt, 213); each
  type its own silhouette and color, the enemy's in reds; each ability its effect. A damaged
  ship shows a hull bar; the dead burst. Pointing at a ship draws its reach circles.
  Readouts: wave N of M, the share destroyed, the next wave's countdown, humanity's ships
  left by type, the enemy on the field, damage and repair a second. The Moon orbits as
  scenery. A fall turns Earth red with the swarm on it; a win scatters the swarm. The end
  panel gives the result's fingerprint (hh-sim's for the same inputs).
- **A ship's size on screen** (for art, 214): its `LOOK` size (`battleData.ts`) times the
  scale, min(width, height) / 2 / zoom (`battleDraw.ts`), never under its `minSize` (times the
  battle's floor); so a small ship's painted detail is mostly lost at rest zoom.

## The Space screen

Where the arrival is fought (250), and the swarm and fleet are watched before it: [space.md](space.md).

## The battle summary

After each arrival wave (273; Matt: nothing wins at random, fleet strength predicts the
battle), the result banner on the Space screen (in the takeover, its side panel) shows a
summary, display only:
hh-core's `view::battle_summary` from the wave's record (`WaveFight`), in the live arrival's
view (`swarm.battle.summaries`) and the ended timeline's (`saga.last_end.battle_summaries`);
`BattleSummary.tsx` words it.

- **Each side's combined strength** as the wave began, by the fleet-strength estimate
  ([rules/arrival.md](../rules/arrival.md), *Fleet strength*): Earth's ships `Σ s·√q`
  times combat strength (`s` a ship's unit strength, `q` the share of its full hull it
  carried in); the swarm's wave units plus intel's extra ones, times the wave's threat and
  the swarm's strength.
- **The odds** (278): the ratio and what it means, "ahead 1.25× — about 90%" ("behind",
  "even" within 0.005), from `arrival::win_odds` ([rules/arrival.md](../rules/arrival.md),
  *Odds*), to the nearest 5%, "under 5%" and "over 95%" past them. The fortune isn't shown.
- **The multipliers behind it.** Earth: its ships by type and their strength at full hull,
  the hull carried in, combat strength (the config's times ship tech, and ship tech's
  sources), and what built the fleet: shipyard output a year and its level multipliers'
  sources ([rules/production.md](../rules/production.md)), the alert level's fill and what it gains a
  day (ideology ranks among them). The swarm: its units by type, intel's extra units, the
  threat (when not 1) and the intel rank's strength. The built-the-fleet lines come from the battle day's swarm
  view: the live one after a wave beaten, the fallen timeline's last day behind a fall.
- **A loss's likely cause, the largest gap.** The strength ratio splits into four factors
  whose product it is: numbers (the ships' strength at full hull over the wave's units'),
  hull carried in, combat strength over the swarm's, and the wave's own units over them with
  intel's extras. With Earth behind on the estimate, the smallest below 1 is named;
  ahead and lost, the odds left that chance (and the mix, counters and reach count too).
- **What to build** (278, Matt: the cause weighs production-side levers): the fight's
  levers (alert level fill, shipyard output's level multiplier, ship tech, each with the most
  the timeline could still reach: the track levers at every row, the rows not reached,
  shipments' factor at its most). Too few ships names the alert level or shipyard output, a
  strength cause ship tech, whichever has most room (5% or more); any other cause, or
  none of those with room, the one of the three with most (`BattleSummary::build`).

## Integration (Matt's to decide, but where 216 and 225 set it)

The rules fight each arrival wave ([rules/arrival.md](../rules/arrival.md)) with the
timeline's own warships (each at its hull) against the swarm at its intel's strength, plus
intel's extra units, and keep its start and result (`WaveFight`, `TimelineEnd.battles`;
`hh-sim timelines` reports them). Enemy hull and fire are multiplied by that strength;
`configs/battle.json`'s `warships` block sets combat strength, the start's types and the
production draw's placeholder weights.

- **What feeds the fleet**: shipyard output's ship points a year (its calendar curve times
  its level multipliers, [rules/production.md](../rules/production.md)) times the alert level's fill (226), from
  timeline 1's first scout or a later timeline's first day
  ([rules/scouts.md](../rules/scouts.md)); each ship drawn from the open types, a track's
  own ships likelier as it advances.
- **What feeds combat strength**: the config's times Earth ship tech
  ([rules/production.md](../rules/production.md)).
- **What opens the battle**: each arrival wave (216, 232), on the Space screen (250), joined
  at once, replaying the wave's record: a wave beaten, Continue goes back
  to the calendar; the fleet wiped out, on to the fall's scene and the timeline summary; the
  mothership destroyed, to the timeline summary.
- **What unlocks types**: Earth Tech's `ship` rows (232, [rules/earth_tech.md](../rules/earth_tech.md));
  Picket and Cutter from the start.
- **What a timeline keeps**: nothing; a fall wipes the fleet and intel
  ([rules/timeline.md](../rules/timeline.md)).
  The win ends the timeline too, the next in Act 3. How the opening year relates to the run: open.
