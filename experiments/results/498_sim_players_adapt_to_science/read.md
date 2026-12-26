# 498: the read, on the updated players

Rules revision 206, unchanged. Nationalist careers of four timelines; timelines 2-4 unless a table says otherwise.
The main tables are the 48 fresh seeds 6969-7016 on the landed players; config and talent arms are seeds
6657-6680 (24 paired), which the players were also tuned on. Fleet is the tier measure: strength held at the
arrival, the mean of timelines 2-4 a seed. Tables: `tables.py`; paired lines: `cmp.py`.

## Against 497's untouched players (fresh seeds, paired)

| Player | Axis | Fleet, untouched | Fleet, updated | Paired difference (SE) | Credits a timeline | Run days |
|---|---|---|---|---|---|---|
| skilled | Nationalist | 69 | 1,171 | +1,102 (9), 48 of 48 up | 119k to 3,819k | 1,572 to 7,069 |
| medium | Nationalist | 69 | 372 | +303 (5), 48 of 48 up | 119k to 3,799k | 1,572 to 7,383 |
| casual | Nationalist | 69 | 286 | +217 (2), 48 of 48 up | 26k to 1,159k | 495 to 6,227 |
| skilled | Humanist | 69 | 1,195 | +1,126 (10), 48 of 48 up | 119k to 4,455k | 1,572 to 6,063 |
| skilled | Rationalist | 69 | 1,192 | +1,124 (9), 48 of 48 up | 119k to 4,447k | 1,572 to 6,075 |

Tiers stay in order: medium beats casual by 86 (6) and skilled beats medium by 799 (9). Medium and casual win
timelines 2 and 3 (casual 45 of 48 in timeline 2) and lose timeline 4 (casual wins 3 of 48); skilled wins all three,
on every axis.

## Science

A run's science, by source and use. Science gain talents and the Telescope raise what labs make, not what is bought.

| Player | Timeline | Runs | Labs | Theorize | Bought | Paid for research | Sent to Earth Tech | Most labs |
|---|---|---|---|---|---|---|---|---|
| casual | 2 | 5.0 | 23,262 | 2,578 | 792 | 7,221 | 17,823 | 7.3 |
| casual | 3 | 5.0 | 24,507 | 2,994 | 1,269 | 8,035 | 18,336 | 6.8 |
| casual | 4 | 3.1 | 27,716 | 3,431 | 1,537 | 9,474 | 20,988 | 6.6 |
| medium | 2 | 4.0 | 13,809 | 4,419 | 2,010 | 17,071 | 2,549 | 8.0 |
| medium | 3 | 4.0 | 17,640 | 5,438 | 2,550 | 17,033 | 4,341 | 8.0 |
| medium | 4 | 3.0 | 17,189 | 5,014 | 2,228 | 15,354 | 5,051 | 8.0 |
| skilled | 2 | 4.4 | 15,102 | 3,798 | 1,169 | 14,952 | 2,028 | 8.0 |
| skilled | 3 | 4.8 | 16,188 | 4,042 | 1,685 | 13,538 | 2,862 | 8.0 |
| skilled | 4 | 3.0 | 18,917 | 4,563 | 1,800 | 16,155 | 5,303 | 8.0 |

## Research bought

The share of timelines 2-4's runs that bought each item, and the median day.

| Research | Science | casual | medium | skilled |
|---|---|---|---|---|
| Panel Efficiency | 150 | 98%, day 882 | 100%, day 500 | 97%, day 533 |
| Regolith Processing | 100 | 98%, day 233 | 100%, day 161 | 96%, day 209 |
| Thought Experiments | 800 | 92%, day 558 | 100%, day 425 | 94%, day 452 |
| Daydreaming | 800 | 94%, day 422 | 100%, day 339 | 92%, day 462 |
| Recreation Dome Blueprints | 800 | 88%, day 774 | 100%, day 644 | 95%, day 662 |
| Class D Theorems | 1,000 | 89%, day 1,120 | 100%, day 813 | 93%, day 870 |
| Precision Lithography | 1,500 | 85%, day 1,121 | 100%, day 880 | 90%, day 962 |
| Class C Theorems | 2,500 | 77%, day 2,829 | 99%, day 1,596 | 90%, day 1,640 |
| Market Awareness | 100 | never | 100%, day 537 | 90%, day 626 |
| Efficient Dreaming | 5,000 | 18%, day 3,868 | 70%, day 4,505 | 63%, day 4,905 |
| Class B Theorems | 6,000 | 13%, day 4,032 | 72%, day 3,457 | 55%, day 3,449 |
| Trade Promotion | 1,500 | never | 46%, day 3,014 | 52%, day 2,505 |
| Speculator Analysis | 540 | never | 52%, day 2,697 | 44%, day 2,669 |
| Shipping Efficiency | 360 | 1%, day 3,594 | 57%, day 3,279 | 32%, day 2,771 |
| Basic Blueprints | 10 | 24%, day 14 | 27%, day 1 | 25%, day 1 |
| Advanced Blueprints | 20 | 24%, day 14 | 27%, day 1 | 25%, day 1 |
| Momentum Tether | 1,000 | never | 5%, day 4,082 | 8%, day 4,202 |
| Propellant Synthesis | 75 | 0%, day 991 | never | 0%, day 1,216 |

Never bought in timelines 2-4: Accelerated Scheduling, Proving Grounds Charter, Modular Construction, Liquid Cooling, Grid Recalibration, Rich Fuel Mix, Class A Theorems, Class S Theorems, Overclock Boost, Threat Forecasting, Geopolitical Intelligence, Programming, Conditional Logic, Metaprogramming, Ice Extractors +25%, Rapid Cycling, Dream relief +50%.

Eight items up to 2,500 science are bought by nearly every run, by day 1,600. The choice is only above them: Class B
Theorems, Efficient Dreaming and the trade items. The never-bought list has three kinds: items behind an Earth Tech row
the player seldom reaches or finishes, items the sims have no use for (Programming, Threat Forecasting), and Class A
and S Theorems, which cost more than a run's whole research (13,500 to 17,000).

## Credits

| Player | Timeline | Earned a run | Ships | Other projects | Buildings | Buy Science (at 20) | Other commands | Land and unspent |
|---|---|---|---|---|---|---|---|---|
| casual | 2 | 218k | 111k (51%) | 1k (1%) | 26k (12%) | 16k (7%) | 67k (31%) | -3k (-1%) |
| casual | 3 | 274k | 135k (49%) | 1k (0%) | 27k (10%) | 25k (9%) | 86k (31%) | -1k (-0%) |
| casual | 4 | 324k | 159k (49%) | 2k (1%) | 26k (8%) | 31k (9%) | 86k (27%) | 20k (6%) |
| medium | 2 | 927k | 185k (20%) | 1k (0%) | 72k (8%) | 40k (4%) | 147k (16%) | 481k (52%) |
| medium | 3 | 1,195k | 172k (14%) | 1k (0%) | 75k (6%) | 51k (4%) | 141k (12%) | 754k (63%) |
| medium | 4 | 955k | 160k (17%) | 2k (0%) | 64k (7%) | 45k (5%) | 123k (13%) | 562k (59%) |
| skilled | 2 | 836k | 467k (56%) | 52k (6%) | 55k (7%) | 23k (3%) | 169k (20%) | 69k (8%) |
| skilled | 3 | 988k | 460k (47%) | 87k (9%) | 54k (5%) | 34k (3%) | 180k (18%) | 173k (17%) |
| skilled | 4 | 1,016k | 420k (41%) | 49k (5%) | 67k (7%) | 36k (4%) | 176k (17%) | 269k (26%) |

Science's double price is 3-5% of skilled's and medium's credits, 7-9% of casual's. A ship class takes 30 credits a
day (60 with War Footing) however much is in hand, so late runs end with credits unspent.

## Runs, launches and the full-launch talent

| Player | Timeline | Run days | Launches a run | Launches the pick eased | Boredom it removed | Ships built | Fleet at the arrival | Talent points |
|---|---|---|---|---|---|---|---|---|
| casual | 2 | 5,629 | 87 | 23 | 113 | 10.3 | 307 | 12.8 |
| casual | 3 | 6,442 | 71 | 40 | 202 | 12.3 | 351 | 15.0 |
| casual | 4 | 6,942 | 81 | 54 | 272 | 9.0 | 199 | 15.1 |
| medium | 2 | 7,397 | 201 | 0 | 0 | 12.8 | 462 | 9.5 |
| medium | 3 | 7,446 | 197 | 0 | 0 | 11.9 | 467 | 10.3 |
| medium | 4 | 7,261 | 155 | 0 | 0 | 8.5 | 187 | 10.4 |
| skilled | 2 | 7,042 | 184 | 0 | 0 | 37.0 | 1,384 | 8.8 |
| skilled | 3 | 7,042 | 157 | 0 | 0 | 40.0 | 1,506 | 9.8 |
| skilled | 4 | 7,141 | 170 | 0 | 0 | 22.5 | 622 | 9.1 |

Casual takes "each full pad launch removes 5 boredom" by its tree order; it removes 113 to 272 boredom a run. Skilled
and medium don't reach it.

## Every good's base price at 0.8

Fresh seeds, against the same players at today's prices (46 to 47 pairs): skilled −206 fleet (SE 14; −374, −165 and −80
by timeline), medium −3 (6), casual −11 (3). At 0.9, skilled −69 (18), 24 pairs.

| Player | Timeline | Earned a run | Ships | Other projects | Buildings | Buy Science (at 20) | Other commands | Land and unspent |
|---|---|---|---|---|---|---|---|---|
| casual | 2 | 141k | 77k (55%) | 1k (1%) | 16k (11%) | 10k (7%) | 42k (30%) | -4k (-3%) |
| casual | 3 | 221k | 123k (56%) | 1k (1%) | 23k (10%) | 19k (8%) | 65k (29%) | -10k (-4%) |
| casual | 4 | 242k | 131k (54%) | 2k (1%) | 22k (9%) | 21k (9%) | 67k (28%) | -1k (-0%) |
| medium | 2 | 689k | 176k (26%) | 1k (0%) | 71k (10%) | 34k (5%) | 139k (20%) | 267k (39%) |
| medium | 3 | 955k | 173k (18%) | 1k (0%) | 73k (8%) | 40k (4%) | 138k (14%) | 530k (55%) |
| medium | 4 | 755k | 161k (21%) | 2k (0%) | 62k (8%) | 34k (5%) | 124k (16%) | 371k (49%) |
| skilled | 2 | 538k | 314k (58%) | 20k (4%) | 57k (11%) | 13k (2%) | 135k (25%) | 0k (0%) |
| skilled | 3 | 837k | 474k (57%) | 55k (7%) | 65k (8%) | 22k (3%) | 191k (23%) | 28k (3%) |
| skilled | 4 | 752k | 387k (52%) | 25k (3%) | 67k (9%) | 25k (3%) | 172k (23%) | 76k (10%) |

| Research | Science | casual | medium | skilled |
|---|---|---|---|---|
| Panel Efficiency | 150 | 91%, day 1,047 | 100%, day 455 | 99%, day 484 |
| Regolith Processing | 100 | 92%, day 201 | 99%, day 143 | 98%, day 204 |
| Thought Experiments | 800 | 87%, day 732 | 99%, day 453 | 92%, day 586 |
| Daydreaming | 800 | 83%, day 433 | 99%, day 396 | 89%, day 487 |
| Class D Theorems | 1,000 | 78%, day 1,543 | 99%, day 832 | 90%, day 946 |
| Precision Lithography | 1,500 | 74%, day 1,250 | 99%, day 952 | 88%, day 1,074 |
| Recreation Dome Blueprints | 800 | 65%, day 910 | 95%, day 625 | 91%, day 667 |
| Class C Theorems | 2,500 | 66%, day 2,836 | 98%, day 1,906 | 85%, day 1,889 |
| Market Awareness | 100 | never | 99%, day 627 | 89%, day 675 |
| Efficient Dreaming | 5,000 | 3%, day 3,887 | 52%, day 4,408 | 62%, day 5,041 |
| Class B Theorems | 6,000 | never | 62%, day 3,957 | 47%, day 4,261 |
| Shipping Efficiency | 360 | 0%, day 3,331 | 56%, day 3,377 | 38%, day 2,944 |
| Basic Blueprints | 10 | 26%, day 36 | 27%, day 1 | 27%, day 1 |
| Advanced Blueprints | 20 | 26%, day 45 | 27%, day 1 | 27%, day 1 |
| Trade Promotion | 1,500 | never | 35%, day 2,855 | 40%, day 2,568 |
| Speculator Analysis | 540 | never | 20%, day 3,486 | 17%, day 3,179 |
| Momentum Tether | 1,000 | never | 7%, day 4,411 | 3%, day 4,268 |
| Propellant Synthesis | 75 | never | 0%, day 1,006 | never |

Never bought in timelines 2-4: Accelerated Scheduling, Proving Grounds Charter, Modular Construction, Liquid Cooling, Grid Recalibration, Rich Fuel Mix, Class A Theorems, Class S Theorems, Overclock Boost, Threat Forecasting, Geopolitical Intelligence, Programming, Conditional Logic, Metaprogramming, Ice Extractors +25%, Rapid Cycling, Dream relief +50%.

## The project's daily limit and War Footing

Today a project takes 30 credits and 10 of each other good a day, doubled by War Footing.

| Player | Arm | Fleet | Against today's rules, paired (SE) |
|---|---|---|---|
| skilled | today | 1,190 | |
| skilled | without War Footing, the point spent on the next talent | 872 | −318 (13) |
| skilled | limit 45 and 15 | 1,255 | +65 (18) |
| skilled | limit 45 and 15, prices at 0.8 | 997 | −193 (26) |
| skilled | limit 40 and 13.3, without War Footing | 1,054 | −136 (13) |
| skilled | limit 60 and 20, without War Footing | 1,230 | +40 (14) |
| medium (never takes War Footing) | today | 368 | |
| medium | limit 45 and 15 | 500 | +132 (11) |

A limit of 40 with War Footing at +50% is today's 60 for whoever holds it, so the talent would be worth 136 rather
than 318, and everyone without it gains about a fifth.

Where credits went at a limit of 45 (seeds 6657-6680):

| Player | Timeline | Earned a run | Ships | Other projects | Buildings | Buy Science (at 20) | Other commands | Land and unspent |
|---|---|---|---|---|---|---|---|---|
| medium | 2 | 860k | 234k (27%) | 1k (0%) | 68k (8%) | 36k (4%) | 156k (18%) | 364k (42%) |
| medium | 3 | 1,165k | 221k (19%) | 1k (0%) | 72k (6%) | 49k (4%) | 155k (13%) | 666k (57%) |
| medium | 4 | 933k | 214k (23%) | 2k (0%) | 63k (7%) | 43k (5%) | 138k (15%) | 474k (51%) |
| skilled | 2 | 815k | 481k (59%) | 48k (6%) | 56k (7%) | 21k (3%) | 167k (21%) | 41k (5%) |
| skilled | 3 | 956k | 475k (50%) | 89k (9%) | 54k (6%) | 31k (3%) | 181k (19%) | 126k (13%) |
| skilled | 4 | 1,013k | 448k (44%) | 50k (5%) | 61k (6%) | 35k (3%) | 176k (17%) | 243k (24%) |

## Talents

Each changed talent taken sixth in skilled's order (after the five first-tier ones it always takes), against the next
Logistics talent it would have bought, 24 pairs.

| Talent | Points | Fleet (SE) |
|---|---|---|
| +2 Science a day | 1 | +50 (19) |
| Science gain +20% | 1 | +17 (16) |
| Dream costs 40% less Energy | 1 | −1 (20) |
| Buy Science costs 15 credits | 1 | −10 (19) |
| Sell Cloud Compute in place of Credits +4 a day | 0 | −14 (19) |
| Ideology decays 60% more slowly | 1 | −19 (16) |
| Science gain, then all research 20% less | 2 | −34 (16) |
| Each full pad launch removes 5 boredom (again on the landed players; −4 before) | 1 | −29 (16) |
| Theorize removes twice as much boredom | 1 | −47 (20) |
| ... then Science and Circuit Board contributions +25% | 3 | −91 (18) |
| Dream's energy, Lucid Dreams, then Introspect's energy | 3 | −121 (19) |

Taken away from skilled's opening instead, the point going to the next talent: War Footing −318 (13); Credits +4 a day
and +20% sale prices together (2 points) −104 (17); boredom cap +1000 −38 (17).

Not read: the ideology-rank pick, "Fund Nationalists also raises the alert level", Serenity's fourth tier and later, the
bridges and the Grand Theorems. Skilled ends a timeline with about 9 talents, so it reaches one capstone at most and
buys no Theorem.

## Two content changes tried, neither worth landing

Farmed from commits that never landed, 24 pairs each.

| Change | Player | Fleet (SE) | Run days (SE) |
|---|---|---|---|
| Artificial Cognition's circuits 1,000 to 500 | casual | +3 (5) | +12 (85) |
| | skilled | +5 (15) | +56 (44) |
| Class A Theorems 15,000 to 9,000, Class S 40,000 to 13,500 | medium | −1 (6) | +639 (58) |
| | skilled | −21 (14) | +246 (51) |

Cheaper circuits bring the Cortex one or two points earlier in Act 2's first timeline and nothing after. Cheaper
Class A is bought by 25% of medium's runs and 13% of skilled's, and makes runs longer, not fleets stronger.

## The Rationalist's boredom tool

Theorize is the Rationalist's own boredom tool (0.1 boredom a step), Dream the Humanist's (1 a step). Theorize against
Dream in its place, on the Rationalist, fresh seeds:

| Player | On Theorize | On Dream, paired (SE) | Run days |
|---|---|---|---|
| skilled (48) | 752 | +440 (19) | 3,458 to 6,075 |
| medium (24) | 243 | +38 (9) | 3,453 to 5,951 |
| casual (24) | 176 | +88 (9) | 2,226 to 4,246 |

Found on seeds 6969-6992 (+408, SE 17) and confirmed on 6993-7016 (+472, SE 32), so every tier's Rationalist now
Dreams. "Theorize removes twice as much boredom" didn't close the gap: −17 (13) for the skilled Rationalist still on
Theorize. On this axis casual and medium are close: casual trails by 17 (7).

The Dream arm changes two things: the command, and Meditation Gardens bought in place of Recreation Domes. Raising
Theorize's relief a step instead (never landed, 24 pairs, skilled still on Theorize): 0.3 reads −32 (40) and 0.6 reads
+2 (20), run days +513. So no single number on Theorize closes the gap.
