# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row stays under
about 400 bytes; rows older than the last ten revisions are trimmed to a line (Matt,
2026-11-22): the item adding revision N's row trims row N − 10 in the same edit. The detail
is in git and each item's write-up.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 79 | 242_ideology_panel_and_ui_text | Only Fund moves ideology: a boredom tool's use (Dream, Theorize, a Recreation Dome purchase) no longer nudges its axis, and the content `nudge` field is gone. | Matt (2026-12-04): a nudge back would be a talent. |
| 78 | 239_fewer_stronger_ships | Battle rescaled to fewer, stronger units: every ship's hull and fire × 3, Drones' and Lancers' × 3 with a third as many in each wave (10/30, 20/60, 40/90); intel adds 1 Lancer a rank, at most 4; pair reaches × √3. Costs refit with the fair Picket at 3600: Picket 4150 … Dreadnought 45500. 77 → 78. | Matt (Dec 4, row C): swarms big, Earth's ships fewer and stronger; about 40 ships and 150 units a battle. |
| 77 | 238_mixed_fleets | Battle: counters (each ship type × each swarm type multiplies its damage; attacks take what they counter first) and signature pairs (Carrier boosts nearby small ships, a Ranger its Hornets, a Tender's repair of big ships), also in scout fights (`fight_seconds_per_day` 0.0075). Costs refit: Picket 1700, Cutter 2950, Hornet 3500, Tender 1700, Ranger 2500, Carrier 10850, Dreadnought 18050, Ark 7200. 76 → 77. | Matt (Dec 4, row C): mixed fleets beat single types. |
| 76 | 237_earth_tech_sources_pacing | Earth Tech: passive 0.5 → 0.025 a day (passive alone reaches under half of each track by 2200); Focus redirects 1% of passive per positive ideology rank to the checked tracks; Active × (1 + 2.5% per positive Rationalist rank); Introspection 50 → 45, and in a later timeline its node is Quiet Mind (a replacement); Earth industry 1 ship point a track point (was 0.05), `track_boost` 0.002. 75 → 76. | Matt (Dec 4): Earth Tech far too fast; 236's unbuilt rulings. |
| 75 | 236_fleet_production | Production draws each warship (seeded, `warships` stream) from the open types, weight × (1 + track_boost × its track's points) / cost; replaces `warships.mix` and `fleet.stages`. Costs refit on the arrival: Picket 1700, Cutter 2200 (fair × 1.15), Hornet 2350, Tender 1400, Ranger 2200, Carrier 10200, Dreadnought 11550, Ark 6250. Wave 1 gains a Scout. 74 → 75. | Matt (Dec 4, design row C): unlocks rewarded, diverse battles, the start's pair a little worse. |
| 74 | 235_formation_fix | Battle: the swarm reckons a big ship `field.screen` times nearer (closing, flak, laser); the fleet closes at its slowest ship's pace; one-type fleets play as before. `warships.mix` refit. 73 → 74. | Matt (Dec 3): a diverse fleet can win; mixes needed ~50% more points. |
| 73 | 234_act2_fixes | Timeline records count from the reveal: a timeline's credits earned and axis investment are its own (`Timeline.credits_earned`, `invested`), so Act 1's runs are out of timeline 1's. Bulk Orders' grant is added as starting credits are, not earned. A run retired on a fall's tick keeps its record (display). 72 → 73. | Matt (Dec 3): 227's deferred rows. |
| 72 | 233_ship_cost_calibration | Warship costs track worth in the arrival battle: Picket 1500, Cutter 1900, Hornet 2500, Tender 1400, Ranger 2150, Carrier 9850, Dreadnought 11200, Ark 6200 (were 1500 small, 6000 big). 71 → 72. | Matt (2026-12-03), amendment 7404: cost tracks usefulness; about equal points to win per type. |
| 71 | 232_battle_waves | Arrival battle fought (module `arrival`): three waves from 2200, a year apart; Earth falls only with its fleet wiped out; wave 3's mothership destroyed ends the timeline `won`. Intel scales and adds units; ships mend between waves; Earth Tech opens ship types; no retirement from 2200; the gap grows Earth Tech. 70 → 71. | Matt (2026-12-03): rows 2.7-2.11; P1; 7409, 7411. |
| 70 | 226_earth_concern | Earth concern: a 10,000 bar from 10% scales warship output, from timeline 1's first scout (a lone one) or a later timeline's 2100; +0.1 a day, +1 per Nationalist rank, +10 per scout; never falls; a fall resets it. 69 → 70. | Matt (2026-12-03): Act 2 row G. |
| 69 | 225_scouts_and_intel | Swarm scouts (module `scouts`): weaponless enemy rows come in waves from 2160; production, intel. | Matt (2026-12-03): Act 2 row G. |
| 68 | 224_earth_tech_real | Earth Tech is real (module `earth_tech`): tracks, funnel, upgrades. | Matt (2026-12-03): Act 2 row E. |
| 67 | 223_cortex_real | The Cortex is real (module `cortex`): Insight, talents, setups. | Matt (2026-12-03): phase 2's F. |
| 66 | 219_fall_reset_fixes | A fall wipes research to its start (eternal items aside). | Matt (2026-12-03). |
| 65 | 216_act2_phase1_calendar_reset | Act 2's calendar (2120, later 2100; arrival 2200), the fall and the timeline records. | Matt (2026-12-02). |
| 64 | 207_telescope_10k_warm_start | Telescope costs 10,000 credits and 500 each of titanium, circuits and science. | Matt (2026-12-02). |
| 63 | 195_panel_research_and_propellant_cost | Panel Efficiency research (+1 energy a Solar Panel); Propellant Synthesis 75 science. | Matt (2026-12-01). |
| 62 | 191_market_boredom_rules_econ_tier_telescope | Promote capped by takers; boredom and Telescope retuned. | Matt (2026-12-01). |
| 61 | 186_arc_build_order_circuits | Telescope costs; Earth science renamed Earth Tech (`earth_tech_points`). | Matt (2026-11-30). |
| 60 | 185_remote_farm_test | Telescope 2,900 credits, 320 titanium, 110 circuits, 1,700 science. | Matt (2026-11-30). |
| 59 | 180_act1_three_run_arc_player | Telescope 2,900 credits, 570 titanium, 1,250 circuits, 800 science. | Matt (2026-11-30). |
| 58 | 178_telescope_resize_strong_economy | Telescope 8,000 credits, 2,000 titanium, 2,000 circuits, 3,000 science. | Matt (2026-11-30). |
| 57 | 177_telescope_capstone_costs | Telescope 500 credits, 50 titanium, 40 circuits, 150 science; `min_days` dropped. | Matt (2026-11-30). |
| 56 | 163_cloud_compute_boredom | Sell Cloud Compute 0.3 boredom an execution (was 0.1). | Matt (2026-11-28). |
| 55 | 162_speculator_rework | Speculator pressure per credit earned; bursts splash other pools; Arbitrage Engine drains more; Nationalist's major rank no longer cancels bursts. | Matt (2026-11-28). |
| 54 | 155_adversary_entities_and_panel | Adversaries are counts of entities (funds, crews) arriving and leaving with pressure. | Matt (2026-11-28). |
| 53 | 150_prose_draft_pass_and_page_breaks | Electrolysis Plant upkeep 3 energy a day (was 1). | Matt (2026-11-28, parked P1). |
| 52 | 146_matt_run1_vs_oracle | Lunar Cartography, Foundation Grant and Conditional Logic cost more. | Matt (2026-11-28): his run 1 got too far. |
| 51 | 143_parked_rules_edits | A run starts at 20 energy (was 100); the last Solar Panel and Data Center can't be sold (`min_count`). | Matt (2026-11-28, parked P1, P2). |
| 50 | 140_ui_batch_legacy_capacity_pointer_modals | Electrochemistry shows once Projects is open (`panel_open`); `edit_program` keeps the pointer; storage buildings' category `capacity`. | Matt's 140 rulings 3-5. |
| 49 | 136_prose_import_act1_quests | Every building's price rounds to whole units, halves up. | Matt (2026-11-27, parked P1): what's shown is what's charged. |
| 48 | 135_play_records_story_format | The first launch's 20 propellant moves to 1.1's completion (new `on_complete`); quest text is one `story` and optional `payoff`. | Matt (2026-11-27). |
| 47 | 134_bug_hunt | A run's close records the run's last ideology ranks and scores as bests first. | A bug (134): a lost rank-5 unlock. |
| 46 | 131_sim_players_overhaul | Rank thresholds to 2 significant figures; AI Consciousness Act keeps only Cloud Compute ×1.5; tagged prices round after ÷m. | Matt's 131 rulings (2026-11-27). |
| 45 | 130_ideology_parity_sim | Electrochemistry research; AI Consciousness Cloud Compute ×1.5; new global project costs; ideology parity tuning. | Matt's 130 rulings. |
| 44 | 129_boredom_ideology_redesign | One modifier per axis (m = 1.1^rank) replaces every per-rank bonus; each axis's boredom tool ×m and nudges its axis; sell refunds half. | Matt's boredom/ideology redesign. |
| 43 | 119_no_partial_purchases | No partial purchases: a command needs its full cost; one whose output would pass a cap is skipped. | Matt's parked edit (2026-11-25). |
| 42 | 117_parked_batch_research_reveal_ideologies | Research groups reveal by this run's triggers (`reveal_when`); Electrolysis Plant 1 propellant a day (was 2). | Matt's parked edits (2026-11-26). |
| 41 | 116_parked_batch_projects_panel_adversaries | Project funding cap 30 credits and 10 of each other resource a day; Full Cluster 12 items; Arbitrage Engine requires Market Awareness. | Matt's parked edits (2026-11-26). |
| 40 | 114_a_voice_projects_and_program_lights | A Voice's start opens Projects (Blueprint Archive, Conditional Logic, Lunar Cartography, Foundation Grant); Liquid Cooling 200 science; per-program tab lights. | Matt: projects at A Voice. |
| 39 | 113_handsoff_loadout_research | Boredom Rising skips the run Burnout fires in. | Matt's parked edit. |
| 38 | 112_right_panel_events_and_popups | Buy Regolith and Propellant 10 credits; Launch Pad 20 titanium; Data Center upkeep 4, Solar Panel 6 energy. | Matt's parked edits (2026-11-26). |
| 37 | 111_act1_unlock_trim_and_run_simulations | 1.4 Science deleted; Trade counts this run's launch pay; the first lab's research; Programming from A Voice. | Matt (2026-11-26). |
| 36 | 110_boredom_after_burnout_and_parked | Boredom stays at 0 until Burnout; research Accelerated Scheduling (50x, 200x). | Matt (2026-11-26; amendment #3261). |
| 35 | 106_dome_blueprint_and_archive_discount | The Dome needs Recreation Dome Blueprints; the Blueprint Archive discounts earlier-run Blueprints ×0.8. | Matt (2026-11-25). |
| 34 | 103_lab_unlock_and_science_quest | The Research Lab requires Advanced Blueprints; 1.4 Science (50 science from Labs this run). | Matt (2026-11-25). |
| 33 | 095_act1_quest_line | Act 1's line is 1.1-1.7; Blueprints, Burnout and Land Rush left it; side quests give permanent rewards; staggered unlocks. | Matt (2026-11-25). |
| 32 | 093_playtest_batch_1 | Playtest batch 1: Blueprints 10/20, Trade in the chain, Lab off it, Regolith Processing. | Matt (2026-11-25). |
| 31 | 091_programming_unlocks_editor_only | Commands run only as program lines; Programming opens only the Programs view. | Matt (2026-11-25). |
| 30 | 090_bug_hunt | `run_command` refuses a free no-effect command (Idle). | By hand Idle was a free credit a click. |
| 29 | 089_programming_unlock | Programming research sets the career flag `programming`; the Programs tile follows it. | Matt: a new player starts with Commands only. |
| 28 | 086_swarm_clock_after_discovery | The countdown runs once the Telescope quest has first completed (career-long), every later timeline's from its first day, Telescope rebuilt or not (`timeline::located` and the view's `located` gone); retirements move it as before. 27 → 28. | Matt (2026-11-24): rebuilding the Telescope is optional, only for its passive. |
| 27 | 085_swarm_clock_and_retirement_gap | One retirement gap (`career.gap_days`) moves the swarm's countdown; arrivals 36,500 days. 26 → 27. | Matt (2026-11-24). |
| 26 | 084_timeline_scoped_project_effects | Project effects live on completion. | Matt (2026-11-24). |
| 25 | 074_act1_opening_and_story_modals | Act 1 opening: one mechanic at a time. | Matt (2026-11-23). |
| 24 | 071_programs_view | Repeat count leads in the text form; `Program.repeats`. | Matt (2026-11-23). |
| 23 | 070_instruction_panel_and_comparison_symbols | Conditions use `>`, `<`, `>=`, `<=` only. | Matt (2026-11-23). |
| 22 | 069_no_cargo_pads | New pads start with No cargo. | Matt (2026-11-23). |
| 21 | 068_bug_hunt_030_deferrals | `Run.events` days; a true 20-day mean; texts. | Matt (030's deferrals). |
| 20 | 067_program_else | Programs get `else`. | Matt (2026-11-23). |
| 19 | 064_general_cleanup | An `if` costs a step; locked lines pass free; the fingerprint leaves out the config. | Matt (2026-11-22). |
| 18 | 063_program_text_editor | Free `note` and `unparsed` lines; `set_program` keeps locked lines; `line_text_max`. | Matt (2026-11-22). |
| 17 | 062_readings_round2 | Capped resources read `amount`; readings `energy_per_day`, `days_since_purchase`. | Matt (2026-11-22). |
| 16 | 059_program_simplify | `wait until` gone; one reading per thing; Full Cluster grants 50 Science. | Matt (2026-11-22). |
| 15 | 049_act1_alignment | Act 1 on the design doc's beats; draft `attention`; `if` from a project. | Matt (2026-11-21). |
| 14 | 046_projects_fixes | Project `scope` replaces `tier`; `unlock` an events condition; `rewards` a list. | Matt (2026-11-21). |
| 13 | 042_draft_whole_arc | Draft Acts 2 and 3 through the Dyson sphere. | Matt's item 042. |
| 12 | 040_golden_program_and_folded_readings | Readings `free processors`, `idle pads`; the golden runs a condition program. | Matt (2026-11-20). |
| 11 | 039_days_since_purchase_and_fund_project | `days since last purchase` reading; `fund` verb. | Matt (2026-11-20). |
| 10 | 038_every_line_costs_a_step | Every non-`if` line costs a step; guard readings. | Matt (2026-11-20). |
| 9 | 037_parameterized_instructions | One flat line template `<verb> <target> [amount]` with the `act` verbs. | Matt (2026-11-20). |
| 8 | 035_program_loadouts_and_rate | Program loadouts (a career library); `rate` is production less demand. | Matt (2026-11-20). |
| 7 | 031_program_conditions_and_build | `build`, `buy land`, `if` and `wait until` program lines; free conditions. | Matt (2026-11-19). |
| 6 | 030_bug_hunt | Unpaid upkeep withholds a building's effects. | Matt (030's questions). |
| 5 | 029_energy_priority_breakdown | Programs are paid before upkeep buildings. | Matt. |
| 4 | 027_art_in_game | `set_pad_good` on a loaded pad returns the cargo. | A parked edit (Matt). |
| 3 | 006_playable_ui | Boredom `base_cap` 500 → 1000; display state. | Matt's Godot cap. |
| 2 | 004_rules_revision1 | The Godot build's Arc 1 rules port. | Revision 1 of the game. |
| 1 | 002_engine_scaffold | First engine: the `placeholder` module. | A stand-in for the engine rules. |
