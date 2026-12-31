# The buildings' day: production and upkeep (module `economy`)

Split from [economy.md](economy.md) (618; resources, caps, working copies, land, the clamp): what a day's
buildings make, who is paid its upkeep, and in what order on a day short of something. In code:
`economy/upkeep.rs`.

## Rules

**Daily resolution**, each building type's active copies together, in two stages around the programs ([the day](day.md)): first the
types that take no upkeep (`produce_free`: Solar Panels, and Batteries once a talent makes
them produce), then programs run and pay, then
the types that take upkeep (`resolve`, in `economy/upkeep.rs`) on what is left. So programs are paid before any
building's upkeep, from the stock and the upkeep-free production; energy an upkeep
building makes (Fuel Cell) reaches programs the next day, through the stock. Each stage:

1. Each type's production is `produces × active × output factor` (`produces` plus any live
   research `building_output_add` naming it and the talents' `talent_rates`, [buildings.md](buildings.md), *Rates a talent changes*; then × any `building_scale`, [research.md](research.md)), where the output factor is
   the overclock factor for its `category` (commands.md) times each of its
   `output_modifiers` and of its resource's (for regolith, also 1 less ATLAS's Lunar fracking:
   [atlas.md](atlas.md), *Effects*). Its upkeep is `upkeep × active × building_upkeep_mult`,
   Energy's also × `building_energy_upkeep_mult`, every other good's × the same overclock factor
   (`economy::upkeep_overclock`, 577)
   (`upkeep` less the talents' cut, never below 0, × any `building_scale` naming it).
2. A type whose every product is at or over its cap is marked `output_capped` for the day; it
   still pays and produces.
3. **A day with enough:** full passes over the types in content order. Each pending type whose every
   upkeep resource has at least `need − upkeep_epsilon` pays its upkeep and adds its production;
   passes repeat while one succeeds, so a later type can feed an earlier one. If that pays every type
   (tried on the amounts first), it is the day.
4. **A short day** (604) goes by the rows of `content/upkeep_order.json`, for every upkeep resource
   alike, each row settled before the next is paid. A row takes full passes, then each type
   still short, in order, runs at `frac` = the least of `max(held, 0) / owed` over its upkeep,
   paying and producing that share of what is left of its day; after each that moved anything the
   row starts over. Once it is settled, the rows so far are asked again from the first, until none
   can take more: Fusion Plants get the day's Helium-3, Regolith Electrolysis the day's regolith,
   before the next row is paid. A type's second and later partial runs need more than
   `upkeep_epsilon` of each input. One that ends the day short is marked `input_starved`.

| Row | Paid in this order |
|---|---|
| 1 | Electrolysis Plant, Regolith Electrolysis, Fuel Cell Array, Fusion Plant, Ice Extractor |
| 2 | Data Center, Cryo Data Center |
| 3 | Excavator, Launch Pad |
| 4 | Smelter, Refinery |
| 5 | Research Lab, Arbitrage Engine, Proving Grounds, Meditation Garden |
| 6 | Fabricator |

The Ice Extractor is last in row 1 so that the Electrolysis Plants get the little energy there is
once some ice is held; first, it would take it all every day. A Fuel Cell chain so restarts from any
energy programs leave; only programs that take all of each day's energy keep it off. One on Fusion Plants
with no Helium-3 held needs enough for rows 1 to 3 before its Refineries: with less it stays down until a program is paused or energy bought (Matt: no special row for it).

Energy produced by buildings in the day (gross) updates the run's peak energy (the career's
`peak_power` takes it at retirement, [career.md](career.md)).

## Content

`content/upkeep_order.json`: the pay order's rows (`row`, `buildings`), every building with upkeep in one, once
(checked at load). It orders nothing else: the Buildings page and other lists keep `buildings.json`'s.
