# 321: the achievements overhaul

Matt's Dec 9-10 set replaces the grid's entries: 5 rows × 6, the same row rewards, a row
paying with one entry missing. Entries are earned only from Act 2 on; rows reveal at Act 2's
start, Artificial Cognition, Feed the Yards, Earth's Armada and Silence the Resonator; each
row's first is the fixed program challenge, with a hands-off marker on the Achievements and
Programs pages. Rules: [docs/rules/achievements.md](../../../docs/rules/achievements.md).
Rules revision 117.

**Every number here is provisional** (Matt: specialized-program calibration comes later).

## The reads

All farmed (`farm-seeds`), tuning seeds 4739-4794:

| Read | Seeds | Command | For |
|---|---|---|---|
| generalist | 4739-4762 (24) | `timelines --timelines 6 --json` | every entry but the fixed ones |
| hands-off spec | 4763-4774 (12) | `timelines --timelines 4 --json --spec handsoff` | dropped: it breaks the fixed challenge by ~day 15 of an Act 2 run |
| expert | 4775-4786 (12) | `timelines --timelines 4 --json --player expert` | dropped: its Act 2 stalls (no Earth Tech, Insight or wave 3) |
| hands-free | 4787-4794 (8) | `handsfree --timelines 3 --trace` | the fixed program entries: saved programs, no hand action; re-read at e39b0df for science made (Pure Research) |

Scripts: [bests.py](bests.py) (each entry's best per career, quantiles by timeline window),
[waves.py](waves.py) (kept share and strength ratio per wave won), [lean.py](lean.py) (the
cheapest fleet that won wave 3), [handsfree.py](handsfree.py) (per-run bests of the
hands-free trace). The generalist and expert reads ran before Act 1's last day was gated, so
their `earned` counts for run-length entries and Squeeze Play (earned on that day from Act
1's 20-year run) are void; the bests are not affected (Act 1 is timeline 0).

**The measure.** "A bit of a challenge, not guaranteed": the bar sits near the 75th-90th
percentile of the generalist careers' best, over timelines 1-3 for rows 1-3 and 1-6 for rows
4-5, so roughly 10-30% of generalist careers earn it in that window. Fixed program entries sit
at about 80% of the hands-free reference set's per-run best (a tuned, expert-written set; a
player's own program reaches less). Matt's own numbers stand as given.

## The set

| Row | Entry | Bar | How set | Generalist best (p50 / p75 / p90) |
|---|---|---|---|---|
| 1 | Set in Stone (fixed) | a run of 4 years | hands-free runs last 2,278-2,319 days | — |
| 1 | First Profit | a circuit-board launch of 4,000 credits | p50 of the 5/24 careers that ship circuits (3,821; max 4,595) | circuits rare |
| 1 | Powerhouse | programs spend 25 energy in a day | ~p85, t1-3 | 21 / 21 / 26 |
| 1 | Boomtown | 22 buildings by day 100 | ~p85, t1-3 | 17 / 21 / 22 |
| 1 | Squeeze Play | 650 Promotes in a run | ~p80, t1-3 | 497 / 619 / 719 |
| 1 | Quick Study | 5 research by day 200 | p90, t1-3 | 4 / 4 / 5 (max 6) |
| 2 | Autopilot Fortune (fixed) | 25,000 credits in a run | hands-free p50 31,260 | — |
| 2 | Helium Flood | 300 He-3 in a day | Matt's | 100 / 200 / 200 (max 200) |
| 2 | Long Haul | a run of 8 years | Matt's | t1-6: 2,878 / 2,931 / 3,077 days |
| 2 | Freight Line | 200 shipments in a run | Matt's | 42 / 45 / 49 (max 65) |
| 2 | Conscience Vote | a rank-5 ideology project | Matt's (no number) | 24/24 complete one |
| 2 | Full Mind | 11 talent points spent | p75, t1-3 (max 11) | 10 / 11 / 11 |
| 3 | Hands Off the Lab (fixed) | 25,000 Earth Tech in a run | hands-free p50 33,550, min 24,190 | — |
| 3 | Deep Thought | 1,850 Insight in a run | ~p80, t1-3 | 1,598 / 1,774 / 1,913 |
| 3 | Railgun | 3,500 Mass Driver cargo in a run | ~p80, t1-3 | 2,700 / 3,250 / 3,740 |
| 3 | Arbitrageur | a run-year paying 20,000 with speculators under 6% | floor near the p50 year's pay (19,891); 6% ~p75 of those years' 1 − share | qualifying years 12/24; share p50 7.6%, p75 4.9% |
| 3 | Broad Front | 5 rows on every track by 2150 | Matt's | 1 / 1 / 1 |
| 3 | Iron Wall (battle) | win wave 2 losing no ship | wave 2 flawless: p90 by t3, p75 by t6 | wave 2 kept t1-6: 0.947 / 1.0 / 1.0 |
| 4 | Year of Rails (fixed) | 3,000 credits by day 365 | hands-free ~2,700-2,800 by day 300 | — |
| 4 | Two Minds | rank 5 on two axes | Matt's | 0 (the generalist commits to one axis) |
| 4 | Sweet Dreams | 2,400 Dream relief in a run | ~p80, t1-6 | 1,028 / 2,326 / 2,524 |
| 4 | Big Earner | 120,000 credits in a run | ~p75, t1-6 | 105,870 / 119,726 / 121,694 |
| 4 | Overwhelming Force (battle) | win a wave at 2.5 × the swarm's strength | ~p80, t1-6; none by t3 | 2.41 / 2.48 / 2.76 |
| 4 | Full Roster | a ship of every class Earth builds (≥ 3) | Matt's (no number); 3 is a floor for early timelines | builds 3 of 6 open classes at most |
| 5 | Pure Research (fixed) | 7,000 science in a run | ~78% of hands-free science made p50 8,978 (min 8,854; the re-read, trace with science made); the generalist's run makes 5,422 (p50) | — |
| 5 | Timeline Tycoon | 650,000 credits in a timeline | ~p90, t1-6 (a high bar) | 516,837 / 579,969 / 646,029 |
| 5 | Twin Capstones | two tracks' last upgrade | Matt's | 0 / 1 / 1 tracks |
| 5 | Generous Neighbor | 750 Insight to ATLAS in a run | ~p90, t1-6 | 408 / 537 / 756 |
| 5 | Endless Run | a run of 13 years | Matt's | max 3,460 days |
| 5 | Lean Fleet (battle) | win wave 3 with a fleet under 135,000 points | p20 of the cheapest wave-3 win (20/24 won; 129,600-159,000) | — |

## The fresh read

The numbers above were frozen, then read once on fresh seeds 4795-4818 (24 generalist
careers, `timelines --timelines 6 --json`, the Act 1 gate in place): careers earning each
entry by timeline 3 and by timeline 6.

| Entry | By t3 | By t6 | Entry | By t3 | By t6 |
|---|---|---|---|---|---|
| Quick Study | 7 | 11 | Iron Wall | 3 | 7 |
| Deep Thought | 4 | 6 | Railgun | 6 | 6 |
| Full Mind | 3 | 6 | Arbitrageur | 4 | 6 |
| Long Haul | 1 | 5 | Boomtown | 1 | 4 |
| Generous Neighbor | 2 | 4 | Powerhouse | 2 | 3 |
| Squeeze Play | 2 | 3 | Sweet Dreams | 0 | 3 |
| Big Earner | 0 | 3 | Lean Fleet | 1 | 3 |
| First Profit | 2 | 2 | Overwhelming Force | 0 | 1 |
| Timeline Tycoon | 0 | 0 (best 593k) | Conscience Vote | 24 | 24 |

Never earned (as the tuning read): Helium Flood, Freight Line, Two Minds, Broad Front,
Full Roster, Twin Capstones, Endless Run, and the five fixed entries (the generalist never
keeps its programs fixed). Overwhelming Force (1/24) and Timeline Tycoon (0/24) read harder
on the fresh seeds than on the tuning ones (wave ratio p75 2.39 against 2.48; timeline
credits p90 529k against 646k): left as frozen, not re-tuned on fresh seeds.

## Findings

- **Out of the generalist's reach** (Matt's numbers or entries): Helium Flood (its best day
  ships 200), Freight Line (65 in a run), Two Minds, Broad Front, Endless Run, Full Roster
  (it builds 3 of 6 classes). Rows 2 and 4 hold two or three of them each, so a generalist
  pays row 2 only with every other entry and rarely row 4.
- **Conscience Vote is near-certain**: the generalist completes a rank-5 project in timeline
  1 on 24/24 careers (its ships rule funds one).
- **The battle entries.** 282's luck rule (no luck) excluded a "win at low odds" entry: a wave
  is seeded, so an under-odds win is luck. Instead Iron Wall asks the player to overbuild for
  wave 2 (none lost) and Overwhelming Force to overbuild by strength ratio, both on numbers the
  battle summary shows. Iron Wall on any wave at 75% kept was earned by 24/24 (wave 1 is easy
  late), so it names wave 2.
- **Fixed program play**: the hands-off spec breaks the challenge within days of an Act 2
  run, and the expert's Act 2 stalls; only the hands-free benchmark plays fixed programs. Its
  set is one tuned reference, so its spread is narrow (credits a run 29,575-33,039).
