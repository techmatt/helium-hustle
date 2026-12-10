# 325: the Telescope raises Earth's Alert level

Rules revision 120. The rule: [docs/rules/scouts.md](../../../docs/rules/scouts.md), *The alert
level*; the ruling: [docs/rulings/act2.md](../../../docs/rulings/act2.md), *Alert level*.

## The rule (Matt, Dec 10, with amendments 11354, 11357, 11360)

- The alert level starts at 0 (`concern_start` 0) and runs from every timeline's first day,
  timeline 1's at the reveal. The bar still first shows at the first scout (display only).
- There's no base rate (`concern_per_day` removed). Alert comes from the Deep Space
  Telescope while it counts as completed (`telescope_concern_per_day` 0.1522 a day, its
  `telescope_alert` flag), from each Nationalist rank at any time, and from the scouts here.
- The rate is sized so a Telescope standing from a later timeline's day 0 fills a third of the
  bar by 2160: 10,000 / 3 / (60 × 365) ≈ 0.1522. Standing from the reveal, timeline 1's fills
  about 22%.
- The Telescope's passive keeps science ×1.1; its Nationalist gain ×1.1 is gone.

What depended on the base rate: only tests (the 10%-start and base-rate checks in
`tests/scouts.rs`, rewritten) and the scaffold's fill formula. In play, a scout adds 10 a day,
100 times the old base, so the bar still fills within about 2.7 years of the first scout with
one scout and no Telescope. The bar was full at every read's arrival (`levers.alert_fill` 1.0).

## Teaching the generalist (tuning on spent seeds 4739-4762, 8 timelines)

A `telescope` knob sets when Act 2 funds the rebuild (a `Rebuild` row in `cases.rs`).
[tuning.txt](tuning.txt) has the full tables; the first mothership fall is below.

| arm | Telescope rebuilt (median year) | careers felling the mothership by tl 8 | median first fall (never = past 8) | tl 3 strength |
|---|---|---|---|---|
| main (rev 119, old rules) | not tracked | 22/24 | 4 | 252.5 |
| `telescope=0`, never | never | 17/24 | 5 | 227.5 |
| `1`, first all run | 2113 | 7/24 | past 8 | 210.9 |
| `2`, first from a timeline's 2nd run | 2121 | 10/24 | past 8 | 211.5 |
| `3`, first in a run's last days | ~2165 (some never) | 11/24 | past 8 | 214.9 |
| `4`, beside the rest as a ship | 2139 | 1/24 | past 8 | 191.8 |
| `5`, first all run, ships and Fund unblocked | 2132 | 2/24 | past 8 | 207.9 |

Every rebuild timing lost fleet against never rebuilding. Why:
- A later timeline's run 1 is a fresh base that earns about 1 credit a day for its first ~500
  days (`trace --economy`, seed 4795). The Telescope's 10,000 credits plus 1,000 titanium and
  science take two to three runs from it.
- While the table's project is open, the generalist funds no ship and its Nationalist Fund
  waits. Funded beside the rest instead (`4`), it takes half the credit income and starves
  the run. Funded first with ships and Fund left running (`5`), it competes with the ships
  for credits, so it comes later (2132) and the fleet is no better.
- It is worth little. Even standing from day 0, its Alert adds about K × (1/3) / 2 × 60 years
  ≈ 6,600 ship points before 2160, under one Cutter (10,250); built in 2113, about a third of
  that. It costs about a Cutter.

So the shipped generalist never rebuilds it (`telescope=0`, the default). The question went
to Matt as a design question (`helium-hustle__325_telescope_alert__1`).

## Fresh read (seeds 4819-4842, `timelines --timelines 8 --json`)

[fresh.txt](fresh.txt): the shipped generalist, and `--knobs telescope=1` on the same seeds.

| arm | Telescope rebuilt | careers felling the mothership by tl 8 | median first fall (fallers) | median (never = past 8) |
|---|---|---|---|---|
| shipped (`telescope=0`) | never (timeline 1's stands from the reveal) | 16/24 | 4 | 6 |
| `telescope=1` | median 2113 (2117 in timeline 2), 13 years in | 7/24 | 6 | past 8 |

Timeline 1's wave 1 was never won in either arm (0/24). The first wave-1 win came in timeline
2 for most seeds.

## Files

- `prog.py`: the read's summary (first falls, waves won, ships, strength, the Telescope's
  rebuild year by timeline from `project:deep_space_telescope` in a fall's `done`).
- `tuning.txt`, `fresh.txt`: its output for the reads above. The JSON lines are kept at
  `out/keep/325_telescope_alert/`.
