# 659: the sim players plan across timelines

The newest full read of the sim players. Rules unchanged (revision 292). The players: [generalist.md](../../../docs/generalist.md); their plans and
Warn Earth: [generalist-plans.md](../../../docs/generalist-plans.md).

**The rules changed too since 657** (658: Warn Earth, a slower alert, flatter yards, ship prices in their rows), so no number here compares with 657's. And 665 has since taken question 4's
price (a light is 53,000 credits, here 60,000), so today's players win sooner than the final read shows.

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

Both fresh sets together, 96 careers (seeds 9047-9142), skilled. Fleet strength at wave 1, paired difference from Fleet throughout (SE). "Won by" counts careers, with Fleet throughout's on the same seeds in brackets:

| Plays | Fleet, T1 | T2 | T3 | T4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 133 | 221 | 246 | 248 | 8 | 86 | 95 | – |
| Insight, Fleet | −45.7 (0.83) | +11.9 (1.27) | −0.27 (1.76) | −1.57 (1.47) | 35 (8) | 86 (86) | 96 (95) | −0.29 (0.09) |
| Credits, Fleet | −34.2 (0.84) | +6.29 (1.50) | +4.21 (1.76) | +4.84 (1.54) | 17 (8) | 88 (86) | 96 (95) | −0.12 (0.07) |

On the final read's seeds alone (9095-9142), the choice's own test, Insight first reads −0.23 (0.12) timelines and wins by 2 in 17 careers against 3 ([orders.md](orders.md)).

Medium, 48 careers (9095-9142):

| Plays | Fleet, T1 | T2 | T3 | T4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 127 | 181 | 200 | 211 | 0 | 0 | 4 | – |
| Credits, Fleet | −28.5 (1.03) | +7.77 (2.20) | +2.97 (2.54) | +0.44 (2.43) | 0 (0) | 0 (0) | 3 (4) | +0.02 (0.05) |

### The orders searched

Fourteen orders for skilled and four for medium, then the best few on fresh seeds: no order with a second record timeline, or a later one, won clearly sooner. The tables, the formula arms, each
objective's ideology and knobs, and what was tried and dropped: [orders.md](orders.md).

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
- **The Earth Tech record** is part of Credits, not an objective ([orders.md](orders.md)).
- **The investment record isn't worth a plan.** At rank 5 it divides by 1.1 what funding another axis takes from that one, and the players fund one axis a timeline.

## 2. Is Warn Earth worth its processor?

**Yes for a Humanist and a Rationalist, by a lot. For a Nationalist it is nearly level, so it isn't automatic.** Skilled with Credits in timeline 1, then Fleet on each ideology, 24 seeds (9047-9070), paired with no Warn Earth (the estimate's: up to four):

| Ideology | Processors | Fleet, timeline 2 | Fleet, timeline 3 | Alert raised, timeline 2 | Bar full, timelines 2 / 3 | Won by 3, of 24 |
|---|---|---|---|---|---|---|
| Nationalist | none | 230 | 242 | 0.00 | 2160 / 2159 | 17 |
| Nationalist | one | −3.20 (3.71) | +6.52 (3.25) | 4,103 | 2145 / 2144 | 24 |
| Nationalist | two | −1.91 (2.93) | +6.72 (2.95) | 5,941 | 2140 / 2140 | 24 |
| Nationalist | the estimate's | −0.49 (2.68) | +6.93 (3.77) | 4,564 | 2143 / 2144 | 22 |
| Humanist | none | 193 | 204 | 0.00 | 2169 / 2169 | 0 |
| Humanist | one | +12.6 (3.37) | +20.2 (4.11) | 6,769 | 2162 / 2162 | 5 |
| Humanist | two | +21.5 (3.55) | +40.6 (3.92) | 9,577 | 2153 / 2150 | 17 |
| Humanist | the estimate's | +21.7 (4.15) | +50.0 (4.79) | 9,394 | 2153 / 2155 | 22 |
| Rationalist | none | 202 | 219 | 0.00 | 2168 / 2170 | 0 |
| Rationalist | one | +5.39 (1.90) | +17.0 (3.84) | 6,706 | 2162 / 2162 | 7 |
| Rationalist | two | +12.6 (3.17) | +24.9 (4.08) | 9,251 | 2154 / 2153 | 14 |
| Rationalist | the estimate's | +18.4 (2.92) | +28.5 (3.91) | 9,275 | 2154 / 2154 | 19 |

- **The estimate asks less of a Nationalist by itself:** it raises about 4,400 alert a timeline that way, the others 9,300.
- **545's early rank 3 no longer shows a gain.** A Nationalist without it, Warn Earth making up the difference, reads −0.22 (3.25) and −2.89 (3.59) fleet in timelines 2 and 3. It is kept: nothing reads better without it. With neither, it
  lost 25 fleet in timeline 2 (SE 4; tuning seeds).
- **Casual** gains a little: +2.64 (1.79) and +3.90 (2.18) fleet in timelines 2 and 3 against none.
- **No margin over break-even:** asking 1.5 times the cost gained a Nationalist about 5 fleet in timeline 2 and cost 8 to 11 in timeline 3 (tuning seeds).

## 3. How far apart are the three ideologies?

**Level by timeline 3, where they were furthest apart.** The same careers, each on its own ideology in timelines 2 and 3; differences from the Nationalist are paired:

| Ideology | Timeline | Fleet | Against the Nationalist | Own ships | Earth's yards | Launches and Drydocks | Credits k | Bar full | Won by then, of 24 |
|---|---|---|---|---|---|---|---|---|---|
| Nationalist | 2 | 229 | – | 95.1 | 68.4 | 65.8 | 1,775 | 2143 | 3 |
| Nationalist | 3 | 249 | – | 106 | 70.9 | 72.7 | 1,905 | 2144 | 22 |
| Humanist | 2 | 215 | −14.3 (3.60) | 83.0 | 67.1 | 64.9 | 1,824 | 2153 | 1 |
| Humanist | 3 | 254 | +4.44 (3.82) | 110 | 70.8 | 73.5 | 2,041 | 2155 | 22 |
| Rationalist | 2 | 221 | −8.45 (3.48) | 89.0 | 69.6 | 62.3 | 1,628 | 2154 | 1 |
| Rationalist | 3 | 248 | −1.46 (3.87) | 108 | 71.4 | 68.4 | 1,809 | 2154 | 19 |

- **Warn Earth closed the gap.** Without it no Humanist or Rationalist career won by timeline 3, against 17 of 24 Nationalists.
- In timeline 2 the Nationalist still leads, by 14 over the Humanist (SE 4) and 8 over the Rationalist (SE 4).

## 4. Which ship price?

**About 53,000 credits a light:** 28 of 48 medium careers won by timeline 4 there, 15 at 54,000. A count of 48 is good to about 3 careers (one SE), so the price to about 1,000 credits. Final players and plans, seeds 9047-9094, every ship's costs moved together (`--content-set projects.@ships.costs=xN`):

| A light / a heavy, credits | Medium won by 3, of 48 | by 4 | Medium's fleet in timeline 4 | Skilled won by 2, of 48 | by 3 |
|---|---|---|---|---|---|
| 60,000 / 180,000 (then) | 2 | 5 | 211 | 18 | 46 |
| 56,000 / 168,000 | 3 | 10 | +10.8 (1.90) | 32 | 47 |
| 54,000 / 162,000 | 8 | 15 | +13.6 (1.83) | 36 | 48 |
| 53,000 / 159,000 | 12 | 28 | +19.6 (1.48) | not read | not read |
| 52,000 / 156,000 | 12 | 29 | +18.9 (1.70) | 43 | 48 |

Skilled's side wasn't read at 53,000, nor at any price but today's past timeline 3, by which nearly all have won. No skilled career won timeline 1's wave 1 at 60,000, 56,000 or 52,000, flying in timeline 1 (48 at each; the best met it at 0.97 of an even fight). Its plan builds no ships then, so it can't.

## The final read

Commit 2852c24872, fresh seeds 9095-9142, 48 careers a side, 4 timelines. Casual has no plan, so its one side is both.

### The tiers

| Timeline | Medium over casual, fleet | Skilled over medium, fleet | First wins by then, casual, medium, skilled |
|---|---|---|---|
| 1 | +11.1 (1.41) | −11.3 (0.41) | 0, 0, 0 |
| 2 | +67.3 (2.34) | +45.3 (2.41) | 0, 0, 17 |
| 3 | +76.3 (2.48) | +41.8 (2.64) | 0, 0, 40 |
| 4 | +83.7 (1.92) | +36.9 (2.07) | 0, 3, 48 |

- **In the Fleet timelines the three are in order** by fleet, each step past 14 SE. Skilled leads in first wins.
- **Medium and casual aren't parted by first wins** before timeline 4, where medium has 3 and casual none: at 60,000 a light a win is out of both's reach (question 4).
- In timeline 1 skilled has less fleet than medium, by choice: Insight's processors come out of launches.

### Every timeline

T: timeline; N, H, R: the ideology, and the objective where it isn't Fleet. Credits ×, Insight at start and Base % (Earth Tech control's base) are what the records give as the timeline starts. Fleet is its
strength at wave 1, then its parts: own ships, Earth's yards, launches and Drydocks. First wins are careers of 48; the alert bar filled in every career.

| Tier, plays | T | Ideology | Credits k | Insight kept | Earth Tech | Talents | Days a run | Credits × | Insight at start | Base % | Fleet | Own | Yards | Launches | Waves won | First wins | Bar full |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| casual | 1 | N | 408 | 11,642 | 30,010 | 6.73 | 2,668 | 1.00 | 0.00 | – | 87.8 | 9.99 | 51.9 | 25.9 | 0.00 | 0 | 2169 |
| casual | 2 | N | 592 | 14,114 | 32,206 | 7.02 | 3,865 | 1.13 | 2,328 | 5.76 | 121 | 15.2 | 67.9 | 38.0 | 0.00 | 0 | 2148 |
| casual | 3 | N | 616 | 14,571 | 32,266 | 7.02 | 4,091 | 1.16 | 2,823 | 6.21 | 127 | 18.0 | 69.3 | 39.6 | 0.00 | 0 | 2146 |
| casual | 4 | N | 617 | 14,571 | 32,607 | 7.04 | 4,090 | 1.16 | 2,937 | 6.36 | 128 | 18.2 | 69.9 | 39.8 | 0.00 | 0 | 2146 |
| medium, its plan | 1 | credits, R | 975 | 17,839 | 28,502 | 7.65 | 4,001 | 1.00 | 0.00 | – | 98.9 | 0.00 | 53.6 | 45.3 | 0.00 | 0 | 2169 |
| medium, its plan | 2 | N | 1,560 | 21,488 | 7,750 | 8.10 | 4,799 | 1.27 | 3,568 | 5.51 | 188 | 60.3 | 69.4 | 58.8 | 1.25 | 0 | 2148 |
| medium, its plan | 3 | N | 1,702 | 24,854 | 6,023 | 8.69 | 4,832 | 1.36 | 4,848 | 5.51 | 203 | 70.1 | 69.6 | 63.5 | 1.67 | 0 | 2146 |
| medium, its plan | 4 | N | 1,783 | 25,165 | 5,694 | 8.88 | 4,881 | 1.39 | 5,855 | 5.51 | 211 | 74.4 | 70.2 | 66.8 | 1.96 | 3 | 2146 |
| medium, all Fleet | 1 | N | 894 | 17,862 | 12,342 | 7.81 | 3,980 | 1.00 | 0.00 | – | 127 | 36.0 | 50.9 | 40.4 | 0.00 | 0 | 2169 |
| medium, all Fleet | 2 | N | 1,497 | 20,707 | 8,500 | 8.02 | 4,808 | 1.25 | 3,572 | 2.74 | 181 | 54.2 | 69.0 | 57.5 | 1.00 | 0 | 2149 |
| medium, all Fleet | 3 | N | 1,719 | 25,060 | 6,385 | 8.75 | 4,838 | 1.35 | 4,563 | 2.75 | 200 | 67.4 | 69.5 | 63.4 | 1.62 | 0 | 2146 |
| medium, all Fleet | 4 | N | 1,828 | 25,759 | 5,721 | 8.92 | 4,860 | 1.40 | 5,851 | 2.75 | 211 | 74.0 | 70.0 | 66.9 | 1.90 | 4 | 2144 |
| skilled, its plan | 1 | insight, H | 730 | 68,323 | 11,596 | 10.8 | 3,392 | 1.00 | 0.00 | – | 87.6 | 0.00 | 52.1 | 35.4 | 0.00 | 0 | 2168 |
| skilled, its plan | 2 | N | 1,804 | 21,722 | 5,110 | 9.00 | 4,750 | 1.21 | 13,665 | 2.59 | 234 | 93.2 | 68.9 | 71.7 | 2.35 | 17 | 2143 |
| skilled, its plan | 3 | N | 1,968 | 32,858 | 3,766 | 9.96 | 5,313 | 1.46 | 13,665 | 2.59 | 245 | 100 | 70.5 | 74.3 | 2.79 | 23 | 2145 |
| skilled, its plan | 4 | N | 1,968 | 33,411 | 3,555 | 9.90 | 5,318 | 1.47 | 13,665 | 2.59 | 248 | 103 | 70.6 | 74.5 | 3.00 | 8 | 2145 |
| skilled, all Fleet | 1 | N | 859 | 22,396 | 10,132 | 8.00 | 3,797 | 1.00 | 0.00 | – | 134 | 45.1 | 50.0 | 39.0 | 0.00 | 0 | 2169 |
| skilled, all Fleet | 2 | N | 1,683 | 31,500 | 4,398 | 9.00 | 5,022 | 1.24 | 4,479 | 2.30 | 221 | 88.4 | 68.2 | 64.9 | 2.02 | 3 | 2143 |
| skilled, all Fleet | 3 | N | 1,805 | 32,066 | 3,789 | 9.04 | 5,057 | 1.42 | 7,575 | 2.30 | 247 | 105 | 70.3 | 71.6 | 2.90 | 40 | 2144 |
| skilled, all Fleet | 4 | N | 1,849 | 32,848 | 3,560 | 9.12 | 5,076 | 1.44 | 8,298 | 2.30 | 248 | 105 | 70.2 | 72.4 | 2.98 | 5 | 2144 |

## Balance suggestions

Suggestions only: nothing here is changed. Strongest first. 2 and 3 are Matt's calls, left.

1. **Ships cheaper:** taken by 665, at question 4's 53,000.
2. **The Insight record carries more: `cortex.timeline_carry` 0.2 → 0.4.** A later Insight timeline would break even (+5 fleet in the next, SE 4) in place of costing 29. It isn't free: skilled with Fleet throughout
   then wins by timeline 2 in 14 of 24 careers in place of about 2. Not together with the cheaper ships without a read of both. **Fairly sure** of the direction; 12 careers a side.
3. **The wave bonus off the credits record: `record_wave_bonus` 0.1 → 0.** It is why a Credits timeline never pays after the first; without it one costs timeline 3 nothing (+3, SE 5, in place of −16).
   **Fairly sure** of the cause, less of the value: 12 careers, the bonus off on every record.
4. **A way for casual to win: each timeline that ends with wave 1 unbeaten makes the next one's wave 1 about 5% weaker, shown where its strength is** (657's, still open). Casual meets wave 1 at 0.82 of an even
   fight in timelines 3 and 4, never better than 0.92 in 192 timelines. At 5% a timeline its first win over a wave would fall about timeline 5. **Sure** of the plateau; the size is arithmetic, not a read.

**Left alone:** Warn Earth's own numbers.

## How it was read

- **Kept files:** conductor's `kept/helium-hustle/659_sim_players_plan_timelines/659/`. `read.py` prints the tables from them (the last one as three).
- **Seeds:** tuning 7815-7862; fresh 9047-9094 (orders, questions 2 to 4) and 9095-9142 (the final read).
- **A fix part way** to Warn Earth's forecast: the orders search, and so the table under *Why no record timeline pays*, ran before it, the rest here after it ([orders.md](orders.md), *The fix part way*).
- **A change after the freeze.** Skilled was frozen on Credits, then Fleet. The fixed player then read Insight first ahead on 9047-9094, and skilled was switched before its read on 9095-9142.
