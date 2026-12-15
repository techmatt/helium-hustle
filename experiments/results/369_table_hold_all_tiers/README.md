# 369: `table_hold=1` in every generalist tier (rules 138, no rules change)

Matt (Dec 14, answering 366): `table_hold=1` goes into every generalist tier. The knob's
default is now 1 (366's candidate patch, re-derived after 367's edits), so skilled, medium,
casual and the checkpoints all play with it. `strong` (the live autoplayer's default) is now
an alias of skilled, and `STRONG_KNOBS` is gone. The Act 1 checkpoints were rebuilt, but the
hold never acts in Act 1, so only their `player_code` changed. The ladder's pins moved for
medium (`author=`) and casual.

Done-when: skilled ahead of medium on timelines won on a fresh read. **Not met.**

## Fresh read: seeds 5639-5686, 48 careers, 8 timelines, at f6fcd031 (paired against medium)

| read | careers | timelines won | careers felling it | first fall (median) | waves won | strength | won paired | strength paired | ships (own) | launches | Earth Tech | ship credits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| medium | 48 | 63 of 336 | 46 | t5 | 569 | 153.2 | - | - | 14.3 (2.15) | 105 | 153k | 174k |
| skilled | 48 | 54 of 336 | 41 | t4 | 534 | 144.6 | -0.19 (0.12) | -8.57 (4.90) | 13.5 (2.56) | 105 | 144k | 182k |

## Diagnosis: tuning seeds 5471-5494, 24 careers, hold off and on (paired against skilled with the hold off)

| read | careers | timelines won | careers felling it | first fall (median) | waves won | strength | won paired | strength paired | ships (own) | launches | Earth Tech | ship credits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| skilled, hold 0 | 24 | 18 of 168 | 14 | t5.5 | 309 | 162.1 | - | - | 15.2 (2.26) | 99 | 152k | 175k |
| skilled, hold 1 | 24 | 26 of 168 | 17 | t4 | 293 | 157.1 | +0.33 (0.20) | -5.08 (6.30) | 14.9 (2.65) | 107 | 149k | 189k |
| medium, hold 0 | 24 | 23 of 168 | 21 | t6 | 296 | 155.3 | +0.21 (0.19) | -6.88 (6.84) | 14.5 (2.05) | 97 | 144k | 175k |
| medium, hold 1 | 24 | 21 of 168 | 16 | t5 | 305 | 159.6 | +0.12 (0.21) | -2.60 (6.15) | 15.0 (2.14) | 107 | 157k | 180k |

Skilled against medium: +0.21 (0.26) with the hold on both, -0.21 (0.19) with it off on both.

**Driver.** Rules 137 (367: cheap Dream and Abstract Theorems, the Theorems' growth cut,
plus the generalist's `theorems` and `dream_tool` switches) lifted both tiers about fourfold.
On rules 136, 366 had skilled felling the mothership in 11 of 48 careers and medium in 0; on
rules 138 both fell it in most careers (41 and 46 of 48). Medium's sparser looks no longer
cost it the battle. The hold still helps skilled a little (+0.33 timelines a career, about
1.6 SE). Every tier comparison sits within about 1.5 SE and changes sign between seed sets.
At this commit skilled and medium win about equally. Skilled's lead in 366 came from a run
under different rules and a different player, so it does not carry over.
Separating the tiers again would take generalist tuning, outside this item
(`questions/helium-hustle__369_table_hold_all_tiers__1`).

Script: 366's [tab.py](../366_winning_generalist/tab.py). Read outputs:
`out/keep/369_table_hold_all_tiers/`.
