# 383: test cleanup (test performance)

Dec 16, 2:00am onward, on a quiet box (conductor ran nothing beside this item). "Before" is
main at `9bd09fab`, measured on this branch before its first edit, in the same worktree and
target dir as "after". Each lane ran 3 rounds; the tables give the median. Every Rust
command ran under `nice -n 10` at `--test-threads=2` per binary. That is the executor's
thread cap (6 threads in all), so default threads were not measured, and they run every lane
faster. Wall clock is Python's `perf_counter` around the command (`timeit.py`, `stamp.py`:
the scripts stayed in the item's `out/`). Per-test times: [tests.md](tests.md).

## Timings

| Lane | Command | Before (s) | After (s) |
|---|---|---|---|
| Fast | `cargo test-fast -- --test-threads=2` | 15.3 (15.29, 15.32, 15.21) | 10.0 (10.05, 9.97, 9.94) |
| Fast, one binary after another | `cargo test --workspace --tests -- --test-threads=2` | 28.4 (28.36, 28.72, 28.41) | 18.1 (18.13, 18.11, 18.25) |
| Slow only | `cargo test-slow -- --test-threads=2` | 14.3 (14.28, 14.41, 13.43) | 18.3 (18.26, 18.10, 18.51) |
| Full run | `cargo test-all -- --test-threads=2` | 30.1 (29.91, 30.14, 30.37) | 24.5 (24.44, 24.63, 24.50) |
| Full run, checkpoints stale | a comment added to `agents/generalist.rs`, then `cargo test-all -j 6 -- --test-threads=2` (1 round) | 52.8 (tests 43.2) | 44.6 (tests 38.2) |
| Web fast lane | `cd web && npm test` | 2.25 (2.26, 2.25, 2.23) | 2.36 (no change to it) |
| Browser e2e | `HH_URL=http://localhost:59461/ npm run e2e` against `vite preview` (1 round, one browser) | 149.7 (one flaky FAIL) | 147.5 |

The slow lane got slower because three fast-lane tests moved into it. A stale-checkpoint run
is the usual full run before a commit after an agent, content or rules change.

**Sums**, each binary alone at one thread: the fast lane's tests went from 43.5 s to 31.1 s,
the slow lane's from 34.5 s to 49.4 s (the moved tests).

**Edit loop**: append a comment to a file, then `cargo test-fast -j 6 -- --test-threads=2`.
"Build" below is the total less the binaries' side-by-side time:

| Touched | Before: total, build (s) | After: total, build (s) |
|---|---|---|
| `crates/hh-core/src/lib.rs` | 17.9, 8.6; 16.3, 7.1 | 21.2, 11.4; 17.7, 8.2 |
| `crates/hh-sim/src/lib.rs` | 16.3, 7.1; 12.7, 3.6 | 16.8, 7.4; 13.0, 3.7 |

The build after an hh-core edit is the same either way. Three `--timings` rebuilds after the
new binary ended at 7.5-8.3 s, against 8.0 s before: its link (1.1 s) runs beside cli.rs's
and ends first. The hh_sim lib test unit is the critical path. The 11.4 above is noise.

## What changed

| Change | Saving | Lane |
|---|---|---|
| `the_ladder_writes_results_and_plays_the_pinned_games` (5.7 s), `real_time_is_a_projection_that_changes_no_game` (2.7 s), `compare_pairs_two_configs_on_the_same_seeds` (2.7 s) moved to the slow lane. All three were over the ~2 s bar already. They are sim-tool and agent-pin tests, not rule tests. The fast lane keeps two agent pins: the generalist's and the planner's (0.2 s each) | ~11 s of fast-lane tests, ~5 s of its wall | fast → slow |
| The full-view ladder grid plays in a child process of the cli test binary (`full_view_child`, run under `HH_FULL_VIEW_CHILD`). The full view is a process-wide switch, so six pinned tests held `view_lock` and the two ladder grids (~6 s and ~8 s) played one after the other. Now no test in cli.rs holds a lock | cli's tests run side by side; with the moves, the full run went from 30.1 to ~24.5 s | slow |
| One scripted game (seed 1, new game, 2,000 ticks, a state every 25) played once per binary (`tests::script_game`). Four hh-core tests read it: Act 1's script (it played the same game itself), the activity feed (900 ticks of it), the view's legality flags (seed 7, 1,500 ticks) and the help cards (seed 3, 1,000 ticks) | ~2.6 s of hh-core's fast tests | fast |
| `stale_checkpoints_are_rebuilt` moved to its own binary, `crates/hh-sim/tests/checkpoints.rs`. In cli.rs it sorted last, so a stale rebuild (~20 s alone, ~35 s under the lane's load) started only after most of cli.rs. Now it starts with the lane | ~5-6 s on a stale full run (tests 43.2 → 38.2 s); no cost on the edit loop (above) | slow |
| e2e: the "Launch Full Pads stays hidden" check read the page twice (the quest, then the command). Full Load could complete between the two reads, and the first before-run failed that way, on main. It now reads both in one evaluate and counts the command only while the same render shows the quest before Full Load and no modal. It passed 4 runs since | a flake removed | browser |
| e2e: the play log is polled (every 100 ms, up to 5 s) for the lines its check wants, instead of a fixed 2.5 s | ~2.4 s | browser |
| e2e prints each section's time (`section N: X s`) | none; for the next look | browser |

No test was deleted and no assertion weakened. The moved tests assert what they did, in the
slow lane, which still runs before a commit. The shared game's tests assert what they did,
on one game.

**Tried and dropped**:
- **`opt-level = 1` for the test profile** (a separate target dir): the build after an
  hh-core edit took the same 7.4 s, and the fast lane slowed from ~9.3 to 11.3 s. The profile
  stays at 2.
- **One seed for `compare_…`**: its check reads "| -" in the paired row, and with one seed the
  SE column prints "-", so the check would pass whatever the difference. Kept at two.
- **The thread-count test against `PINNED`** (medium and casual at `--threads 1`, compared
  with the 5-thread pins, one grid instead of two): casual's careers cost about what random's
  6,000-tick games do (10.6 s against 11.9 s through the CLI), so it saved too little.
- **Sharing playrecord's seed-7 scripted game** between its two tests: `Session` isn't
  `Clone`, and the saving was ~0.4 s.

## Given up

- **The view's legality flags and the help cards now walk one game, seed 1 from a new game,
  instead of their own** (seeds 7 and 3). Each now checks 2,000 ticks, not 1,500 and 1,000, so
  each walks longer, but over one seed, not three. Worth it: the three games cost ~2.6 s of
  hh-core's fast tests, the binary that bounds the fast lane. Both checks are seed-free
  invariants (a flag agrees with `is_legal`; a card names only what is met).
- **The ladder pins, real time and compare now run only in the full run.** An agent edit
  that moves the ladder's games is caught before the commit, not at the first `test-fast`.
  The fast lane still pins the generalist's and the planner's own play.

## Left

The slowest remaining tests, and what would speed them up:

- `a_fresh_career_on_the_autopilot_reaches_every_step` (slow, ~9 s): one career to its
  second fall, sequential (346). Only faster agent looks or engine ticks would help.
- The ladder grid twice (`the_full_view_…` ~8-9 s, `the_ladder_…` ~6 s, slow): random's two
  12,000-tick games are most of each. A per-player tick cap in the grid, or a cheaper random
  player, would cut both. Lowering the grid's cap moves the pins and crowds casual (~8,200).
- `a_game_is_the_same_whatever_the_thread_count` (slow, ~6-7 s): two grids side by side.
- A stale checkpoint rebuild (~20 s alone, ~35 s under load): one career to timeline 4, the
  full run's floor after an agent or rules change.
- The fast lane is bound by hh-core's binary (~9.5 s at 2 threads, ~12.5 s of tests summed).
  The golden game (1.7 s) and the scripted game (1.7 s) are played once each. The rest are
  `timeline_1_falls_even_with_a_very_strong_fleet` (1.4 s, 160 ships against an endless
  wave), the three economy-breakdown games (1.8 s) and ~460 tests of 0-0.3 s.
- e2e (~2.5 min) is game time at the page's speeds. Section 1 plays Act 1's opening at 10x
  through the UI (~56 s of its 68 s), and sections 3 and 6 (~19 s each) time speeds and
  programs. Its fixed sleeps sum ~26 s; most check time-based behavior (a pause holds, a
  speed's days per second) and would flake if shortened. `load()`'s 700 ms settle (7 loads)
  and the cheat helpers' 140 ms redraw (22 calls) are another ~8 s; the settle exists for the
  dev server, so a preview-only run could drop it.
- Outside the tests: every `hh-sim experiment` (and `ladder`) run measures engine speed for
  its table (`lab::speed_line`: the golden game plus 20,000 ticks, then `wasm-speed.mjs`), ~5 s
  a call. A 100-tick, one-game grid takes 5.2 s through the CLI. Tests skip it (run from
  the crate, they can't read `configs/baseline.json`), but every read pays it.
