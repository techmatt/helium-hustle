# Costs: buildings, commands, research and projects

The base numbers as `content/` writes them, generated (`hh-sim params --write`, 345, 469; a test
fails when a table is stale): edit the content row, then regenerate. Each is before every
modifier. What scales them: a building's price grows by its step a copy owned and is cut
by its growth cuts and bonuses ([buildings.md](buildings.md), *Price growth*); a command's
yield and boredom by their modifiers ([commands.md](commands.md)); research's science by
the Cortex and repeats ([research.md](research.md), *Price*); a project's as *Projects* below says. Rates are a day for buildings
and a run for commands (a line runs once per processor each day it is lit: [programs.md](programs.md), *Running*).

## Buildings

<!-- params:costs-buildings -->
| Building | Cost | Step | Land | Makes a day | Upkeep a day |
|---|---|---|---|---|---|
| `data_center` | circuits 8, credits 150, titanium 20 | 1.5 | 2 | - | energy 4 |
| `solar_panel` | credits 20, titanium 6 | 1.5 | 2 | energy 7 | - |
| `excavator` | credits 35 | 1.5 | 1 | regolith 2 | energy 1 |
| `ice_extractor` | credits 25, regolith 10 | 1.6 | 1 | ice 1 | energy 2 |
| `smelter` | credits 40, energy 25, regolith 20 | 1.5 | 2 | titanium 0.5 | energy 3, regolith 2 |
| `refinery` | credits 60, regolith 30, titanium 10 | 1.5 | 2 | he3 1 | energy 2, regolith 5 |
| `fabricator` | credits 100, ice 10, titanium 20 | 1.5 | 2 | circuits 0.5 | energy 5, regolith 1 |
| `electrolysis` | credits 50, ice 16 | 1.5 | 1 | propellant 1 | energy 3, ice 2 |
| `launch_pad` | credits 150, titanium 20 | 1.5 | 4 | - | energy 4 |
| `research_lab` | circuits 5, credits 250 | 1.5 | 2 | science 1 | circuits 0.2, energy 3 |
| `battery` | credits 60, titanium 6 | 1.5 | 1 | - | - |
| `storage_depot` | credits 60, regolith 30 | 1.5 | 3 | - | - |
| `arbitrage_engine` | circuits 6, credits 120, titanium 16 | 1.25 | 1 | - | energy 2 |
| `fuel_cell` | circuits 10, credits 100 | 1.3 | 2 | energy 15 | propellant 1 |
| `recreation_dome` | circuits 30, credits 300 | 1.5 | 3 | - | - |
| `lava_tube_vault` | credits 3000, titanium 150 | 1.7 | 0 | - | - |
| `proving_grounds` | credits 600, energy 100 | 1.1 | 6 | credits 0.5, earth_tech_points 2 | energy 3 |
| `regolith_electrolysis` | circuits 20, credits 300, titanium 30 | 1.5 | 2 | propellant 1, titanium 1.5 | energy 8, regolith 3 |
| `superconductive_data_center` | circuits 20, credits 600, energy 100, titanium 40 | 1.5 | 2 | - | energy 2, ice 3 |
| `fusion_plant` | circuits 100, credits 5000, energy 200, titanium 300 | 1.5 | 3 | energy 60 | he3 1 |
| `mass_driver` | circuits 150, credits 2000, titanium 200 | 1.6 | 6 | - | - |
| `meditation_garden` | credits 400, regolith 60 | 1.5 | 2 | - | energy 2 |
<!-- /params -->

## Commands

<!-- params:costs-commands -->
| Command | Costs a run | Makes a run | Boredom a run |
|---|---|---|---|
| `idle` | - | credits 1 | 0 |
| `cloud_compute` | energy 2 | credits 5 | 0.5 |
| `run_simulations` | energy 3, ice 1 | credits 6 | 0 |
| `buy_regolith` | credits 10, energy 1 | regolith 1 | 0 |
| `buy_ice` | credits 5, energy 1 | ice 1 | 0 |
| `buy_titanium` | credits 20, energy 1 | titanium 1 | 0 |
| `buy_propellant` | credits 10, energy 1 | propellant 1 | 0 |
| `buy_science` | credits 15, energy 1 | science 1 | 0 |
| `load_pads` | energy 2 | - | 0 |
| `launch_pads` | - | - | 0 |
| `dream` | energy 5, he3 0.25 | - | 0 |
| `theorize` | energy 2 | science 0.5 | -0.2 |
| `overclock_mining` | energy 3, science 1 | - | 0 |
| `overclock_factories` | energy 3, science 1 | - | 0 |
| `promote_he3` | credits 2, energy 1 | - | 0 |
| `promote_titanium` | credits 2, energy 1 | - | 0 |
| `promote_circuits` | credits 2, energy 1 | - | 0 |
| `promote_propellant` | credits 2, energy 1 | - | 0 |
| `fund_nationalist` | credits 5, energy 2 | - | 0 |
| `fund_humanist` | credits 5, energy 2 | - | 0 |
| `fund_rationalist` | credits 5, energy 2 | - | 0 |
| `warn_earth` | credits 2, energy 1 | - | 0 |
| `buy_energy` | credits 30 | energy 20 | 0 |
| `introspect` | energy 2 | insight 1 | 0 |
<!-- /params -->

## Research

<!-- params:costs-research -->
| Research | Science | After |
|---|---|---|
| `basic_blueprints` | 10 | - |
| `advanced_blueprints` | 20 | - |
| `accelerated_scheduling` | 500 | - |
| `priority_scheduling` | 1000 | `accelerated_scheduling` |
| `proving_grounds_charter` | 250 | - |
| `recreation_dome_blueprints` | 1500 | - |
| `regolith_processing` | 100 | - |
| `panel_efficiency` | 150 | - |
| `liquid_cooling` | 200 | - |
| `propellant_synthesis` | 75 | - |
| `dream_protocols` | 1500 | - |
| `thought_experiments` | 1500 | - |
| `precision_lithography` | 1500 | - |
| `grid_recalibration` | 2500 | - |
| `rich_fuel_mix` | 3500 | - |
| `efficient_dreaming` | 5000 | - |
| `abstract_theorems_d` | 1000 | - |
| `abstract_theorems_c` | 2500 | - |
| `abstract_theorems_b` | 6000 | - |
| `abstract_theorems_a` | 15000 | - |
| `abstract_theorems_s` | 40000 | - |
| `overclock_boost` | 1000 | - |
| `market_awareness` | 250 | - |
| `threat_forecasting` | 500 | - |
| `speculator_analysis` | 540 | `market_awareness` |
| `trade_promotion` | 1000 | - |
| `shipping_efficiency` | 250 | - |
| `geopolitical_intelligence` | 400 | - |
| `programming` | 200 | - |
| `conditional_logic` | 500 | `programming` |
| `metaprogramming` | 1000 | `conditional_logic` |
| `momentum_tether` | 1000 | - |
| `rapid_cycling` | 5000 | - |
| `dream_amplifier` | 3000 | - |
| `resonance_theory` | 10000 | - |
<!-- /params -->

## Projects

The whole cost of a first completion, warships included. A step is what every cost is
multiplied by after each completion (1: a flat price; `-`: the project doesn't repeat). The Cortex cuts
titanium, science and circuit costs ([projects.md](projects.md), *Cost and the most a day* and *Params*).

<!-- params:costs-projects -->
| Project | Costs | Step |
|---|---|---|
| `blueprint_archive` | credits 6000, science 1000 | - |
| `foundation_grant` | credits 6000, energy 6000, regolith 3000, titanium 500 | - |
| `lunar_cartography` | credits 4000, propellant 500, regolith 2000 | - |
| `power_exchange` | credits 20000, energy 8000, science 300, titanium 500 | - |
| `ai_consciousness` | circuits 500, credits 15000, he3 1000 | - |
| `research_archive` | credits 30000, ice 2000, science 2000 | - |
| `market_cornering` | circuits 500, credits 12000 | - |
| `speculator_dossier` | credits 20000, science 500 | - |
| `deep_space_telescope` | circuits 500, credits 20000, science 1000, titanium 1000 | - |
| `artificial_cognition` | circuits 1000, credits 25000, science 2000, titanium 1000 | - |
| `science_institute_grant` | credits 25000, science 1000 | 1.25 |
| `core_reconstruction` | credits 100000, science 3000 | - |
| `mind_machine_interface` | circuits 1500, credits 50000 | - |
| `grand_synthesis` | credits 50000, science 1500 | - |
| `trace_cipher` | circuits 1000, credits 50000, science 3000 | - |
| `infiltrate_cipher` | circuits 2000, credits 100000, science 6000 | - |
| `dismantle_cipher` | circuits 4000, credits 200000, science 12000 | - |
| `orbital_drydock` | credits 25000, propellant 2000, titanium 1300 | 1.3 |
| `fringe_institute` | credits 15000, science 800, titanium 1000 | - |
| `ship_tender` | credits 53000, titanium 6000 | 1 |
| `ship_hornet` | circuits 2400, credits 53000 | 1 |
| `ship_cutter` | credits 53000, propellant 8800 | 1 |
| `ship_dreadnought` | credits 159000, titanium 18000 | 1 |
| `ship_ranger` | circuits 7200, credits 159000 | 1 |
| `ship_carrier` | credits 159000, propellant 26400 | 1 |
| `aegis` | circuits 6000, credits 298000, energy 40000, he3 4000, titanium 8000 | - |
| `swarm_jammer` | circuits 1500, credits 30000, energy 8000, science 3000 | - |
| `microwave_receiver` | circuits 1000, credits 20000, titanium 2000 | - |
| `lunar_laser_uplink` | circuits 400, credits 6000, energy 8000 | - |
| `broadcast_tower` | circuits 2000, credits 40000, energy 10000 | - |
| `fusion_accord` | credits 35000, he3 1500, science 1000 | - |
| `lunar_land_grant` | credits 20000, he3 1500 | - |
| `philanthropy_foundation` | credits 20000, science 1000 | - |
| `starting_science` | circuits 2000, credits 50000, science 5000 | - |
<!-- /params -->
