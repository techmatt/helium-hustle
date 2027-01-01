# 659: the sim players plan across timelines

The newest full read of the sim players. Rules unchanged (revision 292). The players: [generalist.md](../../../docs/generalist.md); their plans and
Warn Earth: [generalist-plans.md](../../../docs/generalist-plans.md).

**The rules changed too since 657** (658: Warn Earth, a slower alert, flatter yards, ship prices in their rows), so no number here compares with 657's.

What each tier's career looks like now:

- **Skilled:** Insight as a Humanist in timeline 1, then Fleet as a Nationalist. A third of its careers first win in timeline 2, nine in ten by timeline 3, and all by timeline 4.
- **Medium:** Credits as a Rationalist in timeline 1, then Fleet as a Nationalist. It wins waves from timeline 2, and a whole timeline by 4 in about one career in twelve.
- **Casual:** no plan: Fleet as a Nationalist every timeline. It wins no wave by timeline 4.
- **Every tier warns Earth** from timeline 2's start until the alert bar is full, about 2143 to 2149.

## 1. Does any rotation beat playing Fleet every timeline?

**Yes for skilled: Insight in timeline 1, then Fleet.** It first wins 0.29 timelines sooner (SE 0.09), and by timeline 2 in 35 of 96 careers against 8. The gain is all in timeline 2, with 12 more fleet; later timelines are level.

- **Credits, then Fleet, gains fleet more evenly** (+4 to +6 in each later timeline) but first wins only 0.12 sooner (SE 0.07).
- **For medium no rotation wins sooner.** Credits first adds 8 fleet in timeline 2 (SE 2).
- **A record timeline pays only as timeline 1,** where a fleet wins nothing anyway. A second one, or a later one, costs more than it gives.

Both fresh sets together, seeds 9047-9142, skilled. Fleet strength at wave 1, paired difference from Fleet throughout (SE). "Won by" counts careers, with Fleet throughout's on the same seeds in brackets:

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 96 | 133 | 221 | 246 | 248 | 8 | 86 | 95 | – |
| Insight, Fleet | 96 | −45.7 (0.83) | +11.9 (1.27) | −0.27 (1.76) | −1.57 (1.47) | 35 (8) | 86 (86) | 96 (95) | −0.29 (0.09) |
| Credits, Fleet | 96 | −34.2 (0.84) | +6.29 (1.50) | +4.21 (1.76) | +4.84 (1.54) | 17 (8) | 88 (86) | 96 (95) | −0.12 (0.07) |

Insight, then Fleet, was chosen on 9047-9094. The final read's seeds, 9095-9142, are its test:

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 48 | 134 | 221 | 247 | 248 | 3 | 43 | 48 | – |
| Insight, Fleet | 48 | −46.6 (1.24) | +12.2 (1.67) | −2.23 (2.48) | +0.52 (1.87) | 17 (3) | 40 (43) | 48 (48) | −0.23 (0.12) |
| Credits, Fleet | 48 | −35.0 (1.21) | +3.27 (1.97) | +2.05 (2.30) | +4.29 (2.02) | 8 (3) | 44 (43) | 48 (48) | −0.12 (0.08) |

Medium, 9095-9142:

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 48 | 127 | 181 | 200 | 211 | 0 | 0 | 4 | – |
| Credits, Fleet | 48 | −28.5 (1.03) | +7.77 (2.20) | +2.97 (2.54) | +0.44 (2.43) | 0 (0) | 0 (0) | 3 (4) | +0.02 (0.05) |

### The orders searched

Skilled, 12 tuning seeds (7815-7826), 4 timelines; the last objective holds. This search and the two after it ran before the diff review fixed Warn Earth's forecast (*How it was read*):

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 12 | 134 | 219 | 253 | 248 | 0 | 12 | 12 | – |
| Insight, Fleet | 12 | −45.7 (1.48) | +14.7 (2.24) | −8.67 (5.21) | −9.09 (5.39) | 7 (0) | 11 (12) | 12 (12) | −0.50 (0.19) |
| Credits, Fleet | 12 | −35.2 (1.84) | +10.0 (4.40) | −3.60 (5.10) | +3.94 (4.14) | 1 (0) | 11 (12) | 11 (12) | +0.08 (0.19) |
| Fleet, Credits, Fleet | 12 | +0.00 (0.00) | −106 (3.86) | −16.3 (3.48) | +3.69 (2.92) | 0 (0) | 5 (12) | 12 (12) | +0.58 (0.15) |
| Fleet, Insight, Fleet | 12 | +0.00 (0.00) | −115 (3.50) | −29.2 (3.78) | −3.57 (3.28) | 0 (0) | 3 (12) | 10 (12) | +0.92 (0.19) |
| Credits, Credits, Fleet | 12 | −35.2 (1.84) | −108 (3.41) | −12.7 (3.79) | +2.57 (5.10) | 0 (0) | 8 (12) | 12 (12) | +0.33 (0.14) |
| Credits, Insight, Fleet | 12 | −35.2 (1.84) | −114 (3.91) | −13.1 (4.52) | +0.77 (4.76) | 0 (0) | 8 (12) | 12 (12) | +0.33 (0.14) |
| Insight, Credits, Fleet | 12 | −45.7 (1.48) | −102 (3.69) | −17.6 (5.26) | +2.65 (4.86) | 0 (0) | 6 (12) | 11 (12) | +0.58 (0.19) |
| Insight, Insight, Fleet | 12 | −45.7 (1.48) | −115 (3.83) | −20.8 (4.00) | −2.88 (4.83) | 0 (0) | 4 (12) | 11 (12) | +0.75 (0.18) |
| Earth Tech, Insight, Fleet | 12 | −45.3 (1.98) | −112 (3.17) | −21.7 (5.11) | −1.80 (4.15) | 0 (0) | 5 (12) | 10 (12) | +0.75 (0.22) |
| Credits, Credits, Insight, Fleet | 12 | −35.2 (1.84) | −108 (3.41) | −141 (3.04) | −15.2 (3.96) | 0 (0) | 0 (12) | 4 (12) | +1.67 (0.14) |
| Insight, Credits, Credits, Fleet | 12 | −45.7 (1.48) | −102 (3.69) | −133 (3.64) | −8.42 (5.37) | 0 (0) | 0 (12) | 8 (12) | +1.33 (0.14) |
| Credits, Insight, Insight, Fleet | 12 | −35.2 (1.84) | −114 (3.91) | −146 (3.06) | −16.0 (3.81) | 0 (0) | 0 (12) | 5 (12) | +1.58 (0.15) |
| Fleet, Credits, Insight, Fleet | 12 | +0.00 (0.00) | −106 (3.86) | −144 (3.29) | −21.5 (5.36) | 0 (0) | 0 (12) | 2 (12) | +1.83 (0.11) |
| Insight, Fleet, Insight, Fleet | 12 | −45.7 (1.48) | +14.7 (2.24) | −143 (3.68) | −7.17 (5.43) | 7 (0) | 7 (12) | 11 (12) | −0.08 (0.34) |

The best few on 48 fresh seeds (9047-9094):

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 48 | 132 | 222 | 250 | 248 | 8 | 47 | 47 | – |
| Insight, Fleet | 48 | −44.7 (1.09) | +7.84 (1.96) | −8.38 (2.12) | −4.91 (2.43) | 14 (8) | 36 (47) | 46 (47) | +0.12 (0.14) |
| Credits, Fleet | 48 | −33.5 (1.18) | +9.84 (2.52) | −0.78 (2.18) | +3.83 (2.68) | 11 (8) | 43 (47) | 47 (47) | +0.02 (0.11) |
| Credits, Insight, Fleet | 48 | −33.5 (1.18) | −115 (1.67) | −18.1 (2.41) | – | 0 (8) | 26 (47) | – | – |

Medium, 24 tuning seeds (7815-7838). Two record timelines first, the plan the prompt started from, read no better than one and give up timeline 2's fleet:

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 24 | 125 | 191 | 207 | 217 | 0 | 1 | 3 | – |
| Credits, Fleet | 24 | −26.4 (1.35) | +7.71 (2.58) | +7.00 (2.91) | +0.65 (2.43) | 0 (0) | 0 (1) | 0 (3) | +0.17 (0.10) |
| Insight, Fleet | 24 | −45.8 (1.17) | +6.66 (2.00) | +2.19 (3.23) | −5.12 (2.11) | 0 (0) | 0 (1) | 3 (3) | +0.04 (0.11) |
| Credits, Insight, Fleet | 24 | −26.4 (1.35) | −104 (1.70) | +5.02 (3.04) | −6.66 (2.26) | 0 (0) | 1 (1) | 1 (3) | +0.08 (0.10) |
| Insight, Credits, Fleet | 24 | −45.8 (1.17) | −79.0 (1.49) | +1.61 (2.60) | −7.65 (2.17) | 0 (0) | 0 (1) | 1 (3) | +0.12 (0.09) |

### Why no record timeline pays after the first

What timeline 2 passes to timeline 3 (skilled, 12 tuning seeds, Fleet in timelines 1 and 3):

| Timeline 2 played for | Its credits k | Its Insight | Credits × in timeline 3 | Insight timeline 3 starts with | Earth Tech control's base | Fleet given up in timeline 2 | Fleet in timeline 3 |
|---|---|---|---|---|---|---|---|
| Fleet | 1,732 | 32,300 | 1.43 | 7,760 | 2.4% | – | 253 |
| Credits | 1,953 | 28,900 | 1.39 | 5,790 | 7.7% | 106 | −16.3 (3.5) |
| Insight | 1,374 | 100,700 | 1.30 | 20,100 | 2.4% | 115 | −29.2 (3.8) |

- **The credits record is too weak, and its formula can't mend it.** A timeline with no ships earns only 13% more credits, and a Fleet timeline's two waves multiply its own record by 1.2. So the
  timeline that flew leaves the better credits record. With `record_credit_power` at 0.7 in place of 0.35, a Credits timeline 2 still costs timeline 3 18 fleet (SE 6). With no wave bonus it breaks even: +3 (SE 5).
- **The Insight record breaks even there at about twice its carry.** `cortex.timeline_carry` at 0.4 in place of 0.2: +5 fleet in timeline 3 (SE 4). At 0.8: +15 (SE 4). Timeline 2's own fleet is given up either way.
- **The Earth Tech record** follows the ideology: a Credits timeline 1 makes 24,500 as a Rationalist and 11,600 as the others, a base of 4.9% against 2.6%. Spending more on it (Proving Grounds, idle credits into science) made 28,800 for
  95,000 fewer credits, and the next Fleet timeline read +5 (SE 4) against +11 (SE 3). So it is part of Credits, not an objective.
- **The investment record isn't worth a plan.** At rank 5 it divides by 1.1 what funding another axis takes from that one, and the players fund one axis a timeline.

The formula arms (`--set`, 12 tuning seeds, each against Fleet throughout at the same setting):

| Setting | Timeline 2 played for | Fleet in timeline 3 | Won by 3 (Fleet throughout) |
|---|---|---|---|
| `cortex.timeline_carry` 0.4 | Insight | +5.01 (3.85) | 12 (11) of 12 |
| `cortex.timeline_carry` 0.8 | Insight | +15.2 (4.36) | 11 (12) of 12 |
| `timeline.record_credit_power` 0.7 | Credits | −18.1 (5.71) | 10 (12) of 12 |
| `timeline.record_wave_bonus` 0 | Insight | −10.1 (4.78) | 5 (9) of 12 |
| `timeline.record_wave_bonus` 0 | Credits | +3.16 (5.12) | 7 (9) of 12 |

### Each objective's ideology and knobs

Skilled, 12 tuning seeds: the objective in timeline 1, then Fleet. Timeline 2's fleet against Fleet throughout:

| Objective | Nationalist | Humanist | Rationalist | Other arms |
|---|---|---|---|---|
| Credits | +3.6 (3.6) | +4.7 (3.5) | **+10.6 (3.2)** | as a Humanist, growth counted over 120 or 30 days in place of 60, or one processor on Introspect: +3.6, +1.5, +1.6 (2.5 to 6.0) |
| Insight, 6 processors | +12.4 (3.9) | **+10.9 (3.1)** | +10.6 (4.6) | as a Humanist, at most 4: +2.6 (3.6); 10: +3.0 (4.4); 20: +1.3 (4.1) |
| Earth Tech | +2.1 (3.3) | +3.8 (3.4) | +5.2 (4.1) | with no Proving Grounds it reads the same as Credits as a Rationalist |

Bold is what is played. Insight's three ideologies can't be told apart; the Humanist made slightly the most of it (67,300 against 65,700 and 65,900).

### Tried and dropped

- **Evening out the last two runs** before the arrival, by retiring sooner from the first of them: −0.3 (2.5) and −4.3 (3.1) in timelines 2 and 3 with Insight first, −4.4 (3.5) and −0.6 (3.7) with Fleet throughout.
- **The calendar** matters as much as a record does. With the arrival moved 6 years (`timeline.arrival_year`, 24 seeds), Insight first read the same in timeline 2 and very differently in timeline 3:

  | Arrival | Insight first, timelines 2 / 3 | Credits first, timelines 2 / 3 |
  |---|---|---|
  | 2194 | +9.2 (1.4) / +5.4 (2.2) | +2.1 (2.5) / −0.6 (2.5) |
  | 2200, the game's (48 seeds) | +7.8 (2.0) / −8.4 (2.1) | +9.8 (2.5) / −0.8 (2.2) |
  | 2206 | +9.9 (3.1) / +18.7 (4.3) | +14.2 (4.6) / +10.3 (4.1) |

## 2. Is Warn Earth worth its processor?

**Yes for a Humanist and a Rationalist, by a lot. For a Nationalist it is nearly level, so it isn't automatic.** Skilled with Credits in timeline 1, then Fleet on each ideology, 24 seeds (9047-9070), paired with no Warn Earth:

| Ideology | Processors | Fleet, timeline 2 | Fleet, timeline 3 | Alert raised, timeline 2 | Bar full, timelines 2 / 3 | Won by 3 |
|---|---|---|---|---|---|---|
| Nationalist | none | 230 | 242 | 0.00 | 2160 / 2159 | 17 of 24 |
| Nationalist | one | −3.20 (3.71) | +6.52 (3.25) | 4,103 | 2145 / 2144 | 24 of 24 |
| Nationalist | two | −1.91 (2.93) | +6.72 (2.95) | 5,941 | 2140 / 2140 | 24 of 24 |
| Nationalist | the estimate's, up to four | −0.49 (2.68) | +6.93 (3.77) | 4,564 | 2143 / 2144 | 22 of 24 |
| Humanist | none | 193 | 204 | 0.00 | 2169 / 2169 | 0 of 24 |
| Humanist | one | +12.6 (3.37) | +20.2 (4.11) | 6,769 | 2162 / 2162 | 5 of 24 |
| Humanist | two | +21.5 (3.55) | +40.6 (3.92) | 9,577 | 2153 / 2150 | 17 of 24 |
| Humanist | the estimate's, up to four | +21.7 (4.15) | +50.0 (4.79) | 9,394 | 2153 / 2155 | 22 of 24 |
| Rationalist | none | 202 | 219 | 0.00 | 2168 / 2170 | 0 of 24 |
| Rationalist | one | +5.39 (1.90) | +17.0 (3.84) | 6,706 | 2162 / 2162 | 7 of 24 |
| Rationalist | two | +12.6 (3.17) | +24.9 (4.08) | 9,251 | 2154 / 2153 | 14 of 24 |
| Rationalist | the estimate's, up to four | +18.4 (2.92) | +28.5 (3.91) | 9,275 | 2154 / 2154 | 19 of 24 |

- **The estimate asks less of a Nationalist by itself:** it raises about 4,400 alert a timeline that way, the others 9,300.
- **545's early rank 3 no longer shows a gain.** A Nationalist without it, Warn Earth making up the difference, reads −0.22 (3.25) and −2.89 (3.59) fleet in timelines 2 and 3. It is kept: nothing reads better without it. With neither, it
  lost 25 fleet in timeline 2 (SE 4; tuning seeds).
- **Casual** gains a little: +2.64 (1.79) and +3.90 (2.18) fleet in timelines 2 and 3 against none.
- **No margin over break-even:** asking 1.5 times the cost gained a Nationalist about 5 fleet in timeline 2 and cost 8 to 11 in timeline 3 (tuning seeds).

## 3. How far apart are the three ideologies?

**Level by timeline 3, where they were furthest apart.** The same careers, each on its own ideology in timelines 2 and 3; differences from the Nationalist are paired:

| Ideology | Timeline | Fleet | Against the Nationalist | Own ships | Earth's yards | Launches and Drydocks | Credits k | Bar full | Won by then |
|---|---|---|---|---|---|---|---|---|---|
| Nationalist | 2 | 229 | – | 95.1 | 68.4 | 65.8 | 1,775 | 2143 | 3 of 24 |
| Nationalist | 3 | 249 | – | 106 | 70.9 | 72.7 | 1,905 | 2144 | 22 of 24 |
| Humanist | 2 | 215 | −14.3 (3.60) | 83.0 | 67.1 | 64.9 | 1,824 | 2153 | 1 of 24 |
| Humanist | 3 | 254 | +4.44 (3.82) | 110 | 70.8 | 73.5 | 2,041 | 2155 | 22 of 24 |
| Rationalist | 2 | 221 | −8.45 (3.48) | 89.0 | 69.6 | 62.3 | 1,628 | 2154 | 1 of 24 |
| Rationalist | 3 | 248 | −1.46 (3.87) | 108 | 71.4 | 68.4 | 1,809 | 2154 | 19 of 24 |

- **Warn Earth closed the gap.** Without it no Humanist or Rationalist career won by timeline 3, against 17 of 24 Nationalists.
- In timeline 2 the Nationalist still leads, by 14 over the Humanist (SE 4) and 8 over the Rationalist (SE 4).

## 4. Which ship price?

**About 53,000 credits a light:** 28 of 48 medium careers won by timeline 4 there, 15 at 54,000. A count of 48 is good to about 3 careers (one SE), so the price to about 1,000 credits. Final players and plans, seeds 9047-9094, every ship's costs moved together (`--content-set projects.@ships.costs=xN`):

| A light / a heavy, credits | Medium won by 3 | Medium won by 4 | Medium's fleet in timeline 4 | Skilled won by 2 | Skilled won by 3 |
|---|---|---|---|---|---|
| 60,000 / 180,000 (now) | 2 of 48 | 5 of 48 | 211 | 18 of 48 | 46 of 48 |
| 56,000 / 168,000 | 3 of 48 | 10 of 48 | +10.8 (1.90) | 32 of 48 | 47 of 48 |
| 54,000 / 162,000 | 8 of 48 | 15 of 48 | +13.6 (1.83) | 36 of 48 | 48 of 48 |
| 53,000 / 159,000 | 12 of 48 | 28 of 48 | +19.6 (1.48) | not read | not read |
| 52,000 / 156,000 | 12 of 48 | 29 of 48 | +18.9 (1.70) | 43 of 48 | 48 of 48 |

Skilled's side wasn't read at 53,000, nor at any price but today's past timeline 3, by which nearly all have won. No skilled career won timeline 1's wave 1 at 60,000, 56,000 or 52,000, flying in timeline 1 (48 at each; the best met it at 0.97 of an even fight). Its plan builds no ships then, so it can't.

## The final read

Commit 2852c24872, fresh seeds 9095-9142, 48 careers a side, 4 timelines. Casual has no plan, so its one side is both. Every career counts in every timeline. (657 left out timelines after a second win, since "a later act cuts their calendar short". None did
here: they last as long as any.)

### The tiers

| Timeline | Medium over casual, fleet | Skilled over medium, fleet | First wins by then, casual, medium, skilled |
|---|---|---|---|
| 1 | +11.1 (1.41) | −11.3 (0.41) | 0, 0, 0 |
| 2 | +67.3 (2.34) | +45.3 (2.41) | 0, 0, 17 |
| 3 | +76.3 (2.48) | +41.8 (2.64) | 0, 0, 40 |
| 4 | +83.7 (1.92) | +36.9 (2.07) | 0, 3, 48 |

- **In the Fleet timelines the three are in order** by fleet, each step past 14 SE. Skilled leads in first wins.
- **Medium and casual aren't parted by first wins** before timeline 4, where medium has 3 and casual none: at today's ship price a win is out of both's reach (question 4).
- In timeline 1 skilled has less fleet than medium, by choice: Insight's processors come out of launches.

### Economy

| Tier | Plays | Timeline | Careers | Objective | Ideology | Credits k | Insight kept | Earth Tech made | Talent points | Days a run |
|---|---|---|---|---|---|---|---|---|---|---|
| casual | Fleet throughout | 1 | 48 | fleet | nationalist | 408 | 11,642 | 30,010 | 6.73 | 2,668 |
| casual | Fleet throughout | 2 | 48 | fleet | nationalist | 592 | 14,114 | 32,206 | 7.02 | 3,865 |
| casual | Fleet throughout | 3 | 48 | fleet | nationalist | 616 | 14,571 | 32,266 | 7.02 | 4,091 |
| casual | Fleet throughout | 4 | 48 | fleet | nationalist | 617 | 14,571 | 32,607 | 7.04 | 4,090 |
| medium | its plan | 1 | 48 | credits | rationalist | 975 | 17,839 | 28,502 | 7.65 | 4,001 |
| medium | its plan | 2 | 48 | fleet | nationalist | 1,560 | 21,488 | 7,750 | 8.10 | 4,799 |
| medium | its plan | 3 | 48 | fleet | nationalist | 1,702 | 24,854 | 6,023 | 8.69 | 4,832 |
| medium | its plan | 4 | 48 | fleet | nationalist | 1,783 | 25,165 | 5,694 | 8.88 | 4,881 |
| medium | Fleet throughout | 1 | 48 | fleet | nationalist | 894 | 17,862 | 12,342 | 7.81 | 3,980 |
| medium | Fleet throughout | 2 | 48 | fleet | nationalist | 1,497 | 20,707 | 8,500 | 8.02 | 4,808 |
| medium | Fleet throughout | 3 | 48 | fleet | nationalist | 1,719 | 25,060 | 6,385 | 8.75 | 4,838 |
| medium | Fleet throughout | 4 | 48 | fleet | nationalist | 1,828 | 25,759 | 5,721 | 8.92 | 4,860 |
| skilled | its plan | 1 | 48 | insight | humanist | 730 | 68,323 | 11,596 | 10.8 | 3,392 |
| skilled | its plan | 2 | 48 | fleet | nationalist | 1,804 | 21,722 | 5,110 | 9.00 | 4,750 |
| skilled | its plan | 3 | 48 | fleet | nationalist | 1,968 | 32,858 | 3,766 | 9.96 | 5,313 |
| skilled | its plan | 4 | 48 | fleet | nationalist | 1,968 | 33,411 | 3,555 | 9.90 | 5,318 |
| skilled | Fleet throughout | 1 | 48 | fleet | nationalist | 859 | 22,396 | 10,132 | 8.00 | 3,797 |
| skilled | Fleet throughout | 2 | 48 | fleet | nationalist | 1,683 | 31,500 | 4,398 | 9.00 | 5,022 |
| skilled | Fleet throughout | 3 | 48 | fleet | nationalist | 1,805 | 32,066 | 3,789 | 9.04 | 5,057 |
| skilled | Fleet throughout | 4 | 48 | fleet | nationalist | 1,849 | 32,848 | 3,560 | 9.12 | 5,076 |

### What the records give as each timeline starts

| Tier | Plays | Timeline | Careers | Objective | Ideology | Credits × | Insight it starts with | Earth Tech control's base % | Waves behind the credits record |
|---|---|---|---|---|---|---|---|---|---|
| casual | Fleet throughout | 1 | 48 | fleet | nationalist | 1.00 | 0.00 | – | – |
| casual | Fleet throughout | 2 | 48 | fleet | nationalist | 1.13 | 2,328 | 5.76 | 0.00 |
| casual | Fleet throughout | 3 | 48 | fleet | nationalist | 1.16 | 2,823 | 6.21 | 0.00 |
| casual | Fleet throughout | 4 | 48 | fleet | nationalist | 1.16 | 2,937 | 6.36 | 0.00 |
| medium | its plan | 1 | 48 | credits | rationalist | 1.00 | 0.00 | – | – |
| medium | its plan | 2 | 48 | fleet | nationalist | 1.27 | 3,568 | 5.51 | 0.00 |
| medium | its plan | 3 | 48 | fleet | nationalist | 1.36 | 4,848 | 5.51 | 1.25 |
| medium | its plan | 4 | 48 | fleet | nationalist | 1.39 | 5,855 | 5.51 | 1.69 |
| medium | Fleet throughout | 1 | 48 | fleet | nationalist | 1.00 | 0.00 | – | – |
| medium | Fleet throughout | 2 | 48 | fleet | nationalist | 1.25 | 3,572 | 2.74 | 0.00 |
| medium | Fleet throughout | 3 | 48 | fleet | nationalist | 1.35 | 4,563 | 2.75 | 1.00 |
| medium | Fleet throughout | 4 | 48 | fleet | nationalist | 1.40 | 5,851 | 2.75 | 1.62 |
| skilled | its plan | 1 | 48 | insight | humanist | 1.00 | 0.00 | – | – |
| skilled | its plan | 2 | 48 | fleet | nationalist | 1.21 | 13,665 | 2.59 | 0.00 |
| skilled | its plan | 3 | 48 | fleet | nationalist | 1.46 | 13,665 | 2.59 | 2.35 |
| skilled | its plan | 4 | 48 | fleet | nationalist | 1.47 | 13,665 | 2.59 | 2.62 |
| skilled | Fleet throughout | 1 | 48 | fleet | nationalist | 1.00 | 0.00 | – | – |
| skilled | Fleet throughout | 2 | 48 | fleet | nationalist | 1.24 | 4,479 | 2.30 | 0.00 |
| skilled | Fleet throughout | 3 | 48 | fleet | nationalist | 1.42 | 7,575 | 2.30 | 2.02 |
| skilled | Fleet throughout | 4 | 48 | fleet | nationalist | 1.44 | 8,298 | 2.30 | 2.56 |

### Fleet strength, waves and the alert bar

| Tier | Plays | Timeline | Careers | Objective | Ideology | Fleet at wave 1 | Own ships | Earth's yards | Launches and Drydocks | Waves won | First wins | Year the alert bar fills (careers) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| casual | Fleet throughout | 1 | 48 | fleet | nationalist | 87.8 | 9.99 | 51.9 | 25.9 | 0.00 | 0 | 2169 (48) |
| casual | Fleet throughout | 2 | 48 | fleet | nationalist | 121 | 15.2 | 67.9 | 38.0 | 0.00 | 0 | 2148 (48) |
| casual | Fleet throughout | 3 | 48 | fleet | nationalist | 127 | 18.0 | 69.3 | 39.6 | 0.00 | 0 | 2146 (48) |
| casual | Fleet throughout | 4 | 48 | fleet | nationalist | 128 | 18.2 | 69.9 | 39.8 | 0.00 | 0 | 2146 (48) |
| medium | its plan | 1 | 48 | credits | rationalist | 98.9 | 0.00 | 53.6 | 45.3 | 0.00 | 0 | 2169 (48) |
| medium | its plan | 2 | 48 | fleet | nationalist | 188 | 60.3 | 69.4 | 58.8 | 1.25 | 0 | 2148 (48) |
| medium | its plan | 3 | 48 | fleet | nationalist | 203 | 70.1 | 69.6 | 63.5 | 1.67 | 0 | 2146 (48) |
| medium | its plan | 4 | 48 | fleet | nationalist | 211 | 74.4 | 70.2 | 66.8 | 1.96 | 3 | 2146 (48) |
| medium | Fleet throughout | 1 | 48 | fleet | nationalist | 127 | 36.0 | 50.9 | 40.4 | 0.00 | 0 | 2169 (48) |
| medium | Fleet throughout | 2 | 48 | fleet | nationalist | 181 | 54.2 | 69.0 | 57.5 | 1.00 | 0 | 2149 (48) |
| medium | Fleet throughout | 3 | 48 | fleet | nationalist | 200 | 67.4 | 69.5 | 63.4 | 1.62 | 0 | 2146 (48) |
| medium | Fleet throughout | 4 | 48 | fleet | nationalist | 211 | 74.0 | 70.0 | 66.9 | 1.90 | 4 | 2144 (48) |
| skilled | its plan | 1 | 48 | insight | humanist | 87.6 | 0.00 | 52.1 | 35.4 | 0.00 | 0 | 2168 (48) |
| skilled | its plan | 2 | 48 | fleet | nationalist | 234 | 93.2 | 68.9 | 71.7 | 2.35 | 17 | 2143 (48) |
| skilled | its plan | 3 | 48 | fleet | nationalist | 245 | 100 | 70.5 | 74.3 | 2.79 | 23 | 2145 (48) |
| skilled | its plan | 4 | 48 | fleet | nationalist | 248 | 103 | 70.6 | 74.5 | 3.00 | 8 | 2145 (48) |
| skilled | Fleet throughout | 1 | 48 | fleet | nationalist | 134 | 45.1 | 50.0 | 39.0 | 0.00 | 0 | 2169 (48) |
| skilled | Fleet throughout | 2 | 48 | fleet | nationalist | 221 | 88.4 | 68.2 | 64.9 | 2.02 | 3 | 2143 (48) |
| skilled | Fleet throughout | 3 | 48 | fleet | nationalist | 247 | 105 | 70.3 | 71.6 | 2.90 | 40 | 2144 (48) |
| skilled | Fleet throughout | 4 | 48 | fleet | nationalist | 248 | 105 | 70.2 | 72.4 | 2.98 | 5 | 2144 (48) |

## Balance suggestions

Suggestions only: nothing here is changed. Strongest first.

1. **Ships cheaper: a light 60,000 → 53,000 credits, a heavy 180,000 → 159,000, goods in step.** Today 5 of 48 medium careers have a first win by timeline 4, where the design wants about half (question 4).
   It should move medium's first win to timeline 4, and skilled's more often to timeline 2.
   *Weak play:* medium now warns Earth and plays the best of the five orders tried for it. **Sure**, to about 1,000 credits: 48 careers at each of five prices; 28 win by timeline 4 at 53,000 and 15 at 54,000.
2. **The Insight record carries more: `cortex.timeline_carry` 0.2 → 0.4.** A later timeline played for Insight costs the next Fleet timeline 29 fleet now (SE 4) and would break even (+5, SE 4), so a player ahead of the swarm could
   choose one. It isn't free: every plan starts richer, so skilled with Fleet throughout wins by timeline 2 in 14 of 24 careers in place of about 2, and Insight in timeline 1 leads by less (+4 fleet in timeline 2, SE 2, in place of +12).
   So not together with the cheaper ships without a read of both. *Weak play:* 4, 6, 10 and 20 processors and all three ideologies were tried. **Fairly sure** of the direction; 12 careers a side at each carry.
3. **The wave bonus off the credits record: `record_wave_bonus` 0.1 → 0, at least for credits.** It is why a Credits timeline never pays after the first: it earns 13% more, and two waves won add 20% to a Fleet timeline's own record. Without the bonus (on every
   record) a Credits timeline 2 costs timeline 3 nothing (+3, SE 5, in place of −16), and Fleet throughout holds about 238 in timeline 3 in place of about 250. Steepening the credits formula does nothing for it.
   *Weak play:* more growth, less growth, no science for Earth and each ideology were tried. **Fairly sure** of the cause, less of the value: 12 careers, the bonus off everywhere.
4. **A way for casual to win: each timeline that ends with wave 1 unbeaten makes the next one's wave 1 about 5% weaker, shown where its strength is** (657's suggestion, still open). Casual meets wave 1 at 0.82 of an even fight in timelines 3 and 4 and never
   better than 0.92 in 192 timelines, with no growth after timeline 3. At 5% a timeline its first wave would fall about timeline 5, and medium and skilled, who win it in timeline 2, would hardly feel it. *Weak play:* Warn Earth, which it now runs, was worth
   3 to 4 fleet. **Sure** of the plateau; the size is arithmetic, not a read.

**Left alone:** Warn Earth's own numbers. It is level for a Nationalist, strong for the others, and has closed the gap between the ideologies that 657 proposed to close with alert for every axis, so that suggestion is withdrawn.

## How it was read

- **Kept files:** conductor's `kept/helium-hustle/659_sim_players_plan_timelines/659/`. `read.py` prints the tables from them.
- **Seeds:** tuning 7815-7862; fresh 9047-9094 (orders, questions 2 to 4) and 9095-9142 (the final read).
- **A fix part way.** The diff review found that Warn Earth's forecast dropped scouts for good once the first had come, so it misjudged how fast the bar fills. The orders search, its first fresh read, the calendar arms and the arms on ideologies and knobs ran before the
  fix; both sides of each pair have the same player. Everything else ran after it. Question 1's answer moved with it: Insight first read 8 fleet weaker in timeline 3 before, level after.
- **A change after the freeze.** Skilled was frozen on Credits, then Fleet. The fixed player then read Insight first ahead on 9047-9094, and skilled was switched before its read on 9095-9142.
