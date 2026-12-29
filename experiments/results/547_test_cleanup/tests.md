# 547: every test over 1 s, before or after

One test thread per binary, the five binaries side by side, slow lane included, on a quiet box
(`-Z unstable-options --report-time`). "new": split off another here.

| s after | s before | lane after | binary | test |
| --- | --- | --- | --- | --- |
| 10.7 | 15.4 | slow | hh_sim | `autopilot::tests::a_fresh_career_on_the_autopilot_reaches_every_step` |
| 5.4 | 5.3 | slow | hh_sim | `handsfree::tests::a_set_takes_over_a_saved_career` |
| 5.0 | 7.7 | slow | cli | `the_ladder_writes_results_and_plays_the_pinned_games` |
| 4.6 | 10.4 | slow | cli | `the_full_view_plays_the_ladders_pinned_games` |
| 3.7 | 7.8 | slow | cli | `a_game_is_the_same_whatever_the_thread_count` |
| 3.4 | 3.5 | slow | cli | `compare_pairs_two_configs_on_the_same_seeds` |
| 3.2 | 3.6 | slow | hh_core | `tests::until_done_fuzz::random_until_done_blocks_go_round_and_end_as_the_rules_say_2` |
| 3.0 | 5.4 | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_3` |
| 2.8 | 6.7 | slow | hh_sim | `handsfree::tests::each_plain_program_earns_its_hands_free_run_entry` |
| 2.7 | 2.9 | slow | cli | `real_time_is_a_projection_that_changes_no_game` |
| 2.7 | 2.5 | slow | hh_core | `tests::battle::keel_etas_skip_to_the_same_days_all_cases` |
| 2.6 | 4.8 | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_4` |
| 2.5 | 2.5 | slow | cli | `the_handsoff_loadout_ships_and_buys_after_if_opens` |
| 2.5 | 2.5 | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_2` |
| 2.4 | 2.5 | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_4` |
| 2.3 | 2.4 | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_3` |
| 2.3 | 4.0 | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_2` |
| 2.3 | 2.1 | slow | hh_sim | `live::tests::the_live_players_play_past_act_1` |
| 2.1 | 2.5 | slow | hh_sim | `agents::tiers::no_tier_passes_the_one_above_it` |
| 1.9 | 1.7 | slow | hh_sim | `live::tests::the_three_tiers_each_play_a_run_live` |
| 1.8 | 1.8 | fast | cli | `vs_human_sets_the_players_beside_the_human_and_finds_where_they_part` |
| 1.7 | 3.0 | slow | hh_core | `tests::battle::played_fights_bear_the_mix_rule_out` |
| 1.5 | 1.8 | fast | hh_core | `tests::arrival::timeline_1_falls_even_with_a_very_strong_fleet` |
| 1.5 | 6.0 | slow | hh_sim | `autopilot::tests::current_gives_up_on_a_stall` |
| 1.5 | 1.5 | fast | cli | `agents_keep_their_knobs_and_cope_with_one_program` |
| 1.4 | 3.2 | fast | hh_core | `tests::help::cards_stay_inside_what_is_met_through_a_scripted_game` |
| 1.4 | 1.2 | slow | hh_sim | `live::tests::the_ideology_changes_what_it_plays` |
| 1.3 | 1.5 | fast | hh_sim | `farm::tests::a_timelines_record_is_the_plain_text_less_the_clock` |
| 1.3 | 1.2 | fast | hh_sim | `live::tests::an_ideology_from_a_fresh_game_still_builds` |
| 1.2 | 1.6 | fast | hh_core | `tests::typed_variables::a_line_does_what_the_same_line_with_the_name_does` |
| 1.2 | 3.5 | fast | hh_core | `tests::golden_game` |
| 1.1 | 2.4 | fast | hh_sim | `playrecord::tests::a_record_keeps_quests_research_first_builds_and_why_runs_end` |
| 0.9 | 1.2 | fast | cli | `a_play_log_replays_to_its_final_state_and_measures_real_time` |
| 0.8 | 1.4 | fast | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree` |
| 0.8 | 1.7 | fast | hh_core | `tests::complete::a_new_game_is_offered_nothing_the_pickers_do_not_show` |
| 0.6 | 1.1 | fast | hh_sim | `playrecord::tests::a_record_reads_back_as_the_meter_measures` |
| 0.5 | 1.1 | fast | cli | `vs_human_skilled_reads_an_older_record_and_today_replays_best_effort` |
| 0.5 | 1.2 | fast | hh_core | `tests::economy::every_days_breakdown_adds_up_to_each_resources_change_late_unlocks` |
| 0.4 | 23.8 | slow | hh_sim | `handsfree::tests::platform_votes_set_earns_it_in_a_later_timeline` |
| 0.0 | 3.4 | fast | hh_wasm | `tests::cached_state_matches_a_fresh_parse` |
| 0.0 | 2.0 | fast | hh_core | `tests::projects::a_short_stock_never_leaves_a_project_one_step_from_done` |
