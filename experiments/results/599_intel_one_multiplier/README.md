# 599: the swarm's intel is one multiplier

Revision 264. Each intel rank multiplies the swarm's strength by 1.14 (was 1.1) and adds no ships (ranks 1 to 4
added some). Rules: [arrival.md](../../../docs/rules/arrival.md), [scouts.md](../../../docs/rules/scouts.md).

## Does the estimate still mean an even fight?

`even.py` plays six even fleets at each wave, 60 battle seeds a cell. Each number is the even point over the
strength the game shows; brackets give its move from rank 0.

| Wave | Side | Rank 0 | Rank 2 | Rank 4 |
|---|---|---|---|---|
| 1 | before | 1.066 | 1.047 (-1.8%) | 1.019 (-4.4%) |
| | **after** | 1.066 | 1.066 | 1.066 |
| 2 | before | 0.978 | 0.975 (-0.3%) | 0.947 (-3.2%) |
| | **after** | 0.978 | 0.978 | 0.977 |
| 3 | before | 1.017 | 0.996 (-2.0%) | 0.977 (-3.9%) |
| | **after** | 1.017 | 1.017 | 1.018 |

So no `threat` needs refitting: with the same ships, a rank scales the wave's hull and fire alike, and the same
ratio gives the same fight. The added ships were what made the old estimate drift.

| Shown strength | Rank 0 | Rank 2, before → after | Rank 4, before → after |
|---|---|---|---|
| Wave 1 | 100 | 132 → 130 | 182 → 169 |
| Wave 2 | 155 | 199 → 202 | 263 → 262 |
| Wave 3 | 180 | 228 → 233 | 297 → 303 |

The two rules cross: wave 1 is a little weaker than before at ranks 1 to 4, wave 3 a little stronger.

## Careers

Seeds 7791-7814, 3 timelines, main 28f92663 (revision 263) against 65ca4946. The only later engine change is
a display field on Busy Skies. Before, then the change and its SE (`scripts/farm_pair.py`).

| Measure | Tier | Timeline 1 | Timeline 2 | Timeline 3 |
|---|---|---|---|---|
| Waves won | casual | 0 | 0.04, -0.04 (0.04) | 0 |
| | medium | 0 | 0.92, 0.00 (0.09) | 0.92, -0.04 (0.09) |
| | skilled | 0 | 0.88, 0.00 (0.09) | 0.62, -0.08 (0.16) |
| Intel rank at the arrival | casual | 2.08, +0.29 (0.15) | 1.79, +0.33 (0.24) | 1.46, +0.08 (0.29) |
| | medium | 1.46, -0.04 (0.11) | 0.92, 0.00 (0.15) | 0.83, +0.17 (0.20) |
| | skilled | 1.62, +0.08 (0.10) | 1.08, -0.25 (0.14) | 1.00, +0.12 (0.24) |

**First wins:** none, in any tier, on either side, within 3 timelines. Careers that beat wave 1 at least once:
casual 1 → 0, medium 23 → 24, skilled 22 → 23. No other measure moved by more than 3 SE in any tier.

At these ranks (mostly 0 to 2) the two rules differ by 2% or less on wave 1, so this read can't show the
rank 5 and higher effect.

## In the browser

`check.mjs` (against `vite preview`): the label, the same ships at ranks 0, 1, 2 and 4, waves 2 and 3, the battle
ahead, Adversaries, Busy Skies' bar, and wave 1 played at ranks 0 and 4 (36 units each).

The three numbers of a label are each rounded, so one can look 1 off: wave 3 at rank 2 reads
"≈ 233 (180 × 1.30 from intel)".
