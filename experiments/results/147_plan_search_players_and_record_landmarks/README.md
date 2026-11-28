# 147: plan-running players, the plan search, and play-record events

Rules 52, baseline config. The players run plans (`crates/hh-sim/src/agents/plan.rs`); the
skilled plan comes from `hh-sim search` (`crates/hh-sim/src/search.rs`) and is committed in
`configs/sim/plans/rules52.json`. How it works: [docs/agents.md](../../../docs/agents.md),
*Plans*; the oracle on a plan: [docs/oracle.md](../../../docs/oracle.md).

## The search

`search_rules52.log`: dev seeds 100-103, budget 4,000, starts `matt146` (from Matt's 146
career) and `hand` (131's rule), 3,920 plans in 715 s on 4 threads (the box was shared).
The best plan grew out of `matt146`; `hand` reached 6 of 8 projects. A second search from
the winner (budget 2,400, with whole-list clearing moves) found nothing better: the
winner is a local optimum.

| Start | Projects of the ruling (of 8) | Summed days | Run-1 credits |
|---|---|---|---|
| `matt146` | 1 | 22,732 | 27,453 |
| `hand` | 0 | 24,993 | 25,037 |
| best (from `matt146`) | 8 | 13,237 | 59,600 |

What the search changed in `matt146`: a start-phase build order (Fabricator, two Smelters,
a Launch Pad, each bought once unlocked) and a 100-credit reserve on the funding phase.

## Run 1, final read (seed 0 and fresh 3164-3165, after the diff review's fixes)

| Player | Seed | 1.3 | 1.4 | Blueprint Archive | Lunar Cartography | Run-1 days (forced) |
|---|---|---|---|---|---|---|
| skilled: `oracle:profile=4,plan=skilled` | 0 | 849 | 998 | 1228 | 1440 | 1506 |
| | 3164 | 815 | 1029 | 1234 | 1294 | 1463 |
| | 3165 | 849 | 1009 | 1228 | 1385 | 1494 |
| proxy: `author:plan=skilled` | 0 | 849 | 1141 | 1282 | 1483 | 1490 |
| | 3164 | 851 | 1051 | 1222 | 1429 | 1484 |
| | 3165 | 849 | 1141 | 1281 | 1486 | 1489 |
| Matt, 146 log (rules 51; his actions replay on 52 with the same days to 1.5) | 0 | 630 | 958 | 1184 | 1403 | 1579 |

For comparison: the plain author reaches 1.3 on days 683-691 (seeds 0-2) and finishes
neither project. Before 147 the skilled oracle finished neither in run 1 on rules 52 (146).
Both projects land within about 20-170 days of the forced retirement. The read before
the review's fixes (fresh 3162-3163, `final_read.txt` in the kept reads) also had all six;
the oracle's research-buy decision points left seed 0's career unchanged.

## Against Matt (`vs_matt146.txt`)

`vs-human --skilled` on his 146 log: the skilled player is ahead on M1, M3 and M4, behind
on M2 (310 vs 303), M8 (not met) and the first project (1229 vs 1185). His log predates the
`event` lines, so its quest and research rows read `not recorded`; his 1.3 and 1.4 days
above come from 146's replay. A fresh browser log (`out/keep/147_.../fresh_record.jsonl`, a
`bot_` career on `vite preview`) carries them: `quest_start:qfirst_shipment`,
`quest_done:qpower_boot_sequence`, `research:basic_blueprints`, `first:excavator`, ...,
and `gap_min`/`look_min` on every action.

## Why 1.3 and 1.4 stay behind Matt

The plans start changing play at landmarks the author's own opening reaches; the opening
itself (to 1.3) is the author's builder, which buys Advanced Blueprints on day ~460 where
Matt bought it on day 318, and reaches 1.3 (a full pad of He-3) on day ~683 at best. The
searched plan trades ~165 days of 1.3 for the economy that finishes both projects; the one
plan tried that kept the author's opening untouched (the author's play to 1.3, then
`matt146`'s later phases) reached 1.3 on days 683-691 but not 1.4 or either project, and the
search's single-field moves from the winner toward that opening all lost projects. Four
hand-made openings on the winner (two or three Refineries and two Storage Depots for He-3
first, in different orders) scored worse on seeds 100-103: 4-6 of 8 projects, 14,220-15,860
summed days, against the winner's 8 and 13,237.
Closing the gap needs an opening a plan can express (He-3 storage and refineries before
the second Blueprints), not more search on today's fields.
