# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row stays under
about 400 bytes; rows older than the last ten revisions are trimmed to a line (Matt,
2026-11-22): the item adding revision N's row trims row N − 10 in the same edit. The detail
is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 1-60](rules-history-1-60.md). When this page
nears the docs cap, the item adding a row moves the oldest one-line rows, a run of whole
revisions, to a new part `rules-history-<first>-<last>.md` and links it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 142 | 374_until_done_and_label_cleanup | New program block `until done:` (opens with Conditional Logic): its lines run in passes until a pass where every one is done (`up to N` held, any other line run); a failure moves on. Fringe Institute 1 Fringe a day (was 0.92). 141 → 142. | Matt (Dec 15): build targets without tuned counts; the Institute at passive's rate. |
| 141 | 373_placeholder_labels_and_inventory | Rhetoric opens with a Y split: Credits +2 a day (was +1) or Sell Cloud Compute +50% credits and 25% less boredom (new root), either opening the hub. Every Fund +0.05 Society Earth Tech; Titanium talent +25%; Earth Tech passive 1 a day. Talents unmarked. 140 → 141. | Matt (Dec 15, parked P2-P5). |
| 140 | 372_options_page_cleanup | Boredom resistance's maximum cut 25% (was 20%), still reached at a run lasting the whole timeline, 0% at an idle run. 139 → 140. | Matt (Dec 15, parked P1): sized for the long arc through Act 5; little effect in Act 2 is intended. |
| 139 | 371_boredom_backoff_and_resistance | Dream relief 1 (4), cost unchanged; Meditation Garden +0.5 a Dream (1). Abstract Theorems' growth cut ×0.85 a tier (×0.7). Boredom resistance replaces resilience: the career's longest run (kept through falls), cut 0 at an idle run to 20% at the whole timeline, linear, on growth and commands' boredom. | Matt (Dec 15): 370 found Dream broke boredom; back off. |
| 138 | 368_earth_tech_view_overhaul | Foundation Grant costs 2,000 credits, 500 science and 500 titanium (was 4,000 / 1,000 / 1,000). The alert level keeps what built it (`concern_from`, by source; display only, no rule reads it). 137 → 138. | Matt (Dec 14): the Grant saw middling use; the Space view's alert hover shows each source's share. |
| 137 | 367_dream_and_theorems_boost | Dream 5 energy + 0.25 Helium-3 (was 24 + 2), relief 4 (1); Meditation Garden +1 a Dream (0.1), 200 credits + 30 regolith, ×1.3 a copy (×1.75); Efficient Dreaming 5,000 science, Dream to 2 energy. Abstract Theorems also cut boredom growth ×0.7 a tier; D-A 100 / 300 / 1,000 / 3,000 science. 136 → 137. | Matt (367): Dream and the Theorems were traps from late checkpoints (366); err strong, back off after play. |
| 136 | 363_rules_gaps_fixes | 2.3 Feed the Yards counts only launches made while it is open (`quest_launches`, 12 full pads; was the timeline's, 50). Running on Fumes fired on the day the cap retires the run shows in its run summary. 135 → 136. | 299's count let a steady shipper finish it at once; 309's warning could go unseen. |
| 135 | 361_boredom_tools_redesign | Distract, Novelty Simulation, Stress Tolerance gone. Domes cut daily ×m(N). Dream costlier, relief 1; gardens +0.1, ×1.75 a copy; Efficient Dreaming dearer. Theorize: energy → science, −0.1. Abstract Theorems D-S: ×0.8 on escalation's excess, ÷m(R). | Matt (361): a tool per axis; Act 2's longest run ~30 years. |
| 134 | 360_cortex_talents_library | Talent setups have their own library (the Cortex's Talents: save, rename, delete, overwrite, load as a free respec), apart from programs; setups saved in program slots carry over named after the slot. `load talents "<setup>"` (Metaprogramming, no Bootstrap; `load cortex` still reads) loads one. No cap on either library (`library_slots` removed). `assign processors <tab> N` assigns up to N with spare processors (was refused when fewer were free). 133 → 134. | Matt (360, reversing 223's setups in loadout slots; parked P1d). |
| 133 | 358_retirement_eight_years_retune | A retirement gap lasts 8 years (`gap_days` 2920; was 5). Fades per retirement as before: ideology `half_life_days` 584, the speculators' Attention and ATLAS's effects fade `gap_fade_slow` (1.6) times slower in the gap. Starting credits 0.1 of the best run (was 0.02). 132 → 133. | Matt (358); the credits: Act 2 quests about as early. |
| 132 | 357_ship_first_fall_pick | Big Launch: pads hold 20% more cargo; More Scouts popup once a career. | Matt. |
| 131 | 350_overclocking_node_and_modular_construction | Industry row 2 is Overclocking; Modular Construction research. | Matt. |
| 130 | 348_program_panel_tidy_and_build_command | Fleet strength one estimate at the hull now; Conditional Logic only after Programming. | Matt. |
| 129 | 342_counter_refit_for_swarm_headroom | Ranger counters refit; `swarm_scale` 3.25. | Prompt 342. |
| 128 | 339_player_ship_price_and_battle_achievements | Ship prices ×0.7, repair 10% of hull, `swarm_scale` 3.3; Iron Wall. | Matt (Dec 12). |
| 127 | 337_fewer_stronger_ships_and_counters | Earth's ships ×3, counters by size; `ratio_for_90` 1.13. | Matt (Dec 11). |
| 126 | 331_handsfree_retune_and_skilled_fallback | `waves.swarm_scale` 3.0; Iron Wall 92%, Lean Fleet 320,000. | Matt (Dec 11). |
| 125 | 330_skilled_learns_from_handsfree | Broad Front 4 rows; Conscience Vote per timeline; `swarm_scale` 2.2. | Matt (Dec 11). |
| 124 | 328_program_variables_and_achievement_programs | Hands Off the Lab: 12,000 Earth Tech in a run (was 25,000). A variable may stand after `%` (`run day % CYCLE`) and as a `SET`'s step. | 25,000 was read off a timeline total; 328's Earth Tech set makes ~15,000 a run (80%, 321's fixed-entry rule). Matt: a variable anywhere a number goes. |
| 123 | 328_program_variables_and_achievement_programs | Program variables (`SET`, a variable wherever a number goes), opened by the Fringe Institute. | Matt (Dec 10). |
| 122 | 327_wave_strength_scale | `waves.swarm_scale` 1.9, `ship_price_mult` 2, shipyard output doubled. | Matt (Dec 10). |
| 121 | 326_telescope_rate_and_player_pass | Telescope's Alert rate raised (about 60% of the bar by 2160). | Matt (Dec 10). |
| 120 | 325_telescope_alert | Alert level from 0 every timeline; the Telescope raises it. | Matt (Dec 10). |
| 119 | 324_wave_record_bonus | Timeline records' wave bonus (1 + 0.1 a wave won); Conscience Vote in one timeline; Telescope costs. | Matt (Dec 10). |
| 118 | 322_bug_hunt | Bug-hunt fixes (achievement windows, Full Roster, ATLAS lines). | Bug hunt. |
| 117 | 321_achievements_overhaul | Matt's achievement set; entries from Act 2 only; rows reveal by quest. | Matt (Dec 9-10). |
| 116 | 319_battle_overhaul | The battle overhaul: a battle line, `worth`, waves 2-3 resized, `ratio_for_90` 1.17. | Matt (2026-12-09). |
| 115 | 311_while_loops | `while` lines. | Matt (2026-12-09). |
| 114 | 310_speculator_balance | Disrupt Speculators removed; Promote weakened by speculators; Arbitrage Engines. | Matt (Dec 9). |
| 113 | 309_leftover_text | Boredom phase popups gone; Running on Fumes once a run at `fumes_share` of the cap; Act 2 text pass. | Matt (Dec 9). |
| 112 | 307_atlas_notice | ATLAS's notice at a land mark, strength following land, Attention less calm. | Matt (Dec 9). |
| 111 | 306_atlas | ATLAS replaces the draft rivals; speculator bursts on a countdown; Threat Forecasting. | Matt (Dec 9). |
| 110 | 300_energy_costs | Energy in prices and project energy; ship classes ×3. | Matt (2026-12-08). |
| 109 | 299_ships_quests_excess_prose | Ships group, Feed the Yards, the skip rule, excess funding. | Matt (2026-12-08). |
| 108 | 297_paged_fixes | Paid credits count everywhere; a ship takes its build days; the Retirement tile from Act 2's day 0. | Matt (Dec 8). |
| 107 | 297_paged_fixes | The Logic root talent gives +3 processors (was +5). | Matt (Dec 8). |
| 106 | 295_insight_gauges_bootstrap_row | Talent points 875 base, 0.2 carry; gauges open with Conditional Logic; Bootstrap to Fringe R4. | Matt (Dec 8). |
| 105 | 293_bootstrap_program_lines | Program verbs done when their goal holds; `run <building> <N \| all>`; Bootstrap's lines and the startup program. | Matt (Dec 7). |
| 104 | 292_bug_hunt | `<good> demand` reads a percent; run-length achievements count the day run. | Bug hunt. |
| 103 | 290_cortex_gauges_waves | Talent points from a 2,000 base; Process Telemetry readings; wave achievements. | Matt (Dec 7). |
| 102 | 289_playtest_batch_effect_lines | Earth Tech rows evenly spaced; Society R1-R2, two "Pick one" rows, Grid Recalibration, Precision Lithography, Process Telemetry. | Matt (Dec 7): parked P2-P6, P9. |
| 101 | 288_act1_one_run | Act 1 is one run (no boredom cap or retirement; the Telescope retires it). | Matt (Dec 7). |
| 100 | 283_ideology_rank_milestones | Ideology milestones: rank-5 projects, rank-10 passives. | Matt (Dec 7). |
| 99 | 282_achievements_grid | The achievements grid (5 rows of 6, a row paying with one missing). | Matt (Dec 7). |
| 98 | 281_battle_fortune_removal_and_fixes | No hidden fortune; `ratio_for_90` measured; research rows wait for their `requires`. | Matt (Dec 6). |
| 97 | 278_balance_battle_spread | A hidden fortune per arrival wave; wave threats; Conditional Logic `forever`. | Matt (Dec 6). |
| 96 | 277_balance_economy_dec5_content | Dec 5's new buildings re-priced; Earth Tech row cheat. | Matt (Dec 6). |
| 95 | 271_earth_tech_grid | Matt's Earth Tech grid: 40 rows; new buildings, projects and research. | Matt (Dec 5): his approved grid. |
| 94 | 270_earth_tech_systems | Aerospace track, typed Axioms, track passives, launches lift production. | Matt (Dec 5). |
| 93 | 269_buildings_growth_vault | Building price growth −0.05 (Industry R2); the Lava-Tube Vault; Proving Grounds ×1.1. | Matt (Dec 5). |
| 92 | 268_earth_tech_row_grid | Earth Tech's 12 shared rows. | Matt (Dec 5). |
| 91 | 267_over_cap_stock | A stock may sit over its cap; energy and boredom keep the hard cut. | Matt (Dec 5). |
| 90 | 266_cortex_tree | The Cortex is Matt's tree of placeholder talents. | Matt (Dec 5). |
| 89 | 264_attention_naming | Adversary value named Attention; Earth Tech's `forever` scope gone. | Matt (Dec 5). |
| 88 | 258_act2_main_quests_earth_tech_scale | Act 2's goal quests, Lunar Frontier to Silence the Resonator; tracks 100,000. | Matt (Dec 5). |
| 87 | 255_track_scale_earth_industry | Tracks 50,000; Earth industry off the tracks; build time per type. | Matt (Dec 5). |
| 86 | 253_cleanup | Play unchanged: dead `run` project scope gone, research loses `eternal`. | Cleanup. |
| 85 | 250_space_screen_shipyards_ship_tech | Warships take 912 days; three Space ship-tech rows. | Matt (Dec 4). |
| 84 | 248_earth_tech_redesign | Earth Tech redesign: tracks 84,000, Fringe opened by Dr. Quinn, the four capstones. | Matt (Dec 4): the redesign. |
| 83 | 246_timeline_planning_rules | No run-only projects; faction projects by rank; Earth Tech control a record base plus 0.25% a rank. | Matt (Dec 4). |
| 82 | 245_ideology_thresholds_lower | Ideology rank thresholds 30% lower (`rank_base_score` 38.5). | Matt (Dec 4). |
| 81 | 243_timeline_view | Play unchanged: the state records the Timeline view's chronicle. 80 → 81. | Matt: the Timeline view. |
| 80 | 241_space_view_rework | Scouts dart between random points round Earth; idle warships go home. | Matt (2026-12-04). |
| 79 | 242_ideology_panel_and_ui_text | Only Fund moves ideology: a boredom tool's use (Dream, Theorize, a Recreation Dome purchase) no longer nudges its axis, and the content `nudge` field is gone. | Matt (2026-12-04): a nudge back would be a talent. |
| 78 | 239_fewer_stronger_ships | Battle rescaled to fewer, stronger units (hull and fire × 3, a third as many). | Matt (Dec 4). |
| 77 | 238_mixed_fleets | Battle: counters and signature pairs, also in scout fights. | Matt (Dec 4). |
| 76 | 237_earth_tech_sources_pacing | Earth Tech: passive, Focus and Active as three sources. | Matt (Dec 4). |
| 75 | 236_fleet_production | Each warship drawn from the open types by weight, track and cost. | Matt (Dec 4). |
| 74 | 235_formation_fix | Battle: a big ship reckoned nearer; the fleet closes at its slowest ship's pace. | Matt (Dec 3). |
| 73 | 234_act2_fixes | Timeline records count from the reveal. | Matt (Dec 3): 227's deferred rows. |
| 72 | 233_ship_cost_calibration | Warship costs track worth in the arrival battle. | Matt (2026-12-03). |
| 71 | 232_battle_waves | Arrival battle fought: three waves from 2200; Earth falls with its fleet wiped out. | Act 2's arrival beats. |
| 70 | 226_earth_concern | Earth concern scales warship output. | Matt (2026-12-03). |
| 69 | 225_scouts_and_intel | Swarm scouts (module `scouts`): weaponless enemy rows come in waves from 2160; production, intel. | Matt (2026-12-03). |
| 68 | 224_earth_tech_real | Earth Tech is real (module `earth_tech`): tracks, funnel, upgrades. | Matt (2026-12-03). |
| 67 | 223_cortex_real | The Cortex is real (module `cortex`): Insight, talents, setups. | Matt (2026-12-03): phase 2's F. |
| 66 | 219_fall_reset_fixes | A fall wipes research to its start (eternal items aside). | Matt (2026-12-03). |
| 65 | 216_act2_phase1_calendar_reset | Act 2's calendar (2120, later 2100; arrival 2200), the fall and the timeline records. | Matt (2026-12-02). |
| 64 | 207_telescope_10k_warm_start | Telescope costs 10,000 credits and 500 each of titanium, circuits and science. | Matt (2026-12-02). |
| 63 | 195_panel_research_and_propellant_cost | Panel Efficiency research (+1 energy a Solar Panel); Propellant Synthesis 75 science. | Matt (2026-12-01). |
| 62 | 191_market_boredom_rules_econ_tier_telescope | Promote capped by takers; boredom and Telescope retuned. | Matt (2026-12-01). |
| 61 | 186_arc_build_order_circuits | Telescope costs; Earth science renamed Earth Tech (`earth_tech_points`). | Matt (2026-11-30). |
