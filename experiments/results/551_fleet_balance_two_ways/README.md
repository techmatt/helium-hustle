# 551: about 25 ships, two ways to win

Revision 242. The goal (Matt, Dec 28): the Resonator first falls about timeline 2 with optimal play, 4 for an average player, 8
for a casual one; about 20 Earth ships and 5 of the player's at that win; winnable by helping Earth build or by
one's own ships. The rulings: [rulings/battle.md](../../../docs/rulings/battle.md),
[rulings/shipyards.md](../../../docs/rulings/shipyards.md).

**Shipped:** `projects.ship_price_mult` 3.7 → 3.4 (a light 137,700 credits); the Orbital Drydock 25,000 credits, 1,300 titanium and
2,000 propellant (was 50,000, 2,750, 4,000), ×1.3 a copy (was ×1.25); `waves.swarm_scale` 7 → 7.5, `strength_scale` refit. The
launch rate stays at 8 full launches for +1%.

`hh-sim timelines --ideology nationalist --json --stop-won`, every career from a new game; tables by [read.py](read.py), scale
arms by [arms.py](arms.py), the commands read by [styles.py](styles.py). Strength is as shown, wave 1 reading 100. Paired
differences carry their standard error in brackets. Earth's ships include the bonus ship of A Ship of Your Own.

## The first win

Fresh seeds 7339-7386, 48 careers a player at the shipped numbers. The last column adds the tuning seeds 6657-6704.

| Player | Aim | Median | 10th to 90th | By timeline | Earth's ships | Own | Drydocks | With the tuning seeds |
|---|---|---|---|---|---|---|---|---|
| Optimal: skilled | 2 | **2** | 2 to 3 | 2: 36, 3: 11, 4: 1 | 19.5 | 4.0 | 3.3 | 2 (70 of 96 in timeline 2) |
| Average: medium | 4 | **4** | 3 to never in 8 | 2: 2, 3: 16, 4: 15, 5: 4, 6: 1, 7: 1, 8: 3, never: 6 | 19.3 | 3.6 | 4.2 | 4 (47 of 96 by timeline 3, 74 by 4) |
| Casual | 8 | **never in 12** | | never: 48 | 15.3 | 1.6 | 3.6 | |
| Earth first | within 1 of skilled | **2** | 2 to 3 | 2: 36, 3: 11, 4: 1 | 21.3 | 3.0 | 5.4 | |
| Own ships first | within 1 of skilled | **3** | 2 to 5 | 2: 18, 3: 17, 4: 8, 5: 3, 6: 1, never: 1 | 17.5 | 4.8 | 0 | |

Casual's fleet is timeline 8's. The tuning seeds alone put medium at 3 (29 of 48 by timeline 3).

**Timeline 1**, the same careers: it falls in every one, and none wins a wave.

| Player | Credits | Launches | Earth's ships | Own | Drydocks | Strength |
|---|---|---|---|---|---|---|
| Skilled | 647,000 | 701 | 10.0 | 0 | 1.0 | 84 |
| Medium | 615,000 | 638 | 10.3 | 0.3 | 1.0 | 88 |
| Casual | 379,000 | 348 | 8.1 | 0 | 0.8 | 65 |
| Earth first | 615,000 | 650 | 10.6 | 0 | 3.3 | 90 |
| Own ships first | 640,000 | 691 | 10.0 | 0.1 | 0 | 85 |

**Which scale.** 7.7 was read first: 24 careers each of 7.4, 7.6, 7.7 and 7.8, then 7.7 on 48 fresh seeds (7291-7338) and all 48
tuning seeds. Over those 96, medium's and skilled's medians both sat on the line (4.5 and 2.5, 48 of 96 each), so
the scale went one step down for both, once, and the new fresh seeds above are the read of it. On 24 careers neither median moved from
7.4 to 7.6, and both moved a timeline from 7.6 to 7.8.

## The rules' own before and after

The new players on 550's numbers against the shipped ones, seeds 6657-6680, 24 paired careers (medium's timeline 3: 18, those not yet won on
either side), means at the first arrival.

| Player | Timeline | Strength | Earth's ships | Own | Credits, thousands |
|---|---|---|---|---|---|
| Skilled | 1 | 90 −7.1 (0.6) | 10.0 +0.0 | 0 +0.0 | 650 −14 (7) |
| | 2 | 220 −7.7 (2.2) | 18.2 +1.2 (0.2) | 3.8 +0.1 | 1,275 −24 (14) |
| Medium | 2 | 192 −4.5 (1.9) | 17.5 +0.6 (0.1) | 3.0 +0.4 (0.1) | 1,148 +15 (14) |
| | 3 | 204 −0.2 (2.5) | 17.3 +1.6 (0.2) | 3.3 +0.2 (0.2) | 1,279 −31 (15) |
| Casual | 2 | 136 +1.0 (2.3) | 14.0 +1.1 (0.2) | 1.3 +0.0 | 798 −24 (22) |
| | 4 | 152 −3.2 (3.8) | 14.0 +0.9 (0.2) | 1.8 −0.1 | 959 +3 (21) |

Shown strength is a share of wave 1's, so the stronger swarm alone takes 7% off it. On 550's numbers these players
first win at 2 (skilled, 23 of 24 in timeline 2) and 3 (medium).

## The players

**Unpaid goods** (`owed`), its own before and after at the shipped prices (swarm 7.7), seeds 6657-6680, 24 paired careers (medium's timelines 3 and 4:
22 and 14):

| Player | Timeline | Strength | Own ships | Credits in unfinished ships, thousands | Credits, thousands |
|---|---|---|---|---|---|
| Skilled | 2 | 206 −0.7 (1.7) | 4.0 −0.0 (0.1) | 37 −25 (12) | 1,278 −30 (10) |
| Medium | 2 | 172 +12.8 (2.1) | 2.1 +1.5 (0.1) | 181 −152 (17) | 1,253 −81 (17) |
| | 3 | 188 +9.8 (2.5) | 2.4 +1.0 (0.1) | 175 −117 (23) | 1,337 −78 (10) |
| | 4 | 187 +11.3 (2.6) | 2.2 +1.1 (0.3) | 152 −117 (28) | 1,318 −73 (11) |
| Casual | 2 | 128 +6.2 (2.4) | 0.3 +0.8 (0.2) | 213 −131 (19) | 846 −70 (23) |
| | 3 | 135 +4.1 (2.8) | 0.4 +0.9 (0.2) | 213 −119 (24) | 990 −68 (21) |
| | 4 | 145 −2.6 (2.7) | 0.6 +0.9 (0.2) | 230 −159 (20) | 1,081 −137 (24) |

It costs launch income (goods go into ships rather than onto pads) and is worth it to medium, about even for casual and level for
skilled.

**How far the specialists lean.** Earth first ticks Industry alone and buys Drydocks down to three quarters of their price's return;
own ships first buys none. Both still launch and raise the alert level as skilled does. All-or-nothing was read too (seeds 6657-6680,
24 careers, 6 timelines, swarm 7.7):

| Arm | First win | Earth's / own at timeline 3 | Strength at timeline 3 |
|---|---|---|---|
| Earth first, finishing no ship of its own (one in one career) | 8 of 24 in 6 | 21.9 / 0 | 186 |
| Own ships first, never paying to raise the alert level | 3 of 24 in 6 | 13.3 / 5.1 | 183 |

Industry and more Drydocks add about 2 Earth ships to skilled's fleet and 3.5 to own ships first's. The first arm still put about 225,000
credits into ships it never finished: past the Drydocks, credits have no other way into Earth's yards. Raising the alert level costs about
2,000 credits a timeline in Fund and was worth 4 Earth ships, so own ships first pays for it too.

**What limits the spread between casual's Earth and skilled's** (15 against 19.5, aim 10 against 20). Earth's own growth is the same
for everyone and the alert level nearly so (93% of full against 94%), so only launches differ: about 630 a timeline
against 1,110, ×1.8 output against ×2.4. At 6 launches for +1%, casual gained nearly what skilled did. Launches
differ by ×1.76, so no launch rate alone reaches 10 against 20: at 2 launches for +1% with Earth's own output cut to about a third,
casual would get about 13 against 20 (worked out, not played).

## Drydocks bought within a timeline

| Player | T1 | T2 | T3 | T4 | T5 | T6 | T8 | T12 |
|---|---|---|---|---|---|---|---|---|
| Skilled | 1.0 | 2.9 | 4.2 | | | | | |
| Medium | 1.0 | 2.0 | 4.0 | 4.5 | 4.7 | 4.7 | 4.6 | |
| Casual | 0.8 | 2.0 | 3.0 | 3.3 | 3.4 | 3.5 | 3.6 | 3.8 |
| Earth first | 3.3 | 5.0 | 6.6 | | | | | |

Careers that have won leave the table, so a late row is the slower careers.

**The long read:** 24 timelines, seeds 6657-6662. Skilled against a swarm it can't beat (scale 30, so nothing but repeating the timeline
is read) and casual at 7.7.

| Player | T2 | T3 | T4 | T5 | T8 | T12 | T16 | T20 | T24 |
|---|---|---|---|---|---|---|---|---|---|
| Skilled, credits, thousands | 1,206 | 1,305 | 1,312 | 1,321 | 1,314 | 1,283 | 1,300 | 1,299 | 1,294 |
| Skilled, Drydocks | 2.8 | 4.0 | 4.8 | 5.0 | 5.0 | 5.0 | 5.0 | 4.8 | 5.0 |
| Skilled, ships, Earth's + own | 23.2 | 23.8 | 23.7 | 23.5 | 23.7 | 23.5 | 23.3 | 23.7 | 24.0 |
| Casual, credits, thousands | 813 | 921 | 966 | 1,049 | 952 | 1,004 | 1,025 | 983 | 1,073 |
| Casual, strength | 140 | 140 | 150 | 155 | 144 | 153 | 153 | 146 | 154 |

Both level off by themselves: skilled at timeline 3 or 4, casual at 5.

## Casual

Fresh seeds 7339-7386, 48 careers:

| Timeline | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 |
|---|---|---|---|---|---|---|---|---|---|
| Credits, thousands | 379 | 770 | 935 | 978 | 988 | 993 | 1,017 | 1,030 | 1,009 |
| Earth's ships | 8.1 | 15.0 | 14.8 | 15.2 | 15.1 | 15.2 | 15.3 | 15.5 | 15.4 |
| Own | 0 | 1.1 | 1.7 | 1.4 | 1.6 | 1.4 | 1.6 | 1.6 | 1.4 |
| Strength | 65 | 135 | 146 | 149 | 151 | 150 | 154 | 155 | 153 |
| Waves won | 0 | 1.4 | 1.6 | 1.8 | 1.8 | 1.8 | 1.9 | 1.9 | 1.8 |

At 8 it has all but stopped growing (+3 strength from 5 to 8). It usually beats two waves; the third takes about 205.

**What it lacks is attention.** Casual looking every 15 days instead of 45, and nothing else changed (seeds 6657-6680, 24 careers, 8
timelines, swarm 7.7): strength 190 at timeline 4 against 142, and 8 of 24 win by timeline 8 against none. Its base stands idle between
looks. What Promote alone would give it wasn't read: the arm never bought Trade Promotion.

## The players no longer Promote

Skilled ran about 5,000 Promotes a timeline in 545; now it is 8, and medium's 76. They judge Trade Promotion (1,500 science) not worth
its price each run; the count fell at 548 (3,763 → 598) and again at 550 (2,160 → 0). With it at 100 science (a read, not a proposal; the same 24 careers):

| Player | Promotes a timeline, timeline 2 | Credits, timeline 2 | Strength |
|---|---|---|---|
| Skilled | 92 → 15,560 | 1,251,000 +106,000 (11,000) | −1.4 (1.6) |
| Medium | 622 → 8,681 | 1,162,000 +66,000 (13,000) | −1.0 (2.6) |

So promoting pays 6-8% more credits, the fleets don't move, and the scale above stands. It leaves the tiers differing by less than their
descriptions say. The market tab also works skilled's pads (`quay`) only while something is promoted, so that seat is
idle too.

## Command credits against launches (Amendment #20203)

Skilled, seeds 6657-6668, 12 paired careers, one run at a time played another way: **commands**, two thirds of the
processors on the best of Run Simulations and Sell Cloud Compute; **Loads**, half of them on Loads and launches beside the main
program's own; neither Introspects. The rest play skilled's own programs, which are led by launches. Laser Uplink's ×2 is on both commands from the
start in every arm, as a first run can't have built it. (Commands and the own mix at swarm 7.7, Loads at 7.5, which moves no credits.)

| Run | Commands: credits, days, a day | Loads | Skilled's own mix | Commands less Loads | Commands less own mix |
|---|---|---|---|---|---|
| Timeline 1, run 2 (early) | 24,000 in 1,536 days, 15.5 | 25,000 in 1,881, 13.2 | 32,000 in 1,881, 17.0 | −1,000 (0) | −8,000 |
| Timeline 1, run 5 (late) | 294,000 in 5,776, 50.7 | 168,000 in 4,594, 35.1 | 237,000 in 5,788, 40.8 | +126,000 (13,000) | +58,000 |
| Timeline 2, run 1 (early) | 65,000 in 1,430, 46.1 | 54,000 in 2,169, 24.8 | 63,000 in 2,142, 29.3 | +11,000 (2,000) | +2,000 |
| Timeline 2, run 4 (late) | 389,000 in 6,513, 59.5 | 330,000 in 6,355, 51.9 | 312,000 in 6,223, 50.1 | +59,000 (18,000) | +77,000 |

**A processor-day**, before energy:

| | Timeline 1 | Timeline 2 |
|---|---|---|
| A Load that finds cargo (5 of a pad's 100, at the timeline's mean pay a launch, less a twentieth of its propellant at the market's price) | about 33 | about 40 |
| Run Simulations | 12 | about 14 |
| Sell Cloud Compute | 10 | about 12 |

(Worked out from pay per launch and per step, not counted from a trace.) A Load pays about three times as much, but a late base makes
goods for only about one Load a day. Processors past that find no cargo, and there commands win.

**Where each wins.** On credits, a run mostly on Loads never clearly wins: about level in timeline 1's second run, behind in the other
three. A run led by launches with its spare processors elsewhere wins that second run. **Launches win the fleet**, as they also build the yards: the
timeline-2 late run on commands flew 110 fewer launches and met the arrival with 1.1 fewer Earth ships, 0.5 more of its own and strength −6.6 (2.2).
Its credits lasted only in part: the whole timeline earned 49,000 (22,000) more, and timeline 1's no more than before.

**The number, if credits alone should be even:** Laser Uplink's ×2 to ×1.5 (Run Simulations 9 credits, Sell Cloud Compute 7.5). Worked out, not
played: the late runs on commands would come to about 240,000 against the own mix's 237,000 and about 335,000 against 312,000.

A first form of the commands arm, which loaded nothing and built only for its commands, earned a fifth to under a third of a normal
run: a base has to grow on launches first.
