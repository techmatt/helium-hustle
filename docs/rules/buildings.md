# Buildings (module `economy`)

Split from [economy.md](economy.md) (269): what a building costs, buying, selling and
switching one off. Caps, working copies, the daily resolution and the params stay there.

## Rules

**Price.** (Cortex cuts to the curve's steps, its `cost_modifiers` and the talents' output and
upkeep keys: [cortex.md](cortex.md), *Effects*.) The next building of a type costs, per resource in its `cost`:
`cost × step ^ (owned − bonus) × (1 ÷ m)` (`step`: `cost_scaling` after the growth cuts, *Price growth* below) (`1 ÷ m` floored first), the last factor only for a building tagged
with an `ideology` axis (`m`, that axis's modifier, ideology.md: Recreation Dome, Launch Pad
and Arbitrage Engine Nationalist; Data Center and Battery Humanist; Research Lab and
Fabricator Rationalist), then rounded to whole units, halves up, tagged or not (Matt, 131 and
2026-11-27: what's shown is what's charged). Then each `building_cost_add` of research bought
this run that names the building adds its flat `value` (289: Grid Recalibration's 2,000
credits on each new Solar Panel, Fuel Cell Array and Fusion Plant; [research.md](research.md)),
after the growth, the factors and the rounding, the same on every copy and never multiplied;
copies already built are untouched, and the price hover lists it last ("+ 2000 (Grid
Recalibration)"). Land is not part of the price, so `m` never touches it. `bonus` counts free
buildings granted at run start, so they don't raise the price. Whole powers use `Fx::pow_int`
(see [the rounding rule](numbers.md#rounding)). A price past `Fx`'s range is shown as the maximum and is
never affordable.

**Buy** checks, in order: unlocked (its `requires` holds and, if an event enables it, that
event enabled it this run), under `max_count`, enough land (its `land`), no price over its
resource's cap (refused even if the stock covers it, so storage comes first, 267; the view's
`over_cap`), and every price resource on hand. It then pays the price and the land, and the new building is owned and
active. The price paid is added to the run's `paid` book for the type (per resource); a
purchase moves no ideology score (242, ideology.md). Starting buildings and run-start bonus buildings take no land.

**Energy in a price** (Matt, 2026-12-08; 300): the Smelter's first copy takes 25 energy, the
Superconductive Data Center's and Proving Grounds' 100, the Fusion Plant's 200, each growing
at the building's `cost_scaling` like its other costs. The cap rule above does the rest:
energy's cap (100, and 50 a Battery) bounds the copies, so a fifth Smelter (127) waits for a
Battery, as does a second Superconductive Data Center (150) or Proving Grounds (110). The energy comes out of
the stock; a program's `build` (step 6) pays it before buildings' upkeep (step 7).

A `requires` (on a building or command, [commands.md](commands.md)) is one of: `none`;
`building` (at least `count` owned); `quest` (the quest active now or completed in any run);
`quest_completed` (the quest completed in any run); `research` (bought this run); `flag`
(a career flag, a live project `flag` reward's ([projects-rewards.md](projects-rewards.md)) or a held Earth Tech `flag`); `project` (completed, [projects.md](projects.md)).

**Visible:** unlocked, or (for a building-count requirement only, and not event-gated) owned
in any run of the career. A locked card names what it needs (the view's `lock_reason`, 329):
"Needs research: …", "Needs N …", "Needs the project …", "Needs Earth Tech: …" (the row, or
its part, that sets the flag), or for an event-gated one "Opened by … this run".

**Rates a talent changes** (449). A building's `talent_rates` name a talent key, a resource and
`output` or `upkeep`: the key's sum is added to what each copy makes a day, or taken off its
upkeep (never below 0), before every factor (`economy::base_changes`). Passive Thermal
Regeneration: a Battery makes 2 energy a day. Cold Fabrication: a Fabricator uses 1 less.

**Sell.** A copy that took land (a bought one) goes first and refunds its `land` plus, per
resource in the type's `paid` book, `sell_refund_share` (0.5) × the average price paid
(`total ÷ bought copies owned`), lowering the total by that average (each resource only up to its cap): half what the copies
cost, never today's price, so a rank swing can't be farmed (not shown in the UI). Once only free copies remain (starting and run-start bonus buildings,
counted as `free`), one goes with no land back. Active is lowered only if it would exceed
owned (an idle copy goes first); bonus is lowered the same way, so selling a bought copy
lowers the next price. Starting buildings count toward the price (they are not `bonus`).
Selling never takes a type below its content `min_count`: 1 for the Solar Panel and the Data
Center (the last one can't be sold: the view's `sellable` and `sell_blocked`, the
`last_unsellable` message, the Sell buttons disabled with it as their hover), 0 for the rest.

**Price growth** (Matt, Dec 5; 269; the Ice Extractor's ×1.6 since 270, so ice runs short and
buying ice or propellant is a steady expense). A building's step per copy is `cost_scaling` less
the flat growth cuts done this run (`building_growth_cut` research effects, [research.md](research.md):
Modular Construction's), its growth above ×1 then cut by the Cortex's
`building_cost_growth_mult` ([cortex.md](cortex.md)): `1 + (cost_scaling − cuts − 1) × m`.
The flat cuts reach only a building whose `cost_scaling` is above `building_growth_floor`
(economy.md, *Params*) and that isn't once-only (`max_count` 1), and not one a cut's `except`
names (the Tachyon Condenser, Neodymium Mine and Dyson Foundry, Act 3+ placeholders until
designed: no cut and no floor). For a building they reach the step never goes below the floor. Reaching the floor is a
design bug, not a rule meant to bind: the test `growth_floor_never_reached` checks every such
building stays above it with every research cut and every Cortex growth cut at full rank at
once, and fails naming any that doesn't (none does now). The view's price hover shows the
step (`cost_math`).

**Switching off** (Matt, Dec 5; 269). Only a building with upkeep can run fewer than it
owns (`economy::pausable`): `set_active` below the count owned is refused for one with no
upkeep (the Solar Panel, Battery, Storage Depot, Microwave Receiver, Recreation Dome,
Lava-Tube Vault, Mass Driver and Meditation Garden), its card shows no run-fewer/run-more buttons (the view's `pausable`), and a
program's `run` line takes only buildings with upkeep ([programs-verbs.md](programs-verbs.md)).

**Once only.** A building with `max_count` 1 can't be bought while one is owned (*Buy*'s
`max_count`): the Microwave Receiver, an expensive building at a flat price (`cost_scaling` 1;
Matt, Dec 5).

**The Lava-Tube Vault** (Matt, Dec 5; 269; numbers from 277's read). A sealed stretch of lava
tube, opened by Earth Tech's Aerospace row 1, Lava-Tube Vault (its flag `lava_tube_vaults`).
Each raises every cap a Storage Depot raises by `times` (10) the Depot's own amount for it:
its content effect `store_as {building, times}`, resolved into plain `store` effects when
content loads (`Content::resolve_stores`), so it counts as storage everywhere a Depot's does
(working copies, `storage_cap_mult`). It costs credits and titanium, ×2.2 a copy (few, large Vaults, 277), takes no
land (it is underground) and has no upkeep, so it always runs. Why it exists: a Storage
Depot costs regolith against a regolith cap it raises, so without talents Depots stop at the
copy whose price passes the cap; the Vault lifts that ceiling with credits.

**Earth Tech's buildings** (Matt's grid, Dec 5; 271; numbers from 277's read where named; card
art since 275). Each is buildable while its row's flag is held ([earth_tech_rows.md](earth_tech_rows.md)).
**Regolith Electrolysis** (Industry R4): 2 land, ×1.5, makes 1.5 titanium and 1 propellant
a day for 8 energy and 3 regolith. **Superconductive Data Center** (Industry R7's pick): 2
land, ×1.5, 600 credits, 40 titanium, 20 circuits and 100 energy, 3 processors for 3 ice and 2
energy a day. **Fusion Plant** (Industry R11): 3 land, 60 energy a day for 1 Helium-3; its price
includes 200 energy, the ignition. **Mass Driver** (Aerospace R2): a segment of one
launcher, 6 land, ×1.3, credits, titanium and circuits ([shipments.md](shipments.md), *The Mass
Driver*). **Meditation Garden** (Society R2's pick, its Meditation Garden part): 2 land, 200 credits and 30 regolith, no upkeep;
each working one adds `dream_relief` to every Dream's relief, its price rising per copy ([dream.md](dream.md)).
**Fuel Cell Array** (Industry R1's pick, Electrochemistry's Fuel Cell Array part): 2 land, ×1.3 (Matt, Dec 16, with 100 credits and 10 circuits), 15 energy a day for 1 propellant;
Rich Fuel Mix research makes both ×1.5 ([research.md](research.md)).
