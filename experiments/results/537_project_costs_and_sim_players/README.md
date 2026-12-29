# 537: dearer projects, the sim players brought up to date, and a cost proposal

Rules revision 232. How the players now choose projects: [docs/generalist-projects.md](../../../docs/generalist-projects.md).
Credits in thousands (k); SE in brackets; "fleet" is fleet strength at the arrival. *Proposed costs* is
537's proposal, not the game: Matt's rulings on it are [538](../538_project_costs_round_2/README.md) (revision 233) and
[539](../539_starter_projects_to_6k/README.md) (revision 234).

- `use.py`, `worth.py`, `proposed.py`, `act1.py`: the reads; `arms.py`: what they share. `use.txt`, `worth.txt`: their full tables.
- Tuning seeds 6657-6680. Fresh: 7109-7156 (the tiers) and 7109-7120 of them (every project read, 12 careers an arm).

## Proposed costs

"Start" and "third" are the credits a project adds to the timeline when it is bought as soon as it opens, or a third of the way in,
against never. A project's own credits still have to come off that; the goods it took were not launched, so they are already in it.
Timelines 2 and 3 (t2, t3). SE is mostly 10-40k: a gap under 40k is not a finding.

| Project | Cost now | Proposed | Days to fund, now and proposed | What it returned | Verdict and reasoning |
|---|---|---|---|---|---|
| Foundation Grant | 6,000 credits, 4,000 energy, 500 titanium | **40,000 credits**, rest as now, **and one free Solar Panel, not three** | 150, 1,000 | skilled +368k t2, +374k t3; medium +242k, +331k | **Always taken; no price fixes it.** Three free panels alone return as much as the whole Grant: free copies don't raise the ×1.5 price of the next one. At 40,000 with all three panels skilled still nets +242k and +354k. With one panel at 40,000 it nets +38k (t2) and +75k (t3) from the start, +30k and +58k from a third: paid back in 2-3 runs |
| Lunar Cartography | 8,000 credits, 4,000 regolith, 500 propellant | cost as now, **reward: Excavators, Ice Extractors and Refineries make 10% more** | 300 | skilled −76k t2, +50k t3; medium −57k, −32k | **Never worth it; the reward is the problem.** Land costs ×1.5 a purchase, so 15% off is worth 0.4 of one purchase a run: 1k a timeline to casual, 11k to skilled. 15 free land a run did no better (−83k, +57k). 10% more digging: skilled −66k t2, +100k t3; medium −37k, +26k |
| Blueprint Archive | 6,000 credits, 1,000 science | **12,000 credits**, rest as now | 150, 300 | skilled +114k t2, −12k t3; medium +23k, +25k and +82, +127 fleet | **Taken early by everyone, worth nothing late.** At 12,000 skilled nets +77k (t2) and +48k (t3) |
| Research Archive | 20,000 credits, 1,000 science, 2,000 ice | **45,000 credits, 2,000 science**, ice as now | 500, 1,125 | Rationalist t2: skilled +173k, medium +117k | **Always taken by a Rationalist.** At the new cost skilled nets +89k, medium +36k |
| Speculator Dossier | 8,000 credits, 500 science | **20,000 credits**, rest as now | 200, 500 | skilled +39k t2, +144k t3; medium +32k, +89k | **Always taken by any player past casual.** At 20,000: +22k in t2, +90k in t3; medium +4k in t2 |
| Fusion Accord (row given) | 35,000 credits, 1,500 Helium-3, 1,000 science | **100,000 credits, 3,000 Helium-3**, science as now | 875, 2,500 | skilled t3 +492k, medium +233k | **Always taken once its row is reached** (no player reached it). At 100,000: +178k net at the start, +9k from a third |
| Broadcast Tower (row given) | 40,000 credits, 2,000 circuits, 10,000 energy | **80,000 credits, 8,000 energy**, circuits as now | 1,000, 2,000 | skilled t3 +233k, medium +262k | **Always taken once its row is reached.** At 80,000: +15k net at the start, +131k from a third (SE 50k) |
| Mining Charter (row given) | 20,000 credits, 1,500 Helium-3 | **12,000 credits**, rest as now | 500, 300 | skilled t3 +36k, medium −57k | **Not worth it.** Cartography's trouble again: a quarter more land a purchase is half a purchase. At 12,000: +39k net at the start (SE 37k) |
| AI Consciousness Act | 15,000 credits, 1,000 circuits, 1,000 Helium-3 | **500 circuits**, rest as now | 375 | Humanist t2: skilled +8k and 5,800 Insight | **A real choice: Insight for goods.** Medium never finished it (0 of 12): it had paid the credits and had no circuits; 500 didn't help it. So this is no verdict for medium: the player leaves a project's goods owed once its credits are in, the stall 540 fixed for the Grant alone (546: still 3 of 4 medium careers at revision 238) |
| Market Cornering | 12,000 credits, 500 circuits | as now | 300 | skilled +17k t2, +23k t3; medium +4k, +18k | **A real choice:** about even in two runs for a player with several goods, a loss for others |
| Power Export Treaty | 20,000 credits, 8,000 energy, 500 titanium, 300 science | as now | 500 | Nationalist: skilled −4k t2, +36k t3; medium −5k, +3k | **Worth it only to skilled in t3.** No player builds spare power to sell, the build it is for |
| Deep Space Telescope | 20,000 credits, 1,000 titanium, 500 circuits, 1,000 science | as now | 500 | skilled −2k t2, +100k t3; medium −45k, −16k. 100,000 to 150,000 Earth Tech: 2 rows | **A real choice:** early for Earth Tech, not late. In Act 1 it is the quest |
| Microwave Receiver (row given) | 20,000 credits, 2,000 titanium, 1,000 circuits | as now | 500 | skilled t3 +112k, medium −20k | **A real choice:** pays skilled in t3; in t2 −29k and 63 fleet |
| Artificial Cognition | 25,000 credits, 1,000 titanium, 1,000 circuits, 2,000 science | as now | 625 | skilled +26k t2, +17k t3; medium +5k, −42k. 2,500 to 3,500 Insight, 70,000 Earth Tech (a row) | **A real choice:** Insight and Earth Tech, no credits |
| Science Institute Grant (one) | 25,000 credits, 1,000 science | as now | 625 | skilled −65k t2, +79k t3; medium −29k, +18k. 30,000 to 75,000 Earth Tech | **A real choice:** half a row to a row of Earth Tech. No player buys it unasked |
| Fringe Institute (row given) | 15,000 credits, 1,000 titanium, 800 science | as now | 375 | skilled t3 −42k, medium +7k. 390,000 Fringe points: 2 rows | **A real choice,** for a timeline aimed at Fringe. No player aims at it |
| Philanthropy Foundation (row given) | 20,000 credits, 1,000 science | as now | 500 | skilled t3 −18k, medium +24k; skilled Humanist t2 −172k | **Not judged:** no player spends much on Fund, the build it is for |
| Lasting research (row given) | 50,000 credits, 5,000 science, 2,000 circuits | as now | 1,250 | skilled t3 −2k, medium −34k. 40,000 to 60,000 Earth Tech | **Not judged:** it lasts past the timeline and the read is one timeline long |
| Swarm Jammer (row given) | 30,000 credits, 1,500 circuits, 3,000 science, 8,000 energy | as now | 750 | skilled t3 −57k and −73 fleet; medium −36k | **Never worth it; the reward is the problem.** It strips intel, and from timeline 2 every player ends with the swarm at intel rank 0. Only timeline 1 ends at rank 1.5 to 1.8, long before its row opens. Suggest a reward the arrival feels: the swarm's fire down some percent |
| Laser Uplink (row given) | 25,000 credits, 1,500 circuits, 8,000 energy | as now | 625 | skilled t3 −239k, medium −66k | **Not judged: the players use it badly.** Its doubled Cloud Compute pulls their programs off launches. They don't buy it unasked |

"Row given": no player reaches that Earth Tech row in timelines 2 or 3, so the read gives it at the timeline's start.

**Lunar Cartography in Act 1:** never bought by the players. Bought first, it makes Act 1 1,604 days longer for skilled (161) and 892 for
casual (72), 12 careers each.

### The whole table in play

Today's costs against the proposal (the two reward changes included), each player's own choices, 12 careers:

| Player | Timeline | Credits | Fleet | Projects finished |
|---|---|---|---|---|
| skilled Nationalist | 2 | 1,198k to 910k | 477 to 336 | 5.9 to 4.1 |
| skilled Nationalist | 3 | 1,559k to 1,263k | 750 to 517 | 5.9 to 4.7 |
| skilled Humanist | 2 | 1,161k to 883k | 470 to 313 | 4.7 to 3.1 |
| skilled Rationalist | 2 | 1,241k to 873k | 504 to 263 | 6.6 to 3.3 |
| medium Nationalist | 2 | 1,158k to 982k | 362 to 232 | 5.9 to 4.6 |
| medium Nationalist | 3 | 1,564k to 1,289k | 504 to 356 | 6.0 to 5.0 |
| casual Nationalist | 2 | 548k to 465k | 222 to 200 | 3.0 to 2.8 |
| casual Nationalist | 3 | 672k to 547k | 227 to 197 | 3.0 to 2.9 |

**What this read missed: timeline 1.** Every arm here starts from a career saved at timeline 2 or 3, so the proposal was never played
from a new game. 538 did, with a milder form (the Grant at 10,000 credits with Regolith and two panels, the Archive at 12,000): skilled and medium lost 187k and
188k of about 310k in timeline 1, because the two starters' credits put the first strong run past the arrival. 539 put both back to 6,000.

**This is the proposal's price: 15 to 30% of a timeline's credits.** For skilled and medium most of the timeline 2 loss is the
Grant's two panels; for casual it is the costs. With the costs alone (the Grant at 40,000 with three panels) the losses in timelines 2
and 3 were 105k and 41k for skilled, 25k and 130k for medium, 78k and 73k for casual. The players don't yet count what
Cartography's suggested reward returns, so none buys it here.

Also played and dropped: the Grant with no panel at 10,000 credits (+19k net in t2, +30k in t3; the whole table then costs
skilled 359k in timeline 2).

## All of them

One of each of the 20 costs 420,000 credits now (323,600 before 537) and 594,000 as proposed.

| Player | t1 | t2 | t3 | t4 | Finished a timeline (t1 to t4) | t2, t3 as proposed |
|---|---|---|---|---|---|---|
| skilled Nationalist | 138% | 33% | 26% | 42% | 3.9, 5.9, 6.0, 5.1 | 47%, 37% |
| skilled Humanist | 126% | 36% | 26% | 43% | 3.9, 4.5, 5.6, 4.0 | 51%, 37% |
| skilled Rationalist | 129% | 31% | 18% | 39% | 4.0, 6.8, 7.0, 5.3 | 44%, 26% |
| medium Nationalist | 138% | 35% | 26% | 39% | 3.9, 5.8, 6.0, 4.7 | 49%, 37% |
| medium Humanist | 124% | 39% | 27% | 41% | 3.9, 3.5, 4.5, 3.8 | 56%, 39% |
| medium Rationalist | 129% | 36% | 22% | 38% | 4.1, 5.5, 6.8, 5.2 | 51%, 31% |
| casual Nationalist | 314% | 77% | 63% | 64% | 4.0, 3.0, 3.0, 3.0 | 109%, 89% |

The proposed shares are on today's income; on the lower income the proposal leaves they are a fifth to a third higher. **Credits are not what keeps all 20 out of
reach.** Nine sit behind Earth Tech rows no player reaches in timelines 2 or 3 (Artificial Cognition's opens in timeline 1), and
three behind rank 5 on three different ideologies. Matt's own latest long timeline (a play log of revision 222, before 525 cut
prices by a quarter) ran at about 820,000 credits: 51% now, 72% as proposed.

## Who buys what, when

Share of 48 careers that finish it, with the median year and run (full table, every player: `use.txt`). Always 1 to 2% of a
timeline's credits each from timeline 2, 2 to 10% in timeline 1.

| Project | skilled Nationalist t2, t3 | medium Nationalist t2, t3 | casual t2, t3 |
|---|---|---|---|
| Foundation Grant | all, year 4, run 1; all, year 3, run 1 | all, year 4, run 1; all, year 3, run 1 | all, year 5, run 1; all, year 6, run 1 |
| Blueprint Archive | all, year 5, run 1; all, year 4, run 1 | all, year 4, run 1; all, year 3, run 1 | all, year 16, run 2; all, year 4, run 1 |
| Deep Space Telescope | all, year 17, run 2; all, year 25, run 2 | all, year 24, run 2; all, year 29, run 2 | all, year 35, run 3; all, year 23, run 2 |
| Market Cornering | 98%, year 24, run 2; all, year 29, run 2 | 98%, year 27, run 2; all, year 32, run 2 | none |
| Speculator Dossier | all, year 48, run 3; all, year 31, run 2 | all, year 50, run 3; all, year 28, run 2 | none |
| Lunar Cartography | 94%, year 51, run 3; 96%, year 33, run 2 | 81%, year 54, run 3; all, year 32, run 2 | none |

- The Research Archive: 98 to 100% of Rationalists from timeline 2 (year 55, run 4, then year 43, run 3). The Treaty and the Consciousness Act: no player.
- Artificial Cognition: 98 to 100% in timeline 1 (year 74, run 6; casual year 86, run 7), then almost never.
- No player finishes any of the other nine.

## Project achievements

| Entry | Aimed at | Now | As proposed |
|---|---|---|---|
| Platform Vote | timeline 2 | **Out of reach there.** One hands-free run must pay a rank-5 project whole; the cheapest is 15,000 credits with 1,000 circuits and 1,000 Helium-3. A plain program earns 6,000 to 10,000 a run and any set from timeline 2 11,000 to 18,000. The new set earns it in timeline 3 on 2 of 4 careers | 500 fewer circuits help a little. Timeline 3 is the honest aim |
| Conscience Vote | timeline 3, by 2180 | 55,000 credits for the three, 3% of a skilled timeline. The set got it on 1 of 4 careers in timeline 3 and none in timeline 4: three ranks, not the price | 80,000, 5% |
| Three Platforms | timeline 5 | 2 of 4 careers in timeline 3, none in timeline 4 | the Archive's 45,000 makes it the wall for a program: a run must hold 40 credits a day for 1,125 days |

## The players, before and after

`timelines --timelines 4 --player P --ideology A --json`, seeds 7109-7156, 48 careers a side, farmed at **f00725af** (part 1's costs, the old
players) and **c6ed4cfb** (537's players). Fleet and credits are means of timelines 2-4.

| Player | Fleet before | Fleet now | Paired gain | Careers up | Credits a timeline | Timelines 2-4 won | Timeline 1 credits |
|---|---|---|---|---|---|---|---|
| skilled Nationalist | 449 | 539 | +89 (8) | 45 of 48 | 1,126k to 1,280k | 100% to 99% | 262k to 303k |
| skilled Humanist | 311 | 511 | +200 (23) | 45 of 48 | 843k to 1,248k | 57% to 94% | 261k to 332k |
| skilled Rationalist | 264 | 614 | +350 (18) | 48 of 48 | 794k to 1,583k | 46% to 99% | 257k to 326k |
| medium Nationalist | 315 | 378 | +63 (7) | 45 of 48 | 1,195k to 1,294k | 69% to 73% | 250k to 305k |
| medium Humanist | 264 | 272 | +9 (4) | 29 of 48 | 1,175k to 1,206k | 67% to 67% | 267k to 338k |
| medium Rationalist | 248 | 281 | +33 (6) | 39 of 48 | 1,129k to 1,400k | 60% to 66% | 267k to 327k |
| casual Nationalist | 178 | 224 | +45 (5) | 44 of 48 | 498k to 623k | 9% to 28% | 113k to 134k |

**Part 1's costs alone** (the old players at ddd220a6 against f00725af, same seeds): skilled Nationalist −25 fleet (6), medium −9 (5),
casual −14 (5).

### What changed since 519, and what each asked of the players

| Rules change | What the players needed |
|---|---|
| Prices ×0.75, waves every 45 days, engines slower (525); land ×1.5 (520) | nothing: they read prices, takes, engines and land off the rules |
| Projects 1.5 to 80 times dearer (537) | the judge: a project is bought by its return over the time left, or skipped. Before, a fixed list came first and the rest went cheapest first |
| Buy Power 30 for 20, the Receiver 40 for 40 (521) | the Receiver's saving counted on the power programs buy, not on all energy made |
| Theorize as the Rationalist's tool, linear ranks (521, 522) | more science work in a run, which showed the science deadlock below |
| The stipend (536), last credits to the shipyards (526, 528), variables (524, 527), achievements (532, 533, 534) | nothing in play |

- **The science deadlock** was most of the Rationalist's and Humanist's loss. A project two science short, with four
  processors, asked for less than a day's Buy Science, which rounded to none; the run then waited to its end. It hit 43% of a
  skilled Humanist's runs in timeline 2.
- **An Insight** was counted at 20 credits, now 1: Artificial Cognition was rebought every timeline for 33 fleet less.
- Tried again under these rules and left as they were: the share of Promotes and of engines, the growth pace, one to four projects
  at once for medium.

### The tiers' guard

It counted projects finished by run 3 and was red on 12 of 16 seeds, and on all four tried at part 1's commit with the old players. No
stall: casual, which counts only credits, finishes the Grant at the end of run 3, medium and skilled early in run 4.
It now counts quests done (a default; Matt's ruling to make). Red on 0 of 16, but all 16 tie, so it only catches a tier that stalls.
