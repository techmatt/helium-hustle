# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row stays under
about 400 bytes; rows older than the last ten revisions are trimmed to a line (Matt,
2026-11-22): the item adding revision N's row trims row N − 10 in the same edit. The detail
is in git and each item's write-up.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 70 | 226_earth_concern | Earth concern: a 10,000 bar from 10% scales warship output, from timeline 1's first scout (a lone one) or a later timeline's 2100; +0.1 a day, +1 per Nationalist rank, +10 per scout; never falls; a fall resets it. 69 → 70. | Matt (2026-12-03): Act 2 row G. |
| 69 | 225_scouts_and_intel | Swarm scouts (module `scouts`): weaponless enemy rows of the battle config come in waves of 1-4 every 7-9 years from 2160; each dwells at a named site, jumps, teleports away after 7 years. Warship production from the first scout (points from Industry); automatic targeting at sites; intel per scout-day, ranks ×1.1 against human ships; a fall wipes it. The arrival battle uses the timeline's fleet and intel. 68 → 69. | Matt (2026-12-03): Act 2 row G; amendments 7146, 7147. |
| 68 | 224_earth_tech_real | Earth Tech is real (module `earth_tech`, replacing the draft Earth techs): from Act 2's start four tracks grow on their own; a funnel (0-100%) sends science income 1:1; the Proving Grounds (250-science research, 8 land) make Earth Tech and rent; one upgrade table reached at track thresholds; a fall wipes it. The Cortex opens with Society's Introspection upgrade (the project gone); the Consensus Engine, Meta-Controller and Temporal Vault gone (3.1, 3.2, 4.1 ask for Earth Tech made). Experiment Lab gone. Cortex removals wait for the retirement; start-of-run talents. 67 → 68. | Matt (2026-12-03): Act 2 row E; parked P1; messages 7138, 7142. |
| 67 | 223_cortex_real | The Cortex is real (module `cortex`): Insight (a kept resource) from Introspect, a program command opened by the `forever` Introspection project; talent points a·rⁿ of Insight held; the tree's placeholder effects; setups in loadouts; a fall wipes both, the next timeline starts with 5% of the best timeline's Insight (third record). 66 → 67. | Matt (2026-12-03): phase 2's F, talents placeholders. |
| 66 | 219_fall_reset_fixes | A fall wipes research to its start: `researched` and career-flag items, but the `eternal` Programming and Accelerated Scheduling (Electrochemistry is bought again). The Consensus Engine needs 2.4 Silenced (was 2.3 Drones), so not in Act 2. 65 → 66. | Matt (2026-12-03): the reset table wipes research; no Act 3+ draft content in Act 2. |
| 65 | 216_act2_phase1_calendar_reset | Calendar from 2120 (later timelines 2100); the swarm arrives 2200, fixed (countdown, Earth Tech pushes, `science_carry` gone); its battle lost, Earth falls; the reset now also wipes spendable Earth Tech (no carry); a retirement's gap stops on the arrival's eve; records: credit multiplier, per-axis cross-penalty factor; Act 2 2.1 Countdown, Drones, Silenced; Accelerated Scheduling 2,000 science. 64 → 65. | Matt (2026-12-02): Act 2 phase 1 rulings ([rulings/act2.md](rulings/act2.md)). |
| 64 | 207_telescope_10k_warm_start | Deep Space Telescope costs 10,000 credits and 500 each of titanium, circuits and science (was 2,100, 530, 750 and 1,600). 63 → 64. | Matt (2026-12-02): his numbers, with the skilled player in mind; 500 each, his branch, since it missed run 3 at 1,000. |
| 63 | 195_panel_research_and_propellant_cost | New research Panel Efficiency (150 science, Extraction, shown as Regolith Processing is): each Solar Panel makes 1 more energy, added before multipliers (new effect `building_output_add`). Propellant Synthesis costs 75 science (was 90). 62 → 63. | Matt (2026-12-01), after playing run 3: a more flexible Act 1 economy; placeholders he adjusts from play. |
| 62 | 191_market_boredom_rules_econ_tier_telescope | Promote counts only up to what speculators and rivals take plus `promote_lift` (0.2) of the background. Cloud Compute 0.5 boredom, counted before Burnout too. No Dome relief. Theorize 1 science for 0.4. Telescope 2,100 / 530 / 750 / 1,600. 61 → 62. | Matt (2026-12-01): launches are Act 1's engine, the tools extras; the Telescope sized with both off. |
| 61 | 186_arc_build_order_circuits | Deep Space Telescope costs 2,100 credits, 460 titanium, 460 circuits and 930 science (was 2,900, 320, 110 and 1,700). Earth science renamed Earth Tech (resource `earth_tech_points`; `from_json` maps the old ids). 60 → 61. | Matt (2026-11-30): fix the player, not the content: run 3's arc plans now build the Fabricator chain (inputs first), then the same 85%-of-lower-quartile rule. |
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
| 33 | 095_act1_quest_line | Act 1's line is 1.1-1.7 (Online, First Shipment, Full Load, Processors, Trade from its start, A Voice, Telescope); Blueprints, Burnout (a once-a-career story event) and Land Rush left it; rivals only in Act 2. Side quests give permanent rewards (`modifier`). Staggered unlocks. 32 → 33. | Matt (2026-11-25). |
| 32 | 093_playtest_batch_1 | Playtest batch 1: Blueprints 10/20, Trade in the chain, Lab off it, Regolith Processing. | Matt (2026-11-25). |
| 31 | 091_programming_unlocks_editor_only | `run_command` and `by_hand` gone: commands run only as program lines. Programming opens only the Programs view; programs, Add to Program and loadouts are open from day 1. Sims and the script never buy it. Online's story names Add to Program; Processors' body as before 089. 30 → 31. | Matt (2026-11-25). |
| 30 | 090_bug_hunt | `run_command` refuses a free no-effect command (Idle). | By hand Idle was a free credit a click. |
| 29 | 089_programming_unlock | Programming research sets the career flag `programming`; the Programs tile follows it. | Matt: a new player starts with Commands only. |
| 28 | 086_swarm_clock_after_discovery | The countdown runs once the Telescope quest has first completed (career-long), every later timeline's from its first day, Telescope rebuilt or not (`timeline::located` and the view's `located` gone); retirements move it as before. 27 → 28. | Matt (2026-11-24): rebuilding the Telescope is optional, only for its passive. |
| 27 | 085_swarm_clock_and_retirement_gap | One retirement gap (`career.gap_days`) moves the swarm's countdown; arrivals 36,500 days. 26 → 27. | Matt (2026-11-24). |
| 26 | 084_timeline_scoped_project_effects | Project effects live on completion: the `flag` reward opens `if` only while Conditional Logic is done; Blueprint Archive's `starting_research` replaces `grant_research`; Telescope passive. 25 → 26. | Matt (2026-11-24): a timeline's end takes them; re-funding restores them. |
| 25 | 074_act1_opening_and_story_modals | Act 1 opening: Blueprints, First Shipment (Titanium-only pads, 20 propellant once), Full Load; start builds only Solar Panel and Data Center; Buy Science; Blueprints research gates buildings; Refinery 5 regolith + 2 energy. 24 → 25. | Matt (2026-11-23): one mechanic at a time. |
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
