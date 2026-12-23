# 459: every test over 1 s

One test thread per binary, the five binaries side by side, slow lane included. The before was read
on a loaded box, so compare rows with each other, not the two columns. "new": split off another here.

| s after | s before | lane | binary | test |
| --- | --- | --- | --- | --- |
| 16.7 | 21.2 | slow | hh_sim | `autopilot::tests::a_fresh_career_on_the_autopilot_reaches_every_step` |
| 10.6 | 14.2 | slow | cli | `the_full_view_plays_the_ladders_pinned_games` |
| 8.4 | 10.0 | slow | cli | `a_game_is_the_same_whatever_the_thread_count` |
| 7.5 | 10.5 | slow | cli | `the_ladder_writes_results_and_plays_the_pinned_games` |
| 5.3 | 7.1 | slow | hh_sim | `autopilot::tests::current_gives_up_on_a_stall` |
| 5.0 | new | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_4` |
| 4.9 | new | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_3` |
| 4.1 | new | slow | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree_2` |
| 3.6 | new | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_2` |
| 3.5 | 3.4 | slow | hh_core | `tests::battle::keel_etas_skip_to_the_same_days_all_cases` |
| 3.4 | new | slow | hh_core | `tests::until_done_fuzz::random_until_done_blocks_go_round_and_end_as_the_rules_say_2` |
| 3.4 | 4.2 | slow | cli | `compare_pairs_two_configs_on_the_same_seeds` |
| 3.2 | 3.6 | slow | cli | `real_time_is_a_projection_that_changes_no_game` |
| 3.2 | 4.8 | fast | hh_wasm | `tests::cached_state_matches_a_fresh_parse` |
| 3.0 | 4.6 | slow | hh_sim | `live::tests::the_three_tiers_each_play_a_run_live` |
| 3.0 | 3.3 | fast | hh_sim | `playrecord::tests::a_record_keeps_quests_research_first_builds_and_why_runs_end` |
| 2.9 | 2.7 | fast | hh_core | `tests::arrival::timeline_1_falls_even_with_a_very_strong_fleet` |
| 2.9 | 3.6 | slow | cli | `the_handsoff_loadout_ships_and_buys_after_if_opens` |
| 2.9 | new | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_3` |
| 2.8 | new | slow | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form_4` |
| 2.7 | 4.5 | slow | hh_sim | `live::tests::the_live_players_play_past_act_1` |
| 2.5 | 4.1 | fast | hh_core | `tests::help::cards_stay_inside_what_is_met_through_a_scripted_game` |
| 2.5 | 3.3 | fast | hh_sim | `agents::tiers::no_tier_passes_the_one_above_it` |
| 2.4 | 2.8 | fast | hh_core | `tests::golden_game` |
| 1.7 | 2.1 | fast | cli | `agents_keep_their_knobs_and_cope_with_one_program` |
| 1.7 | 2.9 | fast | cli | `vs_human_sets_the_players_beside_the_human_and_finds_where_they_part` |
| 1.6 | 1.7 | fast | hh_sim | `farm::tests::a_timelines_record_is_the_plain_text_less_the_clock` |
| 1.6 | 1.8 | fast | hh_sim | `live::tests::the_ideology_changes_what_it_plays` |
| 1.5 | 20.4 | fast | hh_core | `tests::cortex_fuzz::random_cortex_play_keeps_a_legal_tree` |
| 1.4 | 1.6 | fast | hh_sim | `live::tests::an_ideology_from_a_fresh_game_still_builds` |
| 1.2 | 1.6 | fast | hh_core | `tests::economy::every_days_breakdown_adds_up_to_each_resources_change_late_unlocks` |
| 1.2 | 2.1 | fast | hh_sim | `playrecord::tests::a_record_reads_back_as_the_meter_measures` |
| 1.2 | 1.2 | fast | cli | `a_play_log_replays_to_its_final_state_and_measures_real_time` |
| 1.1 | 14.9 | fast | hh_core | `tests::program_fuzz::random_block_programs_play_alike_in_every_form` |
| 1.0 | 1.6 | fast | hh_sim | `ab::tests::an_arm_is_a_farm_read_with_its_change` |
| 0.9 | 1.5 | fast | cli | `vs_human_skilled_reads_an_older_record_and_today_replays_best_effort` |
| 0.8 | 1.1 | fast | cli | `vs_human_skilled_reads_the_play_record` |
| 0.4 | 5.3 | fast | hh_core | `tests::until_done_fuzz::random_until_done_blocks_go_round_and_end_as_the_rules_say` |
