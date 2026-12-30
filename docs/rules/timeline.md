# Timeline (module `timeline`, variant `draft`)

Act 2's loop (216, phase 1: the calendar, the arrival, the temporal reset and the timeline
records; the arrival's battle is [arrival.md](arrival.md)) and, still **draft**, Acts 3 to 5's mechanics (the repel, entanglement, the
vault, the super timeline, the ending): placeholder numbers and text, for Matt to keep, cut
or rewrite. The story they serve is [../arc.md](../arc.md) and
[../storyline.md](../storyline.md). Nothing here runs before the swarm's reveal (the quest Deep Space Telescope),
so Act 1 doesn't see it.

## Rules

**The reveal.** Act 1's last beat, the quest Deep Space Telescope, completes when the
global project of that name first does ([events.md](events.md)). It sets the career flag
`swarm_revealed`, opens the Timeline and Earth Tech panels, retires Act 1's one run at once
([career.md](career.md), *Act 1's end*), and Act 2 begins; all of that stays for the career. The Telescope itself is a `timeline` project: a timeline's end
takes it, and re-funding it brings back its passive and its Alert ([projects-rows.md](projects-rows.md)).

**The calendar.** From the reveal a **timeline** runs: its number, its Earth Tech
([earth_tech.md](earth_tech.md)) and its
calendar day, `Timeline.day`, counted from the first day of `start_year` (2100). The year is
`start_year + day / days_per_year` (economy's 365): a day is still a tick. **Every timeline
starts in `act2_year` (2120, day 1; 598, Matt; `timeline::first_day`)**, 80 years before the arrival, with
Earth's tracks begun ([earth_tech.md](earth_tech.md), *When*). Timeline 1 starts at the reveal (step 17
of the reveal's tick, after Act 1's end retired the run) on the eve, then moves a day as that step does,
so Act 2's first run's day 0 reads 2120, day 1. (A CompleteQuest
cheat that finishes the Telescope runs that last step itself, so the same holds.) Act 1 has no
calendar (the UI dates it 2100 to 2120): its end's gap moves none, as no timeline exists yet
(`timeline::on_retire` returns), and a player who never finishes the Telescope never reaches
a timeline's end. Every later timeline runs its calendar whether or not the Telescope has
been rebuilt. **Each later retirement moves the calendar by the retirement gap**, never
past the arrival's eve ([career.md](career.md), *The retirement gap*: its length and what runs in it). From the
arrival there is no retirement of the player's choosing, and a forced one moves no calendar
([arrival.md](arrival.md)). The `calendar_year` condition reads the year
([events.md](events.md)).

**The day's last step** (after retirement, before the activity trim): Earth Tech's day
(earth_tech.md: tracks grow, the run's stock goes to Earth, the stock adding to this
timeline's `earth_tech_made`); the calendar day rises; the swarm's scouts' day (scouts.md:
waves, production, fire, intel); on the arrival day the swarm arrives, and from then on the
arrival's day (repair, the wave due: arrival.md).

**The arrival** is a fixed date: `arrival_year`'s (2200) first day, the same in every
timeline. Nothing pushes it. Once the swarm has learned entanglement (draft, below) the
arrival day is divided by its strength, `entangle_mult`; a super timeline's is
`super_arrival_days` after its first day. It is never before the timeline's first day plus one.

**The swarm arrives.**

1. In a super timeline with the Dyson Sphere project completed: **victory** (draft). The
   calendar stops for good.
2. Otherwise, once per game, from the second timeline on and only once Act 3 is reached (the
   quest before Act 3's opener completed, `REPEL_FROM_ACT`), if `earth_tech_made ≥
   repel_science`: the swarm is **repelled** (draft, the false victory). It learns
   entanglement: its strength becomes `entangle_mult` for the rest of the game, and it
   returns `return_days` later.
3. Otherwise the **battle at the arrival** begins (232, [arrival.md](arrival.md)): three
   waves, the first that day. Earth's fleet wiped out, **Earth falls**: the timeline ends
   `fell`. The mothership destroyed in the last wave, the timeline ends `won` (Matt,
   message 7409: a temporal reset all the same), and `battle_won` holds from then on.
   The web app replays each wave in the battle view ([../ui/battle-view.md](../ui/battle-view.md))
   from its record; `hh-sim timelines` reports them.

**A timeline ends** (the temporal reset; or a super timeline begins). The timeline goes to
the history (`TimelineEnd`): number, calendar day and year, Earth Tech made,
outcome, its credits earned, and the same before the credits record's multiplier
(`credits_base`, what that record reads; 550), and each axis's investment (all counted from its start in
`Timeline`: timeline 1's from the reveal, so Act 1's runs are not in them; 234),
the arrival's waves fought (`battles`), and its warships (those that met the arrival), intel
rank, swarm strength and scouts. Then:

- *Wiped:* everything a retirement wipes, and the career hard-resets to run 1: retirements,
  lifetime totals, bests but the longest run, ideology (bests and carried scores),
  ATLAS's state (not his `atlas_met` flag), gap days, peak power, and `timeline`
  (persistent, global) projects with every reward and building they give, the
  Archive's Blueprints included, and a `forever` project's unfinished progress (558; a super timeline keeps both), and the values of
  `timeline var` variables with them (527). Research goes
  back to its start (`research::timeline_reset`, 219): the career's `researched` empties
  but for the career-flag items (Programming, Conditional Logic, Metaprogramming, Accelerated and Priority Scheduling: purchase and flag
  kept). The calendar
  starts over in a new timeline, and with it its Earth Tech (every row, earth_tech.md) and its scouts, intel and warships ([scouts.md](scouts.md)). Funding never survives (it is the run's). The Cortex's setup goes
  with the career, and the run's Insight with the run ([cortex.md](cortex.md)).
- *Kept:* flags, owned and used
  ids, seen events, quests (completed and skipped) and sub-objectives, achievements, the log, the program library
  (programs and loadouts) and its startup mark, the program tabs as they are (549), the Talents library (saved setups, 360),
  the excess-production setting (299), the Programs editor's unlocked lists (376), `forever` projects' completions, the
  values of `forever var` variables (527), the longest run (`best_run_days`, 371: boredom resistance reads the career's), and the last
  run's record (display: a run retired on the fall's tick shows its summary first; 234).

A new run of the next timeline begins at once, its Insight the Insight record's share. What
passes back in phase 1 is achievements, the library and the timeline records.

**Timeline records** (216; 324's wave bonus): the credits, per-axis investment, Earth Tech and
Insight records, each the ended timeline with the best effect times its wave bonus, and
the timeline summary: [timeline-records.md](timeline-records.md).

**The chronicle** (243, display only: no rule reads it; `crate::chronicle`). Each timeline
records what the Timeline view draws ([../ui/timeline.md](../ui/timeline.md)), kept through
retirements and archived in its `TimelineEnd`: every run (its start and end, days, credits
earned, Helium-3 shipped, best launch, and why it ended: `retired`, `forced_retirement`,
`act1_end` or the timeline's outcome), a chart sample on each calendar year's first day and at each run's
start and end (Earth Tech's tracks summed, Earth's fleet strength estimate (281, Matt; before it the ships' costs summed), credits
earned this timeline, and each axis's score, none inside a gap), and a pin for each log entry
of kind `earth_tech`, `quest`, `research`, `project` and each scout wave. Act 1's run and
pins are dated in Act 1's own days in `Career::act1`, and timeline 1 takes them at the
reveal with Act 1's length. The view adds
when a retirement now comes back online (the gap stopped on the arrival's eve), each pin's
name and what it opened, and the chart's figures now.

**The draft features** are career flags their quests set: `vault` (The Vault), its goal
an amount of Earth Tech made in one timeline ([../arc.md](../arc.md)). The quest Rules for
Building keeps its place with no unlock until Act 3 is designed (293: the Meta panel's reset
plan is gone; the startup program, Metaprogramming's, replaces it:
[programs-startup.md](programs-startup.md)). **Run start** (`timeline::run_start`, a
new run's step 13: [career.md](career.md)) loads it, after a carried super timeline's resources.

**Vault** (draft; `deposit`): moves the run's whole tachyon stock into the vault, which
outlives every timeline. **Super timeline** (draft; `begin_super_timeline`): legal once the
vault holds `super_tachyon` and no quest waits on the vault's stock; spends it and ends the
timeline into a super timeline. Inside one, each retirement keeps `super_carry` fractions of
those resources for the next run; only the credits it doesn't keep go to the shipyards (526).

The Sandbox cheat freezes the date while on, Earth Tech's own growth with it, and keeps its
days out of the timeline's credits, investment and Insight records ([cheats.md](cheats.md)).

## Actions

`deposit {resource}`, `begin_super_timeline`.

## Params

<!-- params:timeline -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `start_year` | 2100 | 0 to 100000 | The calendar's first year: Act 1, uncounted, spans it to act2_year, and shipyard output grows from it. |
| `act2_year` | 2120 | 0 to 100000 | The year every timeline starts in, on its first day (timeline 1's: the reveal, Act 2's start). |
| `arrival_year` | 2200 | 0 to 100000 | The swarm arrives on the first day of this year, the same date in every timeline (before entanglement). |
| `entangle_mult` | 1.5 | 1 to 100 | The swarm's strength once it learns entanglement (after the first false victory). |
| `repel_science` | 3000 | 0 to 100000000 | Earth Tech made this timeline that repels the swarm once, from Act 3. |
| `return_days` | 600 | 1 to 10000000 | Calendar days until a repelled swarm returns. |
| `super_tachyon` | 3000 | 0 to 100000000 | Tachyon in the vault a super timeline spends. |
| `super_arrival_days` | 29200 | 1 to 10000000 | Calendar days to the swarm in a super timeline. |
| `super_carry` | credits 0.25, dyson_material 1, neodymium 1 | 0 to 1 | Fraction of each resource a super timeline's retirement keeps for the next run. |
| `record_credit_scale` | 1000000 | 1 to 1000000000000 | The credit record's multiplier is (1 + C / this) ^ `record_credit_power`, C a timeline's credits before the record's own multiplier. |
| `record_credit_power` | 0.35 | 0 to 1 | The power the credit record grows by: it slows, and never stops. |
| `record_cross_per_rank` | 0.02 | 0 to 100 | Per record rank: the axis's Fund cross-penalty is divided by 1 + this × rank. |
| `record_focus_max` | 0.25 | 0 to 1 | The Earth Tech record's most base control (Focus share): its base approaches this. |
| `record_focus_half` | 100000 | 1 to 1000000000000 | A timeline's Earth Tech made that gives half the Earth Tech record's most base control. |
| `record_wave_bonus` | 0.1 | 0 to 100 | Per arrival wave won in a timeline: its wave bonus, 1 + this × waves, multiplies each of its records' effects. |
<!-- /params -->

## Content

Resources `tachyon`, `neodymium`, `dyson_material`; buildings Tachyon Condenser, Neodymium Mine, Dyson Foundry; the Dyson Sphere project; Act 2's quests, in order:
The Lunar Frontier (a Proving Grounds), Artificial Cognition (its project), Parallel Processing (`programs_same_day`),
Letting Go (`hands_free_run`), Feed the Shipyards (`quest_launches`), Busy Skies (`fleet_share`), The Base Runs Itself (`hands_free_run`),
First Encounter (after a fall, `wave_won`), Silence the Resonator
(`battle_won`: the mothership destroyed), then Acts 3 to 5's draft quests and the
Epilogue ([../arc.md](../arc.md)); nav tiles `timeline`, `earth_lab`, `vault`,
`dyson`. Fixed in code (`timeline.rs`):
`swarm_revealed`, `tachyon`, `dyson_sphere`, the `vault` flag and
`REPEL_FROM_ACT`.
