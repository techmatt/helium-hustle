# Career (module `career`, variant `arc1`)

A game is a career of runs. **Act 1 is one run** (Matt, 288): `career::act1` holds until the
Deep Space Telescope quest's completion sets `swarm_revealed`, and that completion retires
the run at once (*Act 1's end*, below). From Act 2 on a run ends in retirement, forced when
boredom reaches its cap ([boredom.md](boredom.md)) or chosen by the player; the next run
starts at once with a fresh operation, and a few career bonuses earned from personal bests.
A retirement inside a tick is step 16 of [the day](day.md): Act 1's end first,
else a forced one, else a voluntary one a program's `retire` line asked for that day
(programs.md); the Retire action retires between days.

## Rules

**Persists and resets.** Game state is a `Career` (kept across retirements) and a `Run`
(replaced at each retirement, but for what *Passed on* names):

- *Run (resets):* the run's day, every resource (boredom included) but Insight, which a
  retirement carries whole ([cortex.md](cortex.md)), buildings, land bought,
  launch pads, loading priority, markets and their speculators, the wave
  countdown and the credits it counts, overclocks, research bought, every project's funding rates (every
  scope's), events fired and the buildings, panels and projects they enabled, the
  boredom phase, run stats (best launch and best cargo per good among them). The run's ideology scores are replaced by the carried ones.
- *Passed on to the next run:* the program tabs, each from its top with its processors placed
  afresh (549), and the values of `timeline var` and `forever var` variables (527).
- *Career (persists):* run number, retirements, lifetime totals (credits earned, shipments,
  days, buildings built, research completed, launch pay as `trade_credits`), personal bests (longest run in days, most
  credits earned in a run, most shipments in a run), each axis's best ideology rank and best
  score, the ideology scores carried into the next run, ATLAS's state (the action announced, his effects, the share of new Insight set; [atlas.md](atlas.md)), the days spent in retirement gaps, peak power, career
  flags (the program instructions' unlocks and Programming among them), the program loadout library
  and its startup mark ([programs.md](programs.md)), ids researched (this timeline), owned and used, events seen, quests
  (side quests too) and sub-objectives completed, `timeline` (global) and `forever` project
  progress and completions, the Cortex's setup ([cortex.md](cortex.md)), achievements, the log, and the last finished run's summary
  (display: its number, length, whether forced, whether Act 1's end, stats and final ranks,
  and a forced retirement's unseen Running on Fumes ([boredom.md](boredom.md)), for the UI's
  run summary).

**Retirement.** `retire_as` (its steps in order, by function: [day.md](day.md), *A retirement, step by step*) sends
the run's Earth Tech to Earth, logs `retired`, `forced_retirement` or `act1_end`, sends the run's last credits to
Earth's shipyards once the Ships group is open (526, [production.md](production.md)), records the run's summary,
folds the run into the career (adds its stats and day count to the lifetime totals, raises each personal best
it beats, counts a retirement, raises the run number), keeps its ideology scores in the career, runs the
retirement gap (below), then starts a new run. The run's day
count at retirement is its length (a forced retirement counts the tick it happened on).

**Act 1's end.** At step 16, if Act 1 held at the tick's start and no longer does (the
Telescope quest completed at step 12), the run retires as `act1_end`
(`career::Ending::Act1End`), Sandbox or not, before the forced and voluntary checks; the
player has no choice, and Act 2 always starts on a fresh base. It is a normal retirement
(lifetime totals, retirements and run number count; the gap's ideology decay
runs) except: the one-off events whose conditions now hold fire at once
(`events::fire_one_offs`, 297), so `first_retirement`'s Retirement and Projects are there on
Act 2's day 0; `LastRun.act1_end` (and `forced`)
is true, the message row is `act1_end` (`content/messages.json`), and it sets no best-run
record (`best_run_days`, `best_run_credits`, `best_run_shipments`, `peak_power`) and not the flag
`retired_in_act2`, which every other retirement sets (564: 2.i Electric Sheep). The calendar: no
timeline exists when this retirement runs, so its gap moves no calendar
(`timeline::on_retire` returns without one); step 17 then starts timeline 1 at `act2_year`
and moves it a day, so the new run's day 0 reads 2120, day 1 ([timeline.md](timeline.md)).

**The retirement gap** (draft). Between runs `gap_days` days pass (eight years, Matt, 358), less a year
(`days_per_year`) for each of the Cortex's `retirement_years_cut` (`career::gap_len`, at least 0;
[cortex.md](cortex.md), *Effects*), then × `gap_days_mult` rounded down (Earth Tech's Retirement gaps row, 271, counted
when the retirement's own send reaches it; achievement row 2), cut short at the arrival's eve
(`career::gap_passes`, 521), so the swarm still comes on its date, the next day. No boredom or run day passes in
it; only the slow systems run, a day at a time:

- each carried ideology score fades, one below 0 having returned to 0 as the run closed (532; [ideology.md](ideology.md), *Carried scores and the gap*), and what a rank
  gives in the gap (the Rationalist's research, a rank-10 passive) holds only while the faded rank does (521);
- Earth's own research grows the tracks, Focus as the run left it ([earth_tech.md](earth_tech.md), *What carries*);
- the swarm's scouts and Earth's warships have their days ([scouts.md](scouts.md));
- ATLAS's cycle runs on, his effects falling as on a played day and each action he announces there an empty one
  (no land owned: [atlas.md](atlas.md)).

The career counts the gap's days. It is the one gap of every act: at Act 1's end, with no calendar yet, it is
unseen and only the scores fade; from Act 2 on the same days move the calendar. From the swarm's arrival (232,
[arrival.md](arrival.md)) the gap is 0 days: a forced retirement brings the AI back online at once, nothing decays
and the calendar holds.

**Goals at a retirement** (521; `career::last_goals`). A retirement the player asks for between
days first checks the quests, side quests and achievements once more, as a day's end does, so a
goal met while paused counts; no one-off event fires. What completes is told on the new run's
first day. A forced retirement and a program's `retire` follow the day's own check.

**A new run** (a new game is run 1 of a fresh career), in this order:

1. The Cortex's queued plan applies (`cortex::apply_plan`), so its talents count in what
   follows; then a fresh run: every content resource at 0, the config's `starting_buildings`
   (economy) owned and active, the tradeable goods in content order as loading priority.
2. The config's `starting_resources` (economy: 20 energy, 30 land; land × `land_gain_mult`,
   [economy.md](economy.md)), completed projects' `starting_resources` (271), then the
   Insight the career carries ([cortex.md](cortex.md)). Starting buildings take no land.
3. Ideology: each axis's score is the career's carried score, decayed through the gap, or 0 if under
   `carry_min` (0 in run 1 and after a timeline's end, [ideology.md](ideology.md)).
4. The **Selene stipend** (Matt, 536; `career::starting_credits`), in every run but Act 1's:
   `max(credits_bonus_min, floor(best_run_credits × credits_bonus_fraction))`, whole credits. The
   record is this timeline's, 0 until one of its runs ends (Act 1's sets none, and a timeline's
   end clears it), so a timeline's first run gets the least. Granted, not earned: no quest or
   record counts it. In a later timeline's first run, the wave 1
   achievement's credits on top ([achievements.md](achievements.md), *Wave achievements*).
   With the credits come `stipend_propellant` (Matt, 541; `career::starting_propellant`), the same every
   run, granted alike: never produced, on top of whatever else the run starts with.
5. Bonus buildings from completed projects (`starting_buildings` rewards): owned and active, outside the cost curve
   ([buildings.md](buildings.md)), taking no land.
6. Every building now held is recorded as owned in the career.
7. Each seen event's unlocks are reapplied (panels, buildings, projects, side quest 2.a's 50
   science, 2.e's and 2.f's kept research, 2.g's Energy; [events.md](events.md)).
8. Live `starting_research` project rewards' items counted as bought
   (`projects::starting_research`; [research.md](research.md)).
9. Derived resources and pads refreshed (processors from Data Centers, a pad per Launch Pad).
10. The program tabs stay as they were (549, [programs.md](programs.md), *Across runs*), each
    from its top, with one processor on Program A (`start_processors`) and the rest free
    (436), in every new run: a retirement by hand, forced or by
    a program's `retire`, a fall, a won timeline, Act 2's first run. Program variables start
    over (328), each taking its `var` line's value, but (527) a
    `timeline var`'s and a `forever var`'s value stays
    ([programs-variables.md](programs-variables.md)).
11. Fresh markets: a new swing each, every demand level at rest ([demand.md](demand.md)), no
    speculators, no credits counted and a full countdown to the first wave
    ([speculators.md](speculators.md)).
12. Boredom phase 1.
13. The later acts' run start (`timeline::run_start`, [timeline.md](timeline.md)): a super
    timeline's carried resources (draft), then, once Metaprogramming is researched, the startup program
    loaded into Program A unless it has unsaved edits (549, [programs-startup.md](programs-startup.md)).
14. The Cortex: every active start-of-run talent pays (`cortex::run_start`), then waiting
    additions start (`cortex::promote`, [cortex.md](cortex.md)).
15. (595) The hands-free quest open now, if one is, is the one this run can count for
    (`Run.quest_at_start`, [events-conditions.md](events-conditions.md)).

A timeline's end (at the arrival: the fall, or the win after wave 3; the temporal reset) hard-resets the career itself
to run 1, keeping less than a retirement does: [timeline.md](timeline.md).

**Career bonuses.** Derived from the career on demand, never stored:

- *The Selene stipend*, above (applied once, at run start).
- *Boredom resistance* (371, Matt; shown on the Retirement view and in Stats' Active
  modifiers): `1 − max × clamp((best_run_days − idle) / (full − idle), 0, 1)`, `max`
  `boredom_resistance_max`, `idle` an idle run's length (`career::idle_run_days`: the base
  growth alone from 0 to `base_cap`, phase by phase and the last phase year by year with the
  escalation, in closed form) and `full` the whole timeline to the arrival (`start_year` to
  `arrival_year`). It multiplies the daily growth and every command's added boredom
  ([boredom.md](boredom.md)), stacking with the Abstract Theorems. `best_run_days` is the
  career's: a timeline's end keeps it ([timeline.md](timeline.md)) and counts the run it cuts short.
- *Peak power* (`peak_power`): the most energy buildings made (gross, before upkeep and caps) in one
  day of any finished run, folded in at retirement. A figure to show; no rule reads it (521).

## Actions

- **Retire** (`{"type": "retire"}`): voluntary retirement, exactly as a forced one but logged
  `retired`. Refused in Act 1 ("not in Act 1"; `career::retire_blocker`, which a program's
  `retire` line and the view's `can_retire` also ask). Illegal until the `retirement` panel
  is enabled this run, which the silent `first_retirement` event does at Act 1's end (Act
  2's day 0); seen events reapply it at every later run start. Refused while Sandbox is on ([cheats.md](cheats.md)). Refused from the
  swarm's arrival (232: no retirement from then on).

## Params

<!-- params:career -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `credits_bonus_fraction` | 0.1 | 0 to 10 | The Selene stipend: this fraction of the timeline's best run's credits earned (whole credits). |
| `credits_bonus_min` | 1000 | 0 to 100000000 | The Selene stipend: the least it is, in every run after Act 1. |
| `stipend_propellant` | 20 | 0 to 1000000 | The Selene stipend's propellant, the same in every run after Act 1. |
| `boredom_resistance_max` | 0.25 | 0 to 1 | Boredom resistance's cut to boredom growth for a longest run lasting the whole timeline (0 at an idle run's length, linear between). |
| `gap_days` | 2920 | 0 to 100000 | Days of the retirement gap, simulated day by day (slow systems only). |
<!-- /params -->

The starting resources and buildings are economy params (`configs/baseline.json`).

## Content

`content/events.json` `enable_nav_panel: retirement` (`first_retirement`);
`content/projects.json` `starting_buildings` rewards.
The panel id `retirement` is fixed in code (`career::RETIREMENT_PANEL`: retiring needs it
enabled).

## Port notes

- Conflict: starting credits (the Selene stipend's share). The handoffs say best run credits / 100; the data's
  `career_credits_bonus_fraction` is 0.02 (/50). The engine takes neither: its fraction is
  sized so each run's head start makes up for the retirement gap's fewer runs (358).
- Starting land, milestones and quests' run filter: [economy.md](economy.md#port-notes),
  [events.md](events.md#port-notes).
- Candidate: peak power is the gross energy buildings made in a day.
- The port put every processor on Program A at a run's start; since 436 one, the rest free.
- Candidate: the day. Forced retirement is checked after the day count rises, and the next
  run starts at once, in the same tick.
