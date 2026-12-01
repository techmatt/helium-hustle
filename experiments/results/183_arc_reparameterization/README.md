# 183: arc plans for the skilled axis players, and a farmable search

Rules revision 59, unchanged: the code is sim-player and tooling only. Matt's message 5534
moved the full axis searches and the Telescope's re-size to 184, on remote workers. 183
built the plan shape, the search, `hh-sim farm` and its wasm bundle, and ran a short smoke
search.

## The arc plan (`crates/hh-sim/src/search/arc.rs`)

Each skilled axis plan is 26 integers, compiled onto the tier's run-1 phases:

| Slice | Integers | Meaning |
|---|---|---|
| run 2 | 8 | excavator, ice extractor, electrolysis, smelter, refinery, fabricator, launch pad, labs |
| run 3 | 8 | the same |
| research | 5 | regolith processing, propellant synthesis, shipping efficiency, liquid cooling, electrochemistry (0/1) |
| retire | 1 | run 1: 0 holds it open (boredom ends it), k retires after 50 × k days with nothing bought |
| share | 4 | the Telescope's share of credits, titanium, circuits and science (tenths) |

- **Builds** go level by level: one of each building, then two of each. A `skip` phase drops
  a building entry that makes no progress for 60 days (`SKIP_DAYS`). Labs are never dropped,
  and nothing is dropped while they are short.
- **Run 2's phase** starts at `run:2+<run 1's last landmark>`, so run 2's opening plays run
  1's phases. It keeps that phase's research, labs and funding. A bare `run:2` phase from day
  0 missed rank 5 in run 2 on every axis on seed 100.
- **Share** is a percent of the surplus on hand, spread over the capstone's 10 days. During a
  build-out it takes only science and circuits. Taking credits from run 3's first day starved
  the Blueprints: a humanist run 3 funded credits only.
- **The 100k Telescope** is `--bank`: each day the Telescope's paid progress moves to a
  ledger, so it never completes. The author sees the full cost owed every day, as at 100k.
  No engine change and no rules bump. `hh-sim axes --bank` reads the same.

## Smoke searches (`smoke_<axis>_100_101.txt`)

`hh-sim search --arc --tier axis_<axis>_skilled --seeds 2 --first-seed 100 --steps 3`.
Each axis takes 20-22 s on 6 threads, 94 cases a step. These are dev seeds, 2 of them, 3
steps: not a result.

| Axis | Funded score, step 0 → 3 | Arc played (search seeds) | Fresh 1100-1101 arc |
|---|---|---|---|
| Humanist | 5,230 → 11,681 | 1 → 2 of 2 | 2 of 2 |
| Rationalist | 10,414 → 12,116 | 2 of 2 | 1 of 2 |
| Nationalist | 9,856 → 10,678 | 2 of 2 | 2 of 2 |

These are after the diff review's skip fix; the first smoke, before it, read 13,161, 13,422
and 11,554.

**What 184 starts from.**
- **Humanist and Rationalist.** Their smoke bests fund about 290 circuits a case, 23% of
  the rules-59 1,250. That is the min term. Their run 3 earns about 6,290 credits over
  1,304 days (4.8 a day), none of it launch pay.
- **Nationalist** keeps the hand start's He-3 chain: 8,267 credits on seed 101, 3,607 of
  them launches (5.9 a day). But it funds only about 141 circuits.
- **Fabricators (pre-fix read).** On humanist seed 101, run-3 fabricator targets of 4 and 8
  played identically: the build-out never reached the fourth level. A run-3 plan of
  fabricators and labs alone funded 537 circuits.
- So the climb has room in the run-3 counts. A longer search (184) should find it. If it
  doesn't, the level-by-level build order is the next thing to change (for example, each
  building's count reached in turn).

## Native = wasm (`farm_native_rationalist_100_101.txt`)

- Bundle: `node scripts/farm/build.mjs`, then `node scripts/farm/run.mjs`.
- After the fixes, 12 cases on each axis (seeds 100-101) matched byte for byte. Before them,
  8 cases each on humanist and nationalist (seeds 3242-3243) did too.
- Fingerprints are equal on every axis: `rules 59 content cc3469a9399461eb plans
  cdb578c005326aec cases 8a96bd073c7880dd`.
- A case costs about 0.35 s native and 0.5 s in Node.
