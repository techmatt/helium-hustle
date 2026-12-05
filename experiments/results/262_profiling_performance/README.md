# 262: profiling and performance (Rust side)

Base: main at e26306a248 (rules revision unchanged). No play change: the golden fingerprint,
the sim pins, checkpoints and every read's output are identical before and after (the reads
below were diffed line by line). Seeds 4031-4050 (docs/seeds.md).

## Before and after

Release build, one thread, on the same box a minute apart (base 12:39pm, new 12:40pm on
Dec 5), no quiet lock: **upper bounds**. Recipe: [reads.sh](reads.sh), on the base exe built
by `python scripts/baseline.py` and on this branch's.

| Read | Command (all `--threads 1`) | Base | New |
|---|---|---|---|
| a career's play | `trace --agents skilled --first-seed 4033 --retirements 20` | 19.45 s | 10.77 s |
| `timelines` arrival read | `timelines --seed 4031 --timelines 3` | 12.09 s | 6.65 s |
| battle: 1,000-ship arrival | `battle arrival --fleets fleets1000.json --rank 25 --seeds 16` | 11.11 s | 3.35 s |
| battle: 200-ship arrival | `battle arrival --fleets fleets200.json --rank 3 --seeds 16` | 5.15 s | 3.53 s |
| battle mock sweep | `battle sweep --industry 10.5 --days 10950 --seeds 16` | 0.16 s | 0.18 s |
| battle mock play | `battle play --industry 10.5 --days 10950 --seed 4032` | 0.11 s | 0.11 s |
| generalist | `generalist --seeds 4 --first-seed 4036` | 3.69 s | 3.49 s |
| axes | `axes --skills skilled --first-seed 4034` | 0.65 s | 0.60 s |
| `speed` | ticks/s, scripted (a view a tick) / plain | 3,035 / 88,371 | 3,122 / 95,383 |

The career read is 60,000 ticks (14,195 views timed); `trace` also replays the record, so it
runs 120,000 ticks. The sweep's 0.02 s may be noise or a small real cost: its battles from 64 units pay a grid
build a step that saves little at that size (the cutoff, below).

## Where the time went (base, one thread)

- **A 1,000-ship arrival** (11.5 s): `fire` 7.4 s, almost all of it `pick` (4.6 M calls,
  each scanning every unit); `movement` 4.0 s (each unit's nearest foe, also a full scan).
- **A career** (19.9 s): the sim player's views 9.0 s (636 µs each: the swarm panel 268 µs,
  of which the keel ETAs 305 µs a call when built; the `peek` look-ahead 99; the saga 67),
  the ticks 8.1 s (67 µs: `economy::resolve` 15.7, `clamp` 9.5, `timeline::tick` 8.4,
  programs 5.7). `timelines`: views 7.2 s, ticks 3.7 s.

## The changes

1. **Battle grid** (`battle/grid.rs`, a02f90a). From 64 units (`SCAN_BELOW`), `fire` and
   `movement` build a counting-sort grid (cells of 250, wider on a field past 64 cells a side) per step and ask it for candidates
   only: `pick` still sorts on its total order ending in the unit id, `nearest_foe` still
   ties on index, and the nearest-foe ring search stops on a bound that allows for the
   units moving in place during movement (slack = the largest step + 4 ε). The test
   `the_grid_plays_as_the_scan` (through its helper `same_with_and_without_grid`) plays the
   grid and the scan side by side, every tick equal (9 fleets, 3 to 600 ships, aegis, hurt hulls, waves, a
   tie case). The 1,000-ship arrival: 11.1 → 3.35 s.
2. **Keel ETAs skip repeating days** (`battle/fleet.rs::keel_etas`, a02f90a). The swarm
   panel's ETAs played day by day to the last keel; now, after a day with no finish that
   leaves the state repeating (all keels funded, or the bank empty before and after), it
   jumps the days to the next finish or the bank's limit with checked arithmetic. Test
   `keel_etas_skip_to_the_same_days`: 3,000 random cases against the daily loop. The page's
   path (full view, `timelines`): 305 → 0.70 µs a call, the swarm panel 268 → 8.9 µs.
3. **The sim players' view leaves out what no sim reads** (ruling 138's `Shown`, a02f90a,
   c7aa1a9): the swarm panel, the saga's copies of timelines, records, last end, history,
   pins and chart, and the project texts (unlock, fund, reward). Reading one in a sim
   panics, as before. Projects view 27 → 11.5 µs.
4. **Earth Tech and project flags indexed by key** (cbd7a2b). `modifiers::each_source` walked
   every held Earth Tech's effects for every modifier asked; a `OnceLock` index by key (in
   content order, so the product order is unchanged) gives the held sources directly, and
   `flag_held`, `open_ships` and `projects::flag_live` use the same idea. A late tick:
   67 → 47 µs.

**Tried, no gain, reverted:** an index for `stored()` in clamp (9.6 → 9.3 µs); grid cells of
100-200 (200-250 played fastest; [tuning](#recipe)). The cutoff: at cell 150, a grid from 0,
40, 80 or 150 units played the small sweep in 0.60, 0.57, 0.51, 0.45 s (scan 0.46) but the
200-ship arrival in 2.0, 2.0, 2.1, 2.4 s; 64 sits between 40 and 80. Looking a flow's key up
before making it (`add`, `consume`, `produce` built a `String` key every call): career
10.79 → 10.93 s, `timelines` 6.63 → 6.74 s (two interleaved rounds), no gain.

## After (career, one thread)

Views 151 µs of look-ahead `peek` (its state copy 23 µs), buildings 33, projects 27 (full
view), Earth Tech 20, commands 20; the tick 47 µs: `economy::resolve` 10.9, `timeline::tick`
5.3, `clamp` 5.2, programs 4.8, `produce_free` 3.9.

## Recommendations (not done)

Each is safe in principle; none was cheap enough to do here with its tests.

| Change | Measured cost now | Expected gain |
|---|---|---|
| Share the append-only history and logs (`Arc` or a persistent vector) in the state copy | `peek`'s clone 23 µs a view (saga history 7-8, career 6.5, run 5); `apply`'s 25 µs an action | ~10% of a sim view; ~2.5% of `timelines`. Touches serde and every writer: a refactor item |
| `economy::resolve`: time its parts first (output factors and `modifier` per building, cap checks, the flow breakdown); the flows' key allocations are not it (above) | 10.9 of a late tick's 47 µs | unknown until timed; at most ~20% of a tick |
| `apply` clones the whole state per action to roll back | 25 µs, 16,400 calls a career (0.4 s) | ~2-4% of a career read |
| Price computed twice per building in the view; `pow_int` linear in copies | part of buildings' 33 µs | a few µs a view |
| Battle: reuse the grid's buffers across steps; skip empty rings at a wave's start | ~0.2 s left per 1,000-ship arrival beyond `pick` | ≤5% of an arrival |

## wasm

Built with `node web/scripts/build-wasm.mjs` (97 s), `wasm-smoke` ok (native = wasm). Battle
parity at grid sizes: [wasm_battle.mjs](wasm_battle.mjs) plays 4 fleets (seeds 4041-4044, up
to 1,000 ships with aegis) in wasm; their fingerprints equal `hh-sim battle play` native on
this branch and on the base. `wasm-speed` was not read (staging default: only if under 2 min).

## Recipe

- [instr.py](instr.py) + [prof.rs.txt](prof.rs.txt): temporary timers (thread-summed
  atomics) wrapped around the tick's systems and each view part by an anchor table; hh-sim
  prints them to stderr. [instr_full.py](instr_full.py), after it, gives sim players the full
  view and times `keel_etas` (the page's path). [instr_clone.py](instr_clone.py): the
  state copy's parts. Revert: `git checkout -- crates`, delete `crates/hh-core/src/prof.rs`.
- [reads.sh](reads.sh), [fleets200.json](fleets200.json), [fleets1000.json](fleets1000.json),
  [wasm_battle.mjs](wasm_battle.mjs).
- The cell and cutoff tuning read 1,000- and 200-ship arrivals (8 seeds) and two sweeps per
  setting through temporary environment knobs, since removed. Scan / cell 250, seconds:
  9.8 / 1.84 (1,000), 4.2 / 1.88 (200), 0.46 / 0.49 (sweep), 0.47 / 0.33 (sweep at industry 40).
