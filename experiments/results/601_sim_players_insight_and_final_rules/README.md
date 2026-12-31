# 601: the sim players learn Insight and the current rules

Rules unchanged (revision 265). The players: [generalist-insight.md](../../../docs/generalist-insight.md) and the pages it links. The old
players are main's at c2545193.

- **Insight is in order** in every timeline all three play: skilled makes 31,000 to 52,000 a timeline, medium 20,000 to 32,000, casual 11,000 to 17,000 (skilled
  made the least before).
- **It repays its cost.** Skilled's fleet is 135, 203, 226 and 224 (was 126, 171, 180, 185), medium's 133, 185, 196, 197 (was 133, 174, 190, 194), casual's about 105, then 132 to 136.
- **First wins:** skilled 14 careers of 48 in timeline 2 and 43 by timeline 4 (was 1); medium 25 by timeline 6 (was 13); casual none by 8.

## The read

48 fresh seeds (7863-7910), the same for old and new players, Nationalist, farmed as `hh-sim timelines --json`: skilled over 4 timelines,
medium 6, casual 8. "old → new", means; a star marks a paired difference past 3 SE. The old players were played under this item's tables, so
both sides hold every column. A career's timelines after its second win are left out: a later act cuts their calendar short. The tables:
`read.py`, which prints every row and timeline; this page keeps the ones later work compares against. The page with all of them, each
run's play and the list of every measure that moved: `git show c3cc9654:experiments/results/601_sim_players_insight_and_final_rules/README.md`.

### Insight

(618 corrected made and kept from timeline 2 on.) Processors on Introspect are counted over the days it is open. Matt's ranges: skilled 2 to 3, medium 1 to 2, casual no more than medium.

| Tier | Timeline | Insight made | Kept | Paid to ATLAS | Processors on Introspect | Talent points | Artificial Cognition built, % |
|---|---|---|---|---|---|---|---|
| skilled | 1 | 14,528 → 30,605* | 5,598 → 21,441* | 8,929 → 9,164 | 0.94 → 2.11* | 5.10 → 8.00* | 100 → 100 |
| skilled | 2 | 15,439 → 51,680* | 8,453 → 32,644* | 6,986 → 19,036* | 0.76 → 2.14* | 6.06 → 9.00* | 0.00 → 95.8* |
| skilled | 3 | 15,585 → 51,437* | 8,444 → 31,976* | 7,141 → 19,461* | 0.75 → 2.13* | 6.04 → 9.15* | 0.00 → 91.7* |
| skilled | 4 | 14,982 → 51,907* | 8,527 → 32,406* | 6,456 → 19,500* | 0.72 → 2.15* | 6.14 → 9.22* | 0.00 → 94.6* |
| medium | 1 | 21,284 → 19,715* | 6,635 → 14,707* | 14,649 → 5,008* | 1.37 → 1.40 | 5.58 → 7.00* | 100 → 100 |
| medium | 2 | 22,281 → 28,431* | 8,977 → 21,792* | 13,305 → 6,639* | 1.07 → 1.35* | 6.02 → 8.00* | 0.00 → 0.00 |
| medium | 3 | 21,611 → 32,403* | 9,350 → 24,337* | 12,261 → 8,066* | 1.03 → 1.42* | 6.44 → 8.54* | 0.00 → 52.1* |
| medium | 6 | 21,647 → 28,896* | 9,849 → 22,022* | 11,798 → 6,875* | 1.06 → 1.36* | 6.80 → 8.53* | 0.00 → 22.5* |
| casual | 1 | 18,313 → 11,341* | 18,259 → 11,341* | 53.9 → 0.00 | 1.80 → 0.94* | 7.58 → 6.60* | 100 → 100 |
| casual | 2 | 27,210 → 16,440* | 25,580 → 16,440* | 1,630 → 0.00 | 1.65 → 0.92* | 8.71 → 7.83* | 0.00 → 0.00 |
| casual | 3 | 27,477 → 16,518* | 24,896 → 16,518* | 2,582 → 0.00* | 1.60 → 0.92* | 8.77 → 8.00* | 0.00 → 0.00 |
| casual | 8 | 26,869 → 16,614* | 22,693 → 16,614* | 4,176 → 0.00* | 1.54 → 0.92* | 8.62 → 8.00* | 0.00 → 0.00 |

### ATLAS, action by action

The price is the Insight he asks at the player's worth of an Insight, the cost what the action would take from the run unpaid; paying in full
saves 90% of it. The new players pay when that is above the price, in 99% of actions or more. A timeline from the second on:

- **Grid disruption** is nearly always paid (skilled 25.5 of 28, medium 25.2 of 27.7): it costs 5,200 to 5,800 credits against a price of 1,700 to 2,100.
- **Land tax** about three times in four by skilled (21.2 of 28.5) and two in three by medium (19.3 of 28.1): 2,700 to 2,900 against 1,500 to 1,800.
- **Lunar fracking** two in three by skilled (18.5 of 27.9), a quarter by medium (6.7 of 27.5): 2,700 to 3,400 against 1,500.
- **Share of the Insight asked that was made in time:** skilled 59%, 64% and 30%, medium 23%, 39% and 9%, in that order. Casual pays for none.

### Fleet strength in three columns

The fleet that met wave 1 and its three parts, which sum to it. The arrival often comes in a retirement's gap: ships the yards finished in it are split as the rest of theirs.
(Skilled's fourth has 37 careers. Rows left out here, above and below, among medium's timelines 4 to 6 and casual's 4 to 8, are
close to their neighbors and change no finding.)

| Tier | Timeline | Careers | Fleet at wave 1 | The player's own ships | Earth's yards | What launches and Drydocks add |
|---|---|---|---|---|---|---|
| skilled | 1 | 48 | 126 → 135* | 18.8 → 28.3* | 65.2 → 65.2 | 42.5 → 41.1 |
| skilled | 2 | 48 | 171 → 203* | 48.7 → 71.3* | 65.0 → 67.3* | 57.6 → 64.1* |
| skilled | 3 | 48 | 180 → 226* | 49.0 → 83.2* | 66.1 → 70.4* | 65.1 → 72.8* |
| skilled | 4 | 37 | 185 → 224* | 50.6 → 83.1* | 67.2 → 68.8 | 67.0 → 72.5 |
| medium | 1 | 48 | 133 → 133 | 24.7 → 27.1 | 65.2 → 64.9 | 42.8 → 40.9* |
| medium | 2 | 48 | 174 → 185* | 48.2 → 58.0* | 66.2 → 66.9 | 59.9 → 59.9 |
| medium | 3 | 48 | 190 → 196* | 52.8 → 57.1* | 69.5 → 71.3* | 67.9 → 67.3 |
| medium | 4 | 48 | 194 → 197 | 54.9 → 57.2 | 71.0 → 71.9 | 67.9 → 68.0 |
| medium | 6 | 40 | 187 → 186 | 52.7 → 54.4 | 68.5 → 67.8 | 65.4 → 63.9 |
| casual | 1 | 48 | 81.1 → 105* | 0.00 → 6.68* | 57.4 → 66.9* | 23.7 → 31.0* |
| casual | 2 | 48 | 130 → 133 | 16.3 → 19.2 | 71.4 → 69.3* | 42.1 → 44.0 |
| casual | 3 | 48 | 126 → 136* | 18.5 → 18.0 | 65.9 → 69.3* | 41.9 → 48.3* |
| casual | 8 | 48 | 129 → 134 | 18.2 → 17.2 | 66.5 → 68.4* | 44.8 → 48.2* |

### Credits, Dreams, Promotes, engines

| Tier | Timeline | Credits k | Earth Tech k | Dreams | Promotes | Engines at once | Runs |
|---|---|---|---|---|---|---|---|
| skilled | 1 | 648 → 655 | 11.5 → 8.34* | 36,942 → 24,831* | 7,974 → 6,871* | 4.88 → 3.08* | 5.00 → 5.00 |
| skilled | 2 | 1,016 → 1,180* | 4.41 → 4.85 | 42,109 → 39,188* | 10,650 → 10,183 | 5.81 → 6.27 | 4.83 → 4.31* |
| skilled | 3 | 1,105 → 1,370* | 2.88 → 5.82* | 44,634 → 39,913* | 11,551 → 10,951 | 6.25 → 7.38* | 4.77 → 4.08* |
| skilled | 4 | 1,128 → 1,368* | 3.25 → 6.02* | 45,666 → 38,385* | 11,397 → 11,021 | 6.59 → 7.22 | 4.68 → 4.11* |
| medium | 1 | 653 → 684* | 11.1 → 8.93* | 38,800 → 24,061* | 6,713 → 7,381* | 5.67 → 3.67* | 5.00 → 5.00 |
| medium | 2 | 1,058 → 1,182* | 4.67 → 4.16 | 46,011 → 39,832* | 9,923 → 10,772* | 5.79 → 5.92 | 4.35 → 4.00* |
| medium | 3 | 1,171 → 1,211 | 3.93 → 3.49 | 47,072 → 40,615* | 9,887 → 10,383 | 6.35 → 5.77* | 4.23 → 4.00* |
| casual | 1 | 370 → 401* | 19.3 → 20.8 | 14,601 → 16,070 | 0.00 → 0.00 | 0.00 → 0.00 | 6.02 → 5.25* |
| casual | 2 | 590 → 602 | 23.5 → 22.0 | 22,013 → 22,259 | 0.00 → 0.00 | 0.00 → 0.00 | 5.38 → 4.96* |
| casual | 3 | 627 → 637 | 23.8 → 21.5 | 25,662 → 24,807 | 0.00 → 0.00 | 0.00 → 0.00 | 5.12 → 4.92* |

### First wins

A readout. The design wants about timeline 2 with optimal play, 4 average, 8 casual.

| Tier | Side | Timeline won first (careers of 48) | Won by the last | Beat waves 1 / 2 / 3, by timeline |
|---|---|---|---|---|
| skilled | old | 1 in 4 | 1 | 0/0/0; 48/32/0; 48/36/0; 48/45/1 |
| skilled | new | 14 in 2, 21 in 3, 8 in 4 | 43 | 0/0/0; 48/47/14; 48/48/32; 35/35/29 |
| medium | old | 5 in 3, 3 in 4, 3 in 5, 2 in 6 | 13 | 0/0/0; 48/35/0; 48/46/5; 48/48/4; 46/46/4; 45/44/3 |
| medium | new | 7 in 3, 3 in 4, 8 in 5, 7 in 6 | 25 | 0/0/0; 48/47/0; 48/48/7; 48/47/8; 42/42/9; 39/39/10 |
| casual | old | none | 0 | 0/0/0; 35/0/0; 25/0/0; 32/0/0; 22/0/0; 27/0/0; 33/0/0; 31/0/0 |
| casual | new | none | 0 | 0/0/0; 42/1/0; 42/0/0; 39/0/0; 40/0/0; 38/0/0; 34/0/0; 42/0/0 |

### Skilled as Humanist and Rationalist

24 of the seeds, 3 timelines, old → new.

| Axis | Timeline | Fleet at wave 1 | The player's own ships | Insight made | Processors on Introspect | Credits k | Beat waves 1 / 2 / 3, of 24 |
|---|---|---|---|---|---|---|---|
| humanist | 1 | 138 → 141 | 22.2 → 29.8* | 27,183 → 30,912* | 1.77 → 2.16* | 881 → 874 | 0/0/0 → 0/0/0 |
| humanist | 2 | 158 → 167* | 42.1 → 50.0* | 29,554 → 39,658* | 1.62 → 2.10* | 1,179 → 1,266* | 22/3/0 → 24/4/0 |
| humanist | 3 | 164 → 188* | 45.1 → 64.8* | 30,870 → 50,918* | 1.66 → 2.25* | 1,247 → 1,484* | 23/6/0 → 24/11/0 |
| rationalist | 1 | 139 → 134 | 22.9 → 24.4 | 22,499 → 28,573* | 1.58 → 2.15* | 925 → 850 | 0/0/0 → 0/0/0 |
| rationalist | 2 | 166 → 167 | 46.8 → 50.1 | 26,340 → 37,081* | 1.48 → 2.07* | 1,284 → 1,276 | 22/2/0 → 24/7/0 |
| rationalist | 3 | 173 → 189* | 49.9 → 62.2* | 24,707 → 46,611* | 1.37 → 2.22* | 1,391 → 1,496 | 23/11/0 → 24/12/0 |

## Against Matt's play

His timeline 1, from the Dec 30 play log (`playlog_runs.py`; before 598 to 600, so ships and points cost other prices and his timeline was 100 years). His run 1 was Act 1.

| Run | Days | Credits k | Launches | Research | Insight, start to end | A day, last 1,000 days | Processors at the end | Daydreaming researched | Boredom under 100 until day | Best rank | Buildings |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 2,013 | 32 | 30 | 8 | 0 to 0 | 0.0 | 3 | 1805 | 240 | humanist 0 | 49 |
| 3 | 2,501 | 44 | 46 | 6 | 0 to 399 | 0.4 | 7 | 919 | 2,030 | humanist 5 | 53 |
| 4 | 4,284 | 72 | 79 | 7 | 401 to 26,126 | 8.2 | 10 | 867 | 3,530 | humanist 5 | 64 |
| 5 | 4,301 | 83 | 82 | 7 | 26,169 to 48,115 | 8.4 | 10 | 847 | 3,540 | humanist 5 | 64 |
| 6 | 4,301 | 83 | 82 | 7 | 48,115 to 69,883 | 8.1 | 10 | 847 | 3,540 | humanist 5 | 64 |

Skilled's, over its five runs (new players, mean of 48): 1,959, 1,982, 4,460, 5,651 and 3,396 days (the arrival ends the last); 24, 29, 155, 255 and 191 thousand credits;
0, 0, 1.6, 1.9 and 1.8 processors on Introspect over each run's days.

- **Early runs.** Run lengths are now near his. The second was 1,607 days with the old players because they never dreamed: the boredom tool was
  off while a project was the objective, and Daydreaming's 1,500 science was priced even when already on hand. Skilled still dreams little
  there (0.24 a day): a Dream takes 5 energy, 10 credits, in a run that earns 15 a day.
- **Where skilled still falls short: Insight.** It keeps 21,400 by the end of timeline 1, he 69,900. He made about 8 a day in his last three
  runs; a processor of skilled's makes 1.25 a day, so that would take six or seven, above the 2 to 3 he set for the tier. ATLAS took 9,200
  of skilled's 30,600.
- **Processors come later.** He had 9 or 10 by day 1,600 of his run 4. Skilled had 2 until past day 2,000 of the run it compares with and 10 by day 3,000 (one career, seed 7815).
- **Dream.** He held boredom near 0 for about 3,500 days with four Meditation Gardens and Humanist rank 5. Skilled plays as a Nationalist, and dreams about two processors' worth.
- **What skilled does better:** 656,000 credits in the timeline against his 314,000, and 556 launches against 319.

## The parts, read separately

Seeds 7815-7838 (spent), medium and skilled over 3 timelines, 24 careers an arm. Strength in timelines 1 / 2 / 3; SE about 1.5. Each row changes one thing against the row
it names, on the tree of its time.

| Part | Medium | Skilled | Kept |
|---|---|---|---|
| Old players | 133 / 175 / 190 | 124 / 171 / 184 | |
| ATLAS: by estimate, against never paying | 178, 190 against 184, 187 (2, 3) | 193, 209 against 191, 204 (2, 3) | by estimate |
| ATLAS: always paying, against never (energy at 1) | | 177 against 193 (3) | no: the old ruling was the worst choice |
| Introspect: skilled at 3 processors against 2 | | +10 / +6 (2, 3) | 3 |
| Introspect: medium at 2 at most, against 1 | 178 / 190 against 181 / 195 (2, 3), under 3 SE | | 2 at most: Matt's 1 to 2, the second only when it pays |
| `days_left` averaged, against one look's reading | level | +8 (2) | averaged |
| The calendar from the timeline's first day | level | level | yes |
| Energy at 2 credits everywhere (585 said 1), against 1 and 1.5 | 190 against 182 and 185 (3) | 209 against 199 and 201 (3) | 2 |
| Energy at 3 | 19 of 24 careers stuck in Act 1 | | no |
| Science on hand free of price | 132 / 185 / 195 against 132 / 181 / 195 | 128 / 201 / 226 against 131 / 189 / 210 | yes |
| Dream's energy free while the store overflows, on top of that | 131 / 180 / 188 | 132 / 186 / 214 | no: run 2 lasts 2,350 days, but the fleets lose more |
| Boredom priced half as high again | 137 / 181 / 188 | 131 / 197 / 215 | no |

**What a talent point returns.** With points at a fifth of their price (12 seeds, 3 timelines), one more point was worth 3 to 4% of credits for casual and medium and about 9% for
skilled, between 6 and 10 points. The players use one number, 6%. An Insight then counts about 3 credits for skilled and 4 for
medium over a timeline (the price under *ATLAS*; it was 1).

**Promote** (586: 1.5% each, Trade Promotion 1,000 science) pays: medium buys Trade Promotion in 71 to 91% of its runs, skilled in 71 to 87%. Against
themselves not knowing it (`trade=0`, 24 of the read's seeds; SE in brackets), it brings medium 103 (10) / 178 (11) / 96 (13) thousand credits more in
timelines 1 / 2 / 3 and a fleet no different, skilled 53 (10) / 140 (19) / 188 (16) thousand more and a fleet 4 (1.5) less, 6 (2) more and 16 (3) more.

**Big Launch** isn't aimed for: its reward is 300 to 500 credits a run, less than the Promotes that hold a good at 110%. It completes on the way in
1 of 24 skilled careers in 3 timelines.

## Three levers, roughly

24 of the read's seeds, new players, each lever alone (`levers.py` writes the configs), careers ended at their first win. Rough: SE is about 2 careers.

| Lever | skilled, first won in timeline 1 / 2 / 3 / not by 3 | medium, 1 / 2 / 3 / 4 / 5 / not by 5 | casual, 1 to 8 / not by 8 |
|---|---|---|---|
| Shipped | 0 / 7 / 9 / 8 | 0 / 0 / 3 / 3 / 4 / 14 | 0 / 0 / 0 / 0 / 0 / 0 / 0 / 0 / 24 |
| Earth's yards x1.1 | 0 / 17 / 5 / 2 | 0 / 5 / 14 / 4 / 1 / 0 |  |
| x1.25 | 0 / 18 / 6 / 0 | 0 / 21 / 3 / 0 / 0 / 0 |  |
| x1.4 |  |  | 0 / 0 / 2 / 0 / 5 / 1 / 0 / 0 / 16 |
| x1.6 |  |  | 0 / 11 / 8 / 3 / 2 / 0 / 0 / 0 / 0 |
| Ship price x0.88 | 0 / 15 / 8 / 1 | 0 / 1 / 7 / 6 / 7 / 3 |  |
| x0.7 | 0 / 23 / 1 / 0 | 0 / 16 / 7 / 1 / 0 / 0 |  |
| x0.4 |  |  | 0 / 0 / 1 / 0 / 0 / 2 / 1 / 3 / 17 |
| Waves x0.93 | 0 / 16 / 7 / 1 | 0 / 6 / 9 / 6 / 1 / 2 |  |
| x0.85 | 0 / 20 / 4 / 0 | 0 / 20 / 3 / 1 / 0 / 0 |  |
| x0.75 |  |  | 0 / 0 / 4 / 1 / 2 / 1 / 1 / 0 / 15 |
| x0.65 |  |  | 0 / 9 / 6 / 3 / 3 / 0 / 0 / 2 / 1 |

The timeline by which half the careers have won, against the design's 2, 4 and 8:

- **Ship price about x0.88** meets the first two: skilled in timeline 2, medium in 4.
- **Yard output** x1.1 or **waves** x0.93 bring skilled to 2 and medium to 3.
- **No single lever also meets casual's 8.** Casual needs yards at about x1.45 or waves at about x0.72, where medium already wins in timeline 2. Its ships are few, so
  a price of x0.4 brings only 7 of 24 by timeline 8.
