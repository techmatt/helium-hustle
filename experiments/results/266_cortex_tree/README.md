# 266: Matt's Cortex tree

The Cortex's placeholder content is replaced by Matt's tree (Dec 5): 52 nodes (47 in five
sectors, three of them story gates, plus 5 bridges), five pair Theorems and Epiphany, about
60 talents, each wired to the one rule its text names. Rules: [docs/rules/cortex.md](../../../docs/rules/cortex.md),
*Effects*; rulings: [docs/rulings/cortex.md](../../../docs/rulings/cortex.md).

## Each talent's effect, read ([cortex_read.md](cortex_read.md))

`cargo run --release -p hh-sim -- cortex-read --days 120` (~4 s). The skilled generalist plays
seed 1 to a later timeline's run after a retirement (here timeline 2, run 6, day 615). From
that state each talent is set alone as the active setup, prerequisites aside. Three columns
come from it:

- **In its rule:** the rule's number on the state as it stands. For rules the state doesn't
  reach, it is read on labeled probes: every axis at rank 2, three land purchases, one of
  each Fund.
- **In play:** 120 days played with the programs as they stand, against a copy with no talent.
- **Then a retirement:** what retiring did after those days.

Every talent moves its rule's number. 23 of 61 also move a number in play. For the other
38, the system the talent touches moves no number this read tracks in those 120 days (the
commands it scales aren't run, or what it changes isn't bought or reached in that window).
They are listed at the table's foot as reached in their rule only, not faked.

## The generalist's path ([path_search.md](path_search.md))

`python experiments/results/266_cortex_tree/path_search.py` (about 5 min) compared five
sector orders. Each played skilled, `timelines --timelines 3`, seeds 1-3. Fleet strength at
the arrival is level across all five. Earth Tech made in timeline 3 differs:

| Order | Earth Tech made in timeline 3 |
|---|---|
| Rhetoric first (Rhetoric, Logic, Logistics, Serenity, Vigilance) | 34-40k |
| Logistics first | about 30k |
| Logic first (the first path) | 14-20k |

Rhetoric first's credits a day and sale prices pay early. The path now runs each sector
whole in that order, then the bridges. Seeds 2 and 3 open the Cortex only in timeline 3.

## The view

[cortex-1920.png](cortex-1920.png) shows a path bought in each sector:

- The ring runs clockwise from the top: Serenity, Logistics, Logic, Rhetoric, Vigilance.
- Serenity is a loop, Logistics a supply line with Head start and Steady supply rejoining in
  a V, Logic a binary tree, Rhetoric a fan, Vigilance a ladder.
- The bridges sit at mid-radius, and the Grand Theorems are listed beside the ring.
