# Earth Tech's rows (module `earth_tech`)

What Earth Tech's rows do (split from [earth_tech.md](earth_tech.md) in 270, which holds the
tracks, growth, the row grid, track levers and what carries). The rows are
`content/earth_tech.json`, Matt's approved grid (Dec 5; 271). Matt's rulings: [../rulings/earth-tech-grid.md](../rulings/earth-tech-grid.md).

## The grid

The rows, what each opens or gives, the add-ons, "Pick one" parts, empty slots and costs, generated
from content: [../tables/earth-tech.md](../tables/earth-tech.md) (the grid, the levers) and its two
row pages. "Opens" a building, commands, a project or research: the row's flag or `earth_tech`
unlock makes it available while the row is held (a research shows only then: `visible_when:
earth_tech`). A row the design leaves unnamed shows an effect label.

**Keys added for the grid** (271; the values are content's): `run_simulations_credit_mult` (Run Simulations' pay), `dream_he3_mult` (Dream's Helium-3:
[dream.md](dream.md)), `launch_fuel_mult`, `launch_energy_mult` and `pad_return_mult` (513; a pad
launch's propellant and energy, and the days it returns), `driver_energy_mult` (550; a Mass Driver launch's energy: [shipments.md](shipments.md)), `ice_extractor_output_mult`,
`land_gain_mult` (every land gain: [economy.md](economy.md)), `gap_days_mult` (the retirement
gap's length: [career.md](career.md)). The other keys rows use: [modifiers.md](modifiers.md).

**Effect kinds a row may hold** beyond modifiers, flags, ships and Axioms
([earth_tech.md](earth_tech.md), *Upgrades*): a modifier `when` a condition holds (271:
`boredom_above {share}` of the boredom cap; `project_completed {project}`,
Lasting research's once-done rule; 293: `all {all}`, every one of a list, no shipped row's since
295); `command_output_add {command, resource,
value}`, more output on each execution (Theorize's Insight, `programs::flows`); `science_per_scout {value}`, science a
run day per swarm scout alive, under the source `scout_study` (in the run's day after the
speculators' countdown, before Earth's share is sent and the day's rate and clamp, so the funnel counts it;
`earth_tech::scout_science`); `talent_points {amount}` (513), talent points while the row is held
(`earth_tech::talent_points`, in `cortex::points`).

## Rows

Which row each is on: [../tables/earth-tech.md](../tables/earth-tech.md), generated. Name a row in
docs and comments, never by its number (550 swapped two).

**Axiom nodes** (Matt, Dec 5; 268, typed in 270; one a track, Fringe two). Each held gives the Cortex one Axiom of the
branch its `axiom` effect names (`earth_tech::axioms`, added to the tree's:
[cortex.md](cortex.md)): each track's is the branch whose capstone boosts that track. Each also
gives one talent point while held (Matt, Dec 26; 513), which the Cortex's points tooltip names. Both go
with the timeline (a fall wipes them with the Cortex setup). Each node also carries a placeholder bonus as its add-on, never on its track's lever key (271).

**Overclocking** (Industry, 350; the price growth cut before, now Modular Construction's
research, [research.md](research.md)): its flag opens both overclock commands ([commands.md](commands.md)),
and holding it shows Overclock Boost (`visible_when: earth_tech`); none of them shows in Act 1.

**Capstones** (248): each track's last row, hard to reach and strong. Industry's **Total
Mobilization**: `earth_production_mult` on shipyard output's ship points a year, at once
([production.md](production.md)). Aerospace's **AEGIS Program** and Fringe's **Swarm Jammer**
hold no effect of their own: each opens a global project whose unlock is the row held
(`earth_tech {tech}`; AEGIS's also needs a timeline to have ended, 602: it is in the Ships
group, [projects-ships.md](projects-ships.md)). **AEGIS** (a `ship` reward) puts one AEGIS, a battle config ship Earth
never builds, into the timeline's fleet at completion, once; a lost one isn't rebuilt. The
**Swarm Jammer** (a `flag` reward, `swarm_jammer`) takes `jammer_intel_per_day` off swarm intel
every day while completed, never below 0 ([scouts.md](scouts.md), *Intel*). Society's
**Unity**: `ideology_cross_mult`, so Fund lowers the other axes less while held
([ideology.md](ideology.md)).

**Fringe's first branch** (248): First Results, "Pick one" at Fringe's first row. **Fringe
Institute** opens the Fringe Institute global project ([earth_tech.md](earth_tech.md), *Project
grants*); **Fringe Dividends** gives `credit_income_mult` on every credit the rules pay
(`income::produce`, with the credit record's multiplier).

**The building picks** (289): Electrochemistry (Industry) and Meditation Garden
(Society) are each a "Pick one" that keeps the row's name: the part that opens the building (by its flag,
`electrochemistry` or `meditation_garden`) or a bonus: 20% less building energy upkeep
(`building_energy_upkeep_mult`), or 15% more ideology from every Fund (`ideology_gain_mult`). Every
other building row opens its own outright.

**Earth Grid Expansion** (Aerospace; 513): its flag (`buy_energy`) opens the Buy Energy command, and the row held
offers the **Microwave Receiver** project, which replaces Buy Energy with a better one
(`replace_command`: [projects-rewards.md](projects-rewards.md)).

**The Broadcast Tower** (Society): its project's `demand_nudge` is said as what it does to the
level a market rests at. Drift takes `level_drift` of the gap to `rest_level` each day, so adding
`amount` a day is the same as resting at `rest_level + amount ÷ level_drift`
(`demand::nudged_rest`; a test plays both): the card gives the two levels.

**Artificial Cognition** (Society, 271; its first row since 289, so its quest doesn't wait on a late row): the Earth Tech tutorial. Its global project
([projects.md](projects.md)) unlocks while the row is held (no longer at the quest's
activation); the quest points the player to the row and completes on the project, which opens
the Cortex for good. The row is `"shown": true`, named from the start.

**Lasting research** (Fringe, 271): the row opens a `forever` project (once
completed, kept through every fall; part paid, lost with the timeline, 558) whose rewards are science at the start of every run
(`starting_resources`) and, since 514, more of Earth's own research a day (`earth_research_per_day`,
[earth_tech.md](earth_tech.md)), from the first day of every later timeline; once that project is completed, the row's modifier holds instead
(`when: project_completed`, on all science made), and the project is no longer offered.

**Theorize gives Insight** (Fringe, `theorize_insight`; 452: as soon as the row is reached,
with no project): Insight from each Theorize
(`command_output_add`). **Creative Frenzy** (Fringe,
`creative_frenzy`; plain since 295): `science_output_mult` held only `when` boredom is above a
share of its cap.
