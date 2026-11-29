# 164: plan search widening

Rules 56 (after 162's speculator rework and 163's Sell Cloud Compute boredom). Plans:
`configs/sim/plans/rules56.json` (renamed from `rules54.json`). Dev seeds 100-103; the
fresh read is on 3178-3181 ([fresh.txt](fresh.txt)).

## The check: is the search stuck, or does the score prefer buying?

Hand-written science-first plans, `--eval` / `--agent` on seeds 100-103 ([check.txt](check.txt)):

| Plan | Ruling (of 8) | Summed days | Bought goods (credits) | Propellant Synthesis |
|---|---|---|---|---|
| `skilled` (rules 54's, played on 56) | 3 | 12,122 | 15,890 | 3 of 4 seeds, ~day 770 |
| `science_first` (science and Propellant Synthesis first, fund once Electrolysis runs) | 0 | 17,573 | 2,890 | none |
| hand plan B (bank at 1.3, fund once researched) | 0 | 17,072 | 5,180 | 1 of 4 |

Both hand plans score worse, so the score prefers buying, and Matt's ruling added the
bought-goods term (below the days, above credits). Why they lose: buying science from
every credit slows the economy, and 1.3 slips about 200 days. Propellant Synthesis is
also not on offer until 4 shipments (`propellant_discovery`), so propellant is bought until
then whatever the plan.

**The search was also stuck.** `--require propellant_synthesis` (the best plan that
researches it on every seed) found a ruling-8 plan at 10,749 days. Seeded with that plan
(`propellant_first`), the widened search with restarts reached **8,953 days** (1.3 near
day 470, against ~650). The plain search from the old plans had stopped at 10,320. So
the buying basin was a local optimum: the best plan starts in the research basin, and
1.3 lands earlier.

## The method

- **Bought goods** (`search::BOUGHT`): credits spent on Buy Regolith, Ice, Titanium and
  Propellant in run 1, read each tick from `today.flows` (`program:<n>` sources) at each
  command's price. Science is not counted.
- **Compound moves** (`search::compound`): funding pushed to a later landmark with the
  projects banked meanwhile and science bought for a research first; `science` set together
  with a research moved first.
- **New landmarks**: `research:propellant_synthesis`, `research:regolith_processing`,
  `building:electrolysis:1`.
- **Kicks**: at a local best, the best `KICKS` (3) non-improving moves' neighborhoods are
  played, and the best two-step plan is taken if it improves.
- **Restarts** (iterated local search): the best plan perturbed by `RESTART_MOVES` (3) moves
  from a fixed xorshift stream, then climbed again, until the budget runs out.
- **Starts**: `science_first` and `propellant_first` (164) join the seeds.

Tooling: plans are read at run time (native), `--write` writes in place (reread, one tier
replaced, the file's order kept), progress goes to stderr, and `--stale` searches again only
the tiers whose committed plan's score moved from the recorded one.

## Every tier on rules 56 (seeds 100-103; the score each search wrote)

Round 1 ([search_all.sh](search_all.sh)): kicks and compound moves. Round 3
([search_round3.sh](search_round3.sh)): restarts added and `propellant_first` as a start.
"Current" is the rules-54 plan played on rules 56. Logs: [round1.log](round1.log),
[round2_casual_and_require.log](round2_casual_and_require.log) (casual, and the `--require
propellant_synthesis` read), [round3.log](round3.log). The full table is in [tiers.md](tiers.md).

| Tier | Current | Written (round 3) |
|---|---|---|
| skilled | ruling 3, days 12,122, bought 15,890 | ruling 8, days 8,953, bought 9,090 (committed: the `--require` plan, 8,970 days, bought 8,730: below) |
| medium | ruling 0, days 14,315 | **kept** (the search's ruling 2, days 14,122 plan broke hands-off: below) |
| casual | days 19,094 | days 18,209 (still at the Blueprints: below) |
| axis_humanist_medium | rank5 1, days 6,407 | rank5 4, days 4,162 |
| axis_humanist_skilled | ruling 2, rank5 3, days 10,532 | ruling 8, rank5 3, days 10,907 |
| axis_nationalist_medium | rank5 0, days 6,244 | rank5 3, days 5,208 |
| axis_nationalist_skilled | ruling 3, rank5 0 | ruling 8, rank5 4, days 9,462 |
| axis_rationalist_medium | rank5 1, days 6,381 | rank5 4, days 4,525 |
| axis_rationalist_skilled | ruling 0, rank5 4, days 10,016 | ruling 8, rank5 4, days 9,249 |

Every tier scores at or above its current plan (each tier's current plan is one of its
starts). Restarts paid only on the skilled tier and two axis tiers. Round 1's
axis_humanist_skilled had rank 5 on all 4 cases with ruling 7; round 3 trades one rank-5
case for the 8th project, because the score ranks the run-1 projects first.

**Medium keeps its rules-54 plan.** The search's best (ruling 2 on the search seeds) made
the hands-off player, which plays the medium plan until `if` opens, never open
Conditional Logic within 5 runs (`the_handsoff_loadout_ships_and_buys_after_if_opens`).
On fresh seeds it was no better on projects (0 against 0) and 1.4% faster. The rules-54
plan passes. Its recorded score is now its rules-56 one, so `--stale` reads it as unmoved.

## Fresh read (3178-3181, rules 56; new plan against the rules-54 one)

| Tier | Old plan | New plan |
|---|---|---|
| skilled | ruling 3, days 12,015, bought 16,250, Propellant Synthesis on 2 of 4 | ruling 4, days 11,189, bought 9,090, Propellant Synthesis on 4 of 4 (days 718-1245) |
| medium | ruling 0, days 14,814 | ruling 0, days 14,604 |
| casual | days 18,172, 2 research | days 18,170, 2 research |

The score's best skilled plan (the row above, now seed `skilled_score_best`) got 8 of 8 on
the dev seeds but only 4 of 8 on fresh ones: four seeds overfit the run-1 projects.

**The committed skilled plan is a different one:** a `--require propellant_synthesis`
search from the round-3 plan (budget 1,200; [require_skilled.log](require_skilled.log)).
On the dev seeds it gets ruling 8 at 8,970 days (17 summed days behind the score's best),
2,183 credits of goods bought per seed (score's best: 2,273), and Propellant Synthesis on
4 of 4. On fresh seeds ([fresh_skilled_chosen.txt](fresh_skilled_chosen.txt)) it gets
**ruling 7, 10,010 days, 9,590 bought, and Propellant Synthesis on 4 of 4**, ahead of both the
score's best (4; 11,189) and the rules-54 plan (3; 12,015; 16,250 bought). I chose it over
the strict score's pick for the done-when bar (research propellant), because it costs 0.2%
of the summed days on the dev seeds and wins on fresh seeds.

## Casual

Casual's plan keeps a research phase after the Blueprints (Matt's ruling), and the search
scores out a run 1 that stops at the Blueprints. **No plan meets that bar on rules 56 at
`min_gap=120`.** I checked the coarse search, a full-field search with `--require
regolith_processing` (1,500 plans, 5 starts; [casual_require.log](casual_require.log)), and
5 hand plans with labs and build orders. On every seed, run 1 buys Advanced Blueprints
around day 840, then has one land, 295 credits and a lab short of circuits at day 1100 (no
Fabricator, no Ice Extractor). It buys a second land at day 1320, and boredom forces the
retirement at day 1522. That is a sparse-look agent finding, not something a plan can fix:
question 164-1.
