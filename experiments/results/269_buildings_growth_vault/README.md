# 269: Matt's Dec 5 building rulings: sim reads

All reads are `hh-sim timelines --timelines 2 --seed S` (the skilled generalist unless
noted), main (6e6aa03) against this item's build. "AC" is when 2.2 Artificial Cognition
was done (the Cortex opens); "-" means not in two timelines.

## Final read, fresh seeds 4059-4066 (skilled)

| Seed | main t1 credits | new t1 credits | main AC | new AC | main t2 credits | new t2 credits |
|---|---|---|---|---|---|---|
| 4059 | 106,864 | 165,320 | t2 2198 | t1 2166 | 142,500 | 512,197 |
| 4060 | 103,523 | 95,221 | - | t1 2195 | 135,733 | 464,038 |
| 4061 | 108,613 | 160,711 | - | t1 2166 | 153,508 | 537,631 |
| 4062 | 98,812 | 145,659 | - | t1 2176 | 146,105 | 522,988 |
| 4063 | 110,722 | 129,957 | t2 2178 | t1 2176 | 169,891 | 482,862 |
| 4064 | 103,835 | 129,694 | t2 2198 | t1 2175 | 145,918 | 483,003 |
| 4065 | 104,046 | 116,513 | - | t1 2185 | 145,457 | 449,071 |
| 4066 | 105,004 | 156,072 | - | t1 2166 | 153,089 | 515,133 |

The new build reaches Artificial Cognition in timeline 1 on 8 of 8 seeds; main does so by
the end of timeline 2 on 3 of 8. Arrival fleet strength is equal in timeline 1 (same
calendar) and higher in timeline 2 on 8 of 8 seeds.

## Tuning-side reads (seeds 1-8 skilled, 1-4 medium)

The skilled player is ahead of main on all 8 seeds. The medium player is ahead on 3 of 4;
on seed 1 it reaches Artificial Cognition in timeline 1 later than main (2185 against 2176)
and earns less in timeline 2 (485k against 522k). No re-tuning or loadout search was needed.

## Attribution (fresh seeds 4059-4066, one change at a time)

- **New rules with main's sim agents** (`scripts/baseline.py HEAD --agents-from 6e6aa03182`):
  identical to the new build on all 8 seeds. The planner's switch to `BuildingView::cost_step`
  changes nothing here.
- **Modular Construction's cut set to 0.000001:** still reaches Artificial Cognition in
  timeline 1 on all 8 seeds (up to about ten years earlier or later per seed).
- **Proving Grounds flat again:** still reaches it in timeline 1 on all 8 seeds.

So neither the growth cut nor Proving Grounds' growth drives the shift. The remaining
content change that acts in timeline 1 is Mass Driver's move from Space row 2 to row 1
(+15% cargo a Load, reached by passive growth in about a quarter of the time). It was not
read alone. (The Vault is not built by the sim players, and they only pause buildings with
upkeep.)

The raw outputs were in `out/269_buildings_growth_vault/` (not kept); the comparison script is
`compare.py` there.
