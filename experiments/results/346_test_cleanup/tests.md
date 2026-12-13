# 346: per-test times, before and after

Every test over 0.8 s on either side. Each binary was run alone with `--include-ignored
--test-threads=1 -Z unstable-options --report-time`, under `nice -n 10`, on a box another
project kept ~7 of 12 threads busy (the write-up's README). Before is main at `0d10e55`, after
is this branch, both measured in this worktree's target dir. "Lane" is the test's lane
after. A 0.00 after is a test whose work is now shared or skipped (below).

| Binary | Test | Lane | Before (s) | After (s) |
|---|---|---|---|---|
| hh-sim lib hh_sim | `a_fresh_career_on_the_autopilot_reaches_every_step` | slow | 32.55 | 8.83 |
| hh-sim test cli | `a_game_is_the_same_whatever_the_thread_count` | slow | 12.41 | 4.97 |
| hh-sim test cli | `the_full_view_plays_the_ladders_pinned_games` | slow | 7.80 | 7.37 |
| hh-sim test cli | `agents_keep_their_knobs_and_cope_with_one_program` | fast | 6.94 | 1.18 |
| hh-sim test cli | `bad_grids_are_usage_errors` | fast | 5.30 | 0.00 |
| hh-sim test cli | `the_ladder_writes_results_and_plays_the_pinned_games` | fast | 5.10 | 4.72 |
| hh-sim test cli | `balance_prints_only_balance_lines` | fast | 4.93 | 0.37 |
| hh-sim test cli | `balance_without_a_human_model_says_so` | fast | 4.68 | 0.07 |
| hh-sim lib hh_sim | `current_gives_up_on_a_stall` | slow | 4.11 | 3.85 |
| hh-core lib hh_core | `keel_etas_skip_to_the_same_days_all_cases` | slow | 3.56 | 2.69 |
| hh-sim test cli | `the_handsoff_loadout_ships_and_buys_after_if_opens` | slow | 2.27 | 2.11 |
| hh-sim test cli | `real_time_is_a_projection_that_changes_no_game` | fast | 2.19 | 2.08 |
| hh-sim test cli | `compare_pairs_two_configs_on_the_same_seeds` | fast | 2.10 | 2.03 |
| hh-sim lib hh_sim | `the_live_players_play_past_act_1` | slow | 1.87 | 1.82 |
| hh-core lib hh_core | `golden_game` | fast | 1.83 | 1.58 |
| hh-sim lib hh_sim | `a_record_keeps_quests_research_first_builds_and_why_runs_end` | fast | 1.76 | 1.70 |
| hh-core lib hh_core | `timeline_1_falls_even_with_a_very_strong_fleet` | fast | 1.71 | 1.47 |
| hh-core lib hh_core | `the_script_reaches_the_first_shipment_and_plays_act_1_on` | fast | 1.71 | 1.52 |
| hh-core lib hh_core | `golden_game_runs_its_condition_program` | fast | 1.68 | 0.00 |
| hh-sim lib hh_sim | `casual_trails_medium_trails_skilled` | fast | 1.67 | 1.42 |
| hh-wasm cdylib hh_wasm | `cached_state_matches_a_fresh_parse` | fast | 1.67 | 1.64 |
| hh-core lib hh_core | `the_views_can_apply_flags_agree_with_is_legal` | fast | 1.37 | 1.23 |
| hh-sim lib hh_sim | `the_ideology_changes_what_it_plays` | fast | 1.30 | 1.11 |
| hh-sim lib hh_sim | `a_timelines_record_is_the_plain_text_less_the_clock` | fast | 1.23 | 1.16 |
| hh-sim test cli | `vs_human_sets_the_players_beside_the_human_and_finds_where_they_part` | fast | 1.12 | 1.06 |
| hh-sim test cli | `a_play_log_replays_to_its_final_state_and_measures_real_time` | fast | 0.97 | 0.73 |
| hh-core lib hh_core | `every_days_breakdown_adds_up_to_each_resources_change_late_unlocks` | fast | 0.90 | 0.75 |
| hh-core lib hh_core | `cards_stay_inside_what_is_met_through_a_scripted_game` | fast | 0.82 | 0.76 |
| hh-sim lib hh_sim | `a_record_reads_back_as_the_meter_measures` | fast | 0.81 | 0.76 |

Each binary's tests, summed, at one thread:

| Binary | Fast lane, before | after | Slow lane, before | after |
|---|---|---|---|---|
| hh-core lib hh_core | 18.0 | 14.3 | 3.6 | 2.7 |
| hh-sim lib hh_sim | 8.0 | 7.3 | 38.5 | 14.5 |
| hh-sim test cli | 36.1 | 14.8 | 22.5 | 14.4 |
| hh-wasm cdylib hh_wasm | 1.7 | 1.7 | 0.0 | 0.0 |
| **All** | **63.8** | **38.1** | **64.6** | **31.6** |

Tests that changed only a few percent (the golden game's 1.83 to 1.58, say) changed nothing:
that is the busy box's noise between the two reads.
