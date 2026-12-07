# Ideology (module `ideology`, variant `geometric`)

Three Earth factions, Nationalist, Humanist and Rationalist, each an axis with a score. The
player pushes scores with the Fund commands, and only with them (Matt, 242: using an axis's
boredom tool moves no score); each whole rank on an axis raises its one modifier, and a major rank switches on a
discrete effect. A retirement carries
the scores into the next run, decayed through the retirement gap. Funding
happens when a program runs a Fund command; the career's bests are tracked at the end of
[the day](README.md#the-day).

## Rules

**Fund.** One execution of Fund *axis* adds `fund_push` to that axis (times
its axis's growth key: `nationalist_growth_mult`, ×1.1 while the Deep Space Telescope counts as
completed, [projects.md](projects.md), or `humanist_growth_mult`, `rationalist_growth_mult`,
whose only sources are Cortex talents, [cortex.md](cortex.md), *Effects*; then times
`ideology_gain_mult`, achievements row 1's ×1.1, [achievements.md](achievements.md)) and takes
`fund_push × fund_cross_penalty × ideology_cross_mult` (Unity, Society's Earth Tech capstone, ×0.5 while held since 271; a Cortex Theorem) from each of the other two (+1 / −0.5 / −0.5 at baseline),
each times its own timeline-record factor, `1 / (1 + record_cross_per_rank × rank)` (1 before
the first timeline's end; [timeline.md](timeline.md), *Timeline records*). A Fund's push also
counts as that axis's investment this timeline (from the reveal: none in Act 1),
the record's measure (`Timeline.invested`).
Scores are unbounded either way and may go negative. A Fund command is an effect command: it
runs only if its full cost can be paid ([commands.md](commands.md)).

**Ranks.** Rank *n* costs `rank_base_score × rank_growth^(n−1)` score, so the score that
reaches rank *n* is

```
score_for_rank(n) = rank_base_score × (rank_growth^n − 1) / (rank_growth − 1)
```

with the power exact (`Fx::pow_int`, [README.md](README.md)), then rounded to `rank_figures`
significant figures, halves up (`Fx::round_sig`; Matt, 131): ranks 1-5 at 39 / 96 / 180 /
310 / 510 at baseline (Matt, 245: 30% under the earlier 55 / 140 / 260 / 450 / 730). An axis's rank is the highest whole *n* (at
most `max_rank`) with `score_for_rank(n) <= |score|`, negated for a negative score. A rank
too costly to represent is never reached.

**The modifier.** Each axis has one modifier, `m = rank_multiplier ^ r` with `r` its current
rank (exact, `Fx::pow_int`, floored to 10^-6 and at least 10^-6): ×1.1 per rank at baseline,
so a negative rank gives `m` below 1, never zero. The Ideologies card shows each axis's ×m and, in words, what it gives now; Details lists
every effect below in force, with its formula (`view.ideology_effects`, 242).
It does exactly two things, and nothing else scales by it (not energy, general output or
upkeep; a positive Humanist rank also raises Insight's yield, by its own param, not by `m`:
[cortex.md](cortex.md)):

| Axis | Tagged buildings, price ÷m ([buildings.md](buildings.md)) | Boredom tool, effect ×m |
|---|---|---|
| Nationalist | Recreation Dome, Launch Pad, Arbitrage Engine | Recreation Dome: boredom cap ([boredom.md](boredom.md)) |
| Humanist | Data Center, Battery | Dream relief ([dream.md](dream.md)) |
| Rationalist | Research Lab, Fabricator | Theorize relief ([commands.md](commands.md)) |

A building is tagged by its content `ideology` field: the next copy's whole price (every
resource, never land) is ÷m, then rounded to whole units, halves up (Matt, 131: what's shown
is what's charged); copies already built are unaffected. Boredom tool effects (×m) stay exact
and round only for display. A command's `ideology`
field names the axis whose boredom tool it is. Using a tool (a Dome purchase, a Dream or
Theorize execution) moves no score: 129's nudges were removed in 242 (Matt; back, they would
be a talent).

**Major ranks** (draft, 049; placeholder effects, [../arc.md](../arc.md)). While an axis's
current rank is at least `major_rank` (5), its major effect is on:

| Axis | Major effect |
|---|---|
| Nationalist | none: open (162 removed burst cancellation, which Matt never approved) |
| Humanist | Dream costs only its energy, no He-3 ([dream.md](dream.md)) |
| Rationalist | none for now (130: the earlier-run free research was never approved, Matt) |

Only the first major rank is built; the ranks between raise `m` as above.

**Career bests.** At the end of each tick, and as a run closes (134: a score moved between days, then
Retire), each axis's best rank and best score in the career are raised to the current ones (they start at 0, so a negative axis leaves them at 0).
Despite the name they are a timeline's: a timeline's end clears them (`timeline::end_timeline`).
Three `timeline` (global) projects open on the best rank (rank 5 on an axis opens its
project for the timeline, funded at rank 2 or more: [projects.md](projects.md)), and side quest 1.d Friends Everywhere needs a best rank of 5
on each axis, so separate runs can reach it ([events.md](events.md)). Quest 1.5 Friends in High Places reads
this run's rank instead: 5 on any axis.

**Carried scores and the gap.** A retirement keeps the run's scores in the career. Through
the retirement gap's `gap_days` days ([career.md](career.md)) each is multiplied each day by
`0.5^(1 / (half_life_days × ideology_half_life_mult))` (fractional, through `libm`, floored
to 10^-6): proportional decay toward 0, one half-life for all three axes. The modifier is
side quest 1.d Friends Everywhere's reward (×2 once it is completed). The Cortex's
`ideology_gap_decay_mult` then scales the day's loss, 1 minus that factor. A new run starts
each axis at its carried score.
A run keeps `0.5^(gap_days / half-life)` of the last run's scores (more with Friends
Everywhere or the Cortex's decay talent).
Run 1, and the first run after a timeline's end (the career resets), start every axis at 0.

## Actions

None directly. Funding is a command run by programs: Fund Nationalists, Fund Humanists and
Fund Rationalists (`content/commands.json`, 2 energy and 5 credits each), which need the
Geopolitical Intelligence research.

## Params

<!-- params:ideology -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `rank_base_score` | 38.5 | 0.000001 to 1000000 | Score rank 1 costs, before rounding to `rank_figures`. |
| `rank_growth` | 1.5 | 1.000001 to 10 | Each rank costs this times the one before. |
| `rank_figures` | 2 | 1 to 18 | Significant figures each rank's score threshold rounds to. |
| `max_rank` | 1000 | 1 to 1000 | Highest rank either way. |
| `fund_push` | 1 | 0 to 1000 | Score a Fund command adds to its axis. |
| `fund_cross_penalty` | 0.5 | 0 to 10 | Fraction of the push taken from each other axis. |
| `rank_multiplier` | 1.1 | 1 to 10 | An axis's modifier m is this to the power of its rank: tagged buildings cost ÷m, its boredom tool works ×m. |
| `major_rank` | 5 | 1 to 1000 | The first major rank: at or past it an axis's discrete major effect is on. |
| `half_life_days` | 365 | 1 to 1000000 | Days of the retirement gap that halve every score (proportional decay toward 0). |
<!-- /params -->

## Content

The three axes are fixed ids in code (`content::AXES`), named by content rows:
`content/commands.json` `fund` effects and `ideology` (Dream, Theorize);
`content/buildings.json` `ideology` (tagged buildings); `content/projects.json` `ideology_rank` unlocks; `content/events.json`
`ideology_rank_any` (1.5) and `ideology_rank_each` (1.d) conditions and the `ideologies`
panel (Political Currents event).
The major effects are code, each at its rule's one home.

## Port notes

- Conflict: ranks. The handoffs make rank *n* cost 100 × 1.5^(n−1) (a geometric series); the
  data has `rank_thresholds` 70/175/333/570/925. The engine is geometric: the item's design
  doc and `handoff_active` ("formula has changed") make the thresholds stale. The base and
  growth are config.
- Decision (rounding): rank thresholds and the modifier use exact whole powers
  (`Fx::pow_int`); 1.1^r is not exact in `f64`, so a float power floored would land a step
  low. Only the gap's daily decay factor goes through `libm`.
