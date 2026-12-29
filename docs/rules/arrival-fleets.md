# Arrival: the ships, the mix and the odds (module `arrival`)

Part of the arrival's rules ([arrival.md](arrival.md): the waves, fleet strength, the record,
params): the three ship colors, what a mixed fleet is worth, what a ship costs and the shown
odds. Matt's rulings: [../rulings/battle-fleets.md](../rulings/battle-fleets.md). The rows are
`configs/battle.json`'s; **every number is a placeholder**.

## Three colors, light and heavy (542)

A ship's **color** is an Earth Tech track and its **size** is light or heavy; nothing else tells two
ships apart. Every ship of a size shares one `classes` row: price, build time, hull and fire.

| Color | Light, track row 3 | Heavy, track row 8 | Double damage to | Half damage to |
|---|---|---|---|---|
| Industry | Tender | Dreadnought | Monoliths | Drones |
| Aerospace | Hornet | Ranger | Lancers | Monoliths |
| Society | Cutter | Carrier | Drones | Lancers |
| none | Picket, Earth's starter | AEGIS (Aerospace's row 12) | - | - |

A color does normal damage to the third type, and a colorless ship to every type
(`colors.strong_damage`, `weak_damage`). An attack takes the types its ship does most damage to
first, then its kind's own order ([../ui/battle.md](../ui/battle.md)). The swarm's fire has no
color. The mothership, the Scout and the Surveyor are neutral: every color does normal damage.

**Every wave is about a third of each type** by strength, intel's extra units included
([arrival.md](arrival.md), *Patterns*), so each color meets one type it beats and one it is weak to.

## The mix (Matt, 542; `battle::Mix`)

**Every 2% a color falls short of a third of the fleet's strength costs 1% of its strength:**

`factor = 1 − mix_cost × Σ over colors of max(0, 1/3 − share)`, `mix_cost` ½

An even fleet fights at 100%, two even colors at 83%, one color at 67%. A colorless ship fills
every color's share by `neutral_fill` (a third) of what the same strength in even colors would,
so a fleet of Pickets or of AEGIS alone counts as one color does, 67%.

The factor multiplies the fleet's strength wherever it is shown or read: the Space screen, Armada's
`fleet_share`, the odds, the battle summary, the timeline's record. The battle itself never reads
it: there the mix is the damage table's own work, and the rule is its closed form. Played
fights at equal strength before the mix agree with it within about 4 points on average, and within
15 for any one fleet and wave:
[542's results](../../experiments/results/542_fleet_three_colors/README.md).

**The strip** (`view::fleet_mix`; Projects' Ships group, Space) counts Earth's ships and the
player's, and the ones Earth's yards have under construction, at their full strength. It names the
colors with the least share, none when the fleet is even or every color has as much.

## Ship costs

A ship's `cost` is Earth's price in ship points. A light costs its strength at one fixed rate; a
heavy costs 3 lights and is 3.6 as strong, so it is the better buy; the Picket costs
an eighth more than a light for its strength (Matt: noticeably worse value). AEGIS's is a
placeholder: Earth never builds one. What Earth builds: [production.md](production.md), *What Earth
builds*. The player's prices: [projects-ships.md](projects-ships.md).

## Odds (278, 281)

Matt's ruling ([../rulings/battle.md](../rulings/battle.md), *Odds*): an even fight (the
battle summary's ratio, Earth's strength over the wave's, 1.0) is about a coin flip and the
odds rise smoothly with the ratio; nothing wins by hidden luck (281: the spread is the
battle's own). `ratio_for_90` is the ratio the battle itself wins about 9 in 10, measured
and set to match, so the summary's odds are true: `arrival::win_odds(r) = r^k / (1 + r^k)`,
`k = ln 9 / ln ratio_for_90`. The odds are display only; no rule reads them.

**Why the battle spreads at all.** A fight is decided by its start (fleet, hulls, seed), but
the estimate is not exact: the ratio misses the fight by which colors the fleet holds (the mix rule
treats them alike), by hurt ships, by fleet size and by the battle seed's formation and targeting.
That error is the whole spread.
542's fit on played careers' fights: the even point sits at 1.04, 0.94 and 0.93 of waves 1, 2 and 3's
shown strength, so the odds read a little high on wave 1 and low on waves 2 and 3 near an even fight. The
threats are left alone (each wave's strength is Matt's), and at 545's three times stronger swarm the same fights read
within half a point of these.
