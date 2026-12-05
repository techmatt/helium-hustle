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
  strength for humanity. Damage is instant and simultaneous; no ability fires on a target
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
- **The result** (outcome, wave reached, its share destroyed, ticks, ships left, a
  fingerprint of the battle) is the same natively and in wasm.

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
the **mothership** (hull 2,000, laser, flak at 6 and missiles at 8, reach to 420). Waves
(placeholders, 239): a scout, 10 lancers and 30 drones at one
point; a scout, 20 lancers and 60 drones spread over 12; a surveyor, the mothership, 40
lancers and 90 drones down 3 vectors. **Scouts** (225) are enemy rows marked
`scout`, with no abilities (a check): the **Scout** (hull 400, speed 260, an amber open ring round an eye) and
the **Surveyor** (hull 800, speed 180, bigger, orange, a second ring). Waves 1 and 2 bring a scout, wave 3 a surveyor; on the calendar they come before the arrival ([rules/scouts.md](../rules/scouts.md)).

## The fleet function

`battle::fleet::build_fleet(cfg, {industry, combat_strength, days, unlocked, seed})`.

- **Points and yards** (250): industry `I` a day goes to the game's yards
  (`fleet::yard_day`, [rules/scouts.md](../rules/scouts.md), *Production*): every ship takes
  `warships.build_days`, drawing its cost over that a day; a keel is laid while the unspent
  points cover the next ship's day's draw. More industry, more ships at once; no yard count.
- **Ships**: each drawn by production's draw (every multiplier 1 here), from `seed`'s
  `warships` stream; each joins the day it is paid in full. Ships are listed as they join, so
  a day's fleet is a prefix of the next day's: no ship's place, id or slot moves.
- **Closed form**: `N(D) ≈ I · (D − t) / c̄` ships by day `D`, `t` the build time and `c̄`
  the drawn ships' mean cost. Combat strength multiplies hull and ability strength.

One draw builds the game's fleet, the mock's and the sweeps' (236; `hh-sim battle sweep
--mixes` sets the draw's weights).

Bars (`the_bars_hold`, the three waves straight through with no repair): 3 of the start's ships fall in wave 1; 54 drawn from every type beat
the mothership on most seeds. The arrival's own
read (repair and production between waves): [scaffold.md](../scaffold.md), *Arrival*.

## The view

- **Build-up** (the panel opens on it; the game runs on behind). The fleet grows in place
  round Earth as the date runs from the opening year to the arrival (about 2200, [storyline.md](../storyline.md)), a year or five
  a second; ships join with a flash. Readouts: the date,
  the countdown, the fleet by type with what each does, the next ship. At the
  arrival "They are here", and battle is joined.
- **Mock controls**: presets (Early fleet, Act 2 fleet, End game), industry a day, combat
  strength, the opening year, the seed (also the draw's), the unlocked types (the start's, all, or one by one), the
  build-up's speed, hold, restart, To the arrival, and **Join battle**, which expands the
  panel to the takeover and freezes the game.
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

## The Space screen (225; reworked in 241 and 250)

`SpaceView.tsx` (cards), `spaceDraw.ts` (the field), a takeover; the game runs on behind.
First Contact's slides end on it; the `space` nav tile (from the career's first scout) and the
left column's swarm row open it. **The field** (241): one fixed, close framing of the scouts'
whole area round Earth, the Moon to its upper right, the picked art (`src/assets/space/`,
cut by `experiments/results/241_space_view_rework/cut_sprites.py`); it draws the engine's
`swarm` view tweened by a fractional day (display only): scouts drifting round their points
and darting with a trail, ships parked in rings at home, flying out, ringed round the scout
they fight with fire in their type's color, hull bars when hurt.

**The cards** (250, Matt's gravitas ruling, [rulings/battle.md](../rulings/battle.md)): a
column left of the field, each a big headline, one sentence and a **Breakdown** dropdown;
Earth's blue, the Swarm's red. Top down: **Countdown** (years to the arrival, the date; once
begun, the time to the next wave), **Earth concern** (its fill: "Earth builds warships with
N% of its industry"; dropdown: each source a day), **Earth industrial production** (output a
year; dropdown: industry by source and its multiplier), **Shipyards** (each keel: type,
progress, ETA at today's output; the fleet as art by type; dropdown: the open types, the next
keel), **Strength matchup** ("Our ships ×A · Swarm ×B", intel's rank, its bar and "+N a day
from K scouts"; dropdown: ship tech's rows and intel's sources) and **Scouts here** (hull,
status, time until each teleports away; dropdown: the scouts gone). Nothing on it is an
action. **Key beats** (`Beats.tsx`): a scout wave's coming, a wave closing, a launch and a
battle starting show a banner across the top of every view (about 6 s or a click, three at
most), from the engine's activity notes, dropped while a scene, story page or summary tells
the moment (252); the Space tile pulses while scouts are here.

**The arrival on this screen** (250): on a wave's day the app opens Space and the clock holds;
`ArrivalBattle` (embedded) replaces the cards with a slim strip (our ships by type, the
swarm's, the strength matchup, waves to come, the speed) and the fight takes the rest; at
the end a result banner with Continue (after a fall, on to its scene). Without the Space
tile (a cheat's arrival before any scout) it keeps the old panel. A wave the rules left
`unfinished` ends at its recorded tick, lost; behind a fall's fight and story the fallen
timeline's last day stays on screen (252).

## Integration (Matt's to decide, but where 216 and 225 set it)

The rules fight each arrival wave ([rules/arrival.md](../rules/arrival.md)) with the
timeline's own warships (each at its hull) against the swarm at its intel's strength, plus
intel's extra units, and keep its start and result (`WaveFight`, `TimelineEnd.battles`;
`hh-sim timelines` reports them). Enemy hull and fire are multiplied by that strength;
`configs/battle.json`'s `warships` block sets combat strength, the start's types and the
production draw's placeholder weights.

- **What feeds the fleet**: Earth industry's ship points a year (base plus Earth Tech's
  Industry) times Earth concern's fill (226), from timeline 1's first scout or a later
  timeline's first day ([rules/scouts.md](../rules/scouts.md)); each ship drawn from the
  open types, a track's own ships likelier as it advances.
- **What feeds combat strength**: the config's times Earth ship tech (250: Space-track rows,
  ×1.1 each, hull and fire; [rules/scouts.md](../rules/scouts.md)).
- **What opens the battle**: each arrival wave (216, 232), on the Space screen (250), joined
  at once, replaying the wave's record: a wave beaten, Continue goes back
  to the calendar; the fleet wiped out, on to the fall's scene and the timeline summary; the
  mothership destroyed, to the timeline summary.
- **What unlocks types**: Earth Tech's `ship` rows (232, [rules/earth_tech.md](../rules/earth_tech.md));
  Picket and Cutter from the start. The mock unlocks by its own checkboxes.
- **What a timeline keeps**: nothing; a fall wipes the fleet and intel.
- **What a loss costs**: the fall, the temporal reset ([rules/timeline.md](../rules/timeline.md)).
  The win ends the timeline too, the next in Act 3. How the opening year relates to the run: open.
