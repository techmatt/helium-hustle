# 286: test cleanup (test performance)

Main at `a9ebe50` (285 landed) against this branch. Both sides were built in their own target
dirs (main in a `git archive` copy), and every timing run alternated main and branch round by
round in the same window. The box was **not idle**: another queue item's renders kept it 55-100%
busy for most of the item, and conductor asked for fewer threads (messages 9371, 9388). So
the main reads ran with `RUST_TEST_THREADS=3` under `nice -n 10`. Their absolute times run
high; read the ratios. One later read caught a quiet window and ran at default threads (first
table). Wall clock is from `ab.py` (below).

## Timings (paired, default threads, a quieter window)

Taken at 4:07pm, when the box had gone quiet (~16% busy just before the start). Default
test threads, the way a lane is run, median of 3 rounds:

| Lane | Command | Main | Branch |
|---|---|---|---|
| Fast | `cargo test --workspace` | 17.9 s (17.9, 17.8, 18.6) | 10.9 s (10.9, 10.8, 11.4) |
| Fast, side by side (new) | `cargo test-fast` | (none on main) | 8.2 s (8.2, 8.3, 8.2) |
| Slow only | `cargo test-slow` | 21.6 s (21.4, 22.3, 21.6) | 20.5 s (20.5, 20.5, 19.4) |
| Full run | `cargo test-all` | 30.3 s (30.3, 31.3, 29.9) | 27.5 s (27.5, 28.9, 26.1) |

Main's fast lane had drifted from 260's 8.4 s to 17.9 s, as later items added tests.

## Timings (paired, 3 test threads a binary, busy box)

| Lane | Command | Main | Branch |
|---|---|---|---|
| Fast | `cargo test --workspace` | 28.6 s | 18.2 s |
| Fast, side by side (new) | `cargo test-fast` | (none on main) | 11.6 s |
| Slow only | `cargo test-slow` | 24.4 s | 24.4 s |
| Full run | `cargo test-all` | 35.9 s | 32.7 s |
| Web fast lane | `cd web && npm test` | 2.5-2.9 s | unchanged (no web change) |
| Browser e2e | `HH_URL=... npm run e2e` (one browser) | red at section 6 after 191 s (below); the other ten sections, `HH_ONLY=1,2,3,7,8,9,10,11,5,4`, pass in 222 s | unchanged (no web change) |

Each round: `fast main, fast branch, test-fast branch, slow main, slow branch, all main, all
branch`. Rounds: fast main 30.4/23.7/28.3/28.9, branch 21.0/16.7/15.7/19.8, test-fast
12.5/10.7/9.2/14.3; slow 26.1/22.7/22.0/28.1 against 21.9/20.7/26.8/27.6; all
29.7/33.3/38.6/39.0 against 26.5/31.2/34.6/34.2.

The fast lane now holds more than main's: the three 900-day economy tests moved back in
from the slow lane. The slow lane is unchanged because both sides are bounded by the
autopilot's every-step test, which nothing here shortens. Before the economy tests came back
(a mid-item read, same method), the fast lane was 29.7 s on main against 21.0 s, and
`cargo test-fast` took 12.3 s.

Rebuild after touching `hh-core/src/lib.rs` (`cargo test --workspace --no-run`): ~9 s,
the same with `--lib --tests` (no examples), so that one stays as it is.

## Per test, one thread a binary (busy box)

Each binary's tests were run alone at `--test-threads=1` with `--include-ignored` and
`--report-time`. Sum of all tests, slow lane included:

| Binary | Before | After |
|---|---|---|
| hh-core lib | 65.3 s | 18.1 s |
| hh-sim `tests/cli.rs` | 23.4 s | 18.4 s |
| hh-sim lib | 38.0 s | 35.5 s |
| hh-wasm lib | 1.6 s | 1.7 s |

The fast lane's tests alone summed to 58.5 s before and 35.9 s after, the three economy tests
now among them. Every test over 0.8 s, before and after: [tests.md](tests.md).

## What changed

| Change | Saving (one thread) | Lane |
|---|---|---|
| `driver::play`'s Greedy policy builds the view again only after a buy; it used to build it once per building per tick (~30 views a day). The decisions are the same: 30 of 30 games (5 seeds × 3 starts × `every` 1 and 7, 900 ticks) end in byte-identical states on main and the branch. | the three economy tests 40.5 s → 1.5 s; `hh-sim run --policy greedy` tests ~0.6 s → 0.04 s | economy tests back to the fast lane |
| The golden game is played once per binary (`tests::golden_session`, a `OnceLock`) and shared by `golden_game`, `golden_game_replays` and the agent-view test | ~3 s | fast |
| `keel_etas_skip_to_the_same_days`: the same 3,000 seeded cases, the first 500 checked fast and the other 2,500 in `..._all_cases` (every case is still drawn, so its numbers don't depend on which lane checks it) | 3.3 s off the fast lane | split |
| `unlocks_mean_fewer_starter_ships_and_more_types`: its nine games run on threads | 3.0 → 0.6 s wall | fast |
| `casual_trails_medium_trails_skilled`: its three careers run on threads | 2.1 → 0.8 s wall | fast |
| The play-log tests play their 600-tick game once per binary, not six times | ~2.3 s (two tests) | fast |
| The autopilot's `current:` test split: reaching qtrade (0.05 s) stays fast; giving up on a stall (~17,000 ticks, 6 s) is the new `current_gives_up_on_a_stall` | 5.9 s off the fast lane | moved to slow |
| The ladder's full-view grid, which only checks that the sim players' view plays the same games as the full view, is now `the_full_view_plays_the_ladders_pinned_games`. It checks against `PINNED`, the same pins the fast test checks the agent view against | 2 s off the fast lane | moved to slow |
| `cargo test-fast` (xtask): the fast lane's binaries side by side; `cargo test --workspace` runs them one after another | 18.2 → 11.6 s | fast |

## Given up

- **The fast lane no longer checks view parity by playing.** The full-view grid now runs only
  in the full run. hh-core's `the_sim_players_view_is_the_full_view_without_what_they_never_read`
  still checks the view's fields in the fast lane. A player that starts reading a field the
  view leaves out still panics in any fast-lane game.
- **The fast lane checks 500 of keel_etas' 3,000 cases**, the full run all of them.
- **The autopilot's stall stop runs only in the full run.**

Nothing was deleted, and no assertion was loosened. Each moved test runs in `cargo test-all`.

## The five tests that pinned content numbers (277's note)

Each one now reads the number from its content row and still asserts the mechanic exactly:

- `the_vault_raises_every_cap_a_depot_does_many_times_over` (renamed from `..._two_and_a_half_times`):
  the `store_as` multiple is read back from the Vault's regolith store. The test asserts
  every store is the Depot's times it, the multiple is over 1, the cap rises by that much,
  and eight Depots hold the Vault's titanium.
- `proving_grounds_after_their_research_add_earth_tech_and_credits`: the land taken is the
  row's `land`.
- `a_fusion_plant_pays_energy_to_ignite_and_burns_helium_3_for_energy`: the day's energy and
  Helium-3 come from the row. "A lump of energy" is now a relation, ignition over a day's
  output, instead of `> 100`.
- `a_regolith_electrolysis_plant_makes_titanium_and_propellant`: the outputs and upkeep come
  from the row.
- `the_grids_rows_do_what_they_say`: the Meditation Garden's relief is its `dream_relief`
  amount × 3.

## e2e: red on main, not fixed here

Section 6 (`programLogic`) picks `Pause` → `Solar Panel`. Since 269, Pause names only
buildings with upkeep, so the Solar Panel is gone from the list and the run stops at 191 s.
Nothing in this item touches `web/` or a rule the page reads. Three tries at a fix failed:

1. A Data Center: its pause takes the program's processor, so the resume line never runs.
2. An Excavator: not visible in that run.
3. One of the two Data Centers: the resume still didn't run in 8 s.

So it's reverted, and it's left for an item that knows what the section should pause. The
other ten sections pass.

## Left

The slowest remaining tests, one thread, busy box:

- **`a_fresh_career_on_the_autopilot_reaches_every_step` (~18 s alone, slow lane)**: the
  full run's critical path. Scratch timers (the leftover-budget step, not committed) split
  its 17.7 s (23,000 ticks, quiet box):

  | Part | Time | Calls |
  |---|---|---|
  | The drivers' looks | 13.8 s | 3,144 |
  | of which the author's planner proposals (`Brain::propose`) | 7.5 s | 1,774 (4.2 ms each) |
  | of which building the sim players' view (`Rules::agent_view`) | 4.7 s | 7,574 (0.6 ms each) |
  | The engine's ticks | 3.4 s | 23,000 |
  | The test's per-tick check and the autopilot's step bookkeeping | 0.3 s | 23,000 |

  The view is built only when an action changed the game (`Player::view` caches it). Two
  things would speed it up: a cheaper `agent_view`, which would help every sim read, and
  reusing the planner's model between proposals in a run. Both are engine or sim-player
  work, past a test cleanup.
- **`current_gives_up_on_a_stall` (~6 s, slow)**: the medium player until it stalls. A smaller
  `STALL` for the test would cut it but would test another number than the game's.
- **`a_game_is_the_same_whatever_the_thread_count` (~3 s, slow)**: the grid at two thread
  counts. It is inherent.
- **Fast lane, ~1-1.8 s each**: the ladder grid, `playrecord`'s records, the wasm crate's
  `cached_state_matches_a_fresh_parse` (it plays the golden game again in its own binary),
  the golden condition program (it plays the golden game tick by tick, not shareable with
  `driver::golden_session` without changing what the golden test pins), the 2,000-tick story
  script.

Scripts (in `out/286_test_cleanup/`, not committed): `profile.py` (per-test, one binary at a time),
`ab.py` (paired lanes), `rebuild.py`, `greedy_same.py`, `tables.py`.
