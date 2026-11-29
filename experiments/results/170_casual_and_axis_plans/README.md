# 170: casual past the Blueprints, fresh-seed checks, axis medium plans from a new game

Rules 56, unchanged (agent, plans and tooling only; the golden content hash moved with the
Epilogue's goal text, the fingerprint did not). Plans: `configs/sim/plans/rules56.json`.
Search seeds 100-103 (100-107 for casual and humanist); the `--write` check's fresh seeds
are the search seeds + 1000; the final read is on ledger seeds 3182-3185.

## Casual (Matt's ruling 1)

**Looks.** One coarse search per gap, budget 800, on seeds 100-103 (the author before this
item's change; [gap100](gap100.txt) [gap110](gap110.txt) [gap80](gap80.txt)
[gap70](gap70.txt) [gap50](gap50.txt) [gap40](gap40.txt)):

| `min_gap` | Seeds past the Blueprints | 1.3 | 1.4 |
|---|---|---|---|
| 120 (164) | 0 of 4 | 1200 | ~1340 |
| 110 | **4 of 4** | 1210 | ~1422 |
| 100 | 0 of 4 | 1200 | 1292 |
| 80 | 0 of 4 | 1280-1360 | 1381-1461 |
| 70 | 1 of 4 | 1 seed | 1 seed |
| 50, 40 | 4 of 4 | missed | missed |

The response isn't monotone. Under the author's `hand_gap` (60) the looks aren't sparse,
and casual plays as a hand player that seldom looks (50 and 40 lose 1.3). 110 is the
loosening that works.

**The fresh check refused it** ([casual_write](casual_write.txt)): on 1100-1103, 1 of 4
seeds got past the Blueprints. On 8 search seeds ([cas8_110](cas8_110.txt)) it was 7 of 8.
The seed that missed (107) is one where 1.4 came early (day 1301): Friends in High Places
opens the projects, and Blueprint Archive's science share drained the plan's research
across a casual gap.

**The agent fix** (`author.rs`, `projects()`): at sparse looks, while the plan's next
research waits, no science goes to projects. It plays only past `hand_gap`, so medium,
skilled and hands-off play as before; their pinned ladder games didn't move, casual's did.
With it, the search on 100-107 ([cas8c](cas8c.txt)) gets **8 of 8**, and the written plan
([casual_write8](casual_write8.txt)) gets **7 of 8** fresh (1100-1107). On 1104 the lab
came at day 1430, too late. Seed 0 (the test) gets 3 research, 1.3 and 1.4. The final read
on 3182-3185 ([final_casual](final_casual.txt)) gets **4 of 4**: 3 research each, 1.3 on
day 1210, 1.4 on day 1301 or 1423.

The plan: a lab from the start; from the first Refinery, one lab and Regolith Processing
then Geopolitical Intelligence. Run 1 still ends in a forced retirement near day 1500
(boredom), with no projects.

## The fresh-seed check (Matt's ruling 2)

`search --write` plays the found plan on fresh seeds (the search seeds + 1000, or
`--fresh-first S`). It refuses the write when the plan is well short there:

- a share of landmark cases under 3/4 of the search seeds' share (run-1 projects, rank 5
  reached, casual's bar or `--require`'s), or
- days a seed over 120% of the search seeds'.

`--force` writes the plan anyway and records why. The plan file's `search.<tier>.fresh`
records the fresh seeds and score, and `--stale` replays them. With these numbers, 164's
score-best skilled plan (8 of 8 projects, then 4 of 8; 125% days) is refused, and its
committed plan (8, then 7; 112%) passes. In this item the check refused two writes: casual
at 110 (above) and humanist on 4 seeds ([axis_humanist](axis_humanist.txt): rank 5 on 3 of
4 fresh seeds, 122% days).

## Axis medium plans from a new game (Matt's ruling 3)

The search's medium axis case now starts from a new game and plays up to `MEDIUM_RUNS` (3)
runs. It is scored by rank 5 reached, then career days to it. The written plans:
nationalist and rationalist on 100-103, humanist on 100-107 after the refusal above. Their
fresh checks passed: 4 of 4, 8 of 8 and 4 of 4.

Final read, 3182-3185, career day of rank 5 from a new game (`axes --fresh`). Against it,
165's stopgap (`--fresh --handoff`: the medium plan committed to the axis until the medium
start's projects, then the axis plan; it never got those projects before rank 5):

| Axis | New plan, from the start | 165's stopgap |
|---|---|---|
| nationalist | 4 of 4, run 2, mean day 2602 | 4 of 4, run 2, mean 2686 |
| humanist | 4 of 4, run 2, mean 2523 | 4 of 4, run 2, mean 2944 |
| rationalist | 4 of 4, run 2, mean 2593 | 4 of 4, run 2, mean 2685 |

([final_axes_fresh](final_axes_fresh.txt), [final_axes_handoff](final_axes_handoff.txt);
the same comparison on 100-103: [axes_handoff_old](axes_handoff_old.txt) against each
search's score.) The plans are as good or better on every axis, so the stopgap went
(`live.rs`).

Before this item, the medium-start plans played from a new game reached rank 5 on 1 of 12
cases ([axes_fresh_old](axes_fresh_old.txt)).

**The cost: the parity bar's medium case.** That case is still read from the medium start
(rank 5 within one run). The new plans meet it on 2, 0 and 1 of 4 seeds
([final_axes_medium_start](final_axes_medium_start.txt)); the old plans met it on 4 of 4
(164). The question is Matt's (question 170-1). The default kept the fresh-game plans. The
follow-up would score the axis medium search on both cases.
