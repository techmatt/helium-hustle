# 532: the hands-free entries' numbers

Rules: [docs/rules/achievements.md](../../../docs/rules/achievements.md). Revision 228.

## Hands-free runs

Each number comes from one plain program per entry; the programs, what each reaches on seeds 1-6 and
the goal set from it: [configs/sim/achievements/README.md](../../../configs/sim/achievements/README.md).
What a first draft got wrong, all of it something a new player would meet:

- One processor runs one line a day, so a loop of eight short lines spends most days on checks and
  failed lines. Long counts (`20x sell cloud compute`) and `until done` cut that: the first pad went
  from about day 800 to about day 300.
- A panel costs titanium, so an opening that never buys any stops at one panel.
- `buy propellant` with no credits stalls the pad for good unless the loop sells compute first.
- With one Depot the fourth pad and the seventh panel cost more titanium than there is room for.
- A plain program can't use a second Data Center: its processor starts unassigned, and
  `assign processors` is Metaprogramming's.

## Hands-free timelines

The shipped set (`configs/sim/handsfree/`), `handsfree --timelines 8 --json`, fresh seeds 7089-7100, 96
timelines, none won. What a timeline made (Insight less what it started with), median:

| Timeline | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | All |
|---|---|---|---|---|---|---|---|---|---|
| Credits | 232,135 | 377,776 | 398,950 | 400,789 | 413,588 | 418,554 | 417,048 | 418,663 | 405,697 |
| Insight | 5,028 | 5,844 | 6,339 | 6,332 | 6,524 | 6,634 | 6,679 | 5,968 | 6,284 |

Goals: 400,000 credits (54 of the 96 timelines) and 6,000 Insight (57 of 96, every career in some
timeline).

The other four, on seeds 1-6 over 4 timelines (the shipped set on 7089-7100 over 8):

| Entry | Earned by | If none, what stops it |
|---|---|---|
| Three Platforms | `two_minds`, 5 careers of 6, in timeline 3 or 4 | |
| Unmanned Defense | the shipped set, 12 of 12, mostly in timeline 2 | |
| Balancing Act | none; `two_minds` holds rank 2 in all three | A Fund gives its own faction 1 and takes 0.5 from each other one, so funding all three evenly gains nothing. Only bonuses to a faction's gains or cuts to the penalty move the three up together. |
| Long Research | none; `broad_front` and `twin_capstones` reach row 5 of 10 or 11 by timeline 4 | Rows are 83,333 points apart, so a last row takes 833,000 or more; the best track there has about 453,000. |

Conscience Vote by 2150: `two_minds`, 2 careers of 6 (timelines 3 and 4).

`check.mjs`: the page check.
