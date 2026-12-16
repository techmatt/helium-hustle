# 383: per-test times, before and after

Each test binary alone, one test thread, slow lane included (`RUSTC_BOOTSTRAP=1 <exe>
--include-ignored --test-threads=1 -Z unstable-options --report-time`), on a quiet box: before
at main `9bd09fab`, after at this item's last Rust commit. Every test over 0.3 s either
side; a shared game's first reader carries its cost (`help::cards…` the scripted game's,
`golden_game` the golden game's). `stale_checkpoints_are_rebuilt` with current checkpoints
(a stale rebuild is ~20 s alone).

| Binary | Test | Before (s, lane) | After (s, lane) |
|---|---|---|---|
| hh_sim | `autopilot::tests::a_fresh_career_on_the_autopilot_reaches_every_step` | 9.13 slow | 9.21 slow |
| cli | `the_full_view_plays_the_ladders_pinned_games` | 8.15 slow | 8.94 slow |
| cli | `a_game_is_the_same_whatever_the_thread_count` | 6.08 slow | 7.18 slow |
| cli | `the_ladder_writes_results_and_plays_the_pinned_games` | 5.68 fast | 6.08 slow |
| hh_sim | `autopilot::tests::current_gives_up_on_a_stall` | 4.36 slow | 4.66 slow |
| cli | `compare_pairs_two_configs_on_the_same_seeds` | 2.66 fast | 3.20 slow |
| cli | `real_time_is_a_projection_that_changes_no_game` | 2.71 fast | 3.10 slow |
| hh_core | `tests::battle::keel_etas_skip_to_the_same_days_all_cases` | 2.57 slow | 2.55 slow |
| cli | `the_handsoff_loadout_ships_and_buys_after_if_opens` | 2.20 slow | 2.32 slow |
| hh_sim | `live::tests::the_live_players_play_past_act_1` | 2.01 slow | 2.14 slow |
| hh_sim | `playrecord::tests::a_record_keeps_quests_research_first_builds_and_why_runs_end` | 1.88 fast | 2.06 fast |
| hh_wasm | `tests::cached_state_matches_a_fresh_parse` | 1.71 fast | 1.86 fast |
| hh_sim | `agents::tiers::casual_trails_medium_trails_skilled` | 1.84 fast | 1.81 fast |
| hh_core | `tests::help::cards_stay_inside_what_is_met_through_a_scripted_game` | 0.82 fast | 1.72 fast |
| hh_core | `tests::story::the_script_reaches_the_first_shipment_and_plays_act_1_on` | 1.69 fast | 0.00 fast |
| hh_core | `tests::golden_game` | 1.68 fast | 1.69 fast |
| hh_core | `tests::arrival::timeline_1_falls_even_with_a_very_strong_fleet` | 1.40 fast | 1.45 fast |
| cli | `agents_keep_their_knobs_and_cope_with_one_program` | 1.32 fast | 1.45 fast |
| hh_sim | `farm::tests::a_timelines_record_is_the_plain_text_less_the_clock` | 1.37 fast | 1.42 fast |
| hh_core | `tests::view::the_views_can_apply_flags_agree_with_is_legal` | 1.38 fast | 0.17 fast |
| cli | `vs_human_sets_the_players_beside_the_human_and_finds_where_they_part` | 1.36 fast | 1.35 fast |
| hh_sim | `live::tests::the_ideology_changes_what_it_plays` | 1.32 fast | 1.32 fast |
| hh_sim | `playrecord::tests::a_record_reads_back_as_the_meter_measures` | 0.86 fast | 1.08 fast |
| hh_sim | `live::tests::an_ideology_from_a_fresh_game_still_builds` | 0.91 fast | 0.99 fast |
| cli | `a_play_log_replays_to_its_final_state_and_measures_real_time` | 0.87 fast | 0.96 fast |
| hh_core | `tests::economy::every_days_breakdown_adds_up_to_each_resources_change_late_unlocks` | 0.78 fast | 0.80 fast |
| cli | `vs_human_skilled_reads_an_older_record_and_today_replays_best_effort` | 0.72 fast | 0.80 fast |
| hh_core | `tests::shipments::the_activity_feed_logs_shipments_and_quests_and_keeps_the_newest` | 0.69 fast | 0.00 fast |
| cli | `vs_human_skilled_reads_the_play_record` | 0.65 fast | 0.68 fast |
| cli | `trace_refusals_counts_refused_actions` | 0.48 fast | 0.54 fast |
| hh_core | `tests::battle::keel_etas_skip_to_the_same_days` | 0.52 fast | 0.52 fast |
| hh_core | `tests::economy::every_days_breakdown_adds_up_to_each_resources_change_new_game` | 0.47 fast | 0.49 fast |
| hh_core | `tests::economy::every_days_breakdown_adds_up_to_each_resources_change_rich` | 0.48 fast | 0.49 fast |
| cli | `balance_prints_only_balance_lines` | 0.42 fast | 0.43 fast |
| hh_core | `tests::replay::a_saved_state_reloads_to_the_same_future` | 0.33 fast | 0.33 fast |

- Sum before, fast lane: 43.5 s over 552 tests.
- Sum before, slow lane: 34.5 s over 11 tests.
- Sum after, fast lane: 31.1 s over 550 tests.
- Sum after, slow lane: 49.4 s over 14 tests.

Tests unchanged by this item read 5-15% slower after than before (the thread-count
test 6.1 to 7.2 s): the after profile ran straight after a stale-checkpoint full run, the
box warmer. Compare a changed row with its unchanged neighbors, not alone.
