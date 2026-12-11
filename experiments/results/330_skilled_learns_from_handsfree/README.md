# 330: skilled learns from the hands-free set; the wave scale re-set

Revision 125 (with the parked P1/P2 rules). Matt (Dec 11): the hands-free set (328) first
fell the mothership at median timeline 3 against skilled's 5 (327's read): make skilled at
least as strong, then re-size `waves.swarm_scale` so skilled's median first fall is about
timeline 5 again.

Scripts: `falls.py` (first fall per career, paired differences with SE; reads `timelines`
and `handsfree` farm records alike), `fleets.py` (the fleet as it met wave 1 and each
wave's ratio by timeline), `battle_bars.py` (the battle entries against 321's targets).
Never counts as 9. The farmed records: `out/keep/330_farm/` (kept).

## What ships

| Param | Main | 330 |
|---|---|---|
| generalist `INDUSTRY_FROM` (new, strategy) | none | 2: from timeline 2 Earth Tech ticks Industry alone |
| `waves.swarm_scale` | 1.9 | 2.2 |
| Iron Wall / Overwhelming Force / Lean Fleet | 95% kept / 2.45 / 220,000 | 94% / 2.35 / 265,000 |

Measuring knobs left off: `idle_ships` (no Earth Tech send while a ship class is open),
`vigil` (the hands-free set's Vigilance talents early), `industry=N` (the focus's timeline).

## The premise, re-read on one seed set

327's skilled median 5 and 328's hands-free median 3 were two seed sets and two revisions.
On one set at main (spent 4907-4930, scale 1.9): skilled 21/24, median 3.0, mean 4.25;
hands-free 24/24, median 3.0, mean 3.33 (skilled +0.92, SE 0.59). Before its first fall,
skilled met wave 1 with 413 strength in 38 ships at timeline 2 against hands-free's 436 in
45, and its wave-3 ratio was 0.86 against 0.92: the gap is fleet, not Alert (both fill the
bar by about calendar day 10,000 of a timeline) and not credits (skilled earns ~2x).

## What of the hands-free set carries (tuning seeds 4907-4930, 24 careers x 8 timelines)

Paired against shipped skilled at the same scale:

| Arm (scale) | Fell | Median | Mean | vs shipped (SE) | Ships at wave 1, t2 |
|---|---|---|---|---|---|
| shipped (1.9) | 21 | 3.0 | 4.25 | | 38.3 |
| `ship_share=75` / `95` | 19 / 17 | 4.0 / 6.0 | 4.96 / 5.54 | +0.71 (0.69) / +1.29 (0.86) | 38.3 / 37.2 |
| `act2_rank=5` | 18 | 6.5 | 6.04 | +1.79 (0.64) | 35.7 |
| `vigil` (Vigilance talents early) | 19 | 5.0 | 5.12 | +0.88 (0.66) | 39.3 |
| `idle_ships` (Cutters from spare credits) | 21 | 3.5 | 3.88 | −0.38 (0.48) | 39.4 |
| `idle_ships` + `vigil` / + `ships=2` / + `telescope=0` | 22 / 14 / 22 | 3.0 / 6.0 / 4.0 | 4.00 / 5.83 / 4.00 | −0.25 / +1.58 / −0.25 | |
| shipped (2.0) | 19 | 4.0 | 5.00 | | 38.3 |
| **`industry=2`** (2.0) | **24** | **3.5** | **3.54** | **−1.46 (0.53)** | **43.0** |

Industry alone is the part that carries: the set's `focus industry`. Skilled spread what it
sent over the nearest rows of four tracks (Fringe, Industry, Society, Aerospace) and reached
Industry's rows later in each timeline; Industry alone raises shipyard output sooner, ~5
more Earth ships at the arrival (t3: 45.5 against 39.5). Its spare credits (~250,000 a
timeline of science bought for Earth Tech) were not the lever: `idle_ships` moved them to
ships for a gain inside one SE, and more ship share starved the economy. The player's ships are
capped at 30 credits a day a project and Earth's yards build ~92% of the fleet, so skilled's
own ships stay ~2 a timeline whatever it does with credits.

`idle_ships` shipped first (on 67ec73f); the diff review's version of it ("send past a
funded ship's cap") never held a credit (a funded ship sits at its cap whenever a look's
excess tops 30 a day) and the first fresh pass played as main to the byte. It went back to a
measuring knob once `industry=2` read three times its gain; the two were not read together.

## The scale (tuning seeds 4907-4930, skilled with the Industry focus)

| Scale | Fell | Median | Mean | vs 2.0 (SE) |
|---|---|---|---|---|
| 2.0 | 24 | 3.5 | 3.54 | |
| 2.1 | 23 | 4.0 | 4.46 | +0.92 (0.38) |
| **2.2** | **21** | **4.5** | **5.08** | **+1.54 (0.50)** |

2.2 is the nearest to "about timeline 5" (faster acceptable). The idle-credits arms before
(scale 2.0 and 2.1 with `idle_ships`: medians 5.0 and 7.0) were on a player that no longer
ships and are not this table's.

**The battle entries at 2.2** (`battle_bars.py`, t1-6, 321's targets as 327 applied them):
Iron Wall's wave-2 share kept p75 0.943, so 94% (95% would be ~p83); Overwhelming Force's
best won ratio p80 2.34, so 2.35 (2.45 was 1 career of 24); Lean Fleet's wave-3 winners'
cheapest fleet p15 264,250 (18 winners, min 228,950), so 265,000 (220,000 was none). Full
Roster (any 3 classes) is not wave-bound and stays.

## Fresh read (seeds 4931-4954, 24 careers x 8 timelines, revision 125 against main at ef820980ac)

Paired on the same seeds; never = 9. "Before" is this branch at 1.9 (96cc260, off-branch),
"after" the shipped 2.2 (4d8445f). Hands-free's Act 2 is the set's, so the player change
leaves it alone; its before equals main to the byte, as do skilled's and medium's on the
dropped `idle_ships` pass (P1/P2 move no career here).

| Player | Main (1.9) | Before (1.9) | vs main (SE) | After (2.2) | vs main (SE) |
|---|---|---|---|---|---|
| skilled | 19/24, median 4.0, mean 4.42 | **24/24, 3.0, 3.25** | −1.17 (0.58) | **20/24, 5.0, 5.25** | +0.83 (0.74) |
| hands-free | 24/24, 3.0, 3.25 | 24/24, 3.0, 3.25 | 0 | 9/24, 9, 7.67 | +4.42 (0.47) |
| medium | 21/24, 4.0, 4.67 | 24/24, 3.0, 3.38 | −1.29 (0.59) | 14/24, 7.0, 6.83 | +2.17 (0.52) |

**The bar holds:** before the re-scale skilled's median first fall (3.0) is no later than the
hands-free set's (3.0); paired, skilled − hands-free is 0.00 (SE 0.26). After it, skilled's
median is timeline 5.0 (20 of 24; no timeline-1 wave-1 win) and the battle entries are earned
by 6 (Iron Wall), 5 (Overwhelming Force) and 5 (Lean Fleet) careers of 24.

**Hands-free lands far behind skilled at 2.2**, not near it: 9 of 24 within 8 timelines,
skilled − hands-free −2.42 (SE 0.63). Its four programs are fixed, so the scale that puts
skilled back at about 5 takes the same ~1.4 timelines' worth of fleet from it that skilled's
Industry focus added to skilled; the set has no lever skilled lacks any more. Closing the gap
is a hands-free set retune at 2.2 (its next item), not a different scale: at 2.0 skilled's
tuning median was 3.5 ("2-3 too fast"). Medium (which inherits) is 2 timelines behind
skilled after, as it was 0.3 behind main's skilled at main.
