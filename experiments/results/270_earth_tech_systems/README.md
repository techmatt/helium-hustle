# 270: Earth Tech systems (Matt, Dec 5)

Rules revision 94. What changed: [docs/rules-history.md](../../../docs/rules-history.md), row 94;
the rulings: [docs/rulings/earth-tech.md](../../../docs/rulings/earth-tech.md) (Earth Tech
systems), [battle.md](../../../docs/rulings/battle.md) (shipments build Earth's industry),
[cortex.md](../../../docs/rulings/cortex.md) (typed Axioms), [buildings.md](../../../docs/rulings/buildings.md)
(Ice Extractor).

## `launch_bonus_half`

The prompt: "pick a value a skilled timeline-1 player reaches about halfway". Read as half the
fullness-weighted launches a skilled player ends timeline 1 with (the midpoint count itself
was not read: this assumes launches come at an even pace).

`hh-sim timelines --timelines 1 --player skilled --json`, seeds 1-4 (the half placeholder 100
while it ran; the bonus moves the fleet, not the launches), `TimelineEnd::launches`:

| Seed | Timeline 1 launches (weighted) | Runs |
|---|---|---|
| 1 | 134 | 10 |
| 2 | 126 | 11 |
| 3 | 121 | 11 |
| 4 | 100 | 11 |

Mean about 120, so half of it, **60**, is `launch_bonus_half`: a skilled timeline 1 ends near
`0.25 × 120 / 180`, about +17% Earth production, two thirds of the most. Every launch the
generalist makes is a full pad (whole numbers). The other reading (`half` = the end total,
about 120, ending at +12.5%) is in the report's *For Matt*.

## Sim players after 270 (seed 1, `--timelines 2`)

| Player | Timeline 1 | Timeline 2 |
|---|---|---|
| medium | fell 2200 (1 wave), 73 launches | fell 2201 (2 waves), 678 launches |
| skilled | fell 2200 (1 wave), 134 launches | fell 2200 (1 wave), 285 launches |
| casual | no fall in 2,000,000 ticks (see the report: as on main) | |

Script: `out/270_earth_tech_systems/sim_check.py` (not kept; a three-line loop over
`hh-sim timelines`).
