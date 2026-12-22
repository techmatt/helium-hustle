# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row stays under
about 400 bytes; rows older than the last ten revisions are trimmed to a line (Matt,
2026-11-22): the item adding revision N's row trims row N − 10 in the same edit. The detail
is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 61-100](rules-history-61-100.md), [revisions 1-60](rules-history-1-60.md). When this page
nears the docs cap, the item adding a row moves the oldest one-line rows, a run of whole
revisions, to a new part `rules-history-<first>-<last>.md` and links it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 173 | 448_institutes_and_swarm_cut | Science Institute Grant: a repeatable timeline project (25,000 credits, 1,000 science, ×1.25 each) adding 2 a day to Earth's research and 1% to Focus. All five Cortex capstones add 3 a day. Rationalist's Earth Tech bonus multiplies Focus too. `waves.swarm_scale` 3.25 → 2.2 (`strength_scale` follows: wave 1 still reads 100). Old saves' track points no longer scale. 172 → 173. | Matt (Dec 22): invest to raise Earth's research; a weaker swarm for now. |
| 172 | 446_bug_hunt | An edit no longer cuts short a repeat whose count is a variable (`BATCH x idle` lost its days left). A waiting `else if` whose condition is typed over is still checked, and one made an `else` runs its body. A `load` that finds its tab already holding its lines leaves the tab saved. The golden game is unmoved. 171 → 172. | Bug hunt. |
| 171 | 444_earth_research_x10 | Earth's own research ×10 (`passive_per_day` 10, `track_total` 1,000,000, Fringe Institute 10 a day, a Fund's Society talent 0.5); Focus reaches Fringe and lasts through retirement gaps; the Telescope, Artificial Cognition and the Laser Uplink add 4, 3 and 2 a day to Earth's research. An older save's track points scale once. 170 → 171. | Matt (Dec 21): Focus the main lever. |
| 170 | 443_clear_program_tab | A program tab whose last lines go is a cleared one: its source, inline mark and saved state go too, so lines written anew count as never saved (a `load ... into` is held back). `undo_clear` brings the lines back as they stood; a tab saves its clears (`Program.cleared`) until a load. The golden game is unmoved. 169 → 170. | Matt (Dec 21): an emptied tab read as unsaved. |
| 169 | 442_load_into_this_tab | A program line's tab may be `this`, the tab the line runs in (JSON `"tab": "this"`): both `load ... into` forms and `assign processors`. Read as the line runs, then exactly as that tab's letter; the line keeps the word. Without it play is as before; the golden game is unmoved. 168 → 169. | Matt (Dec 21): a saved program can act on its own slot. |
| 168 | 438_programs_else_if | Programs take `else if <condition>` (op `else_if`): branches at the `if`'s depth, meaning an `if` nested under each `else`. One checked costs the day; one reached from a branch that ran is passed free with its body. A program saves `else_if` only while one waits. Without the line, play is as before; the golden game is unmoved. 167 → 168. | Matt (Dec 21): flat chains, not nesting. |
| 167 | 436_processors_one_on_a_at_run_start | A new run starts with one processor on Program A (`programs.start_processors`) and the rest free, after a retirement (by hand, forced or a program's `retire`), a fall, a won timeline and into Act 2's first run alike; before, every processor started on Program A. A program takes more with its own `assign processors` line. 166 → 167. | Matt (Dec 21): the +3 processors talent's four all sat on Program A after a retirement. |
| 166 | 431_readings_and_tech_level | Each Earth Tech track has a Tech level (its position reached, 1 to 12) and a reading for it. Ideology rank and Tech level read with `if` and their panel, without Process Telemetry. Days since a purchase is removed (a saved line using it, and its block, kept as text). A Fund line may carry `up to rank K`. 165 → 166. | Matt (Dec 20): fund to a rank, push a track to a level. |
| 165 | 430_processors_repeat | Processors repeat, they don't speed up: a program's pointer moves at most one costed line a day, and that line runs once per processor running on it (an `if`, `while` or `until done:` is checked once; a command's count is days on its line; an `up to N` line stops at its target mid-day). A line's result is partial when only some runs went through; the tab light counts runs. 164 → 165. | Matt (Dec 20): one line lit a day, for readability. |
| 164 | 428_effect_audit | A Storage Depot stores more: titanium 30 → 40, regolith 75 → 80 a depot (its other four stores stay); the Lava-Tube Vault, 10 Depots' worth, moves with it (titanium 400, regolith 800). Apart from that the item changed no play: card text, and the AI Consciousness Act's ×1 growth reward dropped. 163 → 164. | Matt (Dec 20): solar panels were too restrictive to build otherwise. |
| 163 | 425_bug_hunt | A project whose every cost is paid completes at the day's drain with no rate set. | Bug hunt. |
| 162 | 420_focus_multi_general_hovers | `focus` names one or more Earth Tech tracks, ticking exactly those. | Matt (Dec 20). |
| 161 | 417_buy_at_cap_done | `buy <resource>` at its cap is `done`; Storage Depot +30 Titanium cap; Cartography, Blueprint Archive and Market Cornering reworked. | Matt (Dec 20). |
| 160 | 416_break_on_load_failure | A `break` line, free like a note; a failed `load` says why (play unchanged). | Matt (Dec 20). |
| 159 | 410_inline_load | Inline code in `load`: `load {introspect; fund nationalists} into B`, plain lines only (play unchanged). | Matt (Dec 19). |
| 158 | 409_funded_project_lines | Modular Construction hidden until an Act 3 gate exists; a project cost line paid in full shows "✓ Funded" (play unchanged). | Matt (Dec 19). |
| 157 | 406_players_catch_up_and_instruction_trial | Rules unchanged: the golden game's script reads every pad, idles for a launch's energy and builds its second pad on `returning pads > 0`; its fingerprint moves. | 403/405's catch-up of the players. |
| 156 | 405_fund_until_complete | A `fund <project>` line is done exactly when its project is completed; `all` is written `max`; a pad launch also draws `energy_per_pad` 50 energy. | Matt (Dec 18). |
| 155 | 403_pad_return_timer | Launch pads return: `launch_cooldown` days (25) neither loading nor launching; the reading `returning pads`. | Matt (Dec 18). |
| 154 | 402_library_save_ctrl_s | Play unchanged: each tab remembers its source Library program (`Program.source`); the view adds `source` and `unsaved` per tab. | Matt (Dec 18). |
| 153 | 401_propellant_grant_hover_cards | Propellant discovery once a career, Propellant Synthesis shown every run after; Foundation Grant's free start; locked lines say "requires X". | Matt (Dec 18). |
| 152 | 398_paged_fixes_batch | A tab's unapplied Text draft counts as unsaved edits for a `load ... into` it (`set_program_draft`); Insight's day flows show ATLAS's share. | Matt (Dec 18). |
| 151 | 395_library_overwrite_button_and_load_block | A `load ... into` never replaces a tab's unsaved edits (`Program.saved`). | Matt (Dec 17). |
| 150 | 393_instruction_dedup_and_short_names | Pad lines one form each: `load pads [good]`, `launch pads [good]`. | Matt (Dec 17). |
| 149 | 392_science_zero_bug_and_quiet_saves | Science's day flows show the Earth Tech funnel's share (display only). | 392's bug. |
| 148 | 391_text_auto_apply_and_load_placeholders | Empty-library `load` placeholders; a line on one is done. | Matt (Dec 17). |
| 147 | 389_save_same_name_overwrites | A save under a held name replaces it. | Matt (Dec 17). |
| 146 | 388_buy_land_up_to | `buy land up to N` program line. | Matt (Dec 17). |
| 145 | 386_archive_fuel_cells_rich_fuel_mix | Research Archive cheaper; Fuel Cell Array price; Rich Fuel Mix. | Matt (Dec 16). |
| 144 | 377_adversaries_copy_restart_button_generous_neighbor | Grid disruption drains every energy building; ATLAS wake 0.5; Generous Neighbor per timeline; `restart_program`. | Matt (Dec 15). |
| 143 | 376_cortex_pause_draft_and_career_pickers | Cortex edits while paused a draft; the career's unlocked set. | Matt (Dec 15). |
| 142 | 374_until_done_and_label_cleanup | `until done:` blocks; Fringe Institute 1 Fringe a day. | Matt (Dec 15). |
| 141 | 373_placeholder_labels_and_inventory | Rhetoric opens with a Y split; every Fund +0.05 Society Earth Tech; Earth Tech passive 1 a day. | Matt (Dec 15). |
| 140 | 372_options_page_cleanup | Boredom resistance's maximum cut 25% (was 20%). | Matt (Dec 15, parked P1). |
| 139 | 371_boredom_backoff_and_resistance | Dream relief 1, Meditation Garden +0.5; boredom resistance replaces resilience. | Matt (371). |
| 138 | 368_earth_tech_view_overhaul | Foundation Grant cheaper; the alert level keeps its sources. | Matt (368). |
| 137 | 367_dream_and_theorems_boost | Dream and Meditation Garden buffed; the Theorems cut boredom growth. | Matt (367). |
| 136 | 363_rules_gaps_fixes | Feed the Yards counts launches while open; Running on Fumes in the run summary. | 299, 309. |
| 135 | 361_boredom_tools_redesign | Boredom tools redesigned: one per axis. | Matt (361). |
| 134 | 360_cortex_talents_library | Talent setups get their own library; `load talents`; no library cap. | Matt (360). |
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
