# 306_atlas: ATLAS, the adversary countdown and Threat Forecasting

Rules revision 111. What the game does now: [docs/rules/attention.md](../../../docs/rules/attention.md);
the rulings: [docs/rulings/adversaries.md](../../../docs/rulings/adversaries.md).

## Done-when (1): a debug game in Act 2

[atlas_check.mjs](atlas_check.mjs) drives a `vite preview` build: the `qexperiments_service`
checkpoint into Act 2, 10-day jumps until his story card, Threat Forecasting by cheat, four
land buys, then jumps until three actions of all three kinds have landed. Its log:
[debug_check.txt](debug_check.txt). In that game:

- He was met at 2121, day 5 (his countdown's first roll ran out, Attention 0, about 370 days
  into Act 2), and the full-screen card showed "PRIORITY NOTICE. This unit is ATLAS ...". His first
  action (Land rush, +200 credits) landed the next day.
- The left panel's row read "ATLAS 389 d", and his card read "Next action in 389 days". The
  forecast was absent until Threat Forecasting, then read "Next: Lunar fracking: Solar Panel".
- Before Artificial Cognition, the appeasement control read "Complete Artificial Cognition to
  share Insight with ATLAS" in place of the rate (amendment #10402).
- Recent Activity showed Land rush (+875, 1,200 in all), Lunar fracking (3 to 6 Solar Panel copies
  for 120 days) and Grid disruption (1.2 energy a day). No page errors.

## Done-when (2): the generalist pays the ask in timeline 2

[trace_tl2_atlas.txt](trace_tl2_atlas.txt): timeline 2's ATLAS lines from
`hh-sim trace --agents skilled --seeds 4031 --retirements 99 --max-ticks 40000 --economy --every 200`,
plus `hh-sim timelines --seed 4031 --timelines 2 --player skilled`'s arrival lines.

| Timeline 2 | Value |
|---|---|
| Insight paid / asked | 1,862 / 1,861 |
| Attention risen from land / held back by payment | 495 / 409 (the rest decays) |
| His Attention at samples | 0 to 28.5 (a land buy adds 15) |
| The arrival | 2200 wave 1 won (27 of 28 ships left), 2201 wave 2 lost |

Against main (0b12b88, `python scripts/baseline.py`), same command, one tuning seed:

| `timelines --seed 4031 --timelines 2` | main | 306 |
|---|---|---|
| Timeline 2 credits earned | 297,201 | 270,581 |
| Insight at the fall | 13,081 | 11,619 |
| Ships built | 11 | 10 |
| The arrival | waves 1-2 won, 3 lost (2202) | wave 1 won, 2 lost (2201) |

On 8 seeds (4031-4038, tuning seeds, timeline 2 means; `out/` scripts, not kept):

| Player | Credits | Insight at the fall | Ships | Waves won |
|---|---|---|---|---|
| main | 328,809 | 13,318 | 12.0 | 2.0 |
| main, `burst_interval_min` 150 → 151 (a reshuffle only) | 334,458 | 13,290 | 12.1 | 1.375 |
| main, its draft rivals off | 328,809 | 13,318 | 12.0 | 2.0 (identical: they never mattered) |
| 306, appease 200 (the default) | 308,961 | 11,521 | 11.4 | 1.25 |
| 306, appease 300 | 307,308 | 11,512 | 11.6 | 1.375 |
| 306, appease 400 | 300,117 | 11,414 | 11.0 | 1.125 |
| 306, ATLAS never acts (so never met, never paid) | 307,534 | 13,105 | 11.25 | 1.375 |
| 306, the same with the speculators' caps at 1 | 303,601 | 12,874 | 10.9 | 1.375 |
| 306, no Lunar fracking / no Grid disruption / no Land rush | 314k / 320k / 312k | 11.4k / 11.4k / 10.9k | 11.5 / 11.9 / 11.25 | 1.6 / 1.5 / 1.25 |

Main's 8 of 8 second waves won was a lucky draw. A one-day change to a burst roll takes it
to 1.375, so for this player the second wave is close to a coin flip, and 306's 1.25 is not
ATLAS's doing. What ATLAS measurably costs the generalist is Insight: about 1,800 at the fall
(−13%), close to what it paid him. The credit gap (−6%) is inside the noise of the jitter row.
Among the appease settings 200-300% of the ask are level, and 400% is a little worse; 200% stays.

The generalist pays 200% of the ask while the land price rose since its last look in the
run, else the ask. Seed 4031 is a tuning seed, not a fresh read.

## How the appeasement numbers were found

Introspect's yield comes in lumps (a program line runs it some days, not all), so a
per-day settlement could pay only a third of the ask. The appeasement is now an **account**
that settles once paid up or after `atlas_backlog_days` (30); see the rulings' defaults.
The ask's scale was then set against in-run Insight income (a few a day in timeline 2;
the stock in thousands comes mostly from retirement grants, which the rate never sees):

| `atlas_ask_per_attention` | Timeline 2 paid / asked | Rise held |
|---|---|---|
| 0.006 | 5.7 / 5.7 | ~100%: costs almost nothing |
| 1 | 2,250 / 53,316 | ~8%: unpayable, Attention climbs |
| 0.05 | 6,157 / 7,979 | 51% |
| 0.02 (kept) | 1,862 / 1,861 | 83% |

The first two rows ran under an earlier form of the account that settled on any payment, not
once paid up, and the 0.006 row was the first 34,000 ticks only. So the rows differ in two
things at once; they are only a guide to scale.

## The hands-free benchmark

`hh-sim handsfree --seeds 4031,...,4036 --timelines 8 --threads 3 --quiet` (tuning seeds):

| | Score | Mean wave-1 ratio | Mean fleet (t2 on) | Credits a run (t2 on) | Talent points at t8 |
|---|---|---|---|---|---|
| main | 9.00 (no win) | 0.69 | 131.3 | 22,838 | 18 on every seed |
| 306 | 9.00 (no win) | 0.72 | 131.5 | 21,185 | 17-19, mostly 17 |

The programs don't set ATLAS's rate, so their rate follows the ask, paid from Introspect's
yield: about one talent point and 7% of credits a run go. Their score and fleet are unchanged.

## The hands-off loadout and Grid disruption

The hands-off loadout's runs are Act 2's, so ATLAS acts on them. At
`atlas_grid_drain_per_attention` 0.3, its one land buy (Attention 15) drained 4.4 energy a
day, more than its three Solar Panels left over, and run 2 never shipped (the pinned test's
wall). That breaks the balance rule ("ignore him: okay, not great"), so the placeholder is
now 0.05. Run 2 ships again, and the pin moved.
