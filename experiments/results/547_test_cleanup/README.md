# 547: test cleanup (test performance)

What an item waits for, before and after, on a quiet box. How the lanes run:
[docs/build-machine.md](../../../docs/build-machine.md), *How the test lanes run*.

## Timings

Before is main at 61f2739e. Whole commands, already built, three rounds each, at below-normal priority.

| what | command | before (s) | after (s) |
| --- | --- | --- | --- |
| fast lane | `cargo test-fast -j 6` | 13.4, 10.5, 10.8 | 7.3, 6.8, 6.7 |
| slow lane alone | `cargo test-slow -j 6` | 41.8, 41.2, 41.0 | 20.6, 20.3, 20.0 |
| full run | `cargo test-all -j 6` | 50.6, 49.1, 49.8 | 22.5, 22.3, 23.3 |
| web lane | `npm test` | 5.7, 5.5, 5.6 | 3.0, 2.9, 2.9 |
| checkpoint rebuild alone | `hh-sim checkpoints make --seed 193142 --dir ...` (one read) | 28.6 | 19.6 |
| full run that rebuilds stale checkpoints, its tests (one read) | `cargo test-all -j 6` | not taken | 34.8 |
| e2e against `vite preview`, one browser (one read) | `npm run e2e` | not changed | 187 |

The after's first fast lane is 7.3 with the build already done; a rebuild after an edit was not
re-measured (459's 8-13 s: no build setting changed).

## Where the time went

The lanes are short of cores: the fast lane's tests are ~40 s of one-thread work on 6 cores, the full
run's were ~180 s (now ~107). The one exception was Platform Vote's test, 24 s on its own and ~36 s in
the lane, which set the full run's length. No sleep, poll or network wait is in either Rust lane.

## What changed

Seconds are one-thread test times ([tests.md](tests.md)).

- **The scripted and greedy policies read the sim players' view** (`driver.rs`): one view a tick, at
  about half the full one's cost. The golden game 3.5 to 1.2, and every test that plays a script. The
  golden fingerprint and every pin of a real player are unmoved, native = wasm holds.
- **Platform Vote's set starts from the Mid-Act 2 checkpoint**: 24 to 0.4.
- **A career stops once the entry it is for is earned** (`Opts::until`), and Standing Order's career,
  which two tests played, is played once: 6.7 to 2.8 (five careers side by side, not three).
- **The ladder's pinned grid is 6,000 ticks**, not 12,000: random and greedy alone play to the cap and
  were two thirds of it. The ladder 7.7 to 5.0; the full view's, on seed 1 alone, 10.5 to 4.6; the
  thread count's, held to the pins instead of a second grid of its own, 7.8 to 3.7.
- **The autopilot's career** jumps to timeline 2's arrival once that timeline has shown what is asked of
  it: 15.4 to 10.7. The stall test plays greedy, which stalls sooner: 6.1 to 1.5.
- **The Cortex fuzz builds the Cortex's part of the view**: 15.5 to 8.7 over its four tests.
- **Rules load once a binary** (`rules()`), battles stop once best of 7 is settled, and hh-wasm no
  longer replays the golden game (its check is hh-core's `the_golden_games_save_reloads`): ~3.4 to 0.
- **The checkpoint rebuild checks its replay in parts, side by side** (`check_replays`), and a comment or
  a test edited in the player's sources no longer makes the checkpoints stale.
- **`cargo test-all` starts the slow lane's tests at once** at 4 test threads a binary.
- **`npm test` runs its seven checks side by side** and prints a line for each that passes.
- **To the slow lane:** `no_tier_passes_the_one_above_it`, `the_ideology_changes_what_it_plays`,
  `played_fights_bear_the_mix_rule_out`.

## Test threads per binary, built (one read each, the binaries' own time)

| threads | fast lane | full run |
| --- | --- | --- |
| 2 | 11.0 | |
| 3 | 8.9 | 21.1 |
| 4 | 7.8 | 21.3 |
| 6 | 6.9 | 23.6 |
| 12 (the default) | 6.2 | 24.4 |

## Broken on purpose

Entries' programs replaced by `idle`, and the stall limit raised a hundredfold: the plain programs',
Platform Vote's (its three fallback careers played too) and the stall's tests each failed. Before the
new pins were copied in, the three pinned-grid tests failed on random and greedy alone. The replay
check has a test of its own (`a_checkpoint_that_does_not_replay_is_refused`).
