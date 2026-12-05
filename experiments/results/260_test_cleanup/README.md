# 260: test cleanup (test performance)

Measured on main at `0e34f3a` (258 landed) and after this item, same machine, nothing running
beside, every command under `nice -n 10`, a warm target dir (built once before timing).
Wall clock is `time`'s `real`.

## Timings

| Lane | Command | Before | After |
|---|---|---|---|
| Fast | `cargo test --workspace` | 8.5 s | 8.4 s, 8.5 s |
| Slow only | `cargo test-slow` | not run alone; at least the autopilot test's 193 s | 11.9 s |
| Full run | `cargo test-all` | 198.3 s (binaries 198.1 s) | 16.8 s, 16.0 s (binaries 16.5 s, 15.7 s) |

Cold build of the test binaries, `cargo test --workspace --no-run -j 6`: 4 min 5 s (before
only; nothing here changes it).

`cargo test-all`'s per-binary times (xtask runs them side by side):

| Binary | Before | After |
|---|---|---|
| hh-sim lib | 198.1 s | 15.7 s |
| hh-core lib | 11.6 s | 11.5 s |
| hh-sim `tests/cli.rs` | 8.4 s | 8.2 s |
| hh-wasm lib | 2.2 s | 2.1 s |

Before, per test (`--include-ignored -Z unstable-options --report-time`, each binary alone):
the slowest in hh-core are the three economy 900-day tests (6.7, 4.1, 3.9 s), then
`scouts::unlocks_mean_fewer_starter_ships_and_more_types` (2.2 s) and the three golden tests
(~1.2 s each); in `cli.rs` the ladder (3.4 s), the planner pin (3.3 s) and the grid at two
thread counts (2.9 s); in hh-sim lib, without the autopilot test, nothing over 2 s.

## The autopilot's every-step test

`autopilot::tests::a_fresh_career_on_the_autopilot_reaches_every_step` played seed 2's career
to its whole 200,000-tick budget (192.8 s with `--nocapture`). A traced run showed where its
assertions were settled:

| What it asserts | Settled at tick |
|---|---|
| Discovery's countdown (~80 years) | 1,164 |
| Every main step before 2.3 Earth's Armada, 2.2 met | 2,036 |
| A retirement moves the countdown | 2,704 |
| Last step of any kind met (M6) | 4,504 |
| First fall; a later timeline counts with no Telescope | 8,013 / 8,014 |
| Both global projects re-funded in a later timeline | 8,250 |
| A second fall | 18,963 |

After tick 18,963 the run met no step and changed no assertion: 23 falls by tick 200,000, the
same two projects re-funded in timelines 2, 6, 7, 11, 12, 16, 17, 21 and 22.

The test now plays in 1,000-tick chunks and stops once every assertion holds and every step
short of the wall is met (tick 19,000 on seed 2: ~10.5 s alone, ~16 s beside the other
binaries). Play is unchanged: `step_watched` in chunks plays the same ticks as one call. A side
step not met by then plays on to the budget, so its printed list misses nothing a longer run
would meet. The budget, now 60,000 (~35 s), only bounds a failing run.

Where the remaining 10.5 s goes (a scratch timer, not committed): the drivers' looks ~8.4 s,
the engine's ticks ~1.6 s, the test's own per-tick check ~0.1 s, the autopilot's step
bookkeeping (`note_hits`) ~0.1 s.

## Tried, no gain

The hh-core economy tests cloned the whole state each day; cloning only the stocks timed the
same (5.77 s against 5.75 s for the slowest, one thread): the Greedy policy and the tick are
the cost. Reverted.
