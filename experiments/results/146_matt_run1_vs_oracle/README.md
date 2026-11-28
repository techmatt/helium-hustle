# 146: Matt's first run-1 career against the skilled oracle

Matt's log `2026-11-28_10-58-29_c2bb4f_seed-0.jsonl` (in `playlogs/`): rules 51, seed 0, baseline
config (`5aeb475666e9de1b`), 94 actions over 1,579 days, then a forced retirement. 61 real minutes,
82% of them paused. It replays to its fingerprint on rules 51 (`hh-sim playlog`). The oracle is
`oracle:profile=4` on the same seed and config: `vs-human --skilled`, plus `trace` for its actions
and `trace --at T` for its state. One seed, one career each, so every difference below is a single
game and not a mean.

## Milestones, rules 51 (run day)

| Milestone | Matt | Oracle |
|---|---|---|
| 1.1 Boot Sequence (2 Solar, M1) | 71 | 60 |
| Basic Blueprints | 145 | 100 |
| 1.2 First Shipment (M2) | 303 | 234 |
| Advanced Blueprints | 318 | 463 |
| 1.3 Full Load | 630 | 833 |
| Regolith Processing | 675 | - |
| Program logic (M3: 2 Data Centers) | 773 | 956 |
| Propellant Synthesis | 883 | - |
| 1.4 Trade, Projects open (1.5 starts) | 958 | 1287 |
| Liquid Cooling | 989 | - |
| Geopolitical Intelligence | 1080 | - |
| First project done (M11) | 1184 (Blueprint Archive) | 1440 (Conditional Logic) |
| Blueprint Archive | 1184 | - (6% funded) |
| Diversified Trade (M8) | 1310 | - |
| Speculators arrive | 1318 | - |
| Conditional Logic | - | 1440 |
| Lunar Cartography | 1403 | - (56% funded) |
| Positive Credit Flow (M5) | - | 1368 |
| Foundation Grant | 98% funded (104 titanium short) | - |
| Retirement (forced) | 1579 | 1493 |
| Shipments | 14 (2 launched by hand) | 6 |
| Credits earned in run 1 | 14,770 | 13,462 |
| Peak credits a day | 23.5 | 28.2 |
| Research bought | 6 | 2 |
| Global projects done in run 1 | 2 (third at 98%) | 1 |

Days are the career log's (a milestone's landmark lands a day later, as in `vs-human`); a
share funded is total paid over total cost. Quests, research and events for Matt come from replaying his log (`playlog` now prints the career log,
each run's events and the project progress at the end), for the oracle from `trace`. Buildings,
the resource tables and the oracle's credits: [curves_rules51.md](curves_rules51.md).

## Where the economies part

- **Science.** Matt built Research Labs on days 571 and 709 and bought 6 research items. The
  oracle built none until day 1207, bought only the two Blueprints, and had no science on hand
  at any day read. That is why Matt reaches 1.3 and 1.4 200-330 days earlier. Projects open
  at 1.5's start, so he had 621 days to fund them and the oracle 206.
- **Shipping.** Matt shipped 14 times (programs loading and launching, plus a second pad for
  propellant on day 1211), the oracle 6. Matt earned 10% more credits in the run, but the
  oracle's best credits a day is higher (28 vs 23.5). Matt's credits sat near zero through
  day 1200, then he banked 1,512 by day 1391 while funding projects.
- **Buildings.** Similar totals at retirement (Matt 39, oracle 38, the starting two included).
  Matt went into ice (3 Ice Extractors, Electrolysis, propellant). The oracle never did, and
  bought more Data Centers (3 vs 1), Refineries (4 vs 2) and Research Labs (late).
- **Projects.** Matt funded Blueprint Archive from day 1080 (done in 104 days), Lunar
  Cartography from 1110 (done 1403) and Foundation Grant from 1411. At retirement it stood at
  4,000/4,000 credits, 500/500 science and 396/500 titanium. The oracle funded Conditional Logic,
  which the rulings don't ask of run 1 (rulings/sim.md, *Projects in skilled run 1*: Blueprint
  Archive and Lunar Cartography), and finished it on day 1440. It left Blueprint Archive and Lunar
  Cartography partly funded.

## After the cost change (rules 52)

Lunar Cartography 1,000 credits + 500 science + 1,000 regolith; Foundation Grant 4,000 + 1,000
science + 1,000 titanium; Conditional Logic 1,000 + 500 science. Credits are unchanged.

| Projects reached in run 1 | Rules 51 | Rules 52 |
|---|---|---|
| Matt | 2 done (Blueprint Archive, Lunar Cartography); Foundation Grant 98% | estimate: 2, Lunar Cartography on its last days; Foundation Grant ~77% |
| Oracle | 1 (Conditional Logic); Lunar Cartography 56%, Blueprint Archive 6% | 0: Conditional Logic 84% (science 254/500), Lunar Cartography 6% |

Matt's estimate replays his own 94 actions on rules 52, and all of them still apply. That
run ends with Blueprint Archive done (day 1184, unchanged), Lunar Cartography at 98.8% (science
470/500) and Foundation Grant at 4,648/6,000 (science 252, titanium 396). He would have reacted to
the higher price, so read it as "two projects, the second only just, and no third": the change
does what Matt asked at his pace. The oracle retires on day 1495 (1493 before). Its run up to
1.5 is unchanged, and it now finishes no project in run 1, which is further from the skilled run-1
ruling than before (see the report's *For Matt*).

Raw reads (traces, `--at` states, playlog reports): `out/keep/146_matt_run1_vs_oracle/`.
`curves.py` rebuilds the tables from a log and a trace.
