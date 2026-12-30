# 574: medium and skilled build Arbitrage Engines; Promote doesn't pay at its price

A player change only. Medium and skilled now build engines (`engine_gain`, [counters.rs](../../../crates/hh-sim/src/agents/generalist/counters.rs)).
Promote's estimate stays as it was. All careers are Nationalist. Changes are paired by seed, the standard error in brackets, `*` past 3 of them.

## Old players against new

Base e6322b17, 48 fresh seeds (7447-7494), `timelines --timelines 3 --player T --ideology nationalist --json`, tabled by
[read.py](read.py) `pair`. The engines are the only change that shipped, so this is also the engine fix read alone.

**Skilled**

| | Timeline 1 | Timeline 2 | Timeline 3 |
|---|---|---|---|
| Credits earned | 640,042 → +57,007 (3,080) * | 1,268,473 → +130,453 (8,887) * | 1,455,993 → +212,900 (12,767) * |
| Credits net of commands | 524,476 → +33,725 (3,003) * | 1,036,448 → +98,672 (8,064) * | 1,180,230 → +166,679 (11,299) * |
| Science made | 70,694 → -11,800 (573) * | 109,197 → -20,677 (824) * | 110,852 → -20,865 (881) * |
| Earth Tech made | 32,433 → -13,833 (557) * | 42,897 → -21,020 (651) * | 45,614 → -23,566 (958) * |
| Trade Promotion bought | 0.00 → +0.10 (0.04) | 0.04 → +0.02 (0.05) | 0.00 → +0.10 (0.06) |
| Promotes | 0 → +117 (73) | 24 → +56 (56) | 0 → +49 (37) |
| Launches | 694 → -10 (4.5) | 1,124 → -25 (10) | 1,145 → +14 (13) |
| Arbitrage Engines built | 0 → +7.0 (0.2) * | 0 → +14.9 (0.2) * | 0.1 → +19.9 (0.3) * |
| Speculators took, credits | 181,119 → -62,447 (2,563) * | 410,843 → -145,557 (5,489) * | 503,257 → -215,792 (6,996) * |
| Own ships built | 0 → +0.10 (0.05) | 4.00 → +1.25 (0.08) * | 4.58 → +0.79 (0.11) * |
| Fleet strength at the arrival | 83.7 → +1.5 (0.9) | 212 → +1.7 (1.5) | 234 → +0.7 (1.8) |
| Waves won | 0 → 0 | 2.77 → -0.02 (0.08) | 3.00 → 0 |

**Medium**

| | Timeline 1 | Timeline 2 | Timeline 3 |
|---|---|---|---|
| Credits earned | 615,956 → +12,007 (3,197) * | 1,181,303 → +123,912 (13,207) * | 1,255,821 → +103,891 (11,211) * |
| Credits net of commands | 477,684 → +8,866 (2,135) * | 945,417 → +88,705 (11,898) * | 984,864 → +54,537 (10,864) * |
| Science made | 67,624 → -8,688 (385) * | 95,197 → -11,974 (1,345) * | 95,774 → -13,524 (975) * |
| Earth Tech made | 28,999 → -9,534 (312) * | 31,704 → -12,680 (1,171) * | 32,198 → -16,884 (994) * |
| Trade Promotion bought | 0.00 → +0.02 (0.02) | 0.17 → +0.33 (0.10) * | 0.02 → +0.29 (0.07) * |
| Promotes | 0 → +26 (26) | 373 → +1,024 (257) * | 65 → +365 (131) |
| Launches | 639 → -14 (4.8) | 1,007 → +1 (13) | 956 → -49 (9.3) * |
| Arbitrage Engines built | 0 → +4.3 (0.2) * | 0 → +11.8 (0.3) * | 0 → +14.8 (0.4) * |
| Speculators took, credits | 166,636 → -37,920 (1,929) * | 365,366 → -85,563 (6,792) * | 389,938 → -128,358 (5,542) * |
| Own ships built | 0.31 → +0.44 (0.08) * | 3.67 → +0.33 (0.08) * | 3.71 → +0.21 (0.08) |
| Fleet strength at the arrival | 90.1 → +8.3 (1.5) * | 191 → -2.1 (1.6) | 206 → +0.3 (1.3) |
| Waves won | 0 → 0 | 2.02 → +0.04 (0.04) | 2.52 → -0.04 (0.09) |

**Casual** (no engines, no Promote): every number the same in all 48 careers. Strength 62.5, 110, 120.

**More credits, level fleets.** Own ships rise by about one, but Earth Tech falls by a third to a half, and with it what Earth's yards send.
The labs make 12-20% less science; the engines' upkeep (2 energy each) is the likely reason, not isolated. Pricing that energy at 3 credits, as the
research estimate does, was tried (24 tuning seeds): it stopped nearly all engine building and left skilled 4.1 (1.5) and 5.7 (2.8) weaker in
timelines 2 and 3, so it was dropped.

Other measures past 3 SE all follow from these: ship and project spending up, ATLAS paid 10-20% less Insight, power bought up by 14-30k credits a
timeline, less Earth Tech in every focused track. `read.py all OLD NEW` lists them.

**The tuning seeds flattered it:** on 6657-6680 the same change read +4.0 (1.5) and +7.4 (3.0) strength for skilled in timelines 2 and 3.

## Trade Promotion's cost against its return, with engines built

Tuning seeds 6657-6680, against players with the engine fix. It costs 1,500 science a run: 22,500 credits at what Buy Science charges.

**Bought in one run alone** (`read.py run`), over the whole timeline:

| Tier | Run | Careers | Promotes | Credits earned | Net of commands | Earth Tech made | Strength |
|---|---|---|---|---|---|---|---|
| Skilled | T1 run 5 | 23 | 5,051 | +16,495 (5,640) | +1,811 (6,781) | -5,212 (554) * | 0.0 (0.0) |
| | T2 run 4 | 24 | 5,292 | +18,400 (13,412) | +21,311 (10,782) | -3,773 (594) * | -0.7 (0.9) |
| | T3 run 4 | 24 | 4,367 | +17,257 (8,081) | +12,532 (8,657) | -2,942 (514) * | -0.7 (2.0) |
| Medium | T1 run 5 | 24 | 3,604 | +31,884 (5,401) * | +10,266 (2,130) * | -4,233 (382) * | +1.1 (2.2) |
| | T2 run 4 | 22 | 4,189 | +10,168 (16,302) | -11,835 (11,722) | -2,775 (670) * | -1.8 (1.7) |
| | T3 run 4 | 12 | 3,586 | +4,922 (12,271) | -15,447 (10,844) | -2,137 (769) | -0.9 (0.9) |

**Bought every run, or by a corrected estimate:**

| Tier | Arm | Bought a timeline | Net credits, T1 / T2 / T3 | Strength, T1 / T2 / T3 |
|---|---|---|---|---|
| Skilled | every run | +2.8 / 3.8 / 4.5 | -8k (7k) / +78k (19k) / +74k (19k) | -0.6 (0.3) / -5.1 (2.2) / -7.7 (2.5) |
| | corrected estimate | +2.4 / 3.7 / 3.5 | -4k (7k) / +47k (16k) / +67k (22k) | -0.5 (0.3) / -4.1 (1.6) / -1.7 (2.3) |
| | the same, bought at half its price | +2.8 / 3.7 / 3.7 | -5k (5k) / +59k (17k) / +119k (21k) | -0.5 (0.3) / -4.6 (1.7) / 0.0 (2.3) |
| Medium | every run | +2.9 / 3.9 / 3.9 | +15k (4k) / -37k (13k) / +16k (16k) | +6.5 (1.8) / -11.6 (2.0) / -7.1 (1.8) |
| | corrected estimate | +2.1 / 3.4 / 3.3 | +10k (4k) / -7k (15k) / +17k (19k) | +3.0 (2.2) / -3.8 (2.9) / -3.0 (1.8) |
| | the same, bought at half its price | +2.8 / 3.5 / 3.5 | +11k (5k) / -12k (15k) / +3k (15k) | +3.0 (2.3) / -5.7 (2.7) / -4.0 (2.1) |

Against 22,500 credits a purchase, medium got back about 10,000 at most. Skilled got back nothing in timeline 1, then 13,000 to 21,000 a purchase in
timeline 2 and 13,000 to 32,000 in timeline 3: about even at best. Fleets came out level or weaker in every case but medium's timeline 1, the one that
always falls. So the players' choice, 0 to 0.5 purchases a timeline, agrees with play.

**What the estimate gets wrong.** It forecasts about 1,000 days left where 5,000 follow, and charges a whole credit step where most displaced steps
earn little (both too harsh); it leaves out Promote's own 3 credits and the Earth Tech its science would have bought (both too kind). The
"corrected" arm puts the days, the step and the 3 credits right, and holds Promote to its whole price. It buys, and plays no better, so it didn't ship.

**What changed between 545 and 551:** the Laser Uplink, which moved to Aerospace's first row in 550 and doubles Run Simulations, the
step a Promote is charged for. With that doubling alone switched off, skilled buys Trade Promotion 1.7, 3.0 and 3.0 times a timeline and Promotes
4,400 to 10,500 times. 548's price for Market Awareness, put back to 100, changed no Promotes.

551's "6-8% more credits" was gross: credits earned don't have Promote's 3 credits taken off. `quay` wasn't re-read, since players still
seldom promote. Without engines (background, bought every run) skilled read 0.8 (0.5), 8.0 (2.4) and 4.4 (2.8) weaker.

## The Dream and credit-command estimates

Neither credits the energy of the step it replaces, and the credit commands' own energy isn't charged. Changed together (tuning seeds):

- Players stop buying Liquid Cooling, which opens Run Simulations (3 energy and an ice for 6 credits), and the energy goes to launches.
- With Promote off, strength moved +5.3 (1.0), +1.9 (2.1), +4.9 (2.6) for skilled and +1.4 (2.3), +1.2 (2.3), +4.8 (1.9) for medium.
- With Promote allowed, skilled buys it 2 to 3 times a timeline. Its part: net credits +13k (4k), +113k (12k), +141k (25k), which is more than its price
  in timelines 2 and 3; strength -2.1 (0.9), +2.6 (2.0), -2.0 (2.6). So with that fix it would pay in credits and still not in fleets.

## The arrival waves

`--stop-won`, seeds 7447-7494, tabled by [559's read.py](../559_wider_wave_two/read.py) `wins`. 559's figures are from other seeds, on revision 245.

| Tier | | First win over wave 1 | Over wave 2 | Waves 1 and 2 first beaten together | Resonator, by timeline |
|---|---|---|---|---|---|
| Skilled | 559 | 2: 48 | 2: 48 | 48 of 48 | 2: 32, 3: 15, 4: 1 |
| | old player | 2: 48 | 2: 48 | 48 of 48 | 2: 37, 3: 11 |
| | new player | 2: 48 | 2: 48 | 48 of 48 | 2: 36, 3: 12 |
| Medium | 559 | 2: 48 | 2: 48 | 48 of 48 | 2: 1, 3: 30, 4: 4, 5: 3, 6: 3, 7: 6, never: 1 |
| | old player | 2: 48 | 2: 47, 3: 1 | 47 of 48 | 2: 2, 3: 23, 4: 7, 5: 8, 6: 4, 7: 1, 8: 1, never: 2 |
| | new player | 2: 48 | 2: 48 | 48 of 48 | 2: 3, 3: 21, 4: 11, 5: 5, 6: 2, 7: 3, 8: 3 |
| Casual | 559 | 2: 47, 3: 1 | 2: 4, 3: 3, 4: 4, 5: 6, 6: 3, 7: 7, 8: 4, never: 17 | 4 of 48 | never: 48 |
| | unchanged | 2: 47, 3: 1 | 2: 3, 3: 2, 4: 8, 5: 9, 6: 2, 7: 3, never: 21 | 3 of 48 | never: 48 |

By timeline, new player: skilled beats waves 1 and 2 in 48 of 48 at timeline 2; medium in 48 of 48 at timeline 2 and every one after. The
Resonator, career by career, old player to new: skilled 7 earlier, 33 the same, 8 later; medium 14, 19 and 15. No wave falls earlier, so no size is proposed.

## Balance arms

Tuning seeds, players with the engine fix. Strength at timelines 1 / 2 / 3:

| Arm | Skilled | Medium |
|---|---|---|
| Trade Promotion at 500 science, player's own choice | -0.5 (0.3) / +1.0 (1.3) / +2.9 (2.0); bought +2.2 / 3.4 / 3.3 | -1.7 (1.2) / +0.6 (1.7) / 0.0 (2.1); bought +0.4 / 1.6 / 1.0 |
| The same, bought every run | +0.6 (0.9) / -10.5 (2.6) / -6.6 (2.7) | +5.5 (2.4) / -8.3 (2.2) / -5.9 (1.7) |
| Overclock run on a tab of its own, as it is (5 days) | -5.5 (2.2) / -18.4 (2.5) / -18.9 (2.8) | not read |
| The same, an overclock lasting 25 days | -0.4 (2.3) / -8.6 (2.3) / +2.1 (2.2) | -4.0 (3.8) / +8.6 (2.8) / +8.7 (2.0) |
| Microwave Receiver at 8,000 credits, 1,000 titanium, 500 circuits | never finished | never finished |

The arms' temporary knobs (Promote's estimates, forced purchases, the Overclock tab) aren't in the final code, so only the price arms can be replayed
from it (`--content-set`).
