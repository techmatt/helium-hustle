# Shipments (module `shipments`, variant `arc1`)

Launch pads turn stockpiled goods into credits: commands load cargo onto pads, a launch burns
propellant and pays by the good's demand ([demand.md](demand.md)). Loading and launching happen
when programs run their commands ([programs.md](programs.md)); a launched pad is **returning** for a while
after, neither loading nor launching, and its timer runs down later in the same day ([the day](day.md)).

## Rules

**Goods.** The tradeable goods are the keys of `base_values`, listed in content resource order
(Helium-3, Titanium, Circuit Boards, Propellant at baseline). A key that is not a content
resource, or an empty map, is a config load error.

**Pads.** There is one pad per Launch Pad owned (`launch_pad`), in purchase order. Each pad
holds a good or **No cargo**, a paused flag, its cargo and its return timer in days (`cooldown`). Whenever
buildings change, pads are matched to the count: a new pad has No cargo, empty and not returning, so
the player picks its good (`set_pad_good`); selling a Launch Pad drops the last pad, cargo and
all. A No-cargo pad is idle: Load skips it, it never holds cargo, and the `idle_pads` reading
counts it ([programs.md](programs.md)); a returning pad is not idle (below). A pad is **active** while its
index is below the number of working Launch Pads (active, upkeep paid:
[economy.md](economy.md)): switching Launch Pads off, or leaving their upkeep unpaid, idles
the last pads, which keep their cargo.

**Loading** (the Load Pads command; Matt, Dec 26; 513). One run is one **Load**: it has a Load's
cargo to place in all, whatever the number of pads. It goes to the active, unpaused pads with a
good that are not returning, in the loading-priority order of their goods, within a good the
fullest pad that isn't full first (ties by pad order), each taking

`take = min(what is left of the Load, pad capacity − cargo, stockpile − reserve)` (never below 0)

What doesn't fit a pad, or whose good has run out, goes on to the next, so nothing is wasted. A
line naming a good places its Load among that good's pads. Two processors on the line place two
Loads. The **reserve** (Matt, Dec 29; 561) is a program line's `above <N | N%>`: N of each good it loads, or
N% of that good's storage now; 0 without one. A good down to its reserve counts as run out.

A Load is `load_per_execution × cargo_capacity_mult` (`shipments::load_amount`). Bought research with a
`load_per_execution` effect replaces the config value (Shipping Efficiency: 5). So a full pad of
100 takes 20 Loads of 5 and returns in 20 days: one processor keeps two such pads busy.

**Can launch.** A pad can launch when it is active, not returning, it holds some cargo,
propellant on hand is at least its fuel: `fuel_per_pad × launch_fuel_mult`, and (405, Matt) the
energy on hand, counted at most to the energy cap (`energy_on_hand`), is at least
`energy_per_pad × launch_energy_mult` (Momentum Tether research halves both; 271, 513). The view's pad
`powered` says so; a full pad's card shows what is on hand against it in red, as for propellant, and one short of
it reads "Full: needs N energy" (a blocked pad, as one short of propellant).

**The Launch Pads command** launches, in pad order, every unpaused pad that can launch and holds a
full **pad capacity**: `pad_cargo_capacity` × `pad_capacity_mult` (the Cortex's), everywhere it is read
(`shipments::pad_capacity`); the pad card's hover breaks it down once something adds to it. Each launch burns its fuel and draws its energy before the next pad
is checked, so propellant or energy can run out partway through (a pad left keeps its cargo).

**A launch:**

1. Burns its fuel and draws its energy (405: the full amount, a partial manual launch too).
2. Pays `base_values[good] × demand × cargo × shipment_credit_mult` credits, the same in every
   act (489, Matt), at the good's
   demand now × completed projects' `demand_mult` for the
   good (the Fusion Accord's Helium-3 ×1.5, past the demand ceiling; `demand_at_launch`),
   times the credit factor every credit takes (the timeline's credit record and
   `credit_income_mult`, Fringe Dividends' among them, less ATLAS's Land tax; `income::credit_factor`). Each
   mark below reads those credits paid (297). **The run's first full launch** (Matt, 513), once
   quest 2.h Big Launch was done before the run began (`run.top_price`), sells at the quest's
   `first_full_launch` demand whatever the market's, speculators taking nothing; the rest still multiplies it. A part-full
   launch neither gets that nor uses it up. Until it is used, a pad's and the Mass Driver's
   full-launch pay show it, with its math.
3. Counts a shipment for the run, raises the run's best launch (the most credits one launch
   paid) and, if full, its best demand (which 2.h's `launch_demand` condition reads,
   [events-conditions.md](events-conditions.md)), adds the pay
   to the run's `trade_credits` (every launch's pay this run, which the `trade_credits`
   condition reads) and raises the good's
   best cargo (the most of it one launch carried this run, `best_cargo`, which the
   `launch_cargo` and `launch_full` conditions read; the pay, as credits earned, counts toward
   the speculators' next waves, [speculators.md](speculators.md)), empties the pad and sets it returning for `launch_cooldown × pad_return_mult` days (Rapid Cycling
   research, ×0.5; 513), whole days (it keeps its good).
   While a timeline runs (and Sandbox is off) it also adds the launch to the timeline's launches, weighted by how
   full the pad was (cargo over a full pad's, at most 1): shipments raise shipyard output
   (270, [production.md](production.md)). While the active quest is a `quest_launches` one
   (Feed the Shipyards), the same weight goes to the timeline's quest launches too (363,
   [events-conditions.md](events-conditions.md)).
4. Lowers the good's demand level ([demand.md](demand.md)) and adds the pay to its launch pay
   since the last wave, which splits the next one ([speculators.md](speculators.md)). Demand moves
   at once, so each launch of a good on one day pays less than the one before.
5. If the pad was full (cargo at least the pad capacity), by a
   program or by hand, takes the Cortex's `pad_launch_boredom_cut` (497) off boredom: flat, no
   multiplier, never below zero, tracked as `full_launch`. Not the Mass Driver's launches, and
   nothing in Sandbox. The pad's card says so while the talent works.
6. Checks the achievements: this launch's pay and good, then every other condition
   (cargo shipped today, shipments this run; [achievements.md](achievements.md)).

**Returning** (403, Matt's ruling, Dec 18). A pad is returning while its timer is above 0: Load
Pads skips it, so it stays empty, and it can't launch; it keeps its good (`set pads` can switch
it, the timer kept) and the `idle_pads` reading doesn't count it (an empty pad waiting is not a No-cargo pad); the
`returning_pads` reading counts it ([programs-readings.md](programs-readings.md)). At the end of
each day's commands (after projects drain), every pad's timer drops by 1, stopping at 0. A pad
launched by a program loads again its return days later. A manual launch between days
loses no day: the next tick's commands still see the full timer, so a program loads that pad
again only a day after that. The intent: one pad ships at most a pad's cargo
per timer plus its filling days, so shipping all a good makes takes several pads of it, about
`1 + rate × return days / pad capacity`.

**Loading priority** is an ordering of every tradeable good, reset to content order each run, set by hand or
by a program's `prioritize` line ([programs-verbs.md](programs-verbs.md)).
Load Pads serves pads in this order of their goods (within a good the fullest that isn't full, then pad order), so a
short stockpile goes to the higher-priority good's pads first; each pad still loads only its
own good. It doesn't pick a new pad's good (a new pad has No cargo).

**The Mass Driver** (Earth Tech, Aerospace; 271, reworked in 513). One launcher,
built in segments (the `mass_driver` building), carrying one good the player picks
(`set_mass_driver_good`; refused with no segment, a good not tradeable or one the active quest
holds pads off; switching to another good returns its cargo to the old good's stockpile). Each day
after the buildings' day every working segment does one free Load: a Load Pads run's amount
(`load_amount`, so all that raises a Load raises it) × working segments from the good's
stockpile, up to `driver_capacity`; once full it launches when the energy on hand, counted at most to the energy cap (so
Batteries hold the pulse; `energy_on_hand`), covers `driver_energy × driver_energy_mult` (Rapid Cycling halves it, 550), drawing that energy. No
processor, pad, propellant, upkeep or return wait; the launch pays and counts as a pad's (steps 2-4 and 6, a full launch for
the timeline, Big Launch and the first-launch price). On **No cargo** (`good` null, or a program's `set mass driver no cargo`) it neither loads nor launches and keeps
what is aboard (`Driver.stopped`): picking the same good goes on from there. The view's `mass_driver` and the Launch Pads panel show it. Selling the last
segment returns the cargo aboard to its good's stockpile, which may pass the cap
(`shipments::driver_sold`, 290). A new run empties it and clears its good.

**A new run** starts with fresh pads (one per Launch Pad the run starts with, No cargo, empty,
unpaused, not returning) and the default loading priority.

## Actions

- **`launch { pad }`**: launches that pad now. Works on a paused pad and on one that is not
  full. Illegal if there is no such pad, or it can't launch (inactive, returning, empty,
  propellant below its fuel, or energy on hand below its energy).
- **`set_pad_good { pad, good }`**: sets the good a pad carries; `good` null returns it to
  No cargo. Illegal if the good is not tradeable, the pad doesn't exist, or the active
  quest's `pad_goods` list doesn't name the good (First Shipment allows only Titanium;
  a pad already on another good keeps it; the view's `pad_goods` lists the goods a pad may
  be set to now, [events.md](events.md)); setting the same
  choice again does nothing. A loaded pad
  switching goods (or to No cargo) returns all its cargo to that good's stockpile, past its
  cap if need be (267, economy.md, *Over-cap stock*).
- **`set_pad_paused { pad, paused }`**: pauses or resumes a pad. A paused pad keeps its good
  and cargo; Load Pads and Launch Pads skip it. Illegal only for a missing pad.
- **`set_loading_priority { goods }`**: replaces the loading priority. Illegal unless the list
  holds every tradeable good exactly once.
- **`set_mass_driver_good { good }`**: the Mass Driver's good, or null for No cargo (*The Mass Driver*).

Pad indices are 0-based. The commands Load Pads and Launch Pads (393)
run through programs, on every pad or one good's (`load pads [good] [above N | N%]`,
[programs-pads.md](programs-pads.md)); they need their full cost to run (Load
Pads costs energy; Launch Pads has no cost of its own, the propellant is the launch's). The
Launch Pads command is locked until the quest Full Load is completed
(`requires: quest_completed`, [commands.md](commands.md)); before then a pad launches by hand (`launch`, from its card), which First Shipment (one launch
carrying 20 titanium) and Full Load (a full pad of He-3) teach.

## Params

<!-- params:shipments -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `base_values` | circuits 31.5, he3 21, propellant 8.4, titanium 12.6 | 0 to 1000000 | The tradeable goods and each one's credits per unit at demand 1. |
| `pad_cargo_capacity` | 100 | 1 to 1000000 | Cargo a pad holds when full. |
| `fuel_per_pad` | 16 | 0 to 1000000 | Propellant burned per launch. |
| `energy_per_pad` | 50 | 0 to 1000000 | Energy one pad launch draws, before `launch_energy_mult` (Matt, Dec 18). |
| `load_per_execution` | 4 | 0 to 1000000 | Cargo one Load places, before research. |
| `launch_cooldown` | 20 | 0 to 100000 | Days a pad is returning after a launch, before pad_return_mult: it neither loads nor launches. |
| `driver_capacity` | 200 | 1 to 1000000 | Cargo the Mass Driver launches at once. |
| `driver_energy` | 200 | 0 to 1000000 | Energy one Mass Driver launch draws, before `driver_energy_mult`. |
<!-- /params -->

Modifiers read ([modifiers.md](modifiers.md)): `launch_fuel_mult` and `launch_energy_mult`
(Momentum Tether), `pad_return_mult` and `driver_energy_mult` (Rapid Cycling), `cargo_capacity_mult` (Earth Tech's Heavy Lift and the Aerospace Axiom's add-on),
`shipment_credit_mult` (the Cortex's talents, [cortex.md](cortex.md); Rapid Cycling; Aerospace's Launch pay pick),
`pad_capacity_mult` (the Cortex's).

## Content

- `content/buildings.json`: `launch_pad` (one pad each). `content/commands.json`: `load_pads`
  (effect `load_pads`), `launch_pads` (effect `launch_full_pads`).
- `content/research.json`: rows with a `load_per_execution` effect (`shipping_efficiency`).
- Fixed ids in code (`shipments.rs` constants): buildings `launch_pad` (one pad per copy)
  and `mass_driver`, and resource `propellant` (the fuel a launch burns).

## Port notes

- Conflict: load per execution was 5 in both the command effect and `game_config`; the engine
  keeps one home, the config's `load_per_execution`.
- Ruling (Matt, Dec 18; revision 155): the launch cooldown is a return timer, blocking loading
  as well as launching (the handoff's 10-day launch-only cooldown before); its days
  (revision 209) and the pad's capacity (revision 215) are Matt's numbers (Dec 26).
- Candidate: a manual launch needs only some cargo (not a full pad) and fuel, and works on a
  paused pad.
- Ruling (revision 4; 267): a loaded pad may switch goods; its cargo returns to the stockpile,
  past the cap if need be (an unload is a one-off transfer).
- Ruling (Matt, 2026-11-23; revision 22): players must learn to pick a pad's cargo, so a new
  pad, and every pad a run starts with, has No cargo; the quest First Shipment teaches it.
- Candidate: `shipment_completed` events and the shipments-this-run achievement count this
  run's shipments.
