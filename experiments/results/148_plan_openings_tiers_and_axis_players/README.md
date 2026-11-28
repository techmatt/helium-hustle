# 148: plans own the opening; every tier and every axis on a searched plan

Rules 52, baseline config, no rules change. Plans: `configs/sim/plans/rules52.json`
(how they work: [docs/agents.md](../../../docs/agents.md), *Plans*). Dated history: the
numbers here are this item's reads.

## Agent fixes (every player)

- **Pause flips the target.** The builder's energy check (`Builder::energy_spare`) now
  counts owned buildings, paused ones as running. Before, the author's pause freed energy,
  the check flipped, and the target alternated each look (147: seed 0, days 463-700).
- **Funding flap.** Side-by-side projects move every resource on their own, for committed
  players too: credits spent to zero no longer stop every rate for a look.
- **`stale_days`** keeps run 1 only, as `hold` does.

These moved the old skilled plan from 8 to 4 run-1 projects on the search seeds (Lunar
Cartography missed), so every plan was searched again on the fixed agent.

## New plan fields

`science` (Buy Science for the next wanted research from every credit, ahead of the target),
landmark `building:<id>:<n>`, and a plan-level `axis`. Seed plan `opening` (146's opening:
science from the start, the Blueprints early, He-3 storage before the Fabricator).

## Searches (dev seeds 100-103)

| Tier | Budget | Plans played | s | Best (ruling of 8, rank 5 of 4, summed days, credits) | From |
|---|---|---|---|---|---|
| skilled | 3000 | 3000 | 316 | 8, -, 9,532, 79,306 | `opening` |
| medium (coarse) | 2000 | 1203 | 124 | 7, -, 13,403, 42,471 | `skilled` cut down |
| axis_humanist_skilled | 600 | 600 | 128 | 8, 4, 9,976 career days | `skilled` |
| axis_rationalist_skilled | 600 | 600 | 96 | 8, 4, 10,360 | `hand` |
| axis_nationalist_skilled | 600 | 600 | 106 | 8, 4, 10,588 | `skilled` |
| axis_humanist_medium | 500 | 487 | 38 | -, 4, 3,521 | `medium` |
| axis_rationalist_medium | 500 | 339 | 29 | -, 4, 4,004 | `medium` |
| axis_nationalist_medium | 500 | 300 | 29 | -, 4, 3,796 | `hand` |

The skilled search's `opening` start was still improving when it moved on to the next start
(budget-bound, not a local optimum). Logs: `search_skilled.log`, `search_medium.log`.

## Run 1 by tier (search seeds 100-103, `hh-sim search --agent`)

| Player | 1.3 | 1.4 | Blueprint Archive | Lunar Cartography | Run-1 projects of 8 |
|---|---|---|---|---|---|
| skilled proxy `author:plan=skilled` | 576-584 | 756-764 | 988-1000 | 1035-1063 | 8 |
| medium `author:plan=medium` | 660-684 | 950-1207 | 1412-1502 | 1472-1519 (3 seeds) | 7 |
| casual `author:min_gap=120,plan=medium` | - | - | - | - | 0 |
| casual without a plan | - | - | - | - | 0 |

**Casual on the medium plan plays badly**: none of 8 run-1 projects, and it never gets past the
two Blueprints, so it never reaches 1.3 in run 1. It played the same way without a plan, so the
plan doesn't cause it. The sparse looks (`min_gap`) are what limit it. It stays on the medium
plan as the tier floor, below medium. Giving casual a plan of its own, searched at its own
looks, is Matt's call.

## Against Matt (`vs_matt146.txt`, seed 0, the oracle on the skilled plan)

| Goal | Matt (146) | Skilled |
|---|---|---|
| 1.3 Full Load | 630 (146's replay) | 579 |
| 1.4 Supply Line | 958 (146's replay) | 754 |
| First project (Blueprint Archive) | 1185 | 1000 |
| Lunar Cartography | 1404 | 1190 |
| M8 Diversified Trade | 1310 | not met in run 1 (the `human` warning) |

## Axes on plan players (`axes_dev_1-2.txt`, dev seeds 1-2)

Every parity bar met. Skilled run-2 days to rank 5: nationalist 1148/1148, humanist
1372/1218, rationalist 1235/1432 (means within -9% to +6% of the three-axis mean). Every
skilled run 1 finished both projects, at 0-69% of the rank-5 score. Medium rank 5 in run 1 on
days 870-1255.

The read was re-run after the diff review's fixes. The games are the same, and only the wall
times moved.

## Final read (seed 0 and fresh 3166-3167, after the diff review's fixes; `final_read.txt`)

| Player | Seed | 1.3 | 1.4 | Blueprint Archive | Lunar Cartography | Run 1 (forced) |
|---|---|---|---|---|---|---|
| skilled `oracle:profile=4,plan=skilled` | 0 | 578 | 753 | 999 | 1189 | 1424 |
| | 3166 | 576 | 760 | 990 | 1124 | 1434 |
| | 3167 | 576 | 754 | 987 | 1161 | 1428 |
| proxy `author:plan=skilled` | 3166 | 576 | 756 | 988 | 1056 | 1429 |
| | 3167 | 576 | 756 | 988 | 1061 | 1430 |

On this plan, the oracle's rollouts finish Lunar Cartography 60-100 days later than the
proxy does. The proxy's plan was searched without rollouts, so the oracle's plan-level
options (a lab more or fewer, research order) mostly trade away from it. 147's read was
the other way around.
