# 167: test timings

This machine (12 logical cores), nothing else running, Nov 29 2026 3:10am to 3:50am, every
command under `nice -n 10`. Wall clock. Before is `main` at 0d44eb8; after is this branch.
Scripts: `out/167_test_cleanup/time_lanes.sh` (the Rust lanes), `per_test.sh` (per-test
times, each binary alone at 6 threads, `--include-ignored`, `--report-time`) and
`e2e_timed.sh` (e2e, each line stamped); recorded here, since `out/` is not kept.

| Lane | Command | Before | After |
|---|---|---|---|
| Rust fast, built | `RUST_TEST_THREADS=6 cargo test --workspace -q` | 9.1, 8.7 s | 6.9, 6.9, 7.1, 6.8, 6.9, 6.8 s |
| Rust fast after a touch of `hh-core/src/lib.rs` | same | 13.6 s | 11.4 s |
| Rust full, built | `RUST_TEST_THREADS=2 cargo test-all` | 24.9, 24.0 s | 22.2, 22.1, 23, 21.9 s (xtask's run phase) |
| Edit-loop build alone (touch, `--no-run -j 6`) | `cargo test --workspace --no-run` | 4.6-4.9 s (default linker and rust-lld alike) | unchanged |
| First build, fresh target dir | `cargo test --workspace --no-run -j 6` | 141 s, 123 s | unchanged |
| web fast | `npm test` in `web/` | 1.3, 1.3 s | unchanged (not touched) |
| e2e | `HH_URL=http://localhost:50144/ npm run e2e` against `vite preview` | 252 s (225 ok, 0 FAIL) | 252 s (225 ok, 0 FAIL; script unchanged) |
| qa | `npm run qa` | not run (126: 19:44) | not run |

The full run's binaries side by side, before: hh-core 10.4, cli 22.4, hh-sim lib 23.8 s;
after: hh-core 9.7, cli 16.9-17.8, hh-sim lib 21.8-22.0 s.

## Per test, before and after (each binary alone, 6 threads)

| Test | Lane | Before | After |
|---|---|---|---|
| hh-sim `autopilot::a_fresh_career_on_the_autopilot_reaches_every_step` | slow | 20.8 s | 19.1 s |
| hh-sim cli `the_oracle_plays_on_copies_and_its_game_replays` | slow | 16.4 s | 12.4 s (8.8 s alone) |
| hh-core `every_days_breakdown_..._late_unlocks` / `_rich` / `_new_game` | slow | 5.8 / 3.5 / 3.2 s | 5.7 / 3.4 / 3.2 s |
| hh-sim cli `the_ladder_prints_its_tables_and_writes_results` | fast | 5.3 s | merged below |
| hh-sim cli `sim_players_play_the_same_games_on_both_views` | fast | 3.1 s | merged below |
| hh-sim cli `the_ladder_writes_results_and_plays_the_same_games_on_both_views` | fast | (8.4 s as two, in turn under the view lock) | 2.4 s (3.8 s beside the slow lane) |
| hh-sim cli `vs_human_skilled_reads_the_play_record_and_today_replays_best_effort` | fast | 4.1 s | split below |
| hh-sim cli `vs_human_skilled_reads_the_play_record` | fast | | 2.4 s |
| hh-sim cli `vs_human_skilled_reads_an_older_record_and_today_replays_best_effort` | fast | | 2.5 s |
| hh-sim cli `the_handsoff_loadout_ships_and_buys_after_if_opens` | slow | 4.0 s | 4.0 s |
| hh-sim cli `a_game_is_the_same_whatever_the_thread_count` | slow | 2.9 s | 2.6 s |
| hh-sim cli `real_time_is_a_projection_that_changes_no_game` | slow -> fast | 1.2 s | 1.2 s |
| hh-sim cli `agents_keep_their_knobs_and_cope_with_one_program` | slow -> fast | 0.6 s | 0.6 s |
| hh-wasm `cached_state_matches_a_fresh_parse` | fast | 1.0 s | 0.6 s |
| hh-sim cli `a_play_log_replays_to_its_final_state_and_measures_real_time` | fast | 1.4 s | 1.3-1.5 s |
| hh-sim lib `live::tests::the_ideology_changes_what_it_plays` | fast | 1.2 s | 1.1 s |
| hh-core `golden_game`, `_replays`, `_runs_its_condition_program` | fast | 0.8 s each | 0.8 s each |

The fast lane's binaries, slowest test each (they run in turn): cli 5.3 -> 2.5 s, hh-sim lib
1.2 s, hh-core 0.8 s, hh-wasm 1.0 -> 0.6 s; the rest of its ~6.8 s is cargo and the process
starts.

## Where the time goes

- **The autopilot career (the full run's long pole):** timers around `Autopilot::step_watched`
  (temporary, not committed): the player's looks 11.4 s, the ticks 8.6 s, the tracker and
  hits 1 s. Inside the ticks, summed with the view's day-ahead peeks: `economy::resolve` 3.3 s,
  `programs::run` 2.1 s, `fold_flow_average` 0.9 s, `clamp` 0.8 s, `produce_free` 0.7 s, the
  rest under 0.5 s each. The test's own per-tick `step(1)` loop (a `Status` a tick) cost ~4%.
  An index of each resource's `store` buildings (for `cap`) bought 0.5% paired (19.07/19.09
  vs 19.01/18.99 s) and was dropped. So was `test = false` on the two empty harnesses (hh-sim's
  `main.rs`, xtask): the fast lane read 6.82-6.86 s without them, inside its noise.
- **The linker:** rust-lld (`CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=rust-lld`) against
  the default, two touch-and-build rounds each, alternated: 4.6-4.7 vs 4.6-4.9 s. No gain.
- **e2e:** section 1 is 0:00-2:51 of the 4:12: the opening to 1.3 at 10x ~1 min, then run 1
  played on at 10x to the boredom cap, day 569 to 1608, 104 s with nothing else happening.
  Sections 2-11 take 81 s, 28 s of it in 85 fixed sleeps, most of them sampling the clock at a
  speed (the speed checks 9 s, the program pointer 3.5 s).
- **A fresh target dir's first build:** hh-core's lib 55 s and its test harness 94 s, hh-sim's
  lib 70 s and its harness 57 s, side by side, at `opt-level = 2`; a rebuild of everything in a
  warm dir (incremental caches) took 14 s.
