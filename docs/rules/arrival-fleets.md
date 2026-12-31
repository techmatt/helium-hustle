# Arrival: the ships and fleet strength by color (module `arrival`)

Part of the arrival's rules ([arrival.md](arrival.md): the waves, fleet strength, the record,
params): the three ship colors, a fleet's strength by color, what a ship costs and the strength a
fleet has left after a wave. Matt's rulings: [../rulings/battle-fleets.md](../rulings/battle-fleets.md). The rows are
`configs/battle.json`'s; **every number is a placeholder**.

## Three colors, light and heavy (542)

A ship's **color** is an Earth Tech track and its **size** is light or heavy; nothing else tells two
ships apart. Every ship of a size shares one `classes` row: price, build time, hull and fire.

| Color | Light, track row 3 | Heavy, track row 8 | Double damage to | Half damage to |
|---|---|---|---|---|
| Industry | Tender | Dreadnought | Monoliths | Shards |
| Aerospace | Hornet | Ranger | Lancers | Monoliths |
| Society | Cutter | Carrier | Shards | Lancers |
| none | Picket, Earth's starter | AEGIS (Aerospace's row 12) | - | - |

A color does normal damage to the third type, and a colorless ship to every type
(`colors.strong_damage`, `weak_damage`). An attack takes the types its ship does most damage to
first, then its kind's own order ([../ui/battle.md](../ui/battle.md)). The swarm's fire has no
color. The mothership, the Scout and the Surveyor are neutral: every color does normal damage.

**Every wave is about a third of each type** by strength, at any intel rank
([arrival.md](arrival.md), *Patterns*), so each color meets one type it beats and one it is weak to.

## Strength by color (Matt, 542, 555; `battle::Mix`)

A fleet has a strength in each color and **one combined strength**, the only one a rule reads:

`S = ((I^p + A^p + C^p) / 3)^(1/p)`, `p` = `colors.mix_power`, 2/3

A color's strength is 3 times its ships' summed strength, so an even fleet of strength 100 reads
100, 100, 100 and combines to 100, exactly the sum of its ships. Off even the same ships are worth less:
150, 150, 0 combines to 82; 200, 100, 0 to 80; 300, 0, 0 to 58. No color is special. The mean takes a
weight a color (`math::soft_mean`), all a third now, so a wave that isn't an even mix could weigh them.

A **colorless ship** counts `colors.neutral_strength` (0.62) of its strength, spread evenly over the
three colors: a fleet of Pickets or AEGIS alone reads 62 for 100.

The combined strength is the fleet's strength wherever it is shown or read: the Space screen, Busy Skies'
`fleet_share`, the battle summary, the timeline's record, Overwhelming Force. The battle itself never
reads it: there a mix is the damage table's own work, and this is a closed form of it. Played, 100 of
strength in two colors was worth 74 to 87 (shown 82), in one color 56 to 73 (shown 58), Pickets 62:
[555's results](../../experiments/results/555_fleet_strength_and_battle_view/README.md).

**The strip** (`view::fleet_mix`; Projects' Ships group, and Space's Strength matchup card) counts Earth's ships and the
player's, and the ones Earth's yards have under construction, at their full strength. It names the
colors with the least strength, none when the fleet is even or every color has as much.

## Ship costs

A ship's `cost` is Earth's price in ship points. A light costs its strength at one fixed rate; a
heavy costs 3 lights and is 3.6 as strong, so it is the better buy; the Picket costs
an eighth more than a light for its strength (Matt: noticeably worse value). AEGIS's is a
placeholder: Earth never builds one. What Earth builds: [production.md](production.md), *What Earth
builds*. The player's prices: [projects-ships.md](projects-ships.md).

## Strength left after a wave (Matt, 555)

No odds are shown. The estimate is what a fleet of strength `F` has left after a wave of `W`:

`left = (F^e − W^e)^(1/e)`, 0 when `W` is as large; `e` = `left_power`, 2.4

(`arrival::strength_left`). 2 is the square law; on played fights with even fleets it read up to 15% of the
fleet too low, so one exponent was fitted. It still reads high for a narrow win (1.1 times the wave),
most on wave 1. **Into the next wave** (`strength_mended`): the gap mends `wave_gap_repairs` of a hull, and strength goes
by √hull, so what is left grows by half that share, never past the fleet before the fight. Ships that
launch in the gap aren't counted.

**In words** (`arrival::looks`), by `F / W`: a **clear win** from `looks_clear` (1.25), **likely lost** under
`looks_lost` (0.95), **too close to call** between. On the waves before 559, of 296 fleets tried, even or not, every one that read a clear win won
all of its fights with no intel. A given ratio means the same at any intel rank, though a rank raises `W` and so can change a fleet's word
(599: the even point at ranks 2 and 4 within 0.1% of rank 0's). Display only: no rule reads the estimate or its word.

**Why the estimate is not exact.** A fight is decided by its start (fleet, hulls, seed; no hidden luck,
281), and the ratio misses which colors the fleet holds (each is worth a little more or less than the others), hurt
ships, fleet size and the battle seed's formation and targeting. The even point is near each wave's shown strength, not on it: a little over it on wave 1,
whose threat stays as it is (Matt, 559). The played points: [../scaffold-battle.md](../scaffold-battle.md), *The three waves*.

**The battle ahead** (`view::battle_ahead`; [../ui/space.md](../ui/space.md), *The battle ahead*), from
timeline 2: the fleet at Earth today by color, and each wave met in any timeline (`arrival::met`) at today's
intel, the fleet carried through each. A wave never met gives nothing but its number.
