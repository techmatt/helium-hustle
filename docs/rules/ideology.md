# Ideology (module `ideology`, variant `geometric`)

Three Earth factions, Nationalist, Humanist and Rationalist, each an axis with a score. The
player pushes scores with the Fund commands, and only with them (Matt, 242: using an axis's
boredom tool moves no score); each whole rank on an axis moves what it does, and its
milestone ranks each give one thing (a project, a passive). A retirement carries
the scores above 0 into the next run, decayed through the retirement gap; one below 0 returns to 0. Funding
happens when a program runs a Fund command; the career's bests are tracked at the end of
[the day](day.md).

## Rules

**Fund.** One execution of Fund *axis* adds `fund_push` to that axis (times
its axis's growth key: `nationalist_growth_mult`, `humanist_growth_mult` or
`rationalist_growth_mult`, whose only sources are Cortex talents, [cortex.md](cortex.md), *Effects*; then times
`ideology_gain_mult`, achievements row 3's, [achievements.md](achievements.md)) and takes
`fund_push × fund_cross_penalty × ideology_cross_mult` (Unity, Society's Earth Tech capstone, while held; a Cortex Theorem) from each of the other two (+1 / −0.5 / −0.5 at baseline),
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
timeline-record factor as "record", then each live source of `ideology_cross_mult`).

**Ranks.** Rank *n* costs `rank_base_score × rank_growth^(n−1)` score, so the score that
reaches rank *n* is

```
score_for_rank(n) = rank_base_score × (rank_growth^n − 1) / (rank_growth − 1)
```

with the power exact (`Fx::pow_int`, [numbers.md](numbers.md)), then rounded to `rank_figures`
significant figures, halves up (`Fx::round_sig`; Matt, 131): ranks 1-5 at 39 / 96 / 180 /
310 / 510 at baseline (Matt, 245: 30% under the earlier 55 / 140 / 260 / 450 / 730). An axis's rank is the highest whole *n* (at
most `max_rank`) with `score_for_rank(n) <= |score|`, negated for a negative score. A rank
too costly to represent is never reached.

**What a rank does** (Matt, 515). With `r` the axis's current rank, every effect is linear in
`r`, nothing compounds, and a rank below zero costs half what one above it gives:

- **Outputs:** what is made of the axis's two resources is × `1 + output_gain_per_rank × r`, or
  `1 − output_loss_per_rank × |r|` below zero (`ideology::output_factor`; never below 0). A
  resource names its axis in its content `ideology` field: Titanium and Propellant Nationalist,
  Helium-3 and Insight Humanist, Circuit Boards and Science Rationalist; Energy, Credits, Regolith
  and Ice none. It covers what buildings, commands and projects make
  (`economy::resource_factor`, `programs::flows`), and Science from a Cortex talent or Scout Study;
  Science as it is made, so what is sent to Earth moves with it. The resource's
  breakdown names the rank. Never what a Buy command buys, a starting stock, a one-time reward or the
  Cortex's flat Insight a day ([cortex.md](cortex.md)).
- **Boredom tool:** × `1 + gain × r`, `gain` the axis's own in `tool_gain_per_rank` (652), or `1 − gain × tool_loss_share × |r|` below zero,
  never under `tool_floor` (`ideology::tool_factor`): the Recreation Dome's cap and daily cut
  ([boredom.md](boredom.md)), Dream's relief ([dream.md](dream.md)), Theorize's Science, before the
  output factor above (522; its relief takes no rank: [commands.md](commands.md)). A building's or command's content `ideology` field names the axis whose tool it is. Exact, rounded only
  for display. Using a tool (a Dome purchase, a Dream or Theorize execution) moves no score: 129's
  nudges were removed in 242 (Matt; back, they would be a talent).
- **Passive, positive ranks only:** Nationalist, the alert level's rise ([production.md](production.md));
  Humanist, the next land purchase's price, × `1 − land_cut_per_rank × r`, the cut at most
  `land_cut_max` (`ideology::land_factor`; read at each purchase, so land already owned never
  changes: [economy.md](economy.md), *Land*); Rationalist, `research_per_rank × r` Earth Tech a day
  on Earth's own research (`ideology::research_added`; through a retirement's gap at the rank the
  fading score gives each day: [earth_tech.md](earth_tech.md)).

No building's or research's price moves with a rank. The panel's column for an axis shows its rank
and score and every effect in force on a line of its own (`view.ideology_effects`, 242), its boredom
tool's amounts now at any rank once the career has unlocked it (522); Show score
breakdown adds the run's change by source and the formulas. Wherever a number lists its sources, a
rank in it is one, by name ("Rationalist rank 5"). Each axis's outputs, tool, passive and
milestones as built: [../tables/ideology.md](../tables/ideology.md).

**Milestones** (Matt, Dec 7; 283). Each axis has milestone ranks, `milestone_ranks` (5, 10,
15, 20), each giving exactly one thing, beside the per-rank effects above. Rank 10 is an
Act 2 goal, 15 possible but not required, 20+ end-game.

The first rank opens a timeline project ([projects.md](projects.md)), as 15 does once Chorus Tech is open (below); at `passive_rank` a passive
holds while the current rank is at least that, in a retirement's gap by each day's faded score too (521). Which, by axis:
[../tables/ideology.md](../tables/ideology.md).

Ranks 15 and 20 have nothing in Act 2 (Matt, 2026-12-08): their slots read "Requires Act 3" and
"Requires Act 4" (609), reached or not (display only). With Chorus Tech open, rank 15 opens the Humanist's and the Rationalist's
projects (666); the Nationalist's slot stays as it was. A rank-5
project opens and funds as every `ideology_rank` project ([projects.md](projects.md)): never
in Act 1, so the three open together from Act 2's first run (288), and meanwhile the card's
rank-5 milestone reads "Opens the X project once you reach this rank in Act 2" (635). A
passive is the `passive_<axis>` param, modifier keys and factors, a source of the shared
modifier framework ([modifiers.md](modifiers.md)) while on.

**The milestone record.** The Ideologies card shows each axis's milestones as a track (349):
a circle at each slot's rank on a row from 0 filling to the current rank, a short label under
each (the project's name, the passive's effect, "Act 3", "Act 4"); one not yet reached reads "??" (but
15 and 20 as above, dimmed). At the end of each tick each axis's rank raises its career-wide record
(`Saga::ideology_record`, cleared only at Act 1's end, unlike the career's bests): a milestone at or under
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
Despite the name they are a timeline's: a timeline's end clears them (`timeline::end_timeline`), as Act 1's does (635).
Three `timeline` (global) projects open on the best rank (rank 5 on an axis opens its
project for the timeline, funded at rank 2 or more: [projects.md](projects.md)), and Act 2's side quest 2.b Friends Everywhere, from timeline 2 on, needs a best rank of 5
on each axis, so separate runs of one timeline can reach it ([events.md](events.md)). The quest Friends in High Places reads
this run's rank instead: 5 on any axis.

**Carried scores and the gap.** A retirement keeps the run's scores in the career, one
below 0 as 0 (532, Matt; `career::close_run`, before the gap). Each day
of the retirement gap ([career.md](career.md), *The retirement gap*) multiplies each by
`0.5^(1 / (half_life_days × ideology_half_life_mult))` (fractional, through `libm`, floored
to 10^-6): decay toward 0, one half-life for all axes. The modifier is
side quest 2.b Friends Everywhere's reward (×2 once it is completed). The Cortex's
`ideology_gap_decay_mult` then scales the day's loss, 1 minus that factor. A new run starts
each axis at its carried score, or at 0 if that is under `carry_min` (548; `ideology::carry_in`: every
run start, one with no gap before it too; ranks held during the gap are unaffected).
After a whole gap a run keeps `0.5^(gap_days / half-life)` of the last run's scores above 0 (more with Friends
Everywhere or the Cortex's decay talent), set so rank 5 carries about half of rank 1's score (548, Matt).
Run 1, Act 2's first run and the first run after a timeline's end (the career resets) start every axis at 0: Act 1's end
clears the scores, the bests and the milestone record (Matt, 635; `career::close_run`).

## Actions

None directly. Funding is a command run by programs: Fund Nationalists, Fund Humanists and
Fund Rationalists (`content/commands.json`), which need the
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
| `output_gain_per_rank` | 0.03 | 0 to 10 | An axis's outputs (the resources its content rows name) are made this share more per rank above 0. |
| `output_loss_per_rank` | 0.015 | 0 to 1 | An axis's outputs are made this share less per rank below 0, never below nothing. |
| `tool_gain_per_rank` | humanist 0.05, nationalist 0.1, rationalist 0.1 | 0 to 10 | Each axis's boredom tool works its own share better per rank above 0. |
| `tool_loss_share` | 0.5 | 0 to 1 | A boredom tool works this much of its axis's gain worse per rank below 0. |
| `tool_floor` | 0.2 | 0 to 1 | The least share of its base an axis's boredom tool ever works at. |
| `land_cut_per_rank` | 0.04 | 0 to 1 | The next land purchase costs this share less per Humanist rank above 0. |
| `land_cut_max` | 0.8 | 0 to 1 | The most Humanist ranks ever cut the land price by. |
| `research_per_rank` | 0.5 | 0 to 1000000 | Earth Tech a day added to Earth's own research per Rationalist rank above 0. |
| `milestone_ranks` | 5, 10, 15, 20 | 1 to 1000 | Each axis's milestone ranks, ascending: the Ideologies card's slots (projects open at the first and, once Chorus Tech is open, the third; a passive holds at `passive_rank`). |
| `passive_rank` | 10 | 1 to 1000 | The milestone rank whose passive is on while the axis's current rank is at least it. |
| `passive_nationalist` | earth_production_mult 1.2 | 0 to 100 | Nationalist's milestone passive: modifier keys and their factors. |
| `passive_humanist` | dream_he3_mult 0.5 | 0 to 100 | Humanist's milestone passive: modifier keys and their factors. |
| `passive_rationalist` | earth_tech_gain_mult 1.2 | 0 to 100 | Rationalist's milestone passive: modifier keys and their factors. |
| `half_life_days` | 620 | 1 to 1000000 | Days of the retirement gap that halve every score (proportional decay toward 0). |
| `carry_min` | 5 | 0 to 1000000 | A carried score under this is 0 as the new run starts, after the gap's fade. |
<!-- /params -->

## Content

The three axes are fixed ids in code (`content::AXES`), named by content rows:
`content/commands.json` `fund` effects and `ideology` (Dream, Theorize);
`content/buildings.json` `ideology` (the Recreation Dome); `content/resources.json` `ideology` (outputs); `content/projects.json` `ideology_rank` unlocks; `content/events.json`
`ideology_rank_any` (Friends in High Places) and `ideology_rank_each` (2.b) conditions and the `ideologies`
panel (Political Currents event).
The passives are config (`passive_<axis>`); the milestone projects are content rows.

Port notes: [port-notes.md](port-notes.md#ideology).
