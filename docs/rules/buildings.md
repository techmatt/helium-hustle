# Buildings (module `economy`)

Split from [economy.md](economy.md) (269): what a building costs, buying, selling and
switching one off. Caps, working copies, the daily resolution and the params stay there.

## Rules

**Price.** (Cortex cuts to the curve's steps, its `cost_modifiers` and the talents' output and
upkeep keys: [cortex.md](cortex.md), *Effects*.) The next building of a type costs, per resource in its `cost`:
`cost × step ^ (owned − bonus)` (`step`: `cost_scaling` after the growth cuts, *Price growth* below),
then rounded to whole units, halves up (Matt, 131 and
2026-11-27: what's shown is what's charged). No ideology rank moves it (515). Then each `building_cost_add` of research bought
this run that names the building adds its flat `value` (289: Grid Recalibration's 2,000
credits on each new Solar Panel, Fuel Cell Array and Fusion Plant; [research.md](research.md)),
after the growth, the factors and the rounding, the same on every copy and never multiplied;
copies already built are untouched, and the price hover lists it last ("+ 2000 (Grid
Recalibration)"). Land is not part of the price. `bonus` counts free
buildings granted at run start, so they don't raise the price. Whole powers use `Fx::pow_int`
(see [the rounding rule](numbers.md#rounding)). A price past `Fx`'s range is shown as the maximum and is
never affordable.

**Buy** checks, in order: unlocked (its `requires` holds and, if an event enables it, that
event enabled it this run), under `max_count`, enough land (its `land`), no price over its
resource's cap (refused even if the stock covers it, so storage comes first, 267; the view's
`over_cap`), and every price resource on hand. It then pays the price and the land, and the new building is owned and
active. The price paid is added to the run's `paid` book for the type (per resource); a
purchase moves no ideology score (242, ideology.md). Starting buildings and run-start bonus buildings take no land.

**Energy in a price** (Matt, 2026-12-08; 300): the Smelter, Cryo Data Center,
Proving Grounds and Fusion Plant take energy in their price ([costs.md](costs.md)), growing at the
building's `cost_scaling` like its other costs. The cap rule above does the rest:
energy's cap bounds the copies, so a later one waits for a Battery. The energy comes out of
the stock; a program's `build` (step 6) pays it before buildings' upkeep (step 7).

A `requires` (on a building or command, [commands.md](commands.md)) is one of: `none`;
`building` (at least `count` owned);
`quest_completed` (the quest completed in any run); `research` (bought this run); `flag`
(a career flag, a live project `flag` reward's ([projects-rewards.md](projects-rewards.md)) or a held Earth Tech `flag`);
`all_of` (`all`: two or more of the others, all of them met: the Refinery's; a reason names the first one not met).

**Visible:** unlocked, or (for a building-count requirement only, and not event-gated) owned
in any run of the career. A locked card names what it needs (the view's `lock_reason`, 329):
"Needs research: …", "Opens once <quest> is done", "Needs N …", "Needs Earth Tech: …" (the row, or
its part, that sets the flag), or for an event-gated one "Opened by … this run".

**Rates a talent changes** (449). A building's `talent_rates` name a talent key, a resource and
`output` or `upkeep`: the key's sum is added to what each copy makes a day, or taken off its
upkeep (never below 0), before every factor (`economy::base_changes`). Passive Thermal
Regeneration: a Battery makes 2 energy a day. Cold Fabrication: a Fabricator uses 1 less. A
Vigilance talent: a Proving Grounds makes 0.5 more Earth Tech, for the same energy (481).

**Sell.** A copy that took land (a bought one) goes first and refunds its `land` plus, per
resource in the type's `paid` book, `sell_refund_share` (0.5) × the average price paid
(`total ÷ bought copies owned`), lowering the total by that average (each resource only up to its cap): half what the copies
cost, never today's price (not shown in the UI). Once only free copies remain (starting and run-start bonus buildings,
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
(economy.md, *Params*), and not one a cut's `except`
names (the Tachyon Condenser, Neodymium Mine and Dyson Foundry, Act 3+ placeholders until
designed: no cut and no floor). For a building they reach the step never goes below the floor. Reaching the floor is a
design bug, not a rule meant to bind: the test `growth_floor_never_reached` checks every such
building stays above it with every research cut and every Cortex growth cut at full rank at
once, and fails naming any that doesn't (none does now). The view's price hover shows the
step (`cost_math`).

**Switching off** (Matt, Dec 5; 269). Only a building with upkeep can run fewer than it
owns (`economy::pausable`): `set_active` below the count owned is refused for one with no
upkeep (the Solar Panel, Battery, Storage Depot, Recreation Dome,
Lava-Tube Vault and Mass Driver), its card shows no run-fewer/run-more buttons (the view's `pausable`), and a
program's `run` line takes only buildings with upkeep ([programs-verbs.md](programs-verbs.md)).

**The Lava-Tube Vault** (Matt, Dec 5; 269; numbers Matt's, Dec 26; 513). A sealed stretch of lava
tube, opened by Earth Tech's Lava-Tube Vault row (its flag `lava_tube_vaults`).
Each raises every cap a Storage Depot raises by `times` (5) the Depot's own amount for it:
its content effect `store_as {building, times}`, resolved into plain `store` effects when
content loads (`Content::resolve_stores`), so it counts as storage everywhere a Depot's does
(working copies, `storage_cap_mult`). It costs credits and titanium, ×1.7 a copy, takes no
land (it is underground) and has no upkeep, so it always runs. Why it exists: a Storage
Depot costs regolith against a regolith cap it raises, so without talents Depots stop at the
copy whose price passes the cap; the Vault lifts that ceiling with credits.

**Earth Tech's buildings** (Matt's grid, Dec 5; 271; numbers from 277's read where named; card
art since 275). Each is buildable while its row's flag is held ([earth_tech_rows.md](earth_tech_rows.md)).
Numbers: [costs.md](costs.md). **Regolith Electrolysis** makes titanium and propellant
from regolith. **Cryo Data Center** gives 3 processors for ice and energy.
**Fusion Plant** makes energy from Helium-3; the energy in its price is the ignition.
**Mass Driver**: a segment of one launcher, no upkeep ([shipments.md](shipments.md), *The Mass
Driver*). **Meditation Garden** (its row's pick, the Meditation Garden part): each one owned adds `dream_relief` ×
the Gardens' effectiveness (below) to every Dream's relief ([dream.md](dream.md)); its upkeep is energy.
**Fuel Cell Array** (Electrochemistry's pick, its Fuel Cell Array part) makes energy from propellant;
Rich Fuel Mix research makes both ×1.5 ([research.md](research.md)).

**The Gardens' effectiveness** (Matt, Dec 30; 587; `dream::settle_gardens`). All Meditation Gardens share
one effectiveness, 0% to 100%, 100% as every run starts. Once a day, right after buildings have paid their
upkeep, it moves `garden_step` of the way toward the share of their energy that was paid: the Gardens on ×
the fraction of their upkeep the day paid, over the Gardens owned (3 of the 6 energy three need is 50%).
On a day whose share is within `garden_snap` of 100%, it becomes 100% once that close too. It doesn't move while none
is owned, and buying or selling one leaves it as it is. A Dream reads the percentage as it runs, so the one
settled the day before, and counts every Garden owned, on or off. Below 100% the Garden's card, its line of what one adds to a
Dream and Dream's relief hover show the percentage and which way the day ahead moves it; at 100% none does.
