# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row stays under
about 400 bytes; rows older than the last ten revisions are trimmed to a line (Matt,
2026-11-22): the item adding revision N's row trims row N − 10 in the same edit. The detail
is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 101-129](rules-history-101-129.md), [revisions 61-100](rules-history-61-100.md), [revisions 1-60](rules-history-1-60.md). When this page
nears the docs cap, the item adding a row moves the oldest one-line rows, a run of whole
revisions, to a new part `rules-history-<first>-<last>.md` and links it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 186 | 468_set_pads_and_last_result_hover | `set pads <good> up to N` switches any pad it needs, not only idle ones: No cargo, empty, returning (its timer kept), then loaded, least cargo first, the cargo back to stock. Short of N it fails, having switched what it can (it ran before, if any switched). The golden game is unmoved. 185 → 186. | Matt (Dec 23): two lines on two pads kept failing. |
| 185 | 467_foundation_grant_cost | Foundation Grant costs 3,000 credits (was 2,000) and 2,000 energy (was 1,000); its 500 titanium stays. The golden game is unmoved. 184 → 185. | Matt (Dec 23). |
| 184 | 466_fund_up_to_n | A `fund` line of a repeatable project (a ship, the Science Institute Grant) takes `up to N`: done at N completions this timeline, the project's rates, which it takes over, ending that day. A plain one is done, for `until done:`, after the first (was never) and funds on. The golden game is unmoved. 183 → 184. | Matt (Dec 23): `until done:` around a ship never ended. |
| 183 | 464_compatibility_debt_sweep | Forms and names the game no longer writes don't read in programs (`into program B`, unquoted saved names, `load launch pads`, `fund humanist`, `set game speed`, `fund X all`, 461's seven old names); a saved line that no longer reads is kept as red text, its program whole. Loading converts nothing. Play is unmoved; the state loses `flag_research`, so its fingerprints move. 182 → 183. | Matt (Dec 23): no compatibility code. |
| 182 | 463_continue_break_breakpoint | Two free program lines, with Conditional Logic: `continue` goes round the innermost `while` or `until done:` (an `until done:` always for a fresh pass), or back to the program's first line; `break` leaves that loop. The line that pauses the game, `break` until now, is `breakpoint`; a `break` in an old save reads as the new one. The golden game is unmoved. 181 → 182. | Matt (Dec 23): loop control that reads as in C. |
| 181 | 462_project_cost_swaps | Six projects swap one cost: Foundation Grant 1,000 energy, Lunar Cartography 500 propellant, Mining Charter 1,500 Helium-3 (each for its science), Research Archive 1,000 ice (for circuits), Picket 1,350 and Cutter 2,700 propellant (for titanium). Theorems cost 500, 1,000, 2,500, 6,000 and 30,000 (D to S; were 100 to 1,000,000). 180 → 181. | Matt (Dec 23): use what projects ignored; Class S hard, not impossible. |
| 180 | 461_editor_autocomplete_and_renames | A Theorem learned while paused, or waiting for its Axioms, can be taken back (`cortex_unlearn`). Seven names change (Excavator, Class D to S Theorems, Laser Uplink, Mining Charter, Power Export Treaty, Fusion Accord, Cryo Data Center); a program with an old one still reads. The golden game is unmoved. 179 → 180. | Matt (Dec 23): a draft undoes freely; names that fit and complete quickly. |
| 179 | 458_bug_hunt | A program edited inside an `until done:` pass: a line added, changed or moved in above the pointer, a goal raised, or the block put around lines already passed, holds the block for one more pass; so do the goals under an `if` chain whose waiting `else if` was deleted. A loop body's last line deleted under the pointer, or its count lowered to the days done, goes round where the loop does. A `research` line whose item is kept for good is done, no longer locked and failed. A respec undone by hand no longer holds later talents to the retirement. A talent an older tree had cut off no longer blocks taking another back. The golden game is unmoved. 178 → 179. | Bug hunt: blocks ended with goals unmet. |
| 178 | 456_until_done_skipped_goals | An `until done:` block goes round while a goal an `if` skipped is unmet (`up to N`, `up to rank K`, `research X`, `fund <project>`); a condition on the run or timeline number excepted. A `set pads ... up to N` line that ran short of N is not done. The golden game is unmoved. 177 → 178. | Matt (Dec 22): a block ended with its goals unbuilt. |
| 177 | 455_cortex_two_way_lines_and_talents | Cortex lines work both ways: a talent opens from any talent it shares a line with. Vigilance's Low profile to Fund Nationalists line is gone. Four talents: Calm industry 15% (was 20%); Refinery is Propellant +30%; +10% to all gathering is Ice Extractors +50%; 2 Credits a day a positive rank is 0.1 Insight. 176 → 177. | Matt (Dec 22): no talent plainly eclipses another. |
| 176 | 453_boomtown_shortcut_screenshots | Boomtown counts each building owned once, its goal 15 by day 100 (was 22); the run's count of Insight paid to ATLAS leaves the state. | Matt (Dec 22). |
| 175 | 452_language_researches | The program language opens through three researches kept for good: Programming, Conditional Logic, Metaprogramming. | Matt (Dec 22): buy three and be done. |
| 174 | 449_cortex_restructure | The Cortex's connections rebuilt: any one line opens a talent; Knowledge Exchange, War Footing and two more talents. | Matt (Dec 22). |
| 173 | 448_institutes_and_swarm_cut | Science Institute Grant and the capstones add to Earth's research; the swarm's scale cut to 2.2. | Matt (Dec 22). |
| 172 | 446_bug_hunt | A repeat counted by a variable survives an edit; a waiting `else if` typed over is still checked; a `load` that finds its lines there leaves the tab saved. | Bug hunt. |
| 171 | 444_earth_research_x10 | Earth's own research ×10; Focus reaches Fringe and lasts through the gaps; three projects add to Earth's research. | Matt (Dec 21): Focus the main lever. |
| 170 | 443_clear_program_tab | An emptied program tab is a cleared one: its source and saved state go too; `undo_clear` brings the lines back. | Matt (Dec 21). |
| 169 | 442_load_into_this_tab | A program line's tab may be `this`, the tab the line runs in. | Matt (Dec 21). |
| 168 | 438_programs_else_if | Programs take `else if <condition>`: a chain of branches at the `if`'s depth. | Matt (Dec 21). |
| 167 | 436_processors_one_on_a_at_run_start | A new run starts with one processor on Program A and the rest free. | Matt (Dec 21). |
| 166 | 431_readings_and_tech_level | Tech level and its reading; days since a purchase removed; a Fund line takes `up to rank K`. | Matt (Dec 20). |
| 165 | 430_processors_repeat | Processors repeat a line, one costed line a day; they no longer speed a program up. | Matt (Dec 20). |
| 164 | 428_effect_audit | A Storage Depot stores 40 titanium (was 30) and 80 regolith (was 75); the Lava-Tube Vault moves with it. | Matt (Dec 20). |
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
