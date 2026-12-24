# 483: speculators and demand, one mechanic

Rules revision 194. The rules: [speculators.md](../../../docs/rules/speculators.md) and
[demand.md](../../../docs/rules/demand.md).

## The bars

The share of launch pay a seller keeps against the same play with no speculators, by year of
one run. Real rules code (waves, crowds, levels, swing) driven by a scripted seller: 20 seeds
averaged, each pad launching 12 times a year, about 30% of its credits earned beside launches
(the "launches earn 60% or more" ruling), He-3 unless said. As shipped: one speculator per 300
credits (the prompt's placeholder was 200), every other number as the prompt wrote it.

| seller | y1 | y2 | y3 | y4 | y5 | y6 |
|---|---|---|---|---|---|---|
| two pads, 1 Promote a day, no engines | 93% | 66% | 50% | 57% | 59% | 56% |
| the same, launches its only credits | 95% | 75% | 62% | 71% | 71% | 69% |
| the same, no Promote | 82% | 50% | 42% | 45% | 45% | 45% |
| the same, 2 engines | 99% | 91% | 82% | 85% | 85% | 84% |
| the same, 4 engines | 100% | 96% | 90% | 92% | 92% | 92% |
| 20 pads, 10 Promotes, 40 engines | 96% | 84% | 78% | 80% | 80% | 80% |
| 20 pads, 10 Promotes, 20 engines | 93% | 75% | 66% | 69% | 69% | 69% |
| 5 pads on each good, 3 Promotes each, 40 engines | 100% | 95% | 93% | 93% | 93% | 93% |
| the same, 20 engines | 99% | 90% | 85% | 87% | 88% | 88% |
| ten pads, 1 Promote, no engines | 70% | 28% | 22% | 24% | 24% | 24% |
| ten pads, 5 Promotes, no engines | 80% | 38% | 28% | 42% | 38% | 37% |

The first seller at other wave sizes (10 seeds):

| credits per speculator | y1 | y2 | y3 | y4 | y5 | y6 |
|---|---|---|---|---|---|---|
| 200 | 88% | 51% | 38% | 45% | 46% | 44% |
| 250 | 91% | 59% | 44% | 52% | 53% | 50% |
| 300 | 93% | 66% | 50% | 57% | 59% | 56% |
| 350 | 95% | 71% | 56% | 63% | 64% | 62% |

- 200 and 250 fall under the 45% floor in year 3; 350 is too gentle in year 2. 300 it is.
- The rich seller holds 65% with a wave in step with credits, so there is no power below 1.
- Mean level: two pads with 1 Promote 0.49; ten pads 0.23 with 1 Promote and 0.47 with 5.
- Year 3 is the low point: the first two years' credits are all inside the 2-year window, and
  the crowds have had time to pile up. Lower pay then makes the later waves smaller.

Run it (the env vars take comma lists or one value; one wave size takes about 5 seconds once built):

```
HH_SPECULATORS_READ=1 cargo test -p hh-core speculators_read -- --ignored --nocapture
```

`CREDITS`, `ENGINE` and `SEEDS` set the credits per speculator, an engine's daily removal and the
seed count (`crates/hh-core/src/tests/speculators_read.rs`).

## The generalist, before and after

Seeds 6873-6896 (24, fresh), `timelines --timelines 4 --json`, main 06b7de3f against this item.
Both the rules and the player's handling of engines and Promotes changed, so the difference is
the two together. Nothing was tuned to it.

| | launch credits a timeline | all credits a timeline | launches' share | taken by speculators | engines at most | Promotes | wins |
|---|---|---|---|---|---|---|---|
| before | 125,921 | 192,476 | 65% | 34.0% | 0.2 | 737 | 0 |
| after | 141,162 | 205,802 | 69% | 12.6% | 0.1 | 1,486 | 0 |

Paired by seed: launch credits x1.127 (SE 4.3%), all credits x1.071 (SE 3.1%).

```
farm-seeds --at 06b7de3f1a 6873 24 old.jsonl timelines --timelines 4 --json
farm-seeds --at <this item> 6873 24 new.jsonl timelines --timelines 4 --json
python experiments/results/483_speculators_and_demand_rework/paired.py old.jsonl new.jsonl
```

## Arbitrageur

The Arbitrageur set (`handsfree --timelines 2 --programs configs/sim/achievements/arbitrageur`,
seeds 1-4) earns it on all four seeds before and after: before in timeline 1 on every seed,
after in timeline 1 on three and early in timeline 2 on the fourth. Neither free nor impossible.
