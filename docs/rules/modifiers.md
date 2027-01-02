# Modifiers

The shared modifier framework (`modifiers.rs`) and every key with its sources and what it
applies to. Split from [README.md](README.md) (the modules, the day, content, numbers).

A modifier key's value is the product of every live source naming it, 1 with none, derived
on demand, never stored (`modifiers.rs`; `modifier_sources` names them). An ideology's
milestone passive (283, `passive_<axis>`, [ideology.md](ideology.md), *Milestones*) is a source of
its keys while on (which and how much: [../tables/ideology.md](../tables/ideology.md)).

| Key | Source | Applies to |
|---|---|---|
| `excavator_output_mult` | Regolith Processing (research), Lunar Cartography (global, 538) | Excavator output |
| `fabricator_output_mult` | Precision Lithography (research), Cortex (449: Cold Fabrication) | Fabricator output |
| `power_plant_output_mult` | Grid Recalibration (research, from Earth Tech) | Solar Panel, Fuel Cell Array and Fusion Plant output |
| `machine_output_mult` | Resonant Machines (Chorus Tech, 664, [chorus.md](chorus.md)) | every building's output but energy's and science's makers' |
| `command_energy_cost_mult` | Mind-Machine Interface (666) | every command's own energy cost, not a launch's energy ([commands.md](commands.md)) |
| `building_upkeep_mult` | Earth Tech (the Industry Axiom's add-on) | every building's upkeep |
| `promote_effectiveness_mult` | Market Cornering (global), Earth Tech (the Broadcast Tower's add-on) | the share of its gap to `promote_level_max` a demand level closes with each Promote ([demand.md](demand.md)) |
| `speculator_wave_interval_mult` | Speculator Dossier (global) | days between speculator waves ([speculators.md](speculators.md)) |
| `engine_removal_mult` | Speculator Analysis (research) | speculators each Arbitrage Engine removes a day |
| `land_cost_mult` | Lunar Cartography (global, from Friends in High Places) | land price |
| `storage_cap_mult` | Cortex | every cap but energy's (and boredom's) |
| `shipment_credit_mult` | Cortex, Rapid Cycling (research, from Earth Tech), Earth Tech's Launch pay pick | shipment payouts |
| `cargo_capacity_mult` | Earth Tech (Heavy Lift, the Aerospace Axiom's add-on) | a Load's cargo, a program's and a Mass Driver segment's |
| `pad_capacity_mult` | Cortex | a pad's cargo when full ([shipments.md](shipments.md)) |
| `ideology_gain_mult` | Achievements row 3 (282, 532), Earth Tech's Ideology gain pick | every Fund's push to its own axis ([ideology.md](ideology.md)) |
| `insight_carry_mult` | the Hands-free timelines row (532, [achievements.md](achievements.md)) | the share of the Insight record a new timeline starts with ([timeline-records.md](timeline-records.md)) |
| `boredom_growth_mult` | the Abstract Theorems research (each tier, for its run, 367), Cortex | boredom growth |
| `ideology_cross_mult` | Earth Tech (Unity), Cortex | Fund's cross-penalty on the other axes |
| `credit_income_mult` | Fringe Dividends, Society Axiom (Earth Tech), Cortex, Market Foresight (Chorus Tech, [chorus.md](chorus.md)) | Every credit the rules pay but a project's fixed ones |
| `earth_production_mult` | Earth Tech (Total Mobilization, Industry's track passive), shipments ([production.md](production.md)), the Orbital Drydock's copies ([projects-rows.md](projects-rows.md)), Cortex, the Nationalist rank-10 passive ([ideology.md](ideology.md)), Achievements row 4 | Earth's warship points a year |
| `earth_concern_growth_mult`, `intel_growth_mult` | Cortex talents; Earth Tech (Society's and Fringe's track passives) | The alert level's ([production.md](production.md)) and the swarm's intel growth ([scouts.md](scouts.md)) |
| `warship_strength_mult` | Earth Tech (Aerospace's track passive) | human ships' hull and fire |
| `science_output_mult` | Deep Space Telescope (global), Cortex, Earth Tech (Creative Frenzy, Lasting research) | all the science made (499): Research Labs, projects, Theorize, Introspect's, the Cortex's and Scout Study's; never Buy Science's |
| `nationalist_growth_mult` | Cortex | a Fund Nationalist's push to its own axis |
| `ideology_half_life_mult` | 2.b Friends Everywhere (Act 2 side quest) | the retirement gap's ideology half-life ([ideology.md](ideology.md)) |
| `insight_yield_mult` | Cortex talents; Artificial Cognition and the AI Consciousness Act (global) | Insight made ([cortex.md](cortex.md)) |
| `earth_tech_gain_mult` | Rationalist's rank-10 passive (283); Second Wave Broken (a wave achievement, [achievements.md](achievements.md)) | every point every Earth Tech track gains ([earth_tech.md](earth_tech.md)) |
| the four `<track>_gain_mult` keys; `energy_output_mult`, `titanium_output_mult` | Cortex talents; Earth Tech (the Fringe Axioms' add-ons) | each its one rule: *Talent keys* below; [earth_tech.md](earth_tech.md) |
| `escalation_excess_mult` | the Abstract Theorems research (each tier, for its run) | the yearly escalation's excess over ×1 ([boredom.md](boredom.md)) |
| The rest (`humanist_growth_mult` to `land_cost_growth_mult` in `MODIFIER_KEYS`) | Cortex talents; Earth Tech's projects and research too for `fund_cost_mult`, `cloud_compute_credit_mult`, `dream_relief_mult`, and Electrochemistry's pick for `building_energy_upkeep_mult` | each its one rule: *Talent keys* below |
| 271's keys (`run_simulations_credit_mult` to `gap_days_mult`) | Earth Tech's grid: its projects, research and rows; Achievements row 2 for `gap_days_mult` (282); a Cortex talent for `ice_extractor_output_mult` (455); the Humanist rank-10 passive for `dream_he3_mult` ([ideology.md](ideology.md)) | each its one rule: [earth_tech_rows.md](earth_tech_rows.md) |

A building lists the keys that multiply its output (`output_modifiers`), and may list keys
that multiply its price (`cost_modifiers`); a resource the keys that multiply every
building's output of it (its own `output_modifiers`). What a completed project makes a day
(`produce_per_day`) takes the same keys as a building making that resource, both kinds (Matt, Dec 24;
486; [projects-rewards.md](projects-rewards.md)), and so does science from any other source but Buy
Science (499; `economy::as_produced`). An ideology rank's output factor (515; [ideology.md](ideology.md),
*What a rank does*) is no key: it multiplies beside them, on the same scope. A command lists its
`factors`. Other keys are read in `modules/`, by name or through a const, so a grep misses some
readers: the `keys` list of `hh-sim effect-rows` ([effect-audit.md](../effect-audit.md)) has them all. An achievement row's, a wave achievement's and a `forever` project's rewards apply from the moment they are
earned (a row: once it pays) and in every later run, across timelines; global (`timeline`) ones and Chorus Tech's picks for the rest of
the timeline; research ones for the rest of their run.

## Talent keys

The keys a Cortex talent may name (`content/cortex_effects.json`; how a term applies:
[cortex.md](cortex.md), *Effects*; moved here in 362 for room) and the one rule each feeds. A
modifier key among them also takes the sources in the table above.

| Key | The rule that reads it |
|---|---|
| `boredom_cap_add` | added to boredom's cap (`boredom::cap`) |
| `boredom_growth_mult` | boredom's daily growth ([boredom.md](boredom.md)) |
| `pad_launch_boredom_cut` (497) | boredom each full pad's launch removes, flat ([shipments.md](shipments.md), *A launch*) |
| `cloud_compute_boredom_mult` | Sell Cloud Compute's own boredom (`flat_boredom`) |
| `theorize_relief_mult` | Theorize's boredom removed (no rank touches it) |
| `dream_relief_mult`, `dream_energy_mult` | Dream's relief; its Energy cost |
| `introspect_energy_mult` | Introspect's Energy cost |
| `insight_yield_mult` | Insight a command makes (Introspect's) |
| `dream_insight_add`, `introspect_science_add`, `run_simulations_insight_add` | an extra output of that command each execution (`programs::flows`), after the yield; the science × every science bonus (499) |
| `cloud_compute_credit_mult`, `buy_energy_mult` | Sell Cloud Compute's credits; Buy Energy's Energy |
| `buy_science_cost_cut` (500) | credits taken off Buy Science's price, flat (`programs::flows`) |
| `fund_cost_mult` | every Fund command's costs |
| `humanist_growth_mult`, `rationalist_growth_mult`, `nationalist_growth_mult` | a Fund's push to its own axis ([ideology.md](ideology.md)) |
| `ideology_cross_mult` | Fund's loss on the other axes |
| `ideology_gap_decay_mult` | the retirement's daily ideology loss, 1 − the half-life factor |
| `fund_society_add` | Society Earth Tech each Fund adds (an open track; not counted as made) |
| `fund_nationalist_concern_add` | alert level each Fund Nationalists adds (once its bar runs) |
| `credits_per_day`, `science_per_day`, `insight_per_day_per_rank` | produced each day after the buildings (`cortex::day`), the science × every science bonus (499), the last × the positive ideology ranks summed, no Insight yield on it (455) |
| `processors_add` | processors beside the buildings' grants (`programs::capacity`, `economy::refresh`) |
| `ice_extractor_output_mult` (455) | the Ice Extractor's output (its `output_modifiers` in `buildings.json`) |
| `raw_gathering_mult`, `processed_output_mult` (449: Titanium, Circuit Boards and Propellant), `titanium_output_mult`, `propellant_output_mult` (455), `energy_output_mult`, `epiphany_output_mult` | buildings' output of a resource whose row lists the key (`output_modifiers` in `resources.json`; `economy::resource_factor`); for science, all that is made (499) |
| `building_energy_upkeep_mult` | buildings' Energy upkeep |
| `battery_energy_add`, `fabricator_energy_cut` (449), `proving_grounds_earth_tech_add` (481), `data_center_energy_cut` (635) | a copy's own rate (`talent_rates` in `buildings.json`; [buildings.md](buildings.md), *Rates a talent changes*) |
| `project_rate_mult` (449) | the most a project takes of every resource a day ([projects.md](projects.md), *Cost and the most a day*) |
| `data_center_cost_mult` | the Data Center's and the Cryo Data Center's price (their `cost_modifiers`; land untouched) |
| `building_cost_growth_mult`, `land_cost_growth_mult` | a growth cut on each building's `cost_scaling` (after Chorus Tech's flat cut, [buildings.md](buildings.md)); on `land_cost_scaling` |
| `storage_cap_mult` | every cap but Energy's and boredom's ([economy.md](economy.md)) |
| `pad_capacity_mult` | a pad's cargo when full (`shipments::pad_capacity`) |
| `shipment_credit_mult`, `credit_income_mult` | launch pay; every credit the rules pay (also Chorus Tech's Market Foresight, 666), a fixed reward's aside |
| `promote_speculators_add` (485) | speculators each Promote removes from its good ([speculators.md](speculators.md), *Leaving*) |
| `project_titanium_mult`, `project_science_mult`, `project_circuits_mult` | what a unit contributes to a project: its titanium, science or circuits cost ÷ the key |
| `research_cost_mult` | every research cost |
| `overclock_bonus_add` | added to what each overclock run made while it is held is worth |
| `retirement_years_cut` | whole years off the retirement's `gap_days` (`career::gap_len`) |
| `speculator_wave_mult` | a speculator wave's size (`speculators::wave_mult`) |
| `speculator_wave_cut_per_nationalist_rank` | a wave's size again × (1 − it × the positive Nationalist rank), never below 0 |
| `atlas_price_mult` | the Insight ATLAS asks for an action, as it is announced ([atlas.md](atlas.md), *Announced*) |
| `earth_concern_growth_mult`, `gap_concern_growth_mult` | the alert level a day; on a retirement's days too ([production.md](production.md)) |
| `intel_growth_mult` | intel a scout adds a day |
| `society_gain_mult`, `industry_gain_mult`, `fringe_gain_mult`, `space_gain_mult` | every point that track gains ([earth_tech.md](earth_tech.md)) |
| `active_per_rank_add` | added to the multiplier on Active and Focus × the positive ideology ranks summed |
| `earth_research_add` | added to Earth's own research a day, in all (the five Knowledge Exchanges, 3 each; `earth_tech::research_added`) |
| `earth_production_mult` | shipyard output, the warship points a year |
