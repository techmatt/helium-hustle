# 171: casual taught land and the lab's circuits chain; axis medium plans on both cases

Rules 56, unchanged (agent, plans and search tooling only; no fingerprint, golden or pin
moved). Plans: `configs/sim/plans/rules56.json`. Search seeds 100-103 or 100-107; the
`--write` check's fresh seeds 1100-1107 (reused from 170); final reads on ledger seeds
3186-3189 (a first read, before the 8-seed re-searches) and 3190-3197 (the final).

## Casual (Matt's ruling 1)

**Why gap 120 stalled.** Traced on seed 100 under the plan the search found at 120
([v_111_g120](v_111_g120.txt), before the fix): Advanced Blueprints came on day 840, the
plan's lab phase wanted a Research Lab, the lab works toward a Fabricator for its circuits,
and the Fabricator never got bought: the phase banks credits for the projects, and the bank
let through the lab itself (`BANK_LABS`, the plan's `labs`) but not the lab's Fabricator. At
day 1320 it held 1,538 credits and bought nothing. With 170's gap the same plan got the
Fabricator a look sooner, before the bank phase.

**The teach** (`author.rs` `build`, `builder.rs` `buy_land_for`; sparse looks only, so
medium, skilled and hands-off play as before: their searches' `--stale` scores and every
pinned game unchanged):
- the lab's circuits chain: any step toward a Research Lab (its Fabricator, or what that
  needs first) passes the projects' bank wherever the lab itself would;
- land: a target short of land buys land once credits cover the land alone (before, only
  once they covered land and the target's price), then tries the target again.

Tried and dropped (no effect on the search's best at 110 or 120, or worse): keeping the
chain's land (step plus lab) from the look's other buys (it starved the Refinery and lost
1.3 on 170's plan, [casual_keepland_eval120](casual_keepland_eval120.txt)), and starting a lab's chain at the
circuits end before its own energy and storage.

**The gap.** Coarse searches at budget 800 on seeds 100-103 with the final teach:

| `min_gap` | Past the Blueprints | 1.3 | 1.4 | Search days |
|---|---|---|---|---|
| 120, before the teach (164, 170; [base_eval_120](base_eval_120.txt): 0 of 8 on 170's plan) | 0 of 4 | - | - | - |
| 120 ([casual_gap120](casual_gap120.txt)) | **4 of 4** | missed | missed | 24252 |
| 115 ([casual_gap115](casual_gap115.txt)) | 4 of 4 | missed | missed | 24264 |
| 110 ([casual_gap110](casual_gap110.txt)) | 4 of 4 | day 1210 | 1301-1423 | 18519 |

So the teach alone meets the Blueprints bar at 120, but run 1 then loses 1.3 and 1.4 (the
ruling's "toward 1.3 and the projects"). 110 is the least loosening that keeps them (115
kept them only under the dropped land-keeping variant, [casual_gap115_land_kept](casual_gap115_land_kept.txt)).
**Settled: 110**, 170's value, unchanged (`CASUAL_KNOBS`); Matt's answer to 171-1: keep
110, simplest and least disruptive.

**Re-search** (`search --stale --write`, [stale_write](stale_write.txt)): skilled, medium
and all six axis tiers unchanged; casual moved (its bought goods only) and was searched
again with its recorded settings (8 seeds, 110): the same plan, score 0 misses, days 36923;
fresh 7 of 8 past the Blueprints (1104: 2 research), as 170. Casual's pins (`set_pins.py`)
did not move. Final read, 3190-3197 ([final2_casual](final2_casual.txt)): **8 of 8 past the
Blueprints** (3 research each), 1.3 on day 1210, 1.4 on days 1301-1487, forced retirement
near day 1500, no projects.

## Axis medium plans on both cases (170's follow-up)

The medium axis search now plays each seed twice: from a new game (up to 3 runs, as 170) and
from the medium start (one run). Score: new-game rank 5 reached, then medium-start rank 5
within one run, then both cases' days summed. 164's medium-start plans were added as search
starts (`seeds`: `axis_<axis>_medium_start`). Searches: 4 seeds first
([axis_nationalist4](axis_nationalist4.txt) and the like), then 8 seeds for every axis
(rationalist's 4-seed plan was refused by the fresh check: medium start 1 of 4 fresh; the
first ledger read on 3186-3189 lost cases on the other two:
[final_axes_fresh](final_axes_fresh.txt), [final_axes_medium_start](final_axes_medium_start.txt)).

| Axis (8-seed search) | Search seeds: new game / medium start | Fresh check 1100-1107 |
|---|---|---|
| nationalist ([axis_nationalist8](axis_nationalist8.txt)) | 8 / 6 of 8 | 8 / 7 |
| humanist ([axis_humanist8](axis_humanist8.txt)) | 8 / 7 | 8 / 6 |
| rationalist ([axis_rationalist8](axis_rationalist8.txt)) | 8 / 6 | 8 / 7 |

**Final read, 3190-3197** (`axes --fresh` and `axes`, `--skills medium`), paired with 170's
plans on the same seeds (a sandbox holding 170's plan file; the medium agent is unchanged):

| Axis | New game, 171 | New game, 170 | Medium start, 171 | Medium start, 170 |
|---|---|---|---|---|
| nationalist | 8 of 8 | 8 of 8 | 6 of 8 | 6 of 8 |
| humanist | 7 of 8 | 7 of 8 | **3 of 8** | 0 of 8 |
| rationalist | 8 of 8 | 8 of 8 | **4 of 8** | 3 of 8 |

([final2_axes_fresh](final2_axes_fresh.txt), [final2_axes_medium_start](final2_axes_medium_start.txt),
[final2_axes_fresh_170](final2_axes_fresh_170.txt), [final2_axes_medium_start_170](final2_axes_medium_start_170.txt).)
No plan met both bars on every seed: the new-game case holds (same counts as 170; humanist
reaches it about 100 career days later), the medium start rises on humanist and rationalist
and is unchanged on nationalist (from the medium start its days match 170's plan's on all
8 seeds). The 8-seed scripts ran the final binary; `csearch.sh`'s variant arguments set
temporary toggles since removed. The search seeds' medium-start counts (6-7 of 8) overstate the fresh
ones (3-6 of 8).

**More seeds didn't close that gap.** Humanist searched on 16 seeds (100-115,
[axis_humanist16](axis_humanist16.txt), `step4.sh`): 16 and 15 of 16 on the search seeds,
16 and 10 of 16 fresh (1100-1115), refused by the fresh check. The committed 8-seed plan on
the same 1100-1115 ([hum8_on_1100_1115](hum8_on_1100_1115.txt)): 16 and 11 of 16, so it
stays; the other two axes' 16-seed searches were stopped for load before they ran.
