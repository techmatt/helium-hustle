# 286: per-test times, before and after

Every test over 0.8 s on either side: each binary alone, `--include-ignored --test-threads=1
-Z unstable-options --report-time`, on a busy box (the write-up's README). A dash: the test
doesn't exist on that side (renamed or split). Then each binary's sum.

| Binary | Test | Before (s) | After (s) |
|---|---|---|---|
| hh-sim hh_sim | `a_fresh_career_on_the_autopilot_reaches_every_step` | 21.94 | 19.91 |
| hh-core hh_core | `every_days_breakdown_adds_up_to_each_resources_change_late_unlocks` | 17.46 | 0.68 |
| hh-core hh_core | `every_days_breakdown_adds_up_to_each_resources_change_rich` | 11.83 | 0.42 |
| hh-core hh_core | `every_days_breakdown_adds_up_to_each_resources_change_new_game` | 11.24 | 0.39 |
| hh-sim hh_sim | `current_gives_up_on_a_stall` | - | 6.31 |
| hh-sim hh_sim | `current_plays_until_the_quest_is_active_or_gives_up_on_a_stall` | 5.88 | - |
| hh-sim cli | `the_ladder_writes_results_and_plays_the_same_games_on_both_views` | 4.03 | - |
| hh-core hh_core | `keel_etas_skip_to_the_same_days` | 3.84 | 0.51 |
| hh-sim cli | `a_game_is_the_same_whatever_the_thread_count` | 3.51 | 3.15 |
| hh-core hh_core | `unlocks_mean_fewer_starter_ships_and_more_types` | 3.03 | 0.58 |
| hh-sim hh_sim | `the_live_players_play_past_act_1` | 2.49 | 2.69 |
| hh-core hh_core | `keel_etas_skip_to_the_same_days_all_cases` | - | 2.50 |
| hh-sim cli | `vs_human_sets_the_players_beside_the_human_and_finds_where_they_part` | 2.20 | 1.31 |
| hh-sim cli | `a_play_log_replays_to_its_final_state_and_measures_real_time` | 2.19 | 0.81 |
| hh-sim hh_sim | `casual_trails_medium_trails_skilled` | 2.08 | 0.84 |
| hh-sim cli | `the_full_view_plays_the_ladders_pinned_games` | - | 2.01 |
| hh-sim hh_sim | `a_record_keeps_quests_research_first_builds_and_why_runs_end` | 1.76 | 1.79 |
| hh-sim cli | `the_ladder_writes_results_and_plays_the_pinned_games` | - | 1.76 |
| hh-wasm hh_wasm | `cached_state_matches_a_fresh_parse` | 1.58 | 1.67 |
| hh-core hh_core | `golden_game_replays` | 1.61 | 0.10 |
| hh-sim hh_sim | `the_ideology_changes_what_it_plays` | 1.41 | 1.52 |
| hh-core hh_core | `the_script_reaches_the_first_shipment_and_retires` | 1.49 | 1.33 |
| hh-core hh_core | `golden_game_runs_its_condition_program` | 1.49 | 1.39 |
| hh-core hh_core | `the_sim_players_view_is_the_full_view_without_what_they_never_read` | 1.48 | 0.00 |
| hh-core hh_core | `golden_game` | 1.48 | 1.31 |
| hh-sim cli | `the_handsoff_loadout_ships_and_buys_after_if_opens` | 1.33 | 1.20 |
| hh-sim cli | `real_time_is_a_projection_that_changes_no_game` | 1.26 | 1.18 |
| hh-core hh_core | `the_views_can_apply_flags_agree_with_is_legal` | 1.18 | 1.20 |
| hh-sim cli | `objectives_play_the_reference_scenario_to_a_forced_retirement` | 1.08 | 0.96 |
| hh-sim hh_sim | `an_ideology_from_a_fresh_game_still_builds` | 1.03 | 1.06 |
| hh-sim hh_sim | `a_record_reads_back_as_the_meter_measures` | 0.93 | 0.90 |
| hh-sim cli | `compare_pairs_two_configs_on_the_same_seeds` | 0.89 | 0.88 |
| hh-core hh_core | `a_later_timeline_builds_from_its_first_day` | 0.81 | 0.61 |
| hh-sim cli | `agents_keep_their_knobs_and_cope_with_one_program` | 0.80 | 0.69 |
| hh-sim hh_sim | `current_plays_until_the_quest_is_active` | - | 0.05 |
| hh-core hh_core | `the_vault_raises_every_cap_a_depot_does_many_times_over` | - | 0.00 |
| hh-core hh_core | `the_vault_raises_every_cap_a_depot_does_two_and_a_half_times` | 0.00 | - |

| Binary | Sum before (s) | Sum after (s) |
|---|---|---|
| hh-core hh_core | 65.3 | 18.1 |
| hh-sim cli | 23.4 | 18.4 |
| hh-sim hh_sim | 38.0 | 35.5 |
| hh-wasm hh_wasm | 1.6 | 1.7 |
