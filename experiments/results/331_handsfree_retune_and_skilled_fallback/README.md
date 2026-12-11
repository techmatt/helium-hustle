# 331: the hands-free set retuned; the wave scale sized against the strongest player

Revision 126. The prompt (Matt, Dec 11): 330's `swarm_scale` 2.2 left the hands-free set far
behind skilled (9 of 24 first falls against 20); try skilled's Industry fallback, retune the
set, keep skilled's median first fall about timeline 5. Amendment #11975, once the retuned
set read far ahead of skilled: the mothership should take carried progress even for the best
play, so size `swarm_scale` against the strongest player (the set): its median first fall
about timeline 4 and no career falling the mothership in timeline 2; skilled lands where
that puts it.

Scripts: 330's `falls.py` (first fall per career, paired differences with SE) and `fleets.py`
(the fleet as it met wave 1, each wave's ratio by timeline); here `bars_hf.py` (the battle
entries' bars and the first-fall counts on `handsfree` records, which print ships kept and
fleet cost since this item). Never counts as 9. Candidate sets: `farm/` (a to e, below).
The farmed records: `out/keep/331_farm/` (kept).

## What ships

| Thing | Main | 331 |
|---|---|---|
| The hands-free set (`configs/sim/handsfree/`) | 42 lines, no variables but `RANK` | 51 lines; `FUNNEL_DAY`, `CLIMBED`, `SPACE_TIMELINE`, `SPACE_RUN` |
| `waves.swarm_scale` | 2.2 | 3.0 |
| Iron Wall / Overwhelming Force / Lean Fleet | 94% kept / 2.35 / 265,000 | 92% / 2.35 / 320,000 |
| The mothership's bar (rulings) | skilled's median first fall about timeline 5 | the strongest player's about 4, none in timeline 2 |
| Skilled | | unchanged: four measuring knobs, all off (`fallback`, `pg_first`, `funnel_day`, `space_run`) |

## Why the set trailed: Earth Tech, not the fleet at wave 1

330 compared fleets at the arrival, where skilled and the set tie (44 ships, ~430 strength).
The difference was in `yards x`: skilled made ~82,000 Earth Tech a timeline (mostly science
bought with spare credits) and reached Industry's capstone, Total Mobilization (shipyard
output ×1.5), about the arrival, so its waves 2 and 3 met more ships; the set made ~30,000
with its funnel at 0 and stopped at Industry row 8 in every timeline. Research is wiped at
each retirement, and the set's `research cheapest` spent ~4,000 science a run on rows it
never uses.

## The set (tuning seeds 4907-4954, 48 careers x 8 timelines, scale 2.2)

| Set | Fell | Median | Mean | Paired (SE) |
|---|---|---|---|---|
| skilled, shipped (330's kept reads) | 41 | 5.0 | 5.17 | |
| main's set (330's fresh read, 24 careers) | 9 of 24 | 9 | 7.67 | |
| **c**: science to Earth from run day 800, the `CLIMBED` flag, blueprints by name | **48** | **2.0** | **2.33** | −2.85 (0.33) against skilled |
| c, Aerospace from run 7 of every timeline | 48 | 3.0 | 2.69 | +0.35 (0.10) against c |
| c, Proving Grounds in every run | 48 | 2.0 | 2.42 | +0.08 (0.09) |
| c, `FUNNEL_DAY` 600 / 1000 | 48 / 48 | 3.0 / 2.0 | 2.65 / 2.46 | +0.31 (0.11) / +0.12 (0.12) |
| d (c without its unused variables) | 48 | 2.0 | 2.31 | −0.02 (0.02) |
| d without Cutters / without the blueprint lines | 48 / 48 | 2.0 / 2.0 | 2.42 / 2.44 | +0.08 (0.12) / +0.10 (0.12) |

With the funnel the set makes 90,000-125,000 Earth Tech a timeline (5-7 Proving Grounds and
two Labs' science from day 800 of each run), Industry's capstone comes about 2160 (run 6-7)
and the fleet at wave 1 is 53 ships and 553 strength in timeline 2 (skilled 44 and 425).

- **`CLIMBED`** fixes a race the first funnel candidate (a) exposed: `research cheapest` in
  the economy tab took every 300 science before the earner's Geopolitical Intelligence (400)
  could gather, so in runs where the earner reached 3,000 credits late it sat in its climb all
  run (no rank, Alert stuck at 54%, 19,000 credits unspent). Main's set has the same race;
  its `run day > 250` gate on `research cheapest` usually lets the earner go first.
- **Blueprints by name:** the buildings start at day 0, not at the first `research cheapest`
  (with the flag, 3,000-5,000 more credits a run on the trial seed).
- Not kept: four Labs (the circuits starve the Domes; one seed), the Cutters' and blueprint
  lines dropped (inside one SE each, kept: 4 lines of 51).

## Skilled: the fallback and the set's early Earth Tech (scale 2.2)

| Knob | Seeds | Fell | Median | Mean | Paired against shipped (SE) |
|---|---|---|---|---|---|
| `fallback=1` (past the capstone, the table's next row: Aerospace) | 4907-4954 | 42/48 | 5.0 | 5.19 | +0.02 (0.34) |
| `funnel_day=800` | 4907-4930 | 20/24 | 4.0 | 4.96 | −0.12 (0.57) |
| Proving Grounds under a project aim (removed) | 4907-4930 | 20/24 | 5.0 | 5.71 | +0.62 (0.66) |
| that + `funnel_day=800` | 4907-4930 | 21/24 | 4.0 | 4.83 | −0.25 (0.70) |
| `pg_first=6` (alone, and with `funnel_day=800`) | 4907-4930 | 0/24 | 9 | 9.00 | +3.92 (0.43) |

None carries, so all are off and skilled plays as on main. The fallback has nothing to act
on: skilled reaches the capstone only about the arrival. The late funnel raises its Earth
Tech (82,000 to 95,000 a timeline) but costs credits (550,000 to 390,000). Proving Grounds
ahead of the Domes and the export line starve it (credits 140,000 a timeline). What the set
has and skilled lacks is 5-7 Proving Grounds from about day 600 of **every** run on a small
fixed economy (skilled buys 15 a timeline, under 2 a run, behind its bottleneck makers and
Domes); getting that into the generalist's build order without starving its growth is the
open lever.

## The scale (tuning seeds 4907-4954, the set, 48 careers x 8 timelines)

| Scale | Set | Fell | Median | Mean | Falls in timeline 2 |
|---|---|---|---|---|---|
| 2.2 | d | 48 | 2.0 | 2.31 | 34 |
| 2.6 | d | 48 | 3.0 | 3.44 | 9 |
| 2.8 | d | 38 | 4.0 | 5.04 | 5 |
| 2.9 | d | 38 | 5.0 | 5.75 | 1 |
| 3.0 | d | 25 | 7.5 | 6.92 | 0 |
| 2.9 | e, Aerospace from run 7 of timeline 3 on | 44 | 4.0 | 4.73 | 1 |
| 3.0 | e, run 7 | 42 | 5.0 | 5.52 | 0 |
| **3.0** | **e, run 6 (shipped)** | **47** | **4.0** | **4.44** | **0** |
| 3.0 | e, run 5 | 0 | 9 | 9.00 | 0 |

Set d cannot meet both halves of the bar at any scale: its fleet grows 13% from timeline 2 to
3 (553 to 626 strength, the Earth Tech record's Focus) and then not at all, so a scale that
stops every timeline-2 win (3.0) leaves ~15% of careers winning in each later timeline. Set
e makes later timelines stronger with what carries: from timeline 3 the capstone comes by
run 6, and Focus then turns to Aerospace with the Proving Grounds kept in every run
(strength 666 at timeline 3, 689 at 4). At 3.0 its best timeline-2 wave-3 ratio is 0.83.
The turn is a cliff: a run early and Industry never reaches its capstone.

**Skilled at 3.0** (same seeds): 0 of 48 in 8 timelines; it wins wave 1 (ratio 1.26-1.45)
and about half its wave 2s, and meets wave 3 at 0.32-0.44.

## The battle entries at 3.0

321's targets, read on the shipped set's careers (48, timelines 1-6): skilled wins no wave 3
at 3.0, so its careers cannot size them (330 and 327 read skilled).

| Entry | Target | Read | Bar |
|---|---|---|---|
| Iron Wall | p75 of the best share kept winning wave 2 | p75 0.919 (94%: 5 careers) | 92% (was 94%) |
| Overwhelming Force | ~p75-p80 of the best won ratio | p75 2.36, p80 2.37 (2.35: 15 careers) | 2.35, kept |
| Lean Fleet | near p15 of wave-3 winners' cheapest fleet | p15 321,800 of 43 winners, min 303,750 (265,000: none) | 320,000 (was 265,000) |

Lean Fleet's cost counts every ship that met wave 1, and a fleet that wins wave 3 at 3.0 is
about 650 strength or more, so no winner's fleet came under 300,000.

**328's program sets for these entries no longer earn them** (`configs/sim/achievements/`,
spent seeds 4907-4930, 24 careers x 8 timelines at 3.0): `iron_wall` earns Iron Wall in 1
career and Overwhelming Force in none (best won ratio p90 2.03), `lean_fleet` wins no wave
3. Both are built on 328's shipped set, without the funnel. The shipped set itself earns
them (the fresh read below); re-basing the two sets on it is not done here.

**The set's Aerospace turn, at scale 3.0** (`space_run=N`: Aerospace in place of Industry from run N
of timeline 3 on; seeds 4907-4930, timelines 3-6). Skilled as shipped falls the mothership in
0/48 there and reaches wave 3 in 19-31 of 48 careers a timeline:

| Knobs | Fell | Reached wave 3, of 24, timelines 3-6 | Earth Tech a timeline | Credits a timeline |
|---|---|---|---|---|
| `space_run=6` | 0/24 | 7, 8, 4, 9 | 75,000-82,000 | 540,000 |
| `space_run=6,funnel_day=800` | 0/24 | 8, 7, 7, 6 | 92,000-97,000 | 380,000-440,000 |
| `space_run=4,funnel_day=800` | 0/24 | 8, 6, 4, 8 | 90,000-95,000 | 400,000-470,000 |

Worse on each: skilled's Industry is short of its capstone when it turns, so the turn gives
up shipyard output for Aerospace rows it does not reach. Off. Side by side on the fresh
read at 3.0 (timelines 3-8, medians): skilled makes about 82,000 Earth Tech a timeline and
meets wave 1 with 43-45 ships at 445-475 strength; the set makes about 140,000 and meets it
with 48-56 ships at 680-710; the shipyard levers are close (2.11 against 2.17). The gap is
the Earth Tech made (the set's Proving Grounds in every run) and what the fleet is made of.

**The set against the scale, apart** (fresh seeds 4955-4978): the retuned set at scale 2.2
(an off-branch arm of this branch, `scale_arm.py 2.2`) falls the mothership in 24/24, median
2.0, mean 2.33, against main's set at 2.2 with 7/24, median 9. So the set alone is worth
about −5.5 timelines, and the scale 2.2 to 3.0 gives back about +2.75.

## Fresh read (seeds 4955-4978, 24 careers x 8 timelines; main at 186c50a759, the branch at 31d7bb5)

Paired on the same seeds; never = 9.

| Player | Main (2.2; its set) | 331 (3.0; the retuned set) | Paired (SE) |
|---|---|---|---|
| skilled | 16/24, median 6.0, mean 6.00 | 0/24, 9, 9.00 | +3.00 (0.51) |
| hands-free | 7/24, median 9, mean 7.83 | **21/24, 4.0, 5.08** | −2.75 (0.58) |
| medium | 13/24, median 8.0, mean 7.12 | 0/24, 9, 9.00 | +1.88 (0.46) |

**The bar holds on fresh seeds:** the set's median first fall is timeline 4.0 (first falls:
4 in timeline 3, 11 in 4, 1 in 5, 2 in 6, 2 in 7, 1 in 8, 3 never) and none falls the
mothership in timeline 2 (best timeline-2 wave-3 ratio 0.80; 21 careers reached wave 3
there). Its fleet as it met wave 1: 550 strength in timeline 2, 667 in 3, 679 in 4.

**Skilled and medium fall it in no career of 24** (as on the 48 tuning seeds): skilled meets
wave 3 at 0.32-0.49 (fleet 431-474 strength, flat across timelines), medium at 0.29-0.37.
Hands-free minus skilled is −3.92 (SE 0.41) timelines here, where main's was +1.83 (0.64).
Main's skilled read 16/24 and median 6.0 on these seeds, where 330's fresh read (4931-4954,
the same build) had 20/24 and 5.0: seed sets differ by about a timeline.

The battle entries on this read (24 careers, timelines 1-6): Iron Wall (92%) 8 careers,
Overwhelming Force (2.35) 5, Lean Fleet (320,000) 1 of 18 wave-3 winners (cheapest p15
339,150 here; 321,800 on the tuning seeds). Skilled and medium earn none of the three (best
share kept in a won wave 2: p90 0.79; best won ratio p90 1.70).

The commits after 31d7bb5 change comments, docs and an off-by-default knob only. Each row
against main changes the scale and (hands-free) the set at once; the tuning tables above
separate them.
