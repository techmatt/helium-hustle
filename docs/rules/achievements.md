# Achievements (module `achievements`, variant `grid`)

The achievements grid (Matt's Dec 7 design, 282; his Dec 9-10 set, 321; six rows, two of them
hands-free, 532): rows of six entries. **A row pays its reward once at most `row_missing_allowed` (1) of its entries are
missing**; a single entry gives nothing. **Entries are earned only from Act 2 on** (321), in
any run of any timeline; nothing in the main quest waits on them. Earned entries are kept
across every retirement and timeline end. Cheats and the Sandbox run count (Matt, Dec 7; 282
reverses 256's default). Each entry asks the player to master or overdo one mechanic, never
to avoid one (Matt, Dec 9-10).

## Rules

**Earning.** In Act 1 (before the Deep Space Telescope, `career::act1`) no entry is earned,
whatever holds. From Act 2 on, an entry not yet earned is earned when its condition holds at
a check, once a career; it is logged (`achievement`), and the first time its row pays the row
is logged too (`achievement_row`). An entry id not in the content counts for nothing.

**Checks.** Every condition a standing settles is checked at the day's step 13 ([the
day](day.md)), after the clamp and the events, and again after
every launch (by a program's Launch command or the Launch action), and once more at a retirement asked
for between days, where `run_days` counts only the days played ([career.md](career.md), *Goals at a
retirement*). A launch's own pay is read
at the launch; a run-year's speculator share at the run-year's last day's step 13; an arrival
wave's conditions when the wave is fought.

**Scopes.** Each condition counts what was gained or done within its scope, never standing carried
in from earlier runs (what a player does with a carry counts: rulings/act2.md, *Carried is never gained*): today's flows (from the day's step 1 to the check; a launch between
days counts toward the day just played), this run's totals, or this timeline's.

| `condition` | Holds when |
|---|---|
| `program_energy_in_a_day` | energy program commands used today (the `program:<n>` flows) is at least `at_least`; a building purchase's, a project's or the Mass Driver's energy is no command's |
| `shipped_in_a_day` | cargo of `good` launched today (pads and the Mass Driver) is at least `at_least` |
| `shipment_revenue` | at a launch (of `good`, if given): it paid at least `at_least` credits |
| `shipments_this_run` | this run's shipments reach `at_least` |
| `promotes_in_run` | Promote commands run this run reach `at_least` |
| `research_in_run` | research completed this run reaches `at_least`; with `by_day`, on or before that day of the run, the first day being day 1 (the run's `day` + 1; 322) |
| `full_pads_of_each_good_in_run` | full pads launched this run reach `at_least` for each traded good (a part-full launch and the Mass Driver's don't count) |
| `project_in_run` | any one of `projects` was begun and completed in this run: one an earlier run paid anything toward doesn't count, excess production sent to it included (`RunStats.projects_begun`; 536) |
| `run_days` | this run has lasted `days` days, the day being run counted (the check comes before the day's increment) |
| `buildings_by_day` | buildings owned, each counted once and the granted copies (the Foundation Grant's) included, reach `at_least` on or before the run's day `by_day` |
| `produced_in_run` | `resource` made this run (before caps, as the run's `produced` counts it) reaches `at_least` (on or before `by_day`, if given): credits, science (less the funnel's share), Insight (less what ATLAS takes), Earth Tech (the funnel's points and Proving Grounds', before the track multipliers) |
| `dream_relief_in_run` | boredom Dream relieved this run reaches `at_least` |
| `driver_cargo_in_run` | cargo the Mass Driver launched this run reaches `at_least` |
| `atlas_paid_in_timeline` | Insight paid to ATLAS this timeline, across its runs (`Timeline.atlas_paid`, taken from new Insight: [atlas.md](atlas.md)) reaches `at_least` (377; was a run's) |
| `speculator_share_in_year` | at a run-year's end (its days 1 to `days_per_year`, then the next `days_per_year`): launches paid at least `pay_at_least` credits in it, and speculators took under `share_under` of what they would have paid with none (take ÷ (pay + take), the take read against the same launch with no speculators on its market: [demand.md](demand.md), *Without speculators*) |
| `ideology_rank` | at least `axes` axes are at rank `rank` or more on what this run gained (the score now less the one carried in, ranked by the ideology's thresholds) |
| `ideology_ranks_held` | every axis is at rank `rank` or more now, on its whole score, the part carried in included |
| `projects_completed` | every one of `projects` is completed in this timeline, in a year up to `by_year` if given (the rank-5 ideology projects are `timeline`-scoped: all three in one timeline; Matt, Dec 10); in a super timeline, not one carried in from the timeline before (`Timeline.projects_carried`; Matt, Dec 11; 330) |
| `credits_in_timeline` | this timeline's credits made (its record's count) reach `at_least` |
| `insight_in_timeline` | this timeline's Insight made (less what ATLAS takes; `Timeline.insight_made`, so none it started with) reaches `at_least` |
| `talent_points_spent` | talent points held in the active Cortex setup (`Career.cortex`: a build queued for the next retirement counts once it takes over, [cortex.md](cortex.md), *Switching*) reach `at_least` |
| `ship_classes_built` | a Ships-group ship ([projects-ships.md](projects-ships.md)) has been built this timeline (in a super timeline, not one carried in: 322) of `classes` classes, any of the group's; AEGIS is no class |
| `earth_tech_rows` | at least `tracks` Earth Tech tracks have each reached `rows` upgrades (rows) this timeline; the bar shows the short track's count |
| `earth_tech_rows_by_year` | every Earth Tech track has reached `rows` rows, in a year up to `by_year` |
| `wave_won_keeping_ships` | at an arrival wave won (wave `wave`, any wave if absent): at least `share_at_least` of the ships that met it are still alive |
| `wave_won_at_ratio` | at an arrival wave won (any wave): its strength ratio as it began (Earth's estimate over the swarm's, the battle summary's: [arrival.md](arrival.md)) was at least `ratio_at_least` |
| `wave_won` | at an arrival wave won (any wave) |

Where each condition reads its quantity (the state field or module function: a map of where
each measured quantity lives) is its arm of `achievements::standing`; the launch, run-year and
wave conditions' are in `on_shipment`, `check` and `on_wave`.

**Hands-free** (532). An entry of a row with `hands_free` is earned only while that scope holds: the
run's for `run`, the timeline's for `timeline`. **An action by hand ends it if a program line can do it, and
only then** (`achievements::hand_act`, which sorts every action):

- **Ends it:** a program edit, clear or its undo; a load; a processor change; a variable added, changed or removed;
  buying a building, land or research; switching buildings on or off; a project's funding; the share of
  Insight ATLAS gets; an Earth Tech funnel, focus or pick; a talent choice, respec or setup load;
  a launch; a pad's good or the Mass Driver's; the loading priority; retiring (the timeline's only: the run is over).
- **Leaves it:** selling a building, setting a pad to No cargo or pausing it, unticking the last focused track, the switch that sends excess
  production to projects, a program's Restart (377), an edit of blank lines alone (492), a
  Text draft, the startup mark, saving, renaming, deleting or importing in the Library and the talents library,
  a Cortex draft, a deposit in the vault, beginning a super timeline, and cheats.
- What a program does is no action, so it never ends one, `load`, `load talents` and `retire`
  included. The game's speed and pauses are the page's clock, never an action either, so no speed
  change, pause or break (416) touches it; a player speed change applies a pending Text draft (391),
  which is that edit's, not the speed's.

A run may still be set up on its first day (day 0): an action then leaves the run. A
timeline has the first day of its first run (`Timeline.first_run`; in timeline 1, Act 2's first):
on a later run's first day the same action ends the timeline and not the run. An action the engine refuses changes nothing. The first
action that ended each is kept with its run and day (`Run.hand`, `Timeline.hand`).

**The marker** (321, 532): from Act 2 on, the Achievements and Programs pages (only those) show the
run's state with its days to the day being run, and, exactly while the Hands-free timelines row
shows (*Rows*, below; 566), the timeline's, each in its row's color; its hover says the rule or, once ended, what was done by hand and when. The Programs tab
row shows it short. There is no locked mode.

**The list** (every entry, each row's reward and when it shows, the wave achievements) is a table
generated from content: [../tables/achievements.md](../tables/achievements.md).

**Rows.** A row shows on the Achievements view once its stage is reached (its `reveal`, a
[visibility](README.md) condition: Act 2's start for Hands-free runs and row 1, a quest, active or done, for the others: 2.4 Feed the Yards for row 3, 2.6 Earth's Armada for row 4 and, 564, Hands-free timelines),
once any of its entries is earned, or, among the ordinary rows only, once `reveal_after` (4) entries of the ordinary row before it
are earned; the reveal is display only. A shown row shows every entry.

**Rewards** (`reward` on the row), live from the moment the row pays, in every later run and
timeline:

- `modifier`: the modifier `key` is multiplied by `value` ([modifiers.md](modifiers.md)).
  Row 3's `ideology_gain_mult` multiplies every Fund's push to its own axis
  ([ideology.md](ideology.md)); row 2's `gap_days_mult` shortens the retirement gap
  ([career.md](career.md)); row 4's `earth_production_mult` multiplies shipyard output
  ([production.md](production.md)); Hands-free timelines' `insight_carry_mult` multiplies the share
  of Insight a timeline hands the next ([timeline-records.md](timeline-records.md)).
- `talent_points` (Hands-free runs): `count` talent points on top of those the Insight held earns
  ([cortex.md](cortex.md)), in every timeline.
- `boredom_cap` (row 1, +100 since 564): `amount` added to the boredom cap, flat ([boredom.md](boredom.md),
  *Cap*); Boredom's help card names Achievements among the cap's sources.

**Wave achievements** (Matt, Dec 7; 290; `content/wave_achievements.json`, every row
`placeholder`), apart from the grid: one per arrival wave, earned on that wave's first win in
any timeline (`achievements::on_wave_won`, at the fight, [arrival.md](arrival.md)), logged
(`wave_achievement`) and named in the timeline's end summary. Kept in the saga
(`Saga.waves_beaten`), so a fall keeps them. Rewards (`reward`):

- `first_run_credits` (wave 1): `amount` credits added at the start
  of each later timeline's first run (`career::new_run`, after the Selene stipend; granted,
  not earned), so from the next timeline on.
- `modifier` (wave 2): `earth_tech_gain_mult`, live at once.
- `opens_act3` (wave 3): shows "Opens: Act 3" and is a record that changes no
  play itself: Act 3 (a draft) opens through the quest chain on the same win, as `battle_won`
  completes 2.9 Silence the Resonator.

The Achievements view shows them in their own section; each is "??" until the arrival has been
seen this career (the `swarm_arrived` flag) or while cheats are on.

## Actions

None: the engine checks everything.

## Params

<!-- params:achievements -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `row_missing_allowed` | 1 | 0 to 100 | Entries a row may miss and still pay its reward. |
| `reveal_after` | 4 | 0 to 100 | Entries earned in an ordinary row that reveal the next ordinary row. |
<!-- /params -->

Conditions, rows and rewards are content (`content/achievements.json`, `content/achievement_rows.json`).

## Content

`content/achievement_rows.json`: six rows, each with its `stage`, `reveal`, `reward` and
`reward_description`, and `hands_free` (`run` or `timeline`) on the two hands-free ones. `content/achievements.json`: six entries a row (Matt's Dec 9-10 set,
321; the hands-free rows, 532), each with its `row`, one `condition` and a `description` (display text). The hands-free
entries: `experiments/results/532_handsfree_achievement_rows_and_ideology_floor/`. Every number but the four
battle entries' is aimed at a timeline, one a row ([rulings](../rulings/achievements.md)), as read in
`experiments/results/533_achievement_numbers_pass/`; the battle entries' (Iron Wall, Full Roster, Unmanned Defense,
Overwhelming Force) were set to 327's
wave scale and ship prices (Full Roster's condition to any classes), by 321's targets:
`experiments/results/327_wave_strength_scale/`, and to 330's and 331's scales (Iron Wall,
Overwhelming Force; 331 on the hands-free set's careers, skilled winning no wave 3 at its scale):
`experiments/results/330_skilled_learns_from_handsfree/`, `experiments/results/331_handsfree_retune_and_skilled_fallback/`;
to 337's fewer, stronger ships (Iron Wall back to no ship lost; Full Roster kept at 3 classes,
its set earning it at 339's ship price; 559 raised wave 2, making Iron Wall harder, and retuned nothing): `experiments/results/339_player_ship_price_and_battle_achievements/`. A
program set for each entry with what it earns: `configs/sim/achievements/`,
`experiments/results/328_program_variables_and_achievement_programs/`.

