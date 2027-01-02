# 659: the orders searched, and the arms

The tuning reads behind question 1 of [the write-up](README.md). Each cell is a paired difference from Fleet throughout (SE).

## The orders searched

Skilled, 12 tuning seeds (7815-7826), 4 timelines; the last objective holds. This search and the two after it ran before the diff review fixed Warn Earth's forecast (*The fix part way*):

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

The formula arms (`--set`, 12 tuning seeds, each against Fleet throughout at the same setting):

| Setting | Timeline 2 played for | Fleet in timeline 3 | Won by 3 (Fleet throughout) |
|---|---|---|---|
| `cortex.timeline_carry` 0.4 | Insight | +5.01 (3.85) | 12 (11) of 12 |
| `cortex.timeline_carry` 0.8 | Insight | +15.2 (4.36) | 11 (12) of 12 |
| `timeline.record_credit_power` 0.7 | Credits | −18.1 (5.71) | 10 (12) of 12 |
| `timeline.record_wave_bonus` 0 | Insight | −10.1 (4.78) | 5 (9) of 12 |
| `timeline.record_wave_bonus` 0 | Credits | +3.16 (5.12) | 7 (9) of 12 |

## Each objective's ideology and knobs

Skilled, 12 tuning seeds: the objective in timeline 1, then Fleet. Timeline 2's fleet against Fleet throughout:

| Objective | Nationalist | Humanist | Rationalist | Other arms |
|---|---|---|---|---|
| Credits | +3.6 (3.6) | +4.7 (3.5) | **+10.6 (3.2)** | as a Humanist, growth counted over 120 or 30 days in place of 60, or one processor on Introspect: +3.6, +1.5, +1.6 (2.5 to 6.0) |
| Insight, 6 processors | +12.4 (3.9) | **+10.9 (3.1)** | +10.6 (4.6) | as a Humanist, at most 4: +2.6 (3.6); 10: +3.0 (4.4); 20: +1.3 (4.1) |
| Earth Tech | +2.1 (3.3) | +3.8 (3.4) | +5.2 (4.1) | with no Proving Grounds it reads the same as Credits as a Rationalist |

Bold is what is played. Insight's three ideologies can't be told apart; the Humanist made slightly the most of it (67,300 against 65,700 and 65,900).

## Tried and dropped

- **Evening out the last two runs** before the arrival, by retiring sooner from the first of them: −0.3 (2.5) and −4.3 (3.1) in timelines 2 and 3 with Insight first, −4.4 (3.5) and −0.6 (3.7) with Fleet throughout.
- **The calendar** matters as much as a record does. With the arrival moved 6 years (`timeline.arrival_year`, 24 seeds), Insight first read the same in timeline 2 and very differently in timeline 3:

  | Arrival | Insight first, timelines 2 / 3 | Credits first, timelines 2 / 3 |
  |---|---|---|
  | 2194 | +9.2 (1.4) / +5.4 (2.2) | +2.1 (2.5) / −0.6 (2.5) |
  | 2200, the game's (48 seeds) | +7.8 (2.0) / −8.4 (2.1) | +9.8 (2.5) / −0.8 (2.2) |
  | 2206 | +9.9 (3.1) / +18.7 (4.3) | +14.2 (4.6) / +10.3 (4.1) |

## Skilled on the final read's seeds alone

Insight, then Fleet, was chosen on 9047-9094. The final read's seeds, 9095-9142, are its test:

| Plays | Seeds | Fleet, timeline 1 | Fleet, timeline 2 | Fleet, timeline 3 | Fleet, timeline 4 | Won by 2 | Won by 3 | Won by 4 | First win, timelines later |
|---|---|---|---|---|---|---|---|---|---|
| Fleet throughout | 48 | 134 | 221 | 247 | 248 | 3 | 43 | 48 | – |
| Insight, Fleet | 48 | −46.6 (1.24) | +12.2 (1.67) | −2.23 (2.48) | +0.52 (1.87) | 17 (3) | 40 (43) | 48 (48) | −0.23 (0.12) |
| Credits, Fleet | 48 | −35.0 (1.21) | +3.27 (1.97) | +2.05 (2.30) | +4.29 (2.02) | 8 (3) | 44 (43) | 48 (48) | −0.12 (0.08) |

## The Earth Tech record

- **The Earth Tech record** follows the ideology: a Credits timeline 1 makes 24,500 as a Rationalist and 11,600 as the others, a base of 4.9% against 2.6%. Spending more on it (Proving Grounds, idle credits into science) made 28,800 for
  95,000 fewer credits, and the next Fleet timeline read +5 (SE 4) against +11 (SE 3). So it is part of Credits, not an objective.

## The fix part way

- **A fix part way.** The diff review found that Warn Earth's forecast dropped scouts for good once the first had come, so it misjudged how fast the bar fills. The orders search, its first fresh read, the calendar arms and the arms on ideologies and knobs ran before the
  fix; both sides of each pair have the same player. Everything else ran after it. Question 1's answer moved with it: Insight first read 8 fleet weaker in timeline 3 before, level after.
