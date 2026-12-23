# Achievements (module `achievements`, variant `grid`)

The achievements grid (Matt's Dec 7 design, 282; his Dec 9-10 set, 321): rows of six
entries. **A row pays its reward once at most `row_missing_allowed` (1) of its entries are
missing**; a single entry gives nothing. **Entries are earned only from Act 2 on** (321), in
any run of any timeline; nothing in the main quest waits on them. Earned entries are kept
across every retirement and timeline end. Cheats and the Sandbox run count (Matt, Dec 7; 282
reverses 256's default). Each entry asks the player to master or overdo one mechanic, never
to avoid one (Matt, Dec 9-10).

## Rules

**Earning.** In Act 1 (before the Deep Space Telescope, `career::act1`) no entry is earned,
whatever holds. From Act 2 on, an entry not yet earned is earned when its condition holds at
a check, once a career; it is logged (`achievement`), and the first time its row pays the row
is logged too (`achievement_row`). An entry id no longer in the content (an older save's)
counts for nothing.

**Checks.** Every condition a standing settles is checked at the day's step 13 ([the
day](day.md)), after the clamp, the events and auto-research, and again after
every launch (by a program's Launch command or the Launch action). A launch's own pay is read
at the launch; a run-year's speculator share at the run-year's last day's step 13; an arrival
wave's conditions when the wave is fought.

**Scopes.** Each condition counts what was gained within its scope, never standing carried
in from earlier runs: today's flows (from the day's step 1 to the check; a launch between
days counts toward the day just played), this run's totals, or this timeline's.

| `condition` | Holds when |
|---|---|
| `program_energy_in_a_day` | energy program commands used today (the `program:<n>` flows) is at least `at_least`; a building purchase's, a project's or the Mass Driver's energy is no command's |
| `shipped_in_a_day` | cargo of `good` launched today (pads and the Mass Driver) is at least `at_least` |
| `shipment_revenue` | at a launch (of `good`, if given): it paid at least `at_least` credits |
| `shipments_this_run` | this run's shipments reach `at_least` |
| `promotes_in_run` | Promote commands run this run reach `at_least` |
| `research_by_day` | research completed this run reaches `at_least` on or before the run's day `by_day`, the first day being day 1 (the run's `day` + 1; 322) (auto-research counts) |
| `run_days` | this run has lasted `days` days, the day being run counted (as a quest's `days_survived`: the check comes before the day's increment) |
| `buildings_by_day` | buildings owned, each counted once and the granted copies (the Foundation Grant's) included, reach `at_least` on or before the run's day `by_day` |
| `produced_in_run` | `resource` made this run (before caps, as the run's `produced` counts it) reaches `at_least` (on or before `by_day`, if given): credits, science (less the funnel's share), Insight (less what ATLAS takes), Earth Tech (the funnel's points and Proving Grounds', before the track multipliers) |
| `dream_relief_in_run` | boredom Dream relieved this run reaches `at_least` |
| `driver_cargo_in_run` | cargo the Mass Driver launched this run reaches `at_least` |
| `atlas_paid_in_timeline` | Insight paid to ATLAS this timeline, across its runs (`Timeline.atlas_paid`; his rate, taken from new Insight: [atlas.md](atlas.md)) reaches `at_least` (377; was a run's) |
| `speculator_share_in_year` | at a run-year's end (its days 1 to `days_per_year`, then the next `days_per_year`): launches paid at least `pay_at_least` credits in it, and speculators took under `share_under` of what they would have paid with none (take ÷ (pay + take), the take as 310's `speculator_take` reckons it) |
| `ideology_rank` | at least `axes` axes are at rank `rank` or more on what this run gained (the score now less the one carried in, ranked by the ideology's thresholds) |
| `projects_completed` | every one of `projects` is completed in this timeline (the rank-5 ideology projects are `timeline`-scoped: all three in one timeline; Matt, Dec 10); in a super timeline, not one carried in from the timeline before (`Timeline.projects_carried`; Matt, Dec 11; 330) |
| `credits_in_timeline` | this timeline's credits made (its record's count) reach `at_least` |
| `talent_points_spent` | talent points held in the active Cortex setup (`Career.cortex`: a build queued for the next retirement counts once it takes over, [cortex.md](cortex.md), *Switching*) reach `at_least` |
| `ship_classes_built` | a Ships-group ship ([projects-ships.md](projects-ships.md)) has been built this timeline (in a super timeline, not one carried in: 322) of `classes` classes, any Earth's yards build (`earth_builds`: Picket and Cutter, then each "-class" row held; AEGIS is no class; 327: was every one of them, at least `classes`) |
| `earth_tech_final` | at least `tracks` Earth Tech tracks have reached their last row this timeline |
| `earth_tech_rows_by_year` | every Earth Tech track has reached `rows` rows, in a year up to `by_year` |
| `wave_won_keeping_ships` | at an arrival wave won (wave `wave`, any wave if absent): at least `share_at_least` of the ships that met it are still alive |
| `wave_won_at_ratio` | at an arrival wave won (any wave): its strength ratio as it began (Earth's estimate over the swarm's, the battle summary's: [arrival.md](arrival.md)) was at least `ratio_at_least` |
| `wave_won_under_cost` | at an arrival wave: wave `wave` is won, by a fleet whose ships as they met wave 1 cost at most `cost_at_most` ship points (each type's battle `cost`) |

Where each condition reads its quantity (the state field or module function: a map of where
each measured quantity lives) is its arm of `achievements::standing`; the launch, run-year and
wave conditions' are in `on_shipment`, `check` and `on_wave`.

**The fixed program challenge** (an entry with `fixed_program`, each row's first): the
entry holds only in a run whose programs stayed fixed. The run loses it, for the rest of the
run, on a program edit (`SetProgram`, `EditProgram`, 443's `UndoClear`, 328's `SetVariable` and `RemoveVariable`), a loadout load or a processor change
after the run's first day (day 0), or on any hand purchase of a building, research or land.
Project funding, Earth Tech and Cortex choices, launches, pad and Mass Driver settings,
selling and switching buildings, auto-research and a program's Restart (`RestartProgram`,
377) leave it.

**The hands-off marker** (321): while a run still counts for the challenge, from Act 2 on,
the Achievements and Programs pages (only those) show "Hands off since day 1 (N days)", N the
run's days to the day being run (`achievements::hands_off_days`); the Programs tab row shows
the short "Hands off: N days", the full line in its hover. There is no locked mode.
The game's speed and pauses are the page's clock, never an action, so no speed change, pause
or break (416) touches it; a player speed change applies a pending Text draft (391), which is
that edit's, not the speed's.

**The list** (every entry, each row's reward and when it shows, the wave achievements) is a table
generated from content: [../tables/achievements.md](../tables/achievements.md).

**Rows.** A row shows on the Achievements view once its stage is reached (its `reveal`, a
[visibility](README.md) condition: the first row's Act 2's start, each later one's a quest, active or done),
once any of its entries is earned, or once `reveal_after` (4) entries of the row before it
are earned; the reveal is display only. A shown row shows every entry.

**Rewards** (`reward` on the row), live from the moment the row pays, in every later run and
timeline:

- `modifier`: the modifier `key` is multiplied by `value` ([modifiers.md](modifiers.md)).
  Row 1's `ideology_gain_mult` multiplies every Fund's push to its own axis
  ([ideology.md](ideology.md)); row 2's `gap_days_mult` shortens the retirement gap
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

- `first_run_credits` (wave 1): `amount` credits added at the start
  of each later timeline's first run (`career::new_run`, after the starting credits; granted,
  not earned), so from the next timeline on.
- `modifier` (wave 2): `earth_tech_gain_mult`, live at once.
- `opens_act3` (wave 3): shows "Opens: Act 3" and is a record that changes no
  play itself: Act 3 (a draft) opens through the quest chain on the same win, as `battle_won`
  completes 2.6 Silence the Resonator.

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

`content/achievement_rows.json`: five rows, each with its `stage`, `reveal`, `reward` and
`reward_description`. `content/achievements.json`: six entries a row (Matt's Dec 9-10 set,
321), each with its `row`, one `condition` and a `description` (display text); the first of
each row is its fixed program challenge. The entries' provisional numbers and how each was
set: `experiments/results/321_achievements_overhaul/`; the battle entries' re-set to 327's
wave scale and ship prices (Full Roster's condition to any classes), by 321's targets:
`experiments/results/327_wave_strength_scale/`, and to 330's and 331's scales (Iron Wall,
Overwhelming Force, Lean Fleet; 331 on the hands-free set's careers, skilled winning no wave 3 at its scale):
`experiments/results/330_skilled_learns_from_handsfree/`, `experiments/results/331_handsfree_retune_and_skilled_fallback/`;
to 337's fewer, stronger ships (Iron Wall back to no ship lost; Full Roster kept at 3 classes,
its set earning it at 339's ship price): `experiments/results/339_player_ship_price_and_battle_achievements/`. Hands Off the Lab's re-set (12,000) and a
program set for each entry with what it earns: `configs/sim/achievements/`,
`experiments/results/328_program_variables_and_achievement_programs/`.

**Old saves.** Entries no longer in the set (282's Strip Mining, Top of the Market, True
Believer, Titanium Hoard, Show of Force, Shipwright, Capstone, Battle Hardened and
Stockpiler; the six before 282 but Powerhouse and First Profit) count for nothing. Ids kept
across the change (Set in Stone and the other fixed entries, First Profit, Powerhouse,
Boomtown, the run, Insight, cargo, Dream, credit and Earth Tech entries) keep a save's earned
status, though some bars changed.
