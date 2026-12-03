# Space battle (mock)

A **mock**, built to see whether a cheap battle model carries a picture worth watching. The
engine has no battle system: this is a client-side takeover behind cheats, on a placeholder
model and placeholder shapes (`web/src/ui/battleModel.ts`, view `BattleView.tsx`; ruling:
[rulings/ui-views.md](../rulings/ui-views.md)). Nothing is wired into the game: no rules,
content, save data or sim player. Options → Debug → Cheats → **Space battle** opens it.

## Matt's rulings (2026-12-02)

- Enemies come in **waves**; the **mothership comes in about wave 5**, and destroying it wins.
- **One loss condition: humanity's forces reach zero.** Earth falls as the consequence.
- A **forced takeover on its own clock**: about 10 battle ticks a second, about 5 seconds
  between waves; fast and deadly. The base is frozen while it plays.
- **The player does nothing important once battle is joined.** What humanity has when it
  starts decides it: forces, firepower, and repair between waves.
- The model is **a graph**: each unit attacks some subset of the other side, longer-ranged
  units covering a wider area. Cheap to simulate, mapping to a 2D picture: Earth at the
  centre, the Moon orbiting, stationary defenses, ships with basic behaviors, swarm units
  coming in.

## The model (placeholder)

A pure, seeded function of the starting forces (`newBattle`, then `stepBattle` once a tick;
`playBattle` plays a whole battle without the view). The view only animates its states: each
unit drawn is a model unit, so the losses shown are the losses computed.

- **The grid.** Space round Earth is a few rings, each cut into angular sectors; every unit
  sits in one cell. A grid step is one ring in or out or one sector round.
- **Reach.** A unit's reach is the cells within its range in grid steps: range 0 is its own
  cell. This is the graph: a unit attacks every enemy in its reach.
- **Fire.** Each tick every unit with an enemy in reach spends its tick of damage on them, by
  one of two rules (a config variant, `fire`; the MOCK strip switches it):
  - **Focus** (the default): all of it on one target, the weakest in reach not already
    doomed by the fire aimed before it this tick (all doomed: the one with least hull left).
    A swarm thins one by one.
  - **Split** (the prompt's placeholder): evenly over every enemy in reach. It reads badly: a
    crowd's hull falls together, so a swarm loses almost nobody until it all dies at once,
    and the default fall read "0% of the wave destroyed".
  Damage is simultaneous: all of a tick's fire lands, then the dead are removed. Humanity's
  damage is multiplied by its firepower.
- **Movement.** Humanity's ships hold while anything is in reach and otherwise step toward the
  nearest enemy cell, going round before out (with no enemy left they go home). Enemies keep
  closing, firing as they come, until they sit on top of a target: nothing outranges the
  defense for good. Movers update cell counts as they go, so two never pass through each
  other. The Moon steps one sector round its orbit on its own clock.
- **Waves.** Each wave enters the outer ring at a few sectors drawn from the seed, more
  sectors in later waves; each enemy's first move is staggered by a seeded draw, so a swarm
  streams in. Those are the only random draws, all as a wave arrives. The next wave comes a short gap after the current
  one is cleared, or after a longer cap if it is not (then it lands on top of the survivors).
  The last wave brings the mothership.
- **Repair.** When a wave is cleared, each survivor gets back the repair share of its lost
  hull. The destroyed stay destroyed.
- **The end.** Humanity's units all gone: lost, Earth falls (checked first, so a last stand
  that takes the mothership with it is still a loss). Otherwise the mothership destroyed: won.

### Unit types the model needed

| Unit | Side | Reach | Moves | Role |
|---|---|---|---|---|
| Station | humanity | 1 | never | the fixed defense in low orbit, spread evenly round Earth |
| Moon base | humanity | 2 | with the Moon | the one long-ranged defender; its reach sweeps round as the Moon orbits |
| Frigate | humanity | 0 | to the nearest enemy | the only mobile defense: meets the swarm where it lands |
| Drone | enemy | 0 | inward | the swarm: weak, many, the count that frightens |
| Lancer | enemy | 1 | inward, slow | from wave 2: outranges a frigate, so the swarm isn't all point-blank |
| Mothership | enemy | 2 | inward, slowest | one large long-ranged unit; destroying it wins |

Every number (hull, damage a second, range, ticks a move, wave sizes, gaps) is a placeholder
in `BATTLE_PLACEHOLDER`, and the default forces in `DEFAULT_START`: picked so the default
falls on an early wave and about four times its stations and frigates at 1.5 firepower (the
Strong preset) beat the mothership on most seeds.

### The even-spread relation

Humanity's damage a tick is `D = Σ fᵢ · [reach i holds an enemy] = F · e`: total firepower
`F` times `e`, the share of that firepower with an enemy in reach. With units spread evenly
and the enemy filling a share `s` of the cells, a point-blank force has `e = s`: total
firepower times the share of the enemy's cells it covers. Reach widens the cover: a unit
reaching `k` cells has `e = 1 − (1 − s)^k` for enemy cells scattered at random, close to
`k · s` while the enemy is sparse and 1 once every reach holds an enemy. The fire rule only
decides where `D` lands (split: `fᵢ / nᵢ` on each of the `nᵢ` enemies in reach; focus: `fᵢ`
on one), not how much there is; focus wastes some on overkill. The same holds for the
enemy's fire. `web/scripts/unit.mjs` checks `D = F · k/12` under both rules for twelve
point-blank stations with the enemy in `k` of twelve sectors; the view's readout shows `D`,
`F` and `e` live.

## The view

- **The field.** Earth at the centre, the rings and sector seams faint, the Moon's orbit
  dotted. Stations are blue squares, the Moon a grey disc with a base, frigates pale
  triangles, drones red dots, lancers orange diamonds, the mothership a red hexagon with a
  pulsing core. Damaged units show a hull bar (drones fade instead); the mothership's bar
  always shows. Units glide between
  cells at their move speed; the dead burst. The inner rings are drawn wider so a swarm on
  a short inner arc still spreads out, and a crowded cell shows its enemy count.
- **Reach on screen.** Each firing unit draws one beam a tick: to its target under focus; under
  split to a different one of its targets each tick, so it flickers over the crowd. Beam width is reach:
  point-blank sparks, mid beams, long glowing lances (the Moon's; the mothership's thick and
  amber). Pointing at a unit outlines its reach cells and says what it is hitting.
- **Readouts** (right): wave N of 5 (tagged at the mothership's), the share of the current
  wave destroyed, the next wave's size and countdown, humanity's forces left of those it
  started with and the enemy on the field by type, each with its reach, and the damage dealt
  against the firepower (the relation above). A wave arrives under a banner with its size.
- **The fall.** Earth turns red, the field reddens at its edge, and a panel gives the wave
  reached and the share of it destroyed, and how many of earlier waves are still up (a wave
  not cleared in time is still there when the next lands). A win shows the mothership destroyed and the time.
- **Mock controls** (a MOCK strip): stations, frigates, the Moon base, firepower, repair, a
  seed, the fire rule, Default and Strong presets, restart, pause, and 1×/2×/4×. A change restarts the
  battle. The game pauses while the view is open (the speed buttons and Space can't resume
  it) and resumes at the speed it had on close. The autopilot is not held.

## Not built

The battle's place in Act 2 (when it fires, what it reads from the base), a real source of
starting forces (the view takes a `BattleSource`, today the mock controls), any player choice
before battle, the model in `hh-core` (it would move to `Fx` and a config), and a sim
player's call to `playBattle`.
