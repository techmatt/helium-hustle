# 346: test cleanup (test performance)

Dec 12, 7:31pm onward. Before is main at `0d10e55`, built in a private copy
(`git archive` into the item's `out/`, its own target dir); after is this branch. Another
project's renders kept ~7 of the box's 12 threads busy the whole time, so **read the ratios**:
the absolute times run high. Every lane run was paired, main then branch, lane by lane,
3 rounds, under `nice -n 10` at `--test-threads=2` per binary (the executor's thread cap:
`cargo test-fast` runs its 4 binaries side by side, so ~8 threads). Wall clock from Python's
`perf_counter` around the command. The default thread count wasn't measured: the cap of
6 threads in all forbids it.

## Timings

| Lane | Command | Before (median, s) | After (median, s) |
|---|---|---|---|
| Fast | `cargo test-fast -- --test-threads=2` | 22.7 (28.7, 21.2, 22.7) | 12.9 (16.1, 12.1, 12.9) |
| Fast, one binary after another | `cargo test --workspace --tests -- --test-threads=2` | 35.0 (42.6, 34.2, 35.0) | 24.9 (24.8, 27.0, 24.9) |
| Slow only | `cargo test-slow -- --test-threads=2` | 33.5 (32.8, 34.4, 33.5) | 12.8 (12.8, 12.6, 13.4) |
| Full run | `cargo test-all -- --test-threads=2` | 40.2 (39.3, 40.2, 41.1) | 26.9 (26.0, 28.7, 26.9) |
| Web fast lane | `cd web && npm test` | 2.4 (2.45, 2.34, 2.37) | unchanged (no web change) |

Tests summed at one thread, each binary alone: the fast lane's 63.8 s became 38.1 s, the
slow lane's 64.6 s became 31.6 s ([tests.md](tests.md), every test over 0.8 s).

**The edit loop** (the leftover-budget step: is README's "+~7 s after an edit" still so?),
after this item, a file touched then `cargo test-fast -j 6 -- --test-threads=2`, twice each.
Build is the total less the binaries' side-by-side time:

| Touched | Total (s) | Build (s) | Tests (s) |
|---|---|---|---|
| `crates/hh-core/src/lib.rs` | 25.3, 20.3 | 12.1, 7.4 | 13.2, 12.9 |
| `content/commands.json` | 20.2, 20.3 | 7.4, 7.3 | 12.8, 13.0 |
| `crates/hh-sim/src/lib.rs` | 16.6, 16.6 | 3.9, 3.7 | 12.7, 12.9 |

So an engine or content edit costs ~7 s of build before the ~13 s of tests (the first 12.1 s
followed a commit). README's figure stands.

The cold build of the test binaries (`cargo test --workspace --tests --no-run -j 6`) took
6 min 4 s on this box (320's 184 s was on a quieter one); nothing here changes it.

Where the time goes now, at 2 threads: the fast lane's two big binaries finish together
(`cli.rs` ~12.6 s, hh-core ~11.4 s), so the lane is bound by CPU over ~38 s of tests, not by one
test. The full run is bound by `cli.rs`, whose slow tests are the ladder's grid twice (the
fast lane's pinned one and the slow lane's full-view one) and the thread-count grid.

## What changed

| Change | Saving (one thread) | Lane |
|---|---|---|
| `compare` builds side B's config before side A plays: a bad `--set` was a usage error only after side A's whole grid. A real bug for anyone who typoed a `--set`; `bad_grids_are_usage_errors` hit it | 5.3 s → 0.0 s | fast |
| `balance_prints_only_balance_lines`: the bare author, which never ends Act 1's run, plays 1,000 ticks, not 12,000. Its output was empty at both (checked) | 4.9 → 0.4 s | fast |
| `balance_without_a_human_model_says_so`: one seed, 300 ticks. The line it checks is said whatever was played | 4.7 → 0.1 s | fast |
| `agents_keep_their_knobs_and_cope_with_one_program`: 3,000 ticks, not 12,000 (neither player ends Act 1's run) | 6.9 → 1.2 s | fast |
| The golden game is played once, tick by tick, for `golden_game`, `golden_game_replays`, the agent-view test and `golden_game_runs_its_condition_program`, which played it a second time to watch its program. The pinned fingerprint still matches, so tick-by-tick play is the one call's | 1.7 s | fast |
| `a_fresh_career_on_the_autopilot_reaches_every_step` stops once all it asserts holds (tick 16,000 on seed 2: two falls, every main step before Earth's Armada). It played the whole 60,000-tick budget on every run, because six side steps the autopilot never meets kept its "every step met" stop from firing. Those steps only fed a printed list, the same at 16,000 ticks as at 60,000 | 32.6 → 8.8 s | slow |
| `a_game_is_the_same_whatever_the_thread_count`: its two grids run side by side, and the random player (which never ends Act 1's run) plays 6,000 ticks, not 12,000. Medium's careers end by ~5,300 either way, so its games are unchanged | 12.4 → 5.0 s | slow |
| Slow-lane annotations whose times had drifted: the full-view grid (~2 s said, 7-8 s measured), the stall test, the two above | none | |
| `cargo fmt --all`: six spots in files this item doesn't otherwise touch were off rustfmt on main | none | |

Nothing moved between lanes, and nothing was deleted. No assertion was loosened: each test
asserts what it did, on less play.

**The staging question on the slow-lane bar** (move tests over ~1 s to the slow lane if that
makes the fast lane a few seconds): the condition doesn't hold. The fast lane's tests over
1 s sum to ~24 s. Most of that is in rule tests (the golden game, Act 1's script, timeline
1's fall, the view's legality flags) and the ladder's agent pins, which an edit should hit at
once. Moving only the non-rule ones (`real_time_…`, `compare_…`, ~4 s) would take ~1-2 s off
the lane, not make it a few seconds. So the ~2 s bar stands and nothing moved.

## Given up

- **The autopilot career's clock checks run through 3 timelines, not 7**, and its printed list
  of side steps not reached is "by the stop", not "in 60,000 ticks". The clock checks (a day
  a tick, a gap a retirement, each timeline's countdown from its first day) are seen in timelines
  1-3, and the extra four timelines asserted nothing new. Worth it: the slow lane's longest
  test went from 33 s to 9 s.
- **The thread-count check compares the random player over 6,000 ticks, not 12,000.** A thread
  count changes how games are scheduled, not what happens late in one game.
- **The knobs test copes with one program for 3,000 ticks, not 12,000**, and the two balance
  tests play 1,000 and 300 ticks. Their outputs or checked lines were the same at both lengths.

## Left

The slowest remaining tests, and what would speed them up:

- `the_full_view_plays_the_ladders_pinned_games` (slow, 7.4 s) and
  `the_ladder_writes_results_and_plays_the_pinned_games` (fast, 4.7 s): the ladder's grid,
  twice. Random's two games at 12,000 ticks are ~7 s of its ~18 s of CPU, greedy's ~4 s. A
  lower cap for the ladder (9,000: casual ends by ~8,100) would move 4 pins and leave little
  margin. Speeding up the random player's ticks (its random programs) is engine work. The
  full-view grid holds `view_lock` (its view switch is process-wide), so it runs after the
  other pinned tests in `cli.rs`. In its own test binary it would need no lock and would run
  beside the rest, taking ~7 s off the full run's longest binary. The cost: one more test
  binary to link on every engine edit, fast lane included, so it isn't done here.
- `a_fresh_career_on_the_autopilot_reaches_every_step` (slow, 8.8 s): one career to its
  second fall, mostly the drivers' looks (286: planner proposals and agent views). It can't
  split: the career is sequential.
- `real_time_…` and `compare_…` (fast, ~2 s each): medium's grid twice each. One retirement
  instead of two saved nothing measurable (the play is ~1 s of each call).
- The web lane is 2.4 s, `tsc` 1.6 s of it. `--incremental` saved 0.35 s, not worth a build-info
  file to keep.
