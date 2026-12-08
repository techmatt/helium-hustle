# Achievements (module `achievements`, variant `grid`)

The achievements grid (Matt's Dec 7 design; 282): rows of six entries. **A row pays its
reward once at most `row_missing_allowed` (1) of its entries are missing**; a single entry
gives nothing. Entries count whenever earned, in any act and any run: the rows are a
calibration order, not a gate, and nothing in the main quest waits on them. Earned entries
are kept across every retirement and timeline end. Cheats and the Sandbox run count (Matt,
Dec 7; 282 reverses 256's default).

## Rules

**Earning.** An entry not yet earned is earned when its condition holds at a check, once a
career; it is logged (`achievement`), and the first time its row pays the row is logged too
(`achievement_row`). An entry id no longer in the content (an older save's) counts for nothing.

**Checks.** Every condition is checked at the day's step 13 ([the day](README.md#the-day)),
after the clamp, the events and auto-research, and again after every launch (by a program's
Launch command or the Launch action), all but `stockpile` and `stockpile_all` (a launch
inside the day comes before the clamp). A launch's own pay and demand are read at the launch;
an arrival wave's conditions when the wave is fought.

**Scopes.** Each condition counts what was gained within its scope, never standing carried
in from earlier runs: today's flows (from the day's step 1 to the check; a launch between
days counts toward the day just played), this run's totals, or this timeline's.

| `condition` | Holds when |
|---|---|
| `produced_in_a_day` | today's production of `resource` (before caps) is at least `at_least` |
| `consumed_in_a_day` | today's use of `resource` is strictly more than `more_than` |
| `shipped_in_a_day` | cargo of `good` launched today (pads and the Mass Driver) is at least `at_least` |
| `shipment_revenue` | at a launch: it paid at least `at_least` credits |
| `shipment_demand` | at a launch: the good's demand just before it is strictly above `more_than` |
| `shipments_this_run` | this run's shipments reach `at_least` |
| `run_days` | this run has lasted `days` days, the day being run counted (as a quest's `days_survived`: the check comes before the day's increment) |
| `buildings_by_day` | buildings owned (bonus copies included) reach `at_least` on or before the run's day `by_day` |
| `stockpile` | `resource` on hand after the clamp is at least `at_least` (on or before `by_day`, if given) |
| `stockpile_all` | every one of `resources` is on hand at `at_least` at once |
| `produced_in_run` | `resource` made this run (before caps, as the run's `produced` counts it) reaches `at_least` (on or before `by_day`, if given): credits, science, Insight, Earth Tech |
| `dream_relief_in_run` | boredom Dream relieved this run reaches `at_least` |
| `driver_cargo_in_run` | cargo the Mass Driver launched this run reaches `at_least` |
| `ideology_rank` | at least `axes` axes are at rank `rank` or more on what this run gained (the score now less the one carried in, ranked by the ideology's thresholds) |
| `credits_in_timeline` | this timeline's credits made (its record's count) reach `at_least` |
| `fleet_strength` | Earth's fleet strength estimate ([arrival.md](arrival.md), *Fleet strength*) is at least `at_least` |
| `shipyard_output` | shipyard output, Earth production's ship points a year ([production.md](production.md)), is at least `at_least` |
| `earth_tech_final` | at least `tracks` Earth Tech tracks have reached their last row this timeline |
| `earth_tech_rows_by_year` | every Earth Tech track has reached `rows` rows, in a year up to `by_year` |
| `wave_met_with_strength` | at an arrival wave: wave `wave` is met by a fleet whose strength estimate is at least `at_least` |
| `wave_won_under_cost` | at an arrival wave: wave `wave` is won, by a fleet whose ships as they met wave 1 cost at most `cost_at_most` ship points (each type's battle `cost`) |

Where each condition reads its quantity (the state field or module function: a map of where
each measured quantity lives) is its arm of `achievements::standing`; the launch and wave
conditions' are in `on_shipment` and `on_wave`.

**The fixed program challenge** (an entry with `fixed_program`, each row's first): the
entry holds only in a run whose programs stayed fixed. The run loses it, for the rest of the
run, on a program edit (`SetProgram`, `EditProgram`), a loadout load or a processor change
after the run's first day (day 0), or on any hand purchase of a building, research or land.
Project funding, Earth Tech and Cortex choices, launches, pad and Mass Driver settings,
selling and switching buildings, and auto-research leave it.

**Rows.** A row shows on the Achievements view once its stage is reached (its `reveal`, a
[visibility](README.md) condition: row 1 always, the later rows an Act 2 quest becoming active),
once any of its entries is earned, or once `reveal_after` (4) entries of the row before it
are earned; the reveal is display only, entries count whether shown or not.

**Rewards** (`reward` on the row), live from the moment the row pays, in every later run and
timeline:

- `modifier`: the modifier `key` is multiplied by `value` ([modifiers.md](modifiers.md)).
  Row 1's `ideology_gain_mult` ×1.1 multiplies every Fund's push to its own axis
  ([ideology.md](ideology.md)); row 2's `gap_days_mult` ×0.9 shortens the retirement gap
  ([career.md](career.md)).
- `auto_research`: research may be flagged to complete on its own. Each day at step 12,
  after the events, each flagged item not yet bought this run whose purchase is allowed
  (visible, its prerequisite bought, its costs on hand and under their caps) is bought, in
  content order. The flags are kept in the career (every run, every timeline) and set by
  `SetAutoResearch`, refused until the reward is live; an auto purchase is no hand purchase.
- `talent_points`: `count` talent points on top of those the Insight held earns
  ([cortex.md](cortex.md)), in every timeline.
- `credits_per_day`: `amount` credits made each day at the Cortex's step (step 7, after the
  buildings), as buildings' output is: the credit multipliers apply and it counts as earned.

**Wave achievements** (Matt, Dec 7; 290; `content/wave_achievements.json`, every row
`placeholder`), apart from the grid: one per arrival wave, earned on that wave's first win in
any timeline (`achievements::on_wave_won`, at the fight, [arrival.md](arrival.md)), logged
(`wave_achievement`) and named in the timeline's end summary. Kept in the saga
(`Saga.waves_beaten`), so a fall keeps them. Rewards (`reward`):

- `first_run_credits` (wave 1, First Wave Broken): `amount` (1,000) credits added at the start
  of each later timeline's first run (`career::new_run`, after the starting credits; granted,
  not earned), so from the next timeline on.
- `modifier` (wave 2, Second Wave Broken): `earth_tech_gain_mult` ×1.1, live at once.
- `opens_act3` (wave 3, The Resonator): opens Act 3. No Act 3 exists yet, so it is a record
  and changes no play.

The Achievements view shows them in their own section; each is "??" until the arrival has been
seen this career (the `swarm_arrived` flag) or while cheats are on.

## Actions

`SetAutoResearch { research, on }`: flags or unflags an item (above). Everything else is
checked by the engine.

## Params

<!-- params:achievements -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `row_missing_allowed` | 1 | 0 to 100 | Entries a row may miss and still pay its reward. |
| `reveal_after` | 4 | 0 to 100 | Entries earned in a row that reveal the next row. |
<!-- /params -->

Conditions, rows and rewards are content (`content/achievements.json`, `content/achievement_rows.json`).

## Content

`content/achievement_rows.json`: five rows (Act 1, three of Act 2, late Act 2), each with its
`stage`, `reveal`, `reward` and `reward_description`. `content/achievements.json`: six
entries a row, each with its `row`, one `condition` and a `description` (display text); the
first of each row is its fixed program challenge. The entries' numbers and how the sim
players reach them: `experiments/results/282_achievements_grid/`.

**Old saves.** The six achievements before 282 (Strip Mining, Silicon Valley, Powerhouse,
First Profit, Bulk Shipper, Market Timer) are gone with their rewards (+10% regolith, +10%
storage, two Batteries a run, +10% shipment pay, +10% cargo, a demand ceiling of 1.1). A
save's earned ids stay in the career; the three the grid reuses by id, whose old condition
was stricter than the new (`strip_mining`, `powerhouse`, `first_profit`), count, the others
count for nothing.
