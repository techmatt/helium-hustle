# Earth Tech's rows (module `earth_tech`)

What Earth Tech's rows do (split from [earth_tech.md](earth_tech.md) in 270, which holds the
tracks, growth, the row grid, track levers and what carries). The rows are
`content/earth_tech.json`, Matt's approved grid (Dec 5; 271); **every number is a
placeholder**. Matt's rulings: [../rulings/earth-tech-grid.md](../rulings/earth-tech-grid.md).

## The grid

Industry skips one row, the other tracks two (blank in the view). "Opens" a building, project or research: the
row's flag or `earth_tech` unlock makes it available while the row is held (a research shows
only then: `visible_when: earth_tech`). A row the design leaves unnamed shows an effect label.

| Row | Industry | Aerospace | Society | Fringe |
|---|---|---|---|---|
| 1 | Pick one (Electrochemistry): Fuel Cell Array (opens it) or Credits +5% (`credit_income_mult` ×1.05) | Lava-Tube Vault: opens it | Artificial Cognition: opens its project (shown from the start) | Pick one (First Results): Fringe Institute (opens its project) or Fringe Dividends (credits ×1.1) |
| 2 | Overclocking: opens Overclock Mining and Overclock Factories | Mass Driver: opens it | Pick one (Meditation Garden): Meditation Garden (opens it) or Fund −10% (`fund_cost_mult` ×0.9) | Scout Study: 0.2 science a day per scout alive |
| 3 | Tender-class | Momentum Tether: opens its research | Carrier-class | — |
| 4 | Regolith Electrolysis: opens it | Hornet-class | — | Bootstrap: opens its career project; once built, Theorize gives Insight: +0.05 a Theorize |
| 5 | Grid Recalibration: opens its research | Pick one: Heavy Lift (`cargo_capacity_mult` ×2) or Mass Driver energy −50% (`driver_energy_mult` ×0.5) | Broadcast Tower: opens its project; add-on Promote ×1.1 | — |
| 6 | Earth Grid Expansion: opens its project | — | The Fusion Accord: opens its project | Dream relief +50%, at twice the Helium-3: opens its research |
| 7 | Pick one: Superconductive Data Center (opens it) or Ice Extractors +25% (opens its research) | Lunar Laser Uplink: opens its project | — | Creative Frenzy: Research Labs ×1.25 while boredom is above 75% of its cap |
| 8 | Industry Axiom (Logic); add-on upkeep ×0.9 | Aerospace Axiom (Vigilance); add-on Load ×1.1 | Society Axiom (Serenity); add-on credits ×1.1 | Fringe Axiom I (Rhetoric); add-on energy ×1.1 |
| 9 | Dreadnought-class | Ranger-class | Ark-class | 100 starting science: opens its career project; once built, Research Labs ×1.1 |
| 10 | — | — | Lunar Land Grant: opens its project | Fringe Axiom II (Logistics); add-on titanium ×1.1 |
| 11 | Fusion Plant: opens it | Rapid Cycling: opens its research | Philanthropy Foundation: opens its project | Retirement gaps −40%: `gap_days_mult` ×0.6 |
| 12 | Total Mobilization: shipyard output ×1.5 | AEGIS Program: opens its project | Unity: `ideology_cross_mult` ×0.5 | Swarm Jammer: opens its project |

**What each opens.** Buildings ([buildings.md](buildings.md), *Earth Tech's buildings*):
the Fuel Cell Array, Lava-Tube Vault, Meditation Garden, Mass Driver
([shipments.md](shipments.md), *The Mass Driver*), Regolith Electrolysis, Superconductive Data
Center and Fusion Plant. Projects ([projects-rows.md](projects-rows.md)):
Artificial Cognition, Earth Grid Expansion (Buy Power's credits ×0.5), Lunar Laser Uplink (Sell
Cloud Compute's and Run Simulations' pay ×2), Broadcast Tower (every market's demand nudged
up a day), The Fusion Accord (Helium-3 demand ×1.5 at launch), Lunar Land Grant (land ×1.25),
Philanthropy Foundation (Fund ×0.5), the career projects Bootstrap and "100 starting science", the Fringe
Institute, AEGIS and the Swarm Jammer. Research ([research.md](research.md)): Grid
Recalibration (800 science: power plants ×1.15, each new one 2,000 credits more, flat), Rich Fuel
Mix (1,500 science, opened with Electrochemistry's Fuel Cell Array part: Fuel Cell Arrays ×1.5, 386), Ice Extractors
+25% (`ice_extractor_output_mult` ×1.25), Momentum Tether (`launch_fuel_mult` ×0.5: pad
launches burn half the propellant), Rapid Cycling (`shipment_credit_mult` ×1.2), Dream relief +50%
(`dream_relief_mult` ×1.5 and `dream_he3_mult` ×2).

**Effect kinds a row may hold** beyond modifiers, flags, ships and Axioms
([earth_tech.md](earth_tech.md), *Upgrades*): a modifier `when` a condition holds (271:
`boredom_above {share}` of the boredom cap; `project_completed {project}`,
Fringe R9's once-done rule; 293: `all {all}`, every one of a list, no shipped row's since
295); a row's `once_built {project, name, description}`, the name and description the view
shows once that project is completed (Fringe R4); `command_output_add {command, resource,
value}`, more output on each execution (Theorize's Insight, `programs::flows`), with the
same optional `when` (295: Fringe R4's `project_completed bootstrap`); `science_per_scout {value}`, science a
run day per swarm scout alive, under the source `scout_study` (in the run's day after the
speculator bursts, before the day's rate and clamp, so the funnel takes its share;
`earth_tech::scout_science`).

## Rows

**Axiom nodes** (Matt, Dec 5; 268, typed in 270, rows 8-11 since 271): five, one each in
Industry, Aerospace and Society and two in Fringe. Each held gives the Cortex one Axiom of the
branch its `axiom` effect names (`earth_tech::axioms`, added to the tree's:
[cortex.md](cortex.md)): each track's is the branch whose capstone boosts that track. It goes
with the timeline (a fall wipes it with the Cortex setup), and carries a placeholder bonus as
its add-on, never on its track's lever key (271).

**Overclocking** (Industry R2, 350; the price growth cut before, now Modular Construction's
research, [research.md](research.md)): its flag opens both overclock commands ([commands.md](commands.md)),
and holding it shows Overclock Boost (`visible_when: earth_tech`); none of them shows in Act 1.

**Capstones** (248): each track's row 12, hard to reach and strong. Industry's **Total
Mobilization**: `earth_production_mult` ×1.5 on shipyard output's ship points a year, at once
([production.md](production.md)). Aerospace's **AEGIS Program** and Fringe's **Swarm Jammer**
hold no effect of their own: each opens a global project whose unlock is the row held
(`earth_tech {tech}`; AEGIS's also needs Earth's Armada started, 299: it is in the Ships
group, [projects-ships.md](projects-ships.md)). **AEGIS** (a `ship` reward) puts one AEGIS, a battle config ship never
drawn (weight 0), into the timeline's fleet at completion, once; a lost one isn't rebuilt. The
**Swarm Jammer** (a `flag` reward, `swarm_jammer`) takes `jammer_intel_per_day` off swarm intel
every day while completed, never below 0 ([scouts.md](scouts.md), *Intel*). Society's
**Unity**: `ideology_cross_mult` ×0.5, so Fund lowers the other axes half as much while held
([ideology.md](ideology.md)).

**Fringe's first branch** (248): First Results, "Pick one" at Fringe's row 1. **Fringe
Institute** opens the Fringe Institute global project ([earth_tech.md](earth_tech.md), *Project
grants*); **Fringe Dividends** gives `credit_income_mult` ×1.1 on every credit the rules pay
(`attention::produce`, with the credit record's multiplier).

**The building picks** (289): Electrochemistry (Industry R1) and Meditation Garden (Society
R2) are each a "Pick one" that keeps the row's name: the part that opens the building
(Fuel Cell Array, sets `electrochemistry`; Meditation Garden, sets `meditation_garden`) or a
small bonus (Credits +5%; Fund −10%). The other building rows open theirs outright.

**Artificial Cognition** (Society R1, 271; row 1 since 289, so quest 2.2 doesn't wait on a late row): the Earth Tech tutorial. Its global project
([projects.md](projects.md)) unlocks while the row is held (no longer at quest 2.2's
activation); quest 2.2 points the player to the row and completes on the project, which opens
the Cortex for good. The row is `"shown": true`, named from the start.

**Fringe R9, "100 starting science"** (271): the row opens a `forever` project (a career's:
kept through every fall) whose reward is 100 science at the start of every run
(`starting_resources`); once that project is completed, the row's modifier holds instead
(`when: project_completed`): Research Labs ×1.1, and the project is no longer offered.

**Fringe R4, Bootstrap** (293; R4 since 295; `bootstrap_tech`): works as R9 does. The row opens the
`forever` project Bootstrap ([projects.md](projects.md)), whose `flag` reward `bootstrap`
opens the programming lines that run whole timelines and the startup program
([programs-verbs.md](programs-verbs.md)). Once that project is completed, for good, the row
is **Theorize gives Insight** (`once_built`): +0.05 Insight a Theorize
(`command_output_add`, `when: project_completed bootstrap`), and the project is no longer
offered. Until then that effect is unavailable. **Fringe R7, Creative Frenzy**
(`creative_frenzy`; plain since 295): Research Labs ×1.25 (`science_output_mult`) while
boredom is above 75% of its cap.
