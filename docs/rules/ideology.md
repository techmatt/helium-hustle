# Ideology (module `ideology`, variant `geometric`)

Three Earth factions, Nationalist, Humanist and Rationalist, each an axis with a score. The
player pushes scores with the Fund commands, and only with them (Matt, 242: using an axis's
boredom tool moves no score); each whole rank on an axis raises its one modifier, and its
milestone ranks each give one thing (a project, a passive). A retirement carries
the scores into the next run, decayed through the retirement gap. Funding
happens when a program runs a Fund command; the career's bests are tracked at the end of
[the day](day.md).

## Rules

**Fund.** One execution of Fund *axis* adds `fund_push` to that axis (times
its axis's growth key: `nationalist_growth_mult`, `humanist_growth_mult` or
`rationalist_growth_mult`, whose only sources are Cortex talents, [cortex.md](cortex.md), *Effects*; then times
`ideology_gain_mult`, achievements row 1's ×1.1, [achievements.md](achievements.md)) and takes
`fund_push × fund_cross_penalty × ideology_cross_mult` (Unity, Society's Earth Tech capstone, ×0.5 while held since 271; a Cortex Theorem) from each of the other two (+1 / −0.5 / −0.5 at baseline),
each times its own timeline-record factor, `1 / (1 + record_cross_per_rank × rank × bonus)`,
the bonus its record timeline's wave bonus (1 before the first timeline's end;
[timeline-records.md](timeline-records.md)). A Fund's push also
counts as that axis's investment this timeline (from the reveal: none in Act 1),
the record's measure (`Timeline.invested`).
Scores are unbounded either way and may go negative. A Fund command is an effect command: it
runs only if its full cost can be paid ([commands.md](commands.md)).

**The run's tally** (423; display only). Each Fund also adds what it moved to
`Run::ideology_moves` (axis → the axis funded → score added or taken this run), which no rule
reads: it is saved, cleared with the run and left out of the state's fingerprint, so it moves
no replay or golden constant. The Ideologies panel's columns show it beside what one Fund
does now, `fund_push`'s and the cut's factors by name (`view.ideology_funding`: the
timeline-record factor as "record", then each live source of `ideology_cross_mult`); a
change the tally doesn't hold (a save from before it) is shown apart.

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
so a negative rank gives `m` below 1, never zero. The Ideologies panel's column for an axis
shows its ×m and every effect below in force (`view.ideology_effects`, 242); Show score
breakdown adds the run's change by source and the formulas.
It divides tagged prices and multiplies the axis's boredom tool, and nothing else scales by it
(not energy, general output or upkeep; a positive Humanist rank also raises Insight's yield,
by its own param, not by `m`: [cortex.md](cortex.md)):

| Axis | Tagged, price ÷m ([buildings.md](buildings.md), [research.md](research.md)) | Boredom tool, effect ×m |
|---|---|---|
| Nationalist | Recreation Dome, Launch Pad, Arbitrage Engine | Recreation Dome: boredom cap and daily cut ([boredom.md](boredom.md)) |
| Humanist | Data Center, Battery | Dream relief ([dream.md](dream.md)) |
| Rationalist | Research Lab, Fabricator; the Abstract Theorems (science) | Theorize relief ([commands.md](commands.md)) |

A building is tagged by its content `ideology` field: the next copy's whole price (every
resource, never land) is ÷m, then rounded to whole units, halves up (Matt, 131: what's shown
is what's charged); copies already built are unaffected. Boredom tool effects (×m) stay exact
and round only for display. A command's `ideology`
field names the axis whose boredom tool it is. Using a tool (a Dome purchase, a Dream or
Theorize execution) moves no score: 129's nudges were removed in 242 (Matt; back, they would
be a talent).

**Milestones** (Matt, Dec 7; 283). Each axis has milestone ranks, `milestone_ranks` (5, 10,
15, 20), each giving exactly one thing; the per-rank ×1.1 stays between them. Rank 10 is an
Act 2 goal, 15 possible but not required, 20+ end-game.

| Axis | Rank 5: a timeline project ([projects.md](projects.md)) | Rank 10 (`passive_rank`): a passive while the current rank is at least 10 |
|---|---|---|
| Nationalist | Lunar Power Exchange: energy past its cap at the day's end sells for credits | Shipyard output (`earth_production_mult`) ×1.2 |
| Humanist | AI Consciousness Act: Introspect makes more Insight, relieves a little boredom, and costs circuits | Dream's Helium-3 (`dream_he3_mult`) ×0.5 |
| Rationalist | Universal Research Archive: every run starts owning the timeline's research | Every Earth Tech gain (`earth_tech_gain_mult`) ×1.2 |

Ranks 15 and 20 have nothing in Act 2 (Matt, 2026-12-08): their slots read "Requires Act 3",
reached or not (display only). A rank-5
project opens and funds as every `ideology_rank` project ([projects.md](projects.md)): never
in Act 1, so the three open together from Act 2's first run (288), and meanwhile the card's
rank-5 milestone reads "Opens the X project in Act 2". A
passive is the `passive_<axis>` param, modifier keys and factors, a source of the shared
modifier framework ([modifiers.md](modifiers.md)) while on.

**The milestone record.** The Ideologies card shows each axis's milestones as a track (349):
a circle at each slot's rank on a row from 0 filling to the current rank, a short label under
each (the project's name, the passive's effect, "Act 3"); one not yet reached reads "??" (15
and 20: "Requires Act 3", above, dimmed). At the end of each tick each axis's rank raises its career-wide record
(`Saga::ideology_record`, never cleared, unlike the career's bests): a milestone at or under
the record stays revealed in every later timeline. A project's circle shows filled once
reached this timeline (the current rank or the career's best rank, which a timeline's end
clears, at least its rank); the passive's only while the current rank holds it (display only:
`MilestoneView::lit`). A shown project slot's hover is that project's Projects card (423).
Its top line names the ranks, read from the engine (437, `MilestoneView::gate`): not yet
opened, what it opens and "Funding it then needs Humanist rank 2."; opened this timeline,
"Opened at rank 5 this timeline. Funding it needs Humanist rank 2", and "; yours is 0" while
the run's rank is under the funding rank ([projects.md](projects.md), `rank_fund_divisor`).
A filled circle carries a small lock while its project, not yet completed, can't be funded
(`MilestoneView::locked`: the run's rank under the funding rank, or Act 1; a completed
one's hover says only that it opened); a timeline's
end clears the best rank, so the circle is unfilled and reads as not yet opened.

**Career bests.** At the end of each tick, and as a run closes (134: a score moved between days, then
Retire), each axis's best rank and best score in the career are raised to the current ones (they start at 0, so a negative axis leaves them at 0).
Despite the name they are a timeline's: a timeline's end clears them (`timeline::end_timeline`).
Three `timeline` (global) projects open on the best rank (rank 5 on an axis opens its
project for the timeline, funded at rank 2 or more: [projects.md](projects.md)), and Act 2's side quest 2.b Friends Everywhere needs a best rank of 5
on each axis, so separate runs can reach it ([events.md](events.md)). Quest 1.6 Friends in High Places reads
this run's rank instead: 5 on any axis.

**Carried scores and the gap.** A retirement keeps the run's scores in the career. Through
the retirement gap's `gap_days` days ([career.md](career.md)) each is multiplied each day by
`0.5^(1 / (half_life_days × ideology_half_life_mult))` (fractional, through `libm`, floored
to 10^-6): proportional decay toward 0, one half-life for all three axes. The modifier is
side quest 2.b Friends Everywhere's reward (×2 once it is completed). The Cortex's
`ideology_gap_decay_mult` then scales the day's loss, 1 minus that factor. A new run starts
each axis at its carried score.
A run keeps `0.5^(gap_days / half-life)` of the last run's scores (more with Friends
Everywhere or the Cortex's decay talent). The half-life is set with the gap (358, Matt): it
scales with `gap_days`, so a retirement fades the share it did at the 5-year gap.
Run 1, and the first run after a timeline's end (the career resets), start every axis at 0.

## Actions

None directly. Funding is a command run by programs: Fund Nationalists, Fund Humanists and
Fund Rationalists (`content/commands.json`, 2 energy and 5 credits each), which need the
Geopolitical Intelligence research. A program's Fund line may stop at a rank (431: `fund
humanists up to rank 2`, [programs.md](programs.md)), and a program reads each rank once the
Ideologies panel is open ([programs-readings.md](programs-readings.md)).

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
| `rank_multiplier` | 1.1 | 1 to 10 | An axis's modifier m is this to the power of its rank: tagged buildings and research cost ÷m, its boredom tool works ×m. |
| `milestone_ranks` | 5, 10, 15, 20 | 1 to 1000 | Each axis's milestone ranks, ascending: the Ideologies card's slots (a project opens at the first, a passive holds at `passive_rank`). |
| `passive_rank` | 10 | 1 to 1000 | The milestone rank whose passive is on while the axis's current rank is at least it. |
| `passive_nationalist` | earth_production_mult 1.2 | 0 to 100 | Nationalist's milestone passive: modifier keys and their factors. |
| `passive_humanist` | dream_he3_mult 0.5 | 0 to 100 | Humanist's milestone passive: modifier keys and their factors. |
| `passive_rationalist` | earth_tech_gain_mult 1.2 | 0 to 100 | Rationalist's milestone passive: modifier keys and their factors. |
| `half_life_days` | 584 | 1 to 1000000 | Days of the retirement gap that halve every score (proportional decay toward 0). |
<!-- /params -->

## Content

The three axes are fixed ids in code (`content::AXES`), named by content rows:
`content/commands.json` `fund` effects and `ideology` (Dream, Theorize);
`content/buildings.json` `ideology` (tagged buildings); `content/projects.json` `ideology_rank` unlocks; `content/events.json`
`ideology_rank_any` (1.6) and `ideology_rank_each` (2.b) conditions and the `ideologies`
panel (Political Currents event).
The passives are config (`passive_<axis>`); the milestone projects are content rows.

## Port notes

- Conflict: ranks. The handoffs make rank *n* cost 100 × 1.5^(n−1) (a geometric series); the
  data has `rank_thresholds` 70/175/333/570/925. The engine is geometric: the item's design
  doc and `handoff_active` ("formula has changed") make the thresholds stale. The base and
  growth are config.
- Decision (rounding): rank thresholds and the modifier use exact whole powers
  (`Fx::pow_int`); 1.1^r is not exact in `f64`, so a float power floored would land a step
  low. Only the gap's daily decay factor goes through `libm`.
