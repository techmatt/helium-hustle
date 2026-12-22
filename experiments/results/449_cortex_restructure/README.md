# 449: the Cortex's connections rebuilt

Rules revision 174, against main 2f9f9578 (173). The rules: [docs/rules/cortex.md](../../../docs/rules/cortex.md),
*The tree*; Matt's ruling: [docs/rulings/cortex.md](../../../docs/rulings/cortex.md), *The connections*.

## What a capstone costs

Exact, over the content (`crates/hh-core/src/tests/cortex_tree.rs`):

| Capstones | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Points at the cheapest | 6 | 11 | 17 | 22 | 28 |

A neighbor's capstone costs 5 more when the first route used the tier 3 talent their bridge joins,
6 by the other tier 3 talent. A branch's two bridges join different tier 3 talents, so a route
that uses one can't use the other for free: that is why the third and fifth cost 6.

## The tier read

`scripts/tiers.py`: fleet strength at the arrival, mean of timelines 2-4, 48 paired seeds
6825-6872, Nationalist. Each side plays its own talent orders, so the difference is the tree and the
new order together.

| Tier | Fleet, 173 | Fleet, 174 | Difference (SE) | Timelines won of 3, 173 / 174 |
|---|---|---|---|---|
| skilled | 203.1 | 207.1 | +4.0 (1.6) | 0.35 / 0.48 |
| medium | 170.9 | 172.6 | +1.7 (1.4) | 0 / 0 |
| casual | 128.6 | 130.7 | +2.1 (0.9) | 0 / 0 |

Every career of all three tiers played its four timelines to the end. The tiers keep their order.
Points spent a timeline (median peak) are as before: 8 to 10 from timeline 2 on (casual from 3).

## Skilled's talent order

Tuning, seeds 6657-6680, one commit (24e023d3), each arm's first ten talents, then the tree's order:

| Arm | Order | Fleet | Timelines won, 72 played | Credits a timeline |
|---|---|---|---|---|
| 0 | processors, Head start, boredom cap, Rhetoric to its capstone | 209.6 | 5 | 283,000 |
| **2** | the same with War Footing second | 210.4 | 18 | 279,000 |
| 3 | War Footing, Vigilance to its capstone, then Head start and the cap | 124.4 | 0 | 75,000 |
| 4 | Head start, War Footing, Logistics to its capstone, then the cap | 154.5 | 0 | 109,000 |
| 5 | War Footing, Logic to its capstone, then Head start and the cap | 132.2 | 0 | 89,000 |

Skilled plays arm 2; medium and casual arm 0 (`simple_talents`). Arms 3 to 5 change two things at
once: another branch, and the boredom cap and Rhetoric's credits taken late or not at all. So they
show that those talents have to come early, not that the other three capstones are weak.

On the tuning seeds arm 2 won 18 timelines against 5. On the fresh seeds, against the old tree and
its player, wins went from 17 to 23 of 144: +0.13 a career, SE 0.11, no clear change.

## What the remote worker could have done earlier

Matt's question (Dec 22). One browser worker (8 cores) was joined. From the first commit (2:05pm) to
the last farm (3:05pm) it played for about 15 minutes, a quarter of the hour; before 2:05pm, none.

- **Main's side of the fresh read** (three tiers, 48 seeds, 4.3 minutes of farm) depended on nothing in this item:
  its commit, seeds and command were in the prompt. It could have run at the start, while the
  content was being written. Only half the final read would then have waited for the end.
- **The wasm bundle of a new commit.** The worker can't start until it is built: the first tuning
  arm waited for it, then ran on the main box alone (272 s; the later arms, 33 to 70 s). The
  final commit's skilled read lost time the same way (307 s against 85 to 110 s). A two-seed farm
  fired right after each commit, before the tests, would have had the bundle ready.
- **One commit at a time.** The fresh read alternated main and branch, tier by tier, and every
  switch rebuilt the farm's native program (2 to 4 minutes, the worker idle): five switches where
  one would do. All of main's tiers, then all of the branch's, saves about 10 minutes
  (docs/farming.md already says to queue one commit's calls together).
- **Building beside a farm.** Test builds ran on the main box while it was also playing half the
  shards, which slowed both. The worker had taken two thirds or more of each later farm.
- **What could not move:** Rust builds, the test lanes, the browser checks and the review run only
  here, and they were most of the hour.
