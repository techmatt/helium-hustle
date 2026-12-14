# Modifiers

The shared modifier framework (`modifiers.rs`) and every key with its sources and what it
applies to. Split from [README.md](README.md) (the modules, the day, content, numbers).

A modifier key's value is the product of every live source naming it, 1 with none, derived
on demand, never stored (`modifiers.rs`; `modifier_sources` names them). An ideology's
milestone passive (283, `passive_<axis>`, [ideology.md](ideology.md), *Milestones*) is a source of
its keys while on: Nationalist `earth_production_mult` ×1.2, Humanist `dream_he3_mult` ×0.5,
Rationalist `earth_tech_gain_mult` ×1.2.

| Key | Source | Applies to |
|---|---|---|
| `excavator_output_mult` | Regolith Processing (research) | Regolith Excavator output |
| `fabricator_output_mult` | Precision Lithography (research) | Fabricator output |
| `power_plant_output_mult` | Grid Recalibration (research, from Earth Tech) | Solar Panel, Fuel Cell Array and Fusion Plant output |
| `building_upkeep_mult` | Earth Tech (the Industry Axiom's add-on) | every building's upkeep |
| `promote_effectiveness_mult` | Market Cornering (global), Earth Tech (the Broadcast Tower's add-on) | Promote's demand effect |
| `speculator_burst_interval_mult` | Speculator Dossier (global) | days between speculator bursts |
| `promote_weakening_mult` | Speculator Analysis (research, 310) | how much each speculator here weakens Promote ([demand.md](demand.md)) |
| `land_cost_mult` | Lunar Cartography (global, from Friends in High Places) | land price |
| `storage_cap_mult` | Cortex | every cap but energy's (and boredom's) |
| `shipment_credit_mult` | Cortex, Rapid Cycling (research, from Earth Tech) | shipment payouts |
| `cargo_capacity_mult` | Earth Tech (Heavy Lift, the Aerospace Axiom's add-on) | cargo loaded per Load |
| `pad_capacity_mult` | 1.a Big Launch (side quest, 357), Cortex | a pad's cargo when full |
| `demand_ceiling` | none since 282 (Market Timer went) | the demand ceiling |
| `ideology_gain_mult` | Achievements row 1 (282) | every Fund's push to its own axis ([ideology.md](ideology.md)) |
| `buy_power_mult` | career peak power ([career.md](career.md)) | Buy Power's cost and output |
| `boredom_growth_mult` | Cortex | boredom growth |
| `ideology_cross_mult` | Earth Tech (Unity: ×0.5), Cortex | Fund's cross-penalty on the other axes |
| `credit_income_mult` | Fringe Dividends, Electrochemistry's Credits +5% pick, Society Axiom (Earth Tech), Cortex | Every credit the rules pay |
| `earth_production_mult` | Earth Tech (Total Mobilization, Industry's track passive), shipments ([production.md](production.md)), Cortex | Earth's warship points a year |
| `earth_concern_growth_mult`, `intel_growth_mult` | Cortex talents; Earth Tech (Society's and Fringe's track passives) | The alert level's and the swarm's intel growth ([scouts.md](scouts.md)) |
| `warship_strength_mult` | Earth Tech (Aerospace's track passive) | human ships' hull and fire |
| `science_output_mult` | Deep Space Telescope (global), Cortex, Earth Tech (Creative Frenzy, Fringe R9) | Research Lab output |
| `nationalist_growth_mult` | Cortex | a Fund Nationalist's push to its own axis |
| `ideology_half_life_mult` | 2.b Friends Everywhere (Act 2 side quest) | the retirement gap's ideology half-life ([ideology.md](ideology.md)) |
| `insight_yield_mult` | Humanist ranks; Cortex talents; Artificial Cognition and the AI Consciousness Act (global) | Insight made ([cortex.md](cortex.md)) |
| `earth_tech_gain_mult` | Rationalist's rank-10 passive (283); Second Wave Broken ×1.1 (a wave achievement, [achievements.md](achievements.md)) | every point every Earth Tech track gains ([earth_tech.md](earth_tech.md)) |
| the four `<track>_gain_mult` keys; `energy_output_mult`, `titanium_output_mult` | Cortex talents; Earth Tech (the Fringe Axioms' add-ons) | each its one rule: [cortex.md](cortex.md), *Effects*; [earth_tech.md](earth_tech.md) |
| `escalation_excess_mult` | the Abstract Theorems research (each tier, for its run) | the yearly escalation's excess over ×1 ([boredom.md](boredom.md)) |
| The rest (`humanist_growth_mult` to `land_cost_growth_mult` in `MODIFIER_KEYS`) | Cortex talents; Earth Tech's projects and research too for `fund_cost_mult` (and the Meditation Garden row's Fund −10% pick), `cloud_compute_credit_mult`, `dream_relief_mult` | each its one rule: [cortex.md](cortex.md), *Effects* |
| 271's keys (`buy_power_cost_mult` to `gap_days_mult`) | Earth Tech's grid: its projects, research and rows; Achievements row 2 for `gap_days_mult` (282) | each its one rule: [earth_tech_rows.md](earth_tech_rows.md) |

A building lists the keys that multiply its output (`output_modifiers`), and may list keys
that multiply its price (`cost_modifiers`); a resource the keys that multiply every
building's output of it (its own `output_modifiers`); a command its `scale_modifier`. An achievement row's, a wave achievement's and a `forever` project's rewards apply from the moment they are
earned (a row: once it pays) and in every later run, across timelines; global (`timeline`) ones for the rest of
the timeline; research ones for the rest of their run.
