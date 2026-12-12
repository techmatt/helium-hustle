# 340: skilled's ship spending and launches

Skilled (the generalist; medium and casual inherit it) felled the mothership in 3 of 24
careers on 339's final seeds. This item changes only the sim agent: two new knobs, on by
default, `ship_day=1200` and `fuel_line=1` ([docs/generalist-ships.md](../../../docs/generalist-ships.md)).
No rule, config or content number moved (revision 128).

## Where skilled's credits went

The new ship-funding read (`timelines` and `handsfree` print it per timeline) on seed 5171's
timeline 2, Act 2's credits:

| player | earned | buildings | commands | ships |
|---|---|---|---|---|
| skilled | 354k | ~134k | 113k | 95k |
| hands-free set | 302k | (its programs) | 132k | 172k |

Skilled's Cutter got about 5 credits a day of its 30 cap: each look saved for the next
building (a bottleneck's maker, Proving Grounds, the export line) and `fund_project` gave the
ship what was left. Credits on hand never passed a few hundred, so a cap on the ship's rate
past N credits (`ship_cap`) and a payback bar on late buildings (`ship_payback`) never fired;
both were dropped. About 36k credits a timeline sat in unbuilt ships at the fall, mostly a
Dreadnought never finished.

Launches: skilled's He-3 chain matched the hands-free set's (one Refinery, 4-5 Excavators a
run), but it shipped about 11 times a run to the set's 20, and was short of credits on about a
quarter of its days: fuel was bought only from the look's credits on hand.

## Tuning (spent seeds 5171-5194, 24 careers × 8 timelines)

Full table: [tuning.txt](tuning.txt) (`summ.py`; its capped-day counts predate the read's
per-ship fix). "Fell" is careers that felled the mothership; paired is the first fall's
timeline against base (negative: sooner).

| arm | fell | paired first fall | own/timeline | strength | launches | Earth Tech |
|---|---|---|---|---|---|---|
| base | 3 | - | 1.10 | 598 | 103 | 133k |
| `ship_day=800` | 2 | +0.12 (0.14) | 1.94 | 594 | 117 | 117k |
| `ship_day=1200`, PG skipped too | 12 | −1.54 (0.45) | 1.42 | 592 | 113 | 138k |
| `ship_day=1000` | 11 | −1.08 (0.48) | 1.14 | 580 | 99 | 139k |
| `ship_day=1200` | 8 | −0.67 (0.37) | 1.21 | 603 | 105 | 142k |
| `ship_day=1600` | 7 | −0.75 (0.48) | 1.24 | 594 | 106 | 138k |
| `ship_horizon=55` (alone / with 1200) | 6 / 8 | −0.62 / −0.96 | 1.15 / 1.26 | 584 / 591 | 105 / 103 | 134k / 138k |
| pace horizon + 1200 | 2 | 0.00 (0.33) | 0.91 | 509 | 84 | 123k |
| **`ship_day=1200` + `fuel_line`** | **15** | **−1.96 (0.58)** | 1.15 | 569 | 100 | 137k |

`ship_horizon` (pass over a class the run can't pay for by the arrival) and its paced form
read worse: with a small budget only the cheap, titanium-heavy class fit, and the titanium
went short. Both were removed. `ship_day` keeps `pg_run`'s Proving Grounds (Earth Tech's,
not the run's): skipping them too read 12 of 24 but cut Earth Tech's rows. The pick was by
falls (the prompt's bar); mean wave-1 strength fell 29 (SE 20) with it.

## Fresh reads (8 timelines, against main at 159f824)

Seeds 5195-5218 ([fresh1.txt](fresh1.txt)):

| tier | fell, main → branch | paired first fall | own/timeline | strength | launches | Earth Tech |
|---|---|---|---|---|---|---|
| skilled | 6 → 11 | −1.17 (SE 0.67) | 1.17 → 1.17 | 578 → 567 | 103 → 103 | 131k → 139k |
| medium | 0 → 12 | −1.96 (SE 0.50) | 1.22 → 1.45 | 567 → 566 | 102 → 107 | 122k → 131k |
| casual | 0 → 0 | 0 | 0 → 0 | 162 → 162 | 0 → 0 | 0 → 0 |

Seeds 5219-5242, skilled and medium ([fresh2.txt](fresh2.txt), with both reads pooled):

| tier | fell, main → branch | paired first fall | own/timeline | strength | launches | Earth Tech |
|---|---|---|---|---|---|---|
| skilled | 6 → 5 | 0.00 (SE 0.58) | 1.11 → 1.15 | 584 → 586 | 101 → 102 | 130k → 140k |
| medium | 3 → 6 | −0.75 (SE 0.31) | 1.20 → 1.49 | 575 → 602 | 103 → 110 | 123k → 134k |
| skilled, 48 | 12 → 16 | −0.58 (SE 0.44) | 1.14 → 1.16 | 581 → 576 | 102 → 103 | 130k → 139k |
| medium, 48 | 3 → 18 | −1.35 (SE 0.30) | 1.21 → 1.47 | 571 → 584 | 102 → 109 | 122k → 132k |

Skilled's tuning gain did not replicate: 15/24 on the tuning seeds, 11/24 and 5/24 fresh.
A career's fall is close to a coin flip: on the 48 fresh seeds main and the branch both
felled the mothership in only 3 of the 25 careers where either did. Medium gains clearly
and now falls the mothership more often than skilled: its ships take more of their cap
(about 1,900 days at the cap a timeline against skilled's 1,400, 120k credits into ships
against 107k, timelines 2 on).

On read 1 skilled won more timelines (15 of 192 against 6) but lost wave 1 more often (54
against 37); on read 2 it won 6 against 6 and lost wave 1 37 times against 34. Casual never reaches
Act 2's economy (no Earth Tech made but a token 11), so the knobs barely touch it.

## Files

`summ.py` tables a `timelines --json` farm and pairs it against a base. The farms are
in the item's `out/` (not kept: the fresh reads are reproducible from the seeds and commits).
