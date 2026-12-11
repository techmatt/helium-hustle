# 326: the Telescope's rate and a pass over every sim player

Revision 121. Part 1 raised `scouts.telescope_concern_per_day` 0.1522 → 0.274: a Telescope
standing from a timeline's day 0 fills 60% of the alert bar by the first scout year (2160),
timeline 1's (built at the reveal, 2120) 40%. The cost is unchanged.

## Skilled's passes (spent seeds 4819-4842, 24 careers × 8 timelines)

`mean` is the first mothership fall's timeline with never counted as 9; `vs` is the paired
difference against the shipped generalist on revision 121 (`b_t0`, which never rebuilds the
Telescope), with its SE. Achievements count careers.

| Arm | Fell | Mean | vs shipped | Deep Thought | Full Mind | Iron Wall | Overwhelming Force | Full Roster |
|---|---|---|---|---|---|---|---|---|
| main (rev 120) | 16 | 5.96 | +0.21 (0.43) | 8 | 21 | 5 | 2 | 0 |
| shipped, rev 121 | 17 | 5.75 | 0 | 9 | 22 | 8 | 4 | 0 |
| telescope=1 (325: first all run) | 11 | 7.50 | +1.75 (0.57) | 24 | 24 | 6 | 2 | 0 |
| telescope=3 (325: a run's last days) | 9 | 7.54 | +1.79 (0.56) | 5 | 17 | 1 | 1 | 0 |
| **telescope=6** (the worth rule) | 22 | 4.79 | −0.96 (0.59) | 1 | 7 | 8 | 9 | 0 |
| t6, fleet=1 (made costs at a quarter) | 2 | 8.67 | +2.92 (0.64) | 2 | 1 | 2 | 0 | 21 |
| t6, fleet=2 (each class once first) | 21 | 5.88 | +0.12 (0.52) | 4 | 6 | 5 | 5 | 24 |
| t6, fleet=3 | 4 | 8.25 | +2.50 (0.71) | 5 | 4 | 1 | 0 | 24 |
| t6, ships=3 (ship-focus tracks) | 21 | 5.33 | −0.42 (0.73) | 2 | 6 | 10 | 9 | 0 |
| t6, fleet=4 (once first until Full Roster) | 23 | 5.17 | −0.58 (0.53) | 3 | 8 | 7 | 7 | 24 |
| t6, fleet=4, Introspect 33% | 24 | 4.83 | −0.92 (0.57) | 21 | 24 | 14 | 15 | 24 |
| t6, fleet=12 (4, after the first fall) | 22 | 4.79 | −0.96 (0.59) | 1 | 7 | 8 | 9 | 18 |
| t6, fleet=12, ship_share 35 | 20 | 4.71 | −1.04 (0.72) | 2 | 1 | 7 | 4 | 17 |
| t6, fleet=12, ship_share 65 | 18 | 5.75 | 0.00 (0.71) | 11 | 24 | 7 | 7 | 12 |
| **t6, fleet=12, Introspect 33%** (the new default) | **24** | **3.79** | **−1.96 (0.53)** | 21 | 24 | 14 | 8 | 21 |
| t6, fleet=4, Introspect 40% | 24 | 4.12 | −1.62 (0.58) | 24 | 24 | 16 | 13 | 24 |
| t6, fleet=4, Introspect 50% | 24 | 4.17 | −1.58 (0.53) | 24 | 24 | 10 | 10 | 24 |
| defaults, Introspect 40% | 22 | 4.08 | −1.67 (0.64) | 24 | 24 | 6 | 11 | 21 |

Each pass cost about 4 minutes of farm time an arm (12 shards on the laptop's browser, 12
native): Telescope timing 5 arms, fleet 6, the wave dial 2, Introspect 6.

- **The Telescope** (`telescope=6`, now the default): rebuilt when its worth a credit of what
  it still needs is at least the best ship class's strength a credit. The worth is the Earth
  warships its Alert adds by the arrival (the alert level year by year with and without it,
  read off the rules) plus the extra science its ×1.1 gives to the arrival, priced as a made
  resource. At 326's rate it pays in every timeline: rebuilt in 168 of 168 timelines 2-8,
  standing by about 2131 in timeline 2 and 2104-2118 later. 325's fixed timings (1-5) all
  lost to never rebuilding; the worth rule weighs it against ships instead of putting it first.
- **Waves against metrics** (`ship_share`): giving ships a set share of the day's credits
  apart from Fund's read no better at 35 or 65 (fewer careers fell), and the ship-focus
  Earth Tech tracks (`ships=3`) no better than the metrics tracks: the generalist keeps its
  metrics run, with ships funded beside it at `fund_share`.
- **Diverse fleets** (`fleet=12`, the default): each class within a third of the best value
  built once a timeline first, only once the career has felled the mothership and until it
  holds Full Roster. Building the roster before the first fall (`fleet=2`, `4`) cost the fall
  about half a timeline; after it, Full Roster came in 21 careers of 24 at no cost.
- **Achievements**: Introspect at a third of the earning steps (was a quarter) brought Deep
  Thought (9 → 21 careers) and the first fall a timeline sooner. Still never reached:
  Helium Flood, Freight Line, Conscience Vote, Broad Front, Two Minds, Twin Capstones, Endless
  Run, and the fixed-program rows. Each asks for play against the generalist's plan (a second
  ideology axis, all three rank-5 projects, a whole run of shipping records, a 13-year run).

The diff review's fixes to the worth (live scouts counted once, Earth's open classes, today's
science multiplier) came after these passes. Re-read on the fixed math (`p10`, the shipped
code): 24 of 24 fall, mean 3.67, −0.12 (SE 0.17) against the same defaults before the fix,
−2.08 (SE 0.53) against the shipped rev-121 generalist; Full Roster 23. Introspect 40% on it:
23 fall, mean 3.88.

**Spare time: the Act 2 rank target** (`act2_rank`, a measuring knob; skilled plays a free
Act 2 run for Nationalist rank 5, 272), against the shipped defaults (`p10`, mean 3.67):

| Target | Fell | Mean | vs rank 5 | Full Mind | Overwhelming Force | Iron Wall |
|---|---|---|---|---|---|---|
| 0 (never) | 24 | 2.12 | −1.54 (0.25) | 0 | 24 | 21 |
| 3 | 24 | 3.50 | −0.17 (0.30) | 24 | 13 | 11 |
| **5 (shipped)** | 24 | 3.67 | 0 | 24 | 9 | 13 |
| 7 | 2 | 8.92 | +5.25 (0.26) | 24 | 0 | 1 |
| 10, 15 | 1 | 8.75 | +5.08 (0.32) | 23 | 0 | 1 |

Fund's credits buy fewer warships through the Alert its Nationalist ranks add than the same
credits buy as ships: at revision 121 a skilled player gains most by not playing for rank in
Act 2 at all. That runs against the brief's "room under the bar keeps Nationalist investment
worthwhile" and would put the first fall near timeline 2, so rank 5 stays shipped (Matt's
call, asked as a design question) and the finding goes to a rules item (alert per rank, or
Fund's price).

## Other players (spent seeds 4819-4830, 12 careers × 8 timelines)

- **Casual** (110-day looks): 0 of 12 fall; about 35k credits a timeline (skilled ~400k).
  Each look buys one step of a chain (the research, then the materials' buy lines, then the
  building), so a run builds about 3 buildings in ~1,270 days. Three gap-aware fixes (no
  science line, the table's project leaving the target's credits, no one-processor Fund line)
  changed nothing or stalled research; none ships.
- **Medium** (15-day looks): 8 of 12 fall, median timeline 5.5 among those that do.
- **Expert**: 0 of 12 fall; its Act 2 runs reuse the author's Act 1 plan (best run ~8.5k
  credits). Funding ships and spending Cortex in its Act 2 hand (`arc.rs`) built 2 Cutters in
  all and still none fell; it was reverted (it also moved the autopilot's boosted career
  into a win on seed 2). Matt (#11467): keep its own Act 2 and record the gap; no hand-over
  to the generalist.
- **Hands-off**: it never opened `if` from a new game (Conditional Logic has been a project
  since 288 and the author funds only its goal's), so the expert at medium's looks rewrote
  its programs within ~15 days. It now funds Conditional Logic and loads its loadout at the
  next run's day 0: a fixed-program run lasts ~1,290 days (was 15). Still no ships: the
  loadout has no ship line.
- **Hands-free**: `farm/tel` adds `fund deep_space_telescope all` after timeline 1's
  Artificial Cognition line; `farm/teltender` also funds the Tender. On 4819-4830 tel fell 10
  (mean 5.83) against shipped 8 (6.25), −0.42 (SE 0.96), but on 4831-4842 9 against 9, +1.50
  (SE 0.97): over 24 seeds +0.54, so the shipped set stays. teltender fell none (Tenders
  took the credits the fleet needed).

## Fresh read (seeds 4843-4866, 24 careers × 8 timelines)

This branch (revision 121, the players above) against main (c7317fa0ed, revision 120).
`fell` counts careers whose mothership falls within 8 timelines; `mean` counts never as 9;
`vs main` and the gaps are paired, with SE. `main's gap` is each player's gap to main's own
skilled. Timeline 2's credits earned give the economy where nothing falls. Hands-free plays
its shipped set on both sides (the rate alone differs). Script: `fresh_table.py`.

| Player | Branch: fell | median (fallers) | mean | Main: fell | median | mean | vs main | gap to skilled | main's gap | t2 credits (branch / main) |
|---|---|---|---|---|---|---|---|---|---|---|
| skilled | 23/24 | 4 | 4.42 | 16/24 | 4 | 6.21 | −1.79 (0.53) | 0 | 0 | 370k / 307k |
| medium | 19/24 | 5 | 5.67 | 6/24 | 4 | 7.75 | −2.08 (0.74) | +1.25 (0.64) | +1.54 (0.66) | 363k / 322k |
| casual | 0/24 | - | 9.00 | 0/24 | - | 9.00 | 0 | +4.58 (0.36) | +2.79 (0.52) | 35k / 35k |
| expert | 0/24 | - | 9.00 | 0/24 | - | 9.00 | 0 | +4.58 (0.36) | +2.79 (0.52) | 191k / 191k |
| hands-off | 0/24 | - | 9.00 | 0/24 | - | 9.00 | 0 | +4.58 (0.36) | +2.79 (0.52) | 149k / 142k |
| hands-free | 17/24 | 5 | 6.04 | 18/24 | 4 | 5.67 | +0.38 (0.69) | +1.62 (0.60) | −0.54 (0.85) | - |

- **Skilled** rebuilds the Telescope in every timeline from 2 (168 of 168): median year 2129
  in timeline 2, 2114 in 3, 2104-2106 from 4 (it is open from a timeline's day 0, and the
  worth rule funds it at once). Main's never does.
- **Skilled's fleet** (player-built, all timelines): Cutter 353, Picket 298, Carrier 98,
  Tender 18; main's: Cutter 380, Picket 292, Carrier 119, no Tender. Full Roster in 18
  careers (main 0).
- **Matt's goal** (the first fall in timelines 3-6): skilled's median is timeline 4 (of 24
  careers, in 3-6: 20, timeline 2: 1, 7-8: 2, never: 1). Stronger play made it earlier than
  main's mean (6.21, a third of careers never); waves are unchanged, as the prompt asks.
- **Late timelines**: skilled's mean fleet strength falls from ~257 (timeline 4) to ~125
  (8), below main's from timeline 6 (143 against 171 in 7). Not weaker play: after a career's
  first win its timelines end about 2167, not 2200, and field smaller fleets, and this
  branch's careers win sooner. Like for like, it is stronger (timeline 6: 142 against 101
  after a win, 264 against 234 before any).
- **Hands-off**: its longest fixed-program run (median over careers) went from 15 days on
  main to 1,310; Run 2's fixed-program record from 85 to 14,916.
- The gaps closed: medium's by 0.3 timeline; the rest moved with skilled (casual, expert and
  hands-off never fall on either side; hands-free's set is unchanged and skilled moved ahead).
