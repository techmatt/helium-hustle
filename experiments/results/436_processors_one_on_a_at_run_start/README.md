# 436: one processor on Program A at a run's start

Matt (2026-12-21): "at the start of every new run, one processor is on Program A and the
rest are free." Before, every processor started on Program A; with the +3 processors talent
all four sat there after a retirement. Rules 166 → 167.

## The change

- `career::new_run` seats `programs::start_processors` on the first program: the new param
  `programs.start_processors` (1), at most the processors the run has. The rest are free.
  Every new run goes through it: a retirement by hand, forced or by a program's `retire`, a
  fall, a won timeline, Act 2's first run (`tests/run_start.rs` holds each).
- The startup program still loads after that, so its own `assign processors A <N>` line
  takes the free ones on the day it runs.
- A scenario's start is unchanged (its processors go to Program A): a default, in
  `docs/scenarios.md`.
- The golden game's fingerprint did not move (one Data Center, no retirement); the config
  hash did (the new key). No sim pin moved.

## The sim players

| Player | How it seats a run's processors | Changed |
|---|---|---|
| Generalist (casual, medium, skilled) | its own `set_processors` at its look on the run's day 0 | no code change; one more action a run |
| Expert (author) | `set_seats` each look | no |
| Hands-off | its loadout's `seat:` line on the run's day 0 | no |
| Fixtures (`greedy`, `random`) | `all_on_first`; a random assignment | no |
| Hands-free hand | leaves the run as the game started it (one on A); at the hand-over sets A to `start_processors` | yes |
| Hands-free sets (shipped and 16 achievement sets) | the hypervisor's `assign processors` lines | the line `assign processors 1 1` removed from the shipped set and 15 achievement sets (`arbitrageur` keeps its `assign processors 1 2`) |

### The generalist's trace (skilled, seed 1, ten retirements, 40,000 days)

`hh-sim trace --player skilled --seed 1 --retirements 10 --max-ticks 40000 --lines` on main
and on the change: [generalist_trace.diff](generalist_trace.diff) is the whole difference.
Every day's lines are the same; the change adds one `set_processors A 4` action on the day
0 of each of the eight runs that start with four processors (the talent held), where main
found them on A already. `timelines --timelines 2 --seed 1` prints the same on both.

### The hands-free trace (shipped set, seed 1)

`hh-sim handsfree --seed 1 --timelines 4 --trace` now lists each tab's processors on a
run's days 0 to 6 with the runs its line took that day. A run that starts with four
(timeline 1's run 3; [handsfree_seats.txt](handsfree_seats.txt)):

| Run day | Main: every processor on A | 436: one on A |
|---|---|---|
| 0 | A 4 | A 1, free 3 |
| 1 | A 4, one run (`load talents`: the other three run nothing) | A 1, free 3 |
| 2 | A 1, free 3 (`assign processors 1 1`) | A 1, C 1, free 2 |
| 3 | A 1, C 1, free 2 | A 1, C 1, free 2 (`load earn into 2`) |
| 4 | A 1, C 1, free 2 (`load earn into 2`) | A 1, B 2, C 1 |
| 5 | A 1, B 2, C 1 | B and C run |
| 6 | B and C run | B runs twice |

Main's four on A ran one line once on day 1, then spent a day setting A back to 1. With
that line gone the earner and the shipper are seated and working one day sooner. The old
side is the new binary on `start_processors` 1000 with main's set: its output matches main's
binary line for line.

## The paired read (fresh seeds 6705-6728)

`farm-seeds --at <commit> 6705 24 … handsfree --timelines 8`, main c9d105e382 against
7c5d64e7:

| | Wins in 8 timelines | Mean score | Wave-1 ratio | Fleet (t2 on) | Credits a run (t2 on) |
|---|---|---|---|---|---|
| Main | 5 of 24 | 8.29 | 1.627 | 180.0 | 31,433 |
| 436 | 5 of 24 | 8.08 | 1.608 | 178.0 | 31,364 |

Paired differences (436 less main): wave-1 ratio −0.018 (SE 0.026), fleet −1.9 (SE 2.2),
credits a run −69 (SE 276); the score is better on 3 seeds and worse on 3. No difference,
so nothing was re-tuned. The set wins 5 careers of 24 at these rules on either side, where
`docs/handsfree.md` quotes 43 of 48 at rules 129: that gap is older than this item.

## In the game

[check.mjs](check.mjs), against `vite preview`: from the `cortex` scenario it buys
logic-root on the Cortex's tree, retires, and reads the engine and the page; then saves a
program `assign processors A 4` / `idle`, marks it startup, retires again and plays a day.
Every line passed (Dec 21): after the retirement the engine holds one on A and three free of
four, the Resources panel's Processors row reads "1 / 4", "3 free" and Program A's tab "1
assigned (3 free)"; the startup run starts the same on its day 0, and after day 1 has four
on A ("4 / 4", "4 assigned (0 free)").

## The achievement sets

Each of the 16 sets on seeds 1-2, 3 timelines, main against the change (`ach/` in the
item's scratch; `handsfree --timelines 3 --programs configs/sim/achievements/<set> --json`):
every set earns its own entries in as many careers as on main. Other entries wobble by a
career either way (5 lost, 4 gained over 32 careers).
