# 365: sim player pass

Dated write-up (2026-12-14, rules revision 136, unchanged: no rules, config or content number
moved). The one play change: the generalist buys a building that raises boredom's cap (the
Recreation Dome first, by price) once boredom is at `cap_at`% of the cap, 20 by default (was a
fixed half). Every tier takes it (casual, medium, skilled, strong are one player at other looks).

## Skilled against medium

The 340 framing ("16 vs 18 careers felled the mothership") no longer holds: at revision 136
no generalist tier fells it. Main b28ab1e8ad, tuning seeds 5471-5494, 8 timelines: skilled,
medium and strong each won 0 of 192 timelines; the hands-free set (`handsfree`, 12 of the
seeds) won a timeline in 6 of 12 careers. Every generalist timeline ends at wave 3 or earlier
(wave 3 lost about 115 times in 192, wave 2 about 45, wave 1 about 35).

**Why skilled does not beat medium.** They are the same player; medium only looks every 15
days. Skilled's extra looks buy buildings the moment they are affordable, so its credits reach
Earth Tech (+4.6k a timeline, SE 1.4k) and medium's reach its ships (+5.3k, SE 1.4k; own ships
1.12 against 1.04). The two cancel: fleet strength at wave 1 −3.9 (SE 2.6), waves won equal.
Neither is close to a win: skilled's best fleet in 192 timelines read 186; the hands-free set's
winning fleets read 215-235 (20+ ships, 3 of them its own Cutters, to skilled's ~13 and 1).

**What a fleet is made of.** ~85% of skilled's strength is Earth's yards (`units_yard`), and the
yards follow Aerospace rows (Hornet and later types, +2% a node): units_yard 46-52 at 4 rows,
123-139 at 7-8. The Industry-first tick is right: ticking Aerospace beside it (`ships=1`,
`ships=2`) cost Industry's capstone and 23 strength.

**Tuning arms** (skilled, seeds 5471-5494; full table [tuning_skilled.md](tuning_skilled.md),
medium's [tuning_medium.md](tuning_medium.md); `tab.py`). Paired strength against skilled:

| arm | strength (SE) | read |
|---|---|---|
| `ship_day=600` / `ship_day=1` | +3.8 (2.4) / −40.9 (2.0) | building stops sooner; at once starves launches |
| `fund_share=80`; a ship-only share 25 / 75 / 100 | −32 ; −0.3 / −18.9 / −45.7 | more to ships starves launches and Earth Tech, no more ships built |
| `pg_run=12` (or 16) | −9.3 (2.0) | |
| `funnel_day=300` | +1.0 (2.6) | Earth Tech +4.4k, ship credits −17k |
| `telescope=0` | −2.0 (2.4) | the rebuild is worth its 10k |
| Abstract Theorems as focus (2 or 4 tiers) | −2.1 (1.9) | run length +4 days (below) |
| one ship class only (no 4/5 band) | +0.4 (0.4) | |
| `idle_ships=0` | +3.2 (2.4) | |
| `ship_day=600,funnel_day=300` | +4.0 (2.3) | |
| **`cap_at=20`** | **+5.4 (2.6)** | runs +180 days, launches +11 |
| `cap_at=10` / `5` | +2.8 (1.6) / +3.2 (2.8) | runs longer still; `5` won one timeline |

The arms that needed code (a ship-only share, Abstract Theorems first, one ship class) were
read and removed. `cap_at=20` was picked: the only arm near 2 SE, and the newest systems' use
(below).

**Fresh read** (seeds 5495-5542, 48 careers × 8 timelines, timelines 2-8; main b28ab1e8ad
against the branch 90e0cbe1):

| read | timelines won | waves won | strength | paired vs main skilled | launches | Earth Tech | run years |
|---|---|---|---|---|---|---|---|
| main skilled | 1 | 533 | 149.6 | - | 79 | 113k | 6.25 |
| main medium | 0 | 536 | 148.9 | −0.7 (1.9) | 82 | 109k | 6.30 |
| branch skilled | **0** | 530 | 150.0 | +0.4 (1.4) | 87 | 114k | 6.74 |
| branch medium | **0** | 530 | 150.9 | +1.3 (2.1) | 89 | 108k | 6.76 |
| branch strong | 0 | 523 | 151.0 | +1.4 (1.6) | 97 | 114k | 7.13 |

Paired branch skilled against branch medium: strength −0.9, waves won equal (all rows:
[fresh.md](fresh.md)).

`cap_at=20`'s strength gain did not replicate (+0.4, SE 1.4); its longer runs (+0.5 years)
and launches (+8 a timeline) did. **The bar (skilled wins more timelines than medium) is not
met: 0 against 0.** The driver is the gap to a winning fleet (~150 against ~215+), not a skilled
handicap.

## Earth Tech branches in live autoplay

255 found no sim player picking branches; the generalist has picked every waiting "Pick one"
at its next look since 272 (the table's part, else the first), and no code moved here. 365 adds a read,
`live::a_live_career_passes_every_tracks_first_branch` (`HH_LIVE_CAREER=1`, release, 1-2 min):
the strong player from a new game on seed 5, played the page's way (fingerprints checked each
look), through 3 Act 2 timelines with each Ideology choice. No branch waits past a look on any;
with no ideology every track's first branch is picked: Industry's (Electrochemistry, row 1; its
second, row 7, too), Aerospace's (row 5), Society's (the Meditation Garden, row 2) and Fringe's
(First Results, row 1). A committed
Humanist never reached Aerospace's row 5 in 3 timelines (points, not a stall).

## The boredom tools and run length (strong, Nationalist)

From a trace of seed 5471's timeline 2 (8 runs; `trace --economy` now names research) and the
farms' per-run spending:

- **Domes** are its tool: ~3.5 a run before, ~4.4 after, from about day 830 (was ~1,100).
- **Dream:** Dream Protocols researched in 4-6 runs of 8, but no Meditation Garden bought in any
  timeline of any read (gardens are bought only while it dreams), and Efficient Dreaming never.
- **Theorize:** Thought Experiments bought in 4-6 runs of 8 (cheap research); Theorize is the
  Rationalist's tool only, so the Nationalist never runs it.
- **Abstract Theorems:** Class D in 3 runs of 8, never C or later. Making them focus research
  moved runs by 4 days: runs end in the first year of the last boredom phase (from day 2,000,
  rate 3 × m), before any escalation year counts, so the escalation tiers buy nothing yet.
- **Run length** (fresh read, timelines 2-8, each timeline's last run left out): strong's Act 2
  runs average 7.1 years on the branch (skilled 6.7; 6.3 on main), the longest about 9;
  361's calculated best is ~32 years. Each run is followed by the 8-year gap, so about 55% of a
  timeline's calendar is gap: runs end at the cap, not by the stale rule.

## Imbalances seen (for tuning, not changed)

- No generalist tier wins a timeline at revision 136 (340 read 16-18 of 48 careers at 128);
  the hands-free set does (6 of 12). Rulings 331/273 size the first fall about timeline 4 for the
  strongest player: the generalist tiers are now far off it.
- The last boredom phase (rate ×3 from day 2,000) ends every run within about a year, so the
  Abstract Theorems (escalation) do nothing for a player at the generalist's relief.
- The Nationalist never dreams; gardens and Efficient Dreaming go unbought.
- Raising ship funding lowers the fleet: the economy and Earth Tech it starves are worth more.
- Casual (seeds 5471-5494, 4 timelines, branch): no Earth Tech, no launch, no rank; about one
  building a 110-day look in 3.5-year runs (25k credits a timeline). An automation finding.

Kept reads: `out/keep/365_sim_player_pass/` (the fresh read's five files, the base reads).
