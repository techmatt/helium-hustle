# 178: the Telescope sized by a strong economy, not a weak sim player

Rules revision 58. The Deep Space Telescope costs 8,000 credits, 2,000 titanium, 2,000
circuits and 3,000 science (was 500, 50, 40 and 150). Every cost is the sanity floor, because
70% of the improved skilled run's output after 1.5 is far under it on every resource.

## The floor

Twice the largest cost of each resource among Act 1's other projects (`content/projects.json`):

| Resource | Largest other Act 1 cost | Floor |
|---|---|---|
| credits | Foundation Grant 4,000 | 8,000 |
| titanium | Foundation Grant, Microwave Power 1,000 | 2,000 |
| circuits | AI Consciousness Act 1,000 | 2,000 |
| science | Research Archive 1,500 | 3,000 |

The prompt quoted 2,000 science, twice Foundation Grant's 1,000. Research Archive (1,500
science) and AI Consciousness Act (1,000 circuits) open at 1.5, inside Act 1. So the rule as
written gives a higher number, and this item took it. The shipped cost meets both readings.

## The skilled player after 1.5

- **Plan.** Each `axis_<axis>_skilled` plan has a post-1.5 phase (from `quest:qa_voice`): a
  build order of excavators, a launch pad, refineries, smelters, fabricators and ice
  extractors, three labs, Regolith Processing and Shipping Efficiency. That phase is also
  every later run's plan, because the landmark is career-wide.
- **Search.** `hh-sim search` scores the phase on what the run makes from rank 5 to its
  retirement (`search::economy`, at most `WINDOW_DAYS`). The term ranks after rank 5's days,
  so a post-1.5 phase can't trade them away. Seeds 100-103, plan-runner, rules-57 plan →
  searched plan:
  - Rationalist: 2,706 → 4,303.
  - Humanist: 5,172 → 8,670. Its rank-5 days also fell, 10,907 → 9,624.
  - Nationalist: 736 → 1,111.
  - Replayed with the final capstone rules (below), the scores are 2,865, 7,824 and 964.
    Taking circuits during the build-out costs the 1.6 window some purchases. In exchange,
    every later run funds the Telescope.
  - Search output: `search_178.txt`.
- **Capstone rules in the agent.** Each was found on a read:
  1. While the phase's build-out is short and still reaching new counts, the capstone takes
     only spare science and circuits. Before this, its credits at the cap stopped every
     purchase from 1.6 on.
  2. A build-out with no new high for 300 days stops holding the capstone back. A build
     order short of a Fabricator with no ice and no land kept the Telescope at science alone
     for 15 runs. Counting "any purchase" as progress, or any change in the count, kept the
     build-out alive: the oracle's lab options move the count.
  3. A building that eats a cost the capstone is taking pauses once the capstone needs none
     of its output. The Research Labs had eaten every circuit: 73-125 of 2,000 after 9-10
     runs.
- **Measure.** `hh-sim axes --window DAYS [--follow]` replaces 177's `produce.py`.

## Daily output after 1.5: 177's player against 178's (paired seeds 3198-3201)

Oracle, 12 cases. 177's side ran on rules 57 (`window_177_seeds3198_3201.txt`). 178's side
ran on rules 58 with the final player (`window_178_seeds3198_3201.txt`). The comparison
changes two things at once: the player and the Telescope's price. 177's windows end soon
after its cheap Telescope finishes. At the floor no window ends that way, so every window
runs to a forced retirement.

| Resource | 177 median a day | 178 median a day | 177 median window | 178 median window |
|---|---|---|---|---|
| credits | 9.32 | 11.37 | 1,368 | 3,056 |
| titanium | 0.56 | 0.55 | 94 | 141 |
| circuits | 0.50 | 0.48 | 82 | 123 |
| science | 1.33 | 1.33 | 304 | 498 |
| He-3 | 0.60 | 0.87 | 100 | 225 |

Median a day by axis, 177 → 178:

| Axis | Credits | Titanium | Circuits | Science | He-3 | Window days |
|---|---|---|---|---|---|---|
| Humanist | 12.0 → 7.0 | 0.86 → 1.42 | 0.40 → 0.67 | 1.22 → 1.11 | 1.05 → 1.77 | 187-1,600 → 2,063-2,119 |
| Rationalist | 8.2 → 11.9 | 0.56 → 0.53 | 0.50 → 0.48 | 2.02 → 1.94 | 0.60 → 0.85 | 152-242 → 239-259 |
| Nationalist | 9.3 → 15.2 | 0.50 → 0.39 | 0.50 → 0.35 | 1.31 → 1.52 | 0.30 → 0.79 | 45-59 → 53-120 |

**The daily output barely moves on two axes.** At 1.6 the run-2 base is tiny: about 1
smelter, 1 refinery, 1 fabricator, 2 labs and no pad. Run 2 pours every credit into Fund for
rank 5, so income is about 10 credits a day. Every building costs 1.5× the last of its kind.
A 250-day Rationalist window or a 50-120-day Nationalist one buys a pad, a few excavators and
a depot. The Humanist's 2,000-day windows (Dream holds boredom) are where the phase shows:
titanium and circuits up about 65%, He-3 up 70%. A strong base at 1.6 needs run 2 to build
before rank 5, and the search's rank-5-days-first order rules that out (*For Matt* in the
report).

## In-run finishes and the finishing run (fresh seeds 3202-3205)

`fresh_178_seeds3202_3205.txt`, `--window 5000 --follow`, at most 30,000 ticks.

- **In-run.** 0 of 12 cases finish within the run 1.6 opens in.
- **The funding cap.** At 30 credits and 10 of each other resource a day, the cap alone
  needs 300 days for the science and 267 for the credits.
- **Best window.** No window comes near the floor's circuits. The best on the sizing seeds
  was a Humanist window with 1,687 circuits.
- **Later runs.** All 12 finish:

| Axis | Finishing run (4 seeds) | Career tick |
|---|---|---|
| Humanist | 4, 5, 5, 5 | 7,061-8,679 |
| Rationalist | 7, 8, 9, 9 | 9,343-12,478 |
| Nationalist | 7, 9, 9, 10 | 8,674-13,588 |

Before the third capstone fix, the same seeds gave Rationalist none in 30,000 ticks and
Nationalist 1 of 4 (`out/` only).

## Parity

- **Nationalist seed 3199 (sizing).** It misses rank 5 in run 2 at 98% of the score. Its
  run 1 already differs from rules 57's (forced at day 1,185, against 1,207), although the
  Nationalist plan's pre-1.5 phases are unchanged and every agent change acts only while the
  Telescope's quest is open. The rules-57 plan on rules 58 misses the same way, so the cause
  is the oracle's rollouts on the new content. Not isolated further.
- **Nationalist fresh read.** Run 1 finishes Blueprint Archive and Lunar Cartography on 3 of
  4 seeds.

## Files

- `size.py`: an `axes --window` table's per-resource medians, 70% and the floor.
- `window_177_seeds3198_3201.txt`, `window_178_seeds3198_3201.txt`,
  `fresh_178_seeds3202_3205.txt`: the `axes` reads.
- `search_178.txt`: the three searches' heads.
