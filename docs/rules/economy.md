# Economy (module `economy`, variant `arc1`)

Resources, storage caps, buildings (buy, sell, set active), land, the daily building
production and the end-of-day clamp. Where each falls in the day: [the day](day.md). Prices and amounts are `Fx`; counts
(owned, active, land bought) are integers.

## Rules

**Resources.** Every content resource is held from the start of a run (0 unless
`starting_resources` says otherwise). Credits, science, land and processors have no cap.
A resource is **shown** (the view's `visible`; display only) if its content says always,
a building making it is owned or was in any run, a command making it was ever used (Buy
Propellant shows Propellant), or some is held now.

**Caps.** A capped resource's cap is its content `cap` plus the `store` effects of every
*working* building on it (per copy; see *Working copies*), times the modifier `storage_cap_mult`; energy's cap skips
`storage_cap_mult`. Boredom's cap is the boredom module's (`boredom.base_cap` plus working
Recreation Domes' `store`; see boredom.md).

**Over-cap stock** (267). A stock may sit above its cap, and never decays. Production
(buildings, commands, the cheat building) adds only up to the cap, judged at the clamp; a sold
building's refund as it lands (`GameState::add_upto`). One-off transfers add in full and may
push a stock over: starting resources and start-of-run talents (Head Start), pad switch
returns, quest, event and timeline grants. Energy and boredom keep a hard cap
(`economy::hard_capped`; energy, Matt's message 8643).

**Working copies.** A building's effects (`grant`, `store`, a Launch Pad's pad,
`remove_speculators`) come from its *working* copies: the active ones whose upkeep the last
building pass paid. A type that ran at `frac` in all leaves `active −
floor(active × frac)` copies unpaid until a later day's pass pays them, so a Data Center short
of energy costs its processor from the next day (production is scaled by `frac` the same day). A
Meditation Garden's effect goes by its effectiveness instead ([buildings.md](buildings.md)).

**Processors** are derived: after any building change (buy, sell, set active, a new run, a
pass that changes how many are unpaid) the processors resource is set to the sum of working
buildings' `grant` effects (1 per working Data Center, 3 per Cryo one) plus the
Cortex's `processors_add`; assignments are bounded by the active
ones' grants, paid or not (programs.md), less what CIPHER holds ([cipher.md](cipher.md)). Launch Pads owned and pads are matched
(shipments.md).

**Buildings** (prices, Chorus Tech's growth cut and its floor, buying, `requires`, selling,
switching off, the Lava-Tube Vault): [buildings.md](buildings.md).

**Land.** The next land purchase costs
`land_base_cost × step ^ land_bought × land_cost_mult × humanist`
credits and gives `land_per_purchase × land_gain_mult` land, rounded down (the Mining
Charter's ×1.25, 271; `economy::land_gain`, every land gain), where `step` is
1 + (`land_cost_scaling` − 1) × `land_cost_growth_mult` (`land_step`), and `humanist` the Humanist
rank's cut now (515; [ideology.md](ideology.md), *What a rank does*). The Charter's completion also grants a
quarter of the land owned that day ([projects-rewards.md](projects-rewards.md), `land_owned_add`). The land owned
(`economy::land_owned`: the free land plus the land under paid copies) is what ATLAS notices
and grows with (307). `land_bought` counts this run's purchases.

**Daily resolution** (who produces, who is paid and in what order on a short day): [upkeep.md](upkeep.md).

**Clamp** (end of the day, `economy::clamp`): what the cut would take of each stock (over
`economy::kept`) is read first. While a `sell_excess` project counts as completed (the Power Export
Treaty, energy at its reward's `credits`), all its resource's excess sells first (613), paid as income and counted in the day's credit rate
([projects-rewards.md](projects-rewards.md)): consumed, not lost (489). Then, while excess funding is on, the rest goes to open projects,
funded ones before the rest (299, `projects::fund_excess`: [projects-ships.md](projects-ships.md)). Then a stock over its cap is cut to the cap or to
what it held without today's production (`today.produced`), whichever is more; energy and
boredom to the cap. The cut is the day's overflow; every resource below zero (left by `upkeep_epsilon`) is
raised to zero.

**Breakdown** (display only, no rule reads it): every change to a resource in play (not
cheats, run setup, derived processors or the clamp's lift of a rounding dip) is recorded
under its source for the day (`today.flows`: each building type, each program, pad
loading and switch returns, launches, building and land purchases, sales, research,
projects, boredom growth, `command:<id>` boredom, and `cap`, what a cap cut). Player actions after a
tick count in that day. Who ran short is recorded too (`today.shorts`): a building type
that ended the day short, or a program line's run short of a cost (that run failed, fraction 0): the scarcest
input, the day's need, what there was of it and the fraction run. At each tick's
start the day folds into a rolling average, `avg += (day − avg) / k`, `k` the days folded
this run up to `flow_average_days` (`Run.flow_days`, counted from the first fold with a
flow: actions before the first tick are one): a source new to it enters at zero and one
absent from the day counts zero, so it is a true mean over the run's first `k` days (a
one-off 200 on day 30 reads 10); a step too small to move it lands on the day's value, so a quiet source
reaches zero and drops out. The view's `breakdown` lists both per resource, sources first; Energy's
programs, then buildings, come last, in the order they are paid, one that got none too (604).

**New run:** resources from `starting_resources` (energy 20 of its 100 cap: the bar climbs
from near-empty), buildings from `starting_buildings` (owned
and active, no land taken), then run-start bonus buildings from projects
([career.md](career.md)).

## Actions

| Action | Refused when |
|---|---|
| `buy {building}` | unknown id, locked, short of land, a price over its resource's cap, or can't afford the price |
| `sell {building}` | unknown id, none owned, or at its `min_count` (the last Solar Panel or Data Center) |
| `set_active {building, active}` | unknown id, `active` over the number owned, or under it for a building with no upkeep ([buildings.md](buildings.md)) |
| `buy_land` | credits short of the price, or the price is past `Fx`'s range |

A refused action changes nothing.

## Params

<!-- params:economy -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `starting_resources` | energy 20, land 30 | 0 to 1000000000 | Resources at the start of every run, by id. |
| `starting_buildings` | data_center 1, solar_panel 1 | 0 to 1000 | Buildings owned (and active) at the start of every run. |
| `land_base_cost` | 200 | 0 to 1000000000 | Credits for the first land purchase. |
| `land_cost_scaling` | 1.5 | 1 to 10 | Each land purchase multiplies the next one's price by this. |
| `building_growth_floor` | 1.1 | 1 to 10 | Chorus Tech's flat growth cut (Modular Construction) applies to buildings whose `cost_scaling` is above this, and never takes one below it. |
| `land_per_purchase` | 15 | 0 to 1000000 | Land gained per purchase. |
| `upkeep_epsilon` | 0.001 | 0 to 1 | A building pays full upkeep if short by no more than this. |
| `flow_average_days` | 20 | 1 to 1000 | Days in the resource breakdown's rolling average (display only). |
| `sell_refund_share` | 0.5 | 0 to 1 | Share of a type's average price paid that selling a bought copy refunds. |
| `days_per_year` | 365 | 1 to 100000 | Days in a player-facing year (dates; boredom's yearly escalation). |
<!-- /params -->

Dates show as years and days: day count `d` reads "Year ⌊d / days_per_year⌋ + 1, day
d mod days_per_year + 1" (day 0 is Year 1, day 1). From Act 2 every date shown (status
bar, Recent Activity, Stats, Retirement, the run summary) is the calendar's instead,
"2120, day 32" (297). State stores days.

## Content

`content/resources.json`: each resource's `cap` (null for none). `content/buildings.json`:
`category`, `ideology`, `requires`, `land`, `cost`, `cost_scaling`, `min_count` (the sell floor), `produces`,
`upkeep`, `effects` (`grant`, `store`, `store_as` resolved at load, buildings.md; `remove_speculators` for speculators.md) and
`output_modifiers`, and a `description` no rule reads: empty (the card shows no line) except
for flavor no stat or effect line carries (now only the Mass Driver's;
docs/rulings/ui-cards.md, *Building lines*). A new game opens with only the Solar Panel and Data Center buildable. The
Excavator needs no research, only the quest First Light completed once in the career. The
Smelter, Launch Pad and Storage Depot require research Basic Blueprints, and so does the
Refinery, with the quest First Shipment completed once in the career; the Battery, Fabricator and
Research Lab require Advanced Blueprints ([research.md](research.md); First Shipment needs the first
research, and its completion shows the second). The Recreation
Dome requires research Recreation Dome Blueprints, shown from the first retirement
([research.md](research.md)). Costs, land, output and upkeep:
[costs.md](costs.md).

Six resource ids are fixed in code (`economy.rs` constants), named by content rows:
`energy` (its cap skips `storage_cap_mult`; its output counts toward peak power),
`credits` (prices, payouts, credits earned), `land`, `processors` (assigned, not stocked),
`boredom` (its cap is the boredom module's) and `science` (research).

Port notes: [port-notes.md](port-notes.md#economy).
