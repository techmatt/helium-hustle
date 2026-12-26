# 498: the sim players adapt to scarcer science

Rules revision 206 (497's), unchanged here. How the players now play: [docs/generalist-research.md](../../../docs/generalist-research.md).
The tier measure throughout: fleet strength held at the arrival, mean of timelines 2-4 a seed, paired by seed,
SE over seeds. The read's tables: [read.md](read.md).

- `q.py`: farms player arms at a commit. `cmp.py`: arms against a base, paired. `read.py`: a file as one line.
  `tables.py`: the read's tables. `farm/prices80.json`: `configs/baseline.json` with every good's base price ×0.8.

## What went wrong with 497's untouched players

On 48 fresh seeds they held 69 at every tier (skilled ~765 before 497), won nothing and earned no talent point:
their runs lasted 1,570 days. Research was bought in a fixed order from credits (`RESEARCH_FIRST`, 300 credits, bought
half the science once Buy Science doubled), so Advanced Blueprints (20 science) waited for years, and the Dome,
Daydreaming and the Theorems, which make runs long, never came. The Cortex opens on Artificial Cognition, which
runs of that length did not finish.

## The tuning reads (Nationalist skilled, seeds 6657-6680, 24 paired careers)

Each arm against the build it was tried on.

| Change | Fleet (SE) | Kept |
|---|---|---|
| The fixed order again, prices corrected (against untouched, 69) | 461 in all | no |
| Research by what it returns (against untouched) | 699 in all | yes |
| An item must return half its price, not all of it (`return_at` 50) | +143 (19) | yes |
| ... a quarter / 2.5 times its price | worse than 50 / −207 (25) | no |
| No rank chased in Act 2 (`act2_rank` 0, was 3) | +116 (19) | yes |
| Goods bought for a ship whose credits are paid, with the two above | +212 (15) over none of them | yes |
| Slower purchases paid back over the run's days left (`returns` 4) | +34 (16) | yes |
| Introspect on two thirds of the steps (was a third) | +163 (17) | yes |
| ... half / four fifths | −68 (16) / −4 (16) | no |
| Propellant +50% in place of Overclock (Logistics) | +63 (14) | yes |
| Cheaper Buy Science and cheaper research as talents 6-7, before Logistics | −60 (11) | no |
| Science gain in place of cheaper Buy Science, the same place | +72 (14) | no: level with neither |
| Full launches ease boredom / stronger Theorize as talent 6 | −54 (14) / −54 (17) | no |
| Rhetoric's credit gain pick (3 points) before Logistics | −84 (13) | no |
| Logistics before Rhetoric; titanium talent; ice pick; titanium contributions | −39 to +20 (12-17) | no |
| Theorems priced by the days they add, yearly growth forecast | −266 (14); −303 without the forecast of days left | no |
| ... at a third of that worth | −85 (16) to −101 (15) | no |
| Boredom priced at 200%, not 300% | −117 (21) | no |
| Priced on the last run's earnings; credits held for every item; labs capped at processors | ties | no |
| Idle steps buy ships' goods | −43 to −87 | no |
| Goods of every funded project; surplus credits to weaker classes or Earth Tech | ties | no |
| Everything at 100 science or less at once (`cheap`; 30 kept) | −33 (18) | no |
| A Load's size and Theorize's place fixed (diff review) | +8 (7) | yes, as right |
| A maker for a paid project's slowest good (`goal_goods`): skilled | −9 (15) | yes, for casual |
| ... casual | +163 (20) | yes |

Last, on fresh Rationalist careers: Dream in place of Theorize as its boredom tool, +440 (SE 19, 48 seeds) for skilled,
kept for every tier ([read.md](read.md)). It moves no other axis.

Medium and casual share all of it but the ship rules and the talent order (`simple_ships`, `simple_talents`). On medium
alone, skilled's talent order adds 213 (11) and skilled's ship rules 414 (7), so the ship rules are most of what sets
the two apart. A Logistics order for medium's and casual's talents: +11 (8) and +2 (6), so their Rhetoric order stays.

**Stalls found on the fresh seeds.** In 1 career in about 50 the player never left Act 1 (casual 6987; skilled 6985 and
7005 as Humanist, 6985 as Rationalist): with the Telescope's credits paid, Run Simulations or makers of goods already
at their caps ate all the energy, and the unpowered labs never made its last science. With the energy out and the
project's credits paid, only the makers of what it lacks now run, and science goes to it first (`starved`). A first,
narrower fix cleared these and stalled another seed (6976), so the confirmation was farmed again on the final code. The
fix was found on these seeds and touches Act 1 only, so it doesn't tune the measure (timelines 2-4).
