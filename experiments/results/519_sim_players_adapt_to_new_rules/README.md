# 519: the sim players adapt to 499-515's rules

Rules revision 218, unchanged here. How the players now play: [docs/generalist.md](../../../docs/generalist.md) and the
pages it links. The measure throughout: fleet strength held at the arrival, mean of timelines 2-4 a seed, paired
by seed, SE over seeds. **Tuning seeds are 6657-6680 (24 careers)**; the confirming read's are fresh.

- `q.py`: farms player arms at a commit. `cmp.py`: arms against a base, paired. `read.py`: a file as one line.
- `ships.py`: what the fleets are made of. `credits.py`: where the credits went. `ends.py`: how each timeline ends.
- `lanes.py`, `trace.py` (diagnosis): what a project's funding does day by day, and a `trace`'s stocks at intervals.

## The confirming read

48 fresh careers a side, seeds 7041-7088: main 2ee19a9c5f's players against 519's (commit 7bbc04e671), the same rules. SE in brackets.

| Player | Fleet before | Fleet now | Paired gain | Careers up | Credits a timeline | Launches a timeline | Run days | Timelines 2-4 won |
|---|---|---|---|---|---|---|---|---|
| skilled Nationalist | 713 | 1,272 | +559 (13) | 48 | 2,086k to 3,631k | 679 to 1,183 | 6,975 to 6,763 | all to all |
| skilled Humanist | 702 | 1,248 | +546 (10) | 48 | 2,353k to 4,527k | 818 to 1,568 | 5,732 to 5,865 | all to all |
| skilled Rationalist | 710 | 1,345 | +635 (9) | 48 | 2,369k to 4,559k | 823 to 1,496 | 5,758 to 5,692 | all to all |
| medium Nationalist | 334 | 834 | +500 (12) | 48 | 2,133k to 3,399k | 637 to 1,150 | 7,184 to 7,360 | 67% to all |
| medium Humanist | 298 | 664 | +366 (12) | 48 | 2,319k to 4,005k | 728 to 1,393 | 5,629 to 6,041 | 65% to all |
| medium Rationalist | 302 | 681 | +379 (10) | 48 | 2,317k to 4,232k | 727 to 1,375 | 5,626 to 5,708 | 65% to 96% |
| casual Nationalist | 249 | 298 | +48 (5) | 44 | 838k to 1,110k | 362 to 585 | 4,326 to 4,428 | 55% to 67% |

The tiers stay in order on the Nationalist: medium is 536 (11) over casual, skilled 438 over medium. The gains are the whole
set of changes together; what each did alone is in the tuning table below, on other seeds.

## What was wrong with the old players

- **They ran out of energy and did not know why.** The count of energy left out the launches, the programs' own lines
  and what ATLAS's Grid disruption takes. A pad whose launch energy isn't paid is shut: runs stood at 0 energy with five of
  seven pads full and shut for a thousand days, while makers of goods lying at their caps ate the energy.
- **They read the buildings' plain rows**, not what a copy makes under this run's research, talents and ranks (since 515 the ranks pay there).
- **The main program's pass takes about a month** (one Load fills one pad since 513), and each pad flew once in it.
- **Medium held over half its credits**: one ship class at its daily funding cap, and nothing else to pay for.

**The tiers' guard (seeds 6 and 9)** was the first of these. After Act 1's long run, medium and skilled (the same player
up to there) played a run of about 1,590 days at 0 energy: on seed 6, 6 launches, 6,314 credits, 16 buildings, 3 research items and no project
finished, where casual finished the Blueprint Archive. With the whole energy count that run earns 20,714 credits and finishes the
Archive and the Foundation Grant. Seed 9 shows the same run. Red on 0 of 16 seeds now.

## The tuning reads

Each arm against the build it was tried on; skilled Nationalist unless said.

| Change | Fleet (SE) | Kept |
|---|---|---|
| Buildings' real rates, energy counted whole | +224 (13); medium +83 (7), casual +26 (7) | yes, every tier |
| The best class's goods before the pads' loads (`lead`) | +104 (14) | yes, skilled |
| ... and nothing else until it is paid | +5 (16) over that | no |
| Buy Power as a daily source and makers worth what they save, together (`grid`, `save`) | +60 (15); medium +137 (20), casual −19 (8) | yes, skilled and medium |
| ... either alone | −24 (14), −17 (14) | |
| Loads and launches on the market tab, 1 / 2 / **3** / 4 processors (`quay`) | +17 (13) / +37 (15) / **+50 (10)** / +40 | yes, skilled; medium −51 (29) at 1 |
| Medium: a second class beside the first (`beside`) | +252 (10) | yes |
| Rank 3 / 5 for the Nationalist | −140 (12) / −165 (21) | no |
| Rank 2 / **3** / 5 for the Humanist | +10 (13) / **+73 (17)** / +33 (13); medium +88 (24), casual −25 (7) at 3 | yes, skilled and medium |
| Rank 2 / 3 / **5** / 7 for the Rationalist | −3 (12) / +32 (14) / **+118 (13)** / +95 (11); medium +107 (16), casual −26 (6) at 5 | yes, skilled and medium |
| ... the closest calls again on seeds 6681-6704, the final players | no grid −101 (20), medium −119 (27); medium without `save` −100 (30); `quay` 2 / 4 against 3 −9 (23) / +44 (23) | the grid and saving hold; 2, 3 and 4 tie, so 3 stays |
| ... the ranks again, same seeds | Humanist rank 3 over none +27 (19), 5 over 3 +11 (11); Rationalist 5 over none +121 (19), 7 over 5 −11 (17) | the Humanist's gain is smaller than the first read said, about +50 over both sets |
| Introspect on 50 / **80** / 90% of the steps (was 67) | −157 (16) / **+63 (17)** / +7 (19); Humanist +2 (15), Rationalist +6 (17), medium +38 (26), casual +3 (7) at 80 | yes |
| Industry-first Earth Tech dropped (the table's rows in order: Aerospace first) | +19, +20, +44 on the three axes; medium +15 (25), casual +27 (7) | yes: a rule and two knobs fewer |
| The minimum income shares of the rank-5 project and the ships dropped (504) | −22 (14) for the old player; −7 (25) after the first row; at the end Nationalist +8 (22), Humanist −8 (18), Rationalist +15 (20), medium +11 (30), casual −5 (7) | yes: level everywhere, so the rule and a knob went |
| A stock kept for the pads; more Loads of what the pads lack | −34 (11); +8 (17) | no |
| Projects that raise Earth's research before the ships | +9 (14) / +29 (14) / −11 (12) at three strengths | no |
| Fuel Cell pick in place of 20% less building energy | −415 (29) | no |
| Launch pay +20% in place of Heavy Lift | −3 (13) | no |
| Fringe ticked for its rows | −18 (12) | no |
| Fund on a quarter of the processors, not half (Rationalist) | −25 (12) | no |
| Talent orders: a full launch eases boredom, fourth / with goods next | −71 (13) / −145 (17) | no |
| ... bigger pads / titanium / Promote's talent early | −80 (16) / −86 (14) / −109 (12) | no |
| ... Cloud Compute's talent for the income one / Head start third / goods before credits | −28 (11) / −72 (18) / −90 (13) | no |
| Growth's window at 120 / 30 days, not 60 | −15 (21) / +8 (21) | no |
| The market tab still loads the other goods while one is kept off the pads (review) | +48 (18) | yes |
| Four more points of the review: a begun pad exempt from `lead`, bought power's seats before the market tab's, no shutdown with the store half full, a new run's purchases counted afresh | −1 (13), +3 (22), −11 (19), +3 (26) | no: level |
| Medium: three classes beside the first, not one | +50 (27) | no: Matt's ruling is a second project |

Proving Grounds priced as growth (up to 12 a run) lost about 200 on one seed and was not farmed.

## Hands-free sets

Every shipped set made 0 launches since 502 took out automatic research: an opening waits for the two Blueprints before it has
a lab, and nothing bought the 25 or so science they cost. Past that, a run's titanium store holds less than the next panel costs while the
Refinery eats the regolith the Depot is built of. The sets now buy that first science and build the Depot first
(`configs/sim/achievements/base.txt`, shared by the one-pad sets). All launch: timelines 1 and 2 of seed 1:

| Set | Launches | Set | Launches |
|---|---|---|---|
| the shipped set (seeds 1-6) | 147-287 a timeline | freight_line | 143 / 252 |
| arbitrageur | 27 / 185 | full_roster, iron_wall | 169 / 287 |
| big_earner | 118 / 170 | generous_neighbor | 70 / 128 |
| broad_front | 6 / 32 | helium_flood | 61 / 131 |
| endless_run | 86 / 151 | lean_fleet | 183 / 260 |
| fixed | 79 / 139 | quick_start | 13 / 109 |
| railgun | 39 / 70 | squeeze_play | 96 / 142 |
| twin_capstones | 18 / 70 | two_minds | 126 / 283 |

None was tuned again for its achievement. A higher ship reserve (`RICH` 4,000) read +18 (7) on seeds 1-6 and −4 (13) on 7-16: not kept.

## What it shows about the balance

Nothing here is broken: no run was found that can't go on. How sure, and whether weak play could explain it:

- **A Nationalist rank does not pay for its cost in fleet** (−140 at rank 3), where a Humanist's and a Rationalist's do. Fairly sure
  for this player; its Fund steps come out of launches, and a player who spends spare processors on Fund could do better.
- **Proving Grounds and Fuel Cells lose fleet whenever this player buys them.** Weak play could explain the Fuel Cells: they burn the
  propellant launches fly on, and it has no plan for making more.
- **Buy Power is worth using all run long** once open: about an eighth of what medium and skilled earn goes to it. Sure.
- **The Mass Driver opens in timeline 3** for 23 of 24 skilled careers and 7 build one. Not before, and never in timeline 2 for a Nationalist.
- **Skilled's fourth timeline is a third shorter** (25,063 days against 37,830: it has won twice), so its fleet there reads low (under
  medium's) for that reason alone.
