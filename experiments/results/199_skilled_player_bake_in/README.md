# 199: the search-then-play skilled player, baked in

The skilled player is now one thing: `agents::skilled` playing the strategies stored in
`configs/sim/strategies.json`, found by `hh-sim strategy search` under Matt's least-paid
objective. The older ways of playing skilled are removed. No rule changed (rules 63).

Recipes: `search.sh` (every stored strategy, in order), `reads.sh` (the held-out reads),
`old_save.sh` (the same objective on the save Matt played, evidence only). Outputs:
`reads/`. Seeds: searches 1 to 6; reads 3527 to 3534, confirm 3535 to 3542 (docs/seeds.md).

## What changed in the player

- **The objective** (ruling 1): goals done, the day of the last, then the open goal's
  **least-paid cost**, then the paid shares summed, what the run keeps, credits.
- **One new strategy choice, goal growth** (`goal_from`, a percent of the run; 100, the
  default, is never). From that day, against a quest project out of reach, growth buys
  the chain that most raises the projected least-paid share, a credit growth chain first
  when that gets it sooner. Without it the least-paid objective had nothing to choose
  between: every strategy paid credits and almost nothing else. A staging default, open
  for Matt's ruling.
- Two diff reviews found the projection wrong twice (it took a chain's whole price from
  credits and ignored goods used; then it counted income past the run's end for a chain
  that could not stand in time). Both fixed; the two strategies that use goal growth were
  searched again on the fixed player.

## The run-3 bar: not met, and why

"From `run3_telescope`, at least Matt's 16,000 earned with a least-paid share clearly above
the sum objective's." Held-out seeds 3527 to 3534, medians (confirm seeds: the same within
1%):

| from the regenerated save | earned | circuits | credits | science | titanium | least paid |
|---|---|---|---|---|---|---|
| stored strategy (least-paid objective) | 5,320 | 902 | 2,235 | 918 | 785 | 3.9% |
| 197's strategy (sum objective) | 9,196 | 396 | 6,412 | 0 | 323 | 0.0% |
| by hand: goal growth and pay-ins from 40% | 10,597 | 256 | 5,730 | 370 | 348 | 1.2% |
| no strategy | 5,590 | 0 | 5,711 | 0 | 0 | 0.0% |
| reference opening | 8,406 | 0 | 0 | 0 | 0 | 0.0% |

The least-paid share is clearly above the sum objective's (3.9% against none). **The
16,000 is not reached by any strategy tried from this save** (the best, 10,600). Matt
confirmed both defaults (messages 6233, 6235): the objective's best is stored as ruled,
and the bar is reported unmet.

**Cause: the regenerated save is a poorer start than the one Matt played.** The old
`run3_telescope` came from the pre-197 player's career, which bought Propellant Synthesis
in runs 1 and 2 (days 854 and 237), so run 3 could research it from day 0, make ice, and
run the simulations command for credits. The new player's career never buys it:

- Propellant Synthesis shows in a run only after that run's fourth shipment (the
  `propellant_discovery` event, counted per run), or if it was bought in an earlier run of
  the career (docs/rules/research.md, *Visibility*).
- Run 1 ships (4 launches by day 320, 9 by the end), so it shows there, and the planner
  does weigh chains through it (`chains.rs`, `candidates`: a research that opens a
  building is a chain head). None is bought. Not measured why; the likely reason is that
  the research alone earns nothing, the buildings it opens need Liquid Cooling (200
  science) before ice turns into credits, and run 1 has one lab from about day 480, so no
  such chain pays back in the days left.
- Runs 2 and 3 launch nothing (the rank and the Telescope need no shipment), so the event
  never fires and the research never shows: the planner cannot buy what the game does not
  offer. The old player's plans named the research outright.
- 197 tried a choice that buys research for later runs (`learn`); it fixed this and broke
  run 1 on some seeds (`../197_skilled_player_search_then_fast_policy/tried_learn/`).

**The same objective on the save Matt played** (`old_save.sh`; evidence only, nothing
stored), seeds 3527 to 3534, medians:

| from the old save | earned | circuits | credits | science | titanium | least paid |
|---|---|---|---|---|---|---|
| the search's best (goal growth from 30%) | 10,434 | 1,401 | 5,137 | 1,554 | 1,720 | 7.0% |
| 197's strategy (sum objective) | 31,463 | 341 | 20,000 | 741 | 1,070 | 1.7% |
| by hand: goal growth and pay-ins from 40% | 33,329 | 805 | 20,000 | 751 | 1,035 | 3.7% |

There the ruled objective gives up two thirds of the credits for four times the least-paid
share; the by-hand line earns more than 197's and doubles its least-paid share, but the
objective ranks it below the 7.0%. Whether least-paid first is still what Matt wants when
it costs that much income is his call.

## The careers from a new game (held-out, 16 seeds: 8 read + 8 confirm)

| axis | run 2 reaches rank 5 | run 3 funds the Telescope |
|---|---|---|
| Nationalist | 15 of 16 (day 1141) | 15 of 16 (day 1376) |
| Humanist | 16 of 16 (day 1088) | 16 of 16 (day 1630) |
| Rationalist | 0 of 16 (96% of it) | 0; rank 5 in run 3 on 7 |

The Nationalist miss is seed 3540: its run 1 ran to day 1257 and run 2 was forced out at
77% of the rank. The Nationalist strategies are 197's unchanged (the search found the same
ones), so this is that player on a seed nobody had read. The Humanist's run 3 now uses goal
growth from 60% (the search's mean Telescope day: 1608). The Rationalist and
Humanist weaknesses are accepted (ruling 2): docs/strategies.md, *Known weak*.

## Checkpoints

Remade with the new player on seed 193001, which still completes the arc (rank 5 in run 2,
the arc done on career day 3613): `reads/checkpoints_make.txt`. In the page all six Act 1
checkpoints and "Run 3: Telescope" load with no stale mark
(`../193_quest_checkpoints/check.mjs` against a `vite preview`).

## The strategies as play advice

- **Run 1, any axis:** spend spare steps on Cloud Compute only, buy the boredom tool, buy
  anything that pays back before the run ends, one extra processor per line.
- **Run 2, Nationalist:** switch spare steps to the best credit command open; start paying
  toward the rank at 30% of the run; buy only what pays back in 70% of the days left.
  **Humanist:** the same, paying from 50% and buying up to 85%. **Rationalist:** no boredom
  tool, pay from day 0; it still ends at 96% of the rank.
- **Run 3, real Telescope:** pay from day 0; once credits have no use, spend spare steps
  on a command that adds no boredom. The Humanist buys nothing to hurry the goal and, from
  60% of the run, builds what raises its least-paid cost.
- **Run 3 against a 20,000 Telescope (out of reach):** sell titanium promoted, skip the
  boredom tool, and from day 0 build makers for whatever cost is furthest behind (a
  Fabricator and Research Lab first, then storage, a Smelter, a Data Center), paying in
  from 20% of the run. It ends with every cost about 4% paid and 5,300 credits earned,
  where the credits-first strategy earns 9,200 and pays no science.

## Removed

The oracle (`agents/oracle/`, its rung, `agents/progress.rs`, `Player::fork`, the pool's
lending, `axes --fixed` and `--bank`, `docs/oracle.md`, `experiments/ceiling.json`, its
tests and pin); the arc-plan search (`search/arc.rs`, `--arc`, `--require`, `Plan.arc`,
`Phase.skip` and `chain`); the old skilled tiers and their plans (`skilled`,
`axis_*_skilled`, the skilled seed plans); the farm (`farm.rs`, `crates/hh-farm`,
`scripts/farm/`: the strategy search does not use it and runs in minutes on one box;
conductor's `[remote]` setting is now unused, Matt's to drop); both `size.py`; the
planner's leftover rollout knob (`line`). Removing them left every neutrality read
byte-identical.

## Kept, though possibly dead

`Directives.target/research/project/hoard` and the `all_research` knob; the unused `_ms`
parameter of `agents::build`; `Author: Clone` and `Agent::new_run`; parts of
`milestones.rs`'s tracker; the non-skilled seed plans; `axes --window/--follow/--last-run/
--handoff`; `search --tier medium|casual|axis_*_medium` (in use); the `starts` lists and
notes in `configs/sim/plans/rules63.json` that name the removed `skilled` plan (records of
past searches); results 178 and 186's READMEs mentioning `size.py`.

## Parked edit P1

Options has a Misc section with "Skip intro", default on (`DEV_SKIPS` in
`web/src/store.ts`: one row per switch). `check_skip_intro.mjs` passes: off, the scene
plays; on, a new career starts in play with quest 1.1 current. The browser lanes store it
off so they still see the scene. Shots: `shots/`.
