# 485: Promote lifts demand, only engines remove speculators

Rules revision 195. The rules: [speculators.md](../../../docs/rules/speculators.md) and
[demand.md](../../../docs/rules/demand.md); the ruling:
[adversaries.md](../../../docs/rulings/adversaries.md).

## The seller read

483's read on the new numbers: the share of launch pay a scripted seller keeps against the same
play with no speculators, by year of one run (20 seeds averaged, each pad launching 12 times a
year, about 30% of its credits earned beside launches, Helium-3 unless said). Pay is year 6's
launch credits.

| seller | y1 | y2 | y3 | y4 | y5 | y6 | pay in y6 |
|---|---|---|---|---|---|---|---|
| two pads, 1 Promote a day, no engines | 86% | 60% | 51% | 53% | 54% | 53% | 24,789 |
| two pads, 1 Promote, launches its only credits | 89% | 66% | 57% | 61% | 61% | 61% | 28,074 |
| two pads, no Promote, no engines | 89% | 65% | 56% | 58% | 59% | 58% | 17,938 |
| two pads, 1 Promote, 2 engines | 98% | 86% | 76% | 79% | 79% | 79% | 36,466 |
| two pads, 1 Promote, 4 engines | 99% | 93% | 85% | 87% | 87% | 87% | 40,171 |
| two pads, 1 Promote, no engines, the talent | 92% | 66% | 54% | 58% | 59% | 58% | 26,983 |
| 8 pads on one good, 4 Promotes a day, no engines | 66% | 31% | 26% | 29% | 29% | 29% | 51,607 |
| the same, the talent | 78% | 37% | 29% | 35% | 35% | 34% | 61,725 |
| 2 pads on each of 4 goods, 1 Promote each, no engines | 82% | 52% | 44% | 47% | 47% | 47% | 75,956 |
| the same, the talent | 88% | 57% | 47% | 50% | 51% | 50% | 81,913 |
| 20 pads, 10 Promotes, 40 engines | 93% | 73% | 64% | 67% | 67% | 67% | 298,820 |
| 20 pads, 10 Promotes, 20 engines | 87% | 57% | 47% | 54% | 52% | 52% | 233,827 |
| 5 pads on each good, 3 Promotes each, 40 engines | 99% | 92% | 87% | 88% | 88% | 88% | 371,677 |
| the same, 20 engines | 98% | 84% | 77% | 79% | 79% | 79% | 332,478 |
| ten pads, 1 Promote, no engines | 70% | 34% | 28% | 30% | 30% | 30% | 33,016 |
| ten pads, 5 Promotes, no engines | 62% | 27% | 23% | 26% | 26% | 25% | 56,808 |

Against the planner's rough model (years 4 to 6, within about 7 points):

| seller | expected | read |
|---|---|---|
| two pads, 1 Promote, no engines | 54% | 53-54% |
| two pads, 1 Promote, 4 engines | 83% | 87% |
| eight pads on one good, 4 Promotes, no engines | 33% | 29% |
| eight pads across four goods, 4 Promotes, no engines | 48% | 47% |

- The sellers across goods launch four goods at their own prices, so their pay beside the one-good
  seller's compares the goods too; the share kept does not.
- A Promote raises pay but lowers the share kept: more pay draws bigger waves.

## The Arbitrageur set

`handsfree --timelines 2 --programs configs/sim/achievements/arbitrageur --json`, seeds 1-4 (483's
check), main c57e815b against this item: earned on all four seeds before and after. Before: timeline 1
on three seeds, timeline 2 on the fourth; after: timeline 1 on all four.

## Running the seller read

```
HH_SPECULATORS_READ=1 cargo test-fast speculators_read -- --ignored --nocapture
```
