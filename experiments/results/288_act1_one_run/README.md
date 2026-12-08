# 288: Act 1 as one run, the sim players' Act 1

Rules 101. Each sim player's Act 1 on seeds 1-2 (`hh-sim trace --agents <tier> --first-seed
<seed> --retirements 1`, a cap of 60,000 ticks): the day 1.6 Friends in High Places
(`qa_voice`) completed and the day the Deep Space Telescope completed, which ends the run.
The script: `out/288_act1_one_run/traces.sh` (scratch, not kept); one game is a few seconds
to a minute on the release build.

| player | seed | 1.6 day | Telescope day (run ends) |
|---|---|---|---|
| skilled | 1 | 1595 | 3340 |
| skilled | 2 | 1627 | 3480 |
| medium | 1 | 1621 | 5435 |
| medium | 2 | 1688 | 3399 |
| casual | 1 | 2931 | 5762 |
| casual | 2 | 3476 | 7387 |
| expert | 1 | 1710 | 2918 |
| expert | 2 | 1765 | 3024 |
| hands-off | 1 | 2029 | 2683 |
| hands-off | 2 | 2310 | 2783 |

Two player fixes got them there (player strategy, no rule or cost moved):

- **The generalist's titanium hold** (`generalist.rs`, `fund_project`): a hold above a
  resource's cap is dropped. Skilled stalled from day ~1600 saving titanium for a Solar Panel
  priced 231 with titanium capped at 220, so the Telescope never got titanium.
- **The planner's `rank_run`** (`planner/under.rs`) defaults to 1 (was 2, the three-run arc's
  run 2): before, the expert and hands-off never seated Fund in run 1 and so never reached
  rank 5, and with no retirement in Act 1 there was no run 2.

The Humanist expert (`commit=2`, `strat=career_humanist`) also finishes, late: 1.6 on day
~12,260 and the Telescope on day 13,021 / 14,439. Its stored strategy was searched on the
three-run arc (stale, regenerated only on Matt's request).
