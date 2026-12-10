# Timeline (module `timeline`, variant `draft`)

Act 2's loop (216, phase 1: the calendar, the arrival, the temporal reset and the timeline
records; the arrival's battle is [arrival.md](arrival.md)) and, still **draft**, Acts 3 to 5's mechanics (the repel, entanglement, the
vault, the super timeline, the ending): placeholder numbers and text, for Matt to keep, cut
or rewrite. The story they serve is [../arc.md](../arc.md) and
[../storyline.md](../storyline.md). Nothing here runs before the swarm's reveal (quest 1.7),
so Act 1 doesn't see it.

## Rules

**The reveal.** Act 1's last beat, quest 1.7 Deep Space Telescope, completes when the Deep
Space Telescope global project first does ([events.md](events.md)). It sets the career flag
`swarm_revealed`, opens the Timeline and Earth Tech panels, retires Act 1's one run at once
([career.md](career.md), *Act 1's end*), and Act 2 begins; all of that stays for the career. The Telescope itself is a `timeline` project: a timeline's end
takes it, and re-funding it brings back only its passive ([projects-rows.md](projects-rows.md)). The
draft `quiet_days` condition counts days this run since the player's last order (`Run.last_order`:
the run's day of the last applied action other than a cheat; programs don't count).

**The calendar.** From the reveal a **timeline** runs: its number, its Earth Tech
([earth_tech.md](earth_tech.md)) and its
calendar day, `Timeline.day`, counted from the first day of `start_year` (2100). The year is
`start_year + day / days_per_year` (economy's 365): a day is still a tick. Timeline 1 starts
at the reveal (step 17 of the reveal's tick, after Act 1's end retired the run) on the eve
of `act2_year` (2120), then moves a day as every timeline start does, so Act 2's first
run's day 0 reads 2120, day 1; every later timeline starts on day 0, 2100. (A CompleteQuest
cheat that finishes the Telescope runs that last step itself, so the same holds.) Act 1 has no
calendar (the UI dates it 2100 to 2120): its end's gap moves none, as no timeline exists yet
(`timeline::on_retire` returns), and a player who never finishes the Telescope never reaches
a timeline's end. Every later timeline runs its calendar whether or not the Telescope has
been rebuilt. **Each later retirement moves the calendar by the retirement gap**,
`career.gap_days` (five years, Matt's placeholder, less the Cortex's cut; [career.md](career.md)), the one gap of every act, and
sends the run's Earth Tech first. The gap is played day by day for Earth Tech's passive growth
(232, [earth_tech.md](earth_tech.md)) and the swarm's scouts ([scouts.md](scouts.md)). A gap
never crosses the arrival: it stops on the arrival's eve, so the swarm still comes on its fixed
date, the next day. From the arrival there is no retirement, and a forced one moves no
calendar ([arrival.md](arrival.md)). The `calendar_year` condition reads the year
([events.md](events.md)).

**The day's last step** (after retirement, before the activity trim): Earth Tech's day
(earth_tech.md: tracks grow, the run's stock goes to Earth, the stock adding to this
timeline's `earth_tech_made`); the calendar day rises; the swarm's scouts' day (scouts.md:
waves, production, fire, intel); on the arrival day the swarm arrives, and from then on the
arrival's day (repair, the wave due: arrival.md).

**The arrival** is a fixed date: `arrival_year`'s (2200) first day, the same in every
timeline. Nothing pushes it. Once the swarm has learned entanglement (draft, below) the
arrival day is divided by its strength, `entangle_mult`; a super timeline's is
`super_arrival_days`. It is never before the timeline's first day plus one.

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
   The web app replays each wave in the battle view ([../ui/battle.md](../ui/battle.md))
   from its record; `hh-sim timelines` reports them.

**A timeline ends** (the temporal reset; or a super timeline begins). The timeline goes to
the history (`TimelineEnd`): number, calendar day and year, Earth Tech made, strength,
outcome, its credits earned and each axis's investment (both counted from its start in
`Timeline`: timeline 1's from the reveal, so Act 1's runs are not in them; 234),
the arrival's waves fought (`battles`), and its warships (those that met the arrival), intel
rank, swarm strength and scouts. Then:

- *Wiped:* everything a retirement wipes, and the career hard-resets to run 1: retirements,
  lifetime totals, bests, ideology (bests and carried scores), the adversaries' Attention
  (Attention and count) and ATLAS's state (not his `atlas_met` flag), gap days, peak power, and `timeline`
  (persistent, global) projects with every reward and building they give, `if` and the
  Archive's Blueprints included (a super timeline keeps `timeline` projects). Research goes
  back to its start (`research::timeline_reset`, 219): the career's `researched` empties
  but for the career-flag items (Programming, Accelerated Scheduling: purchase and flag
  kept). The calendar
  starts over in a new timeline, and with it its Earth Tech (every row, earth_tech.md) and its scouts, intel and warships ([scouts.md](scouts.md)). Funding never survives (it is the run's). The Cortex's setup goes
  with the career, and the run's Insight with the run ([cortex.md](cortex.md)).
- *Kept:* flags, owned and used
  ids, seen events, quests and sub-objectives, achievements, the log, the program library
  (programs and loadouts) and its startup mark, `forever` projects (progress and completions), and the last
  run's record (display: a run retired on the fall's tick shows its summary first; 234).

A new run of the next timeline begins at once, its Insight the Insight record's share. What
passes back in phase 1 is achievements, the library and the timeline records.

**Timeline records** (automatic, permanent, named apart from a run's bests). From the
history, each record is the best of any ended timeline; before the first end each is 0 and
does nothing. Each formula is a placeholder, closed-form, its numbers params:

- *Credits:* the most credits earned in one timeline, `C`, multiplies every credit the rules
  pay by `1 + record_credit_bonus × C / (C + record_credit_half)`,
  in `attention::produce` (buildings, commands, launches; the cheat building's credits skip
  it); a launch's pay as its activity line and the trade view show it is before the
  multiplier.
- *Investment, per axis:* the most positive investment in the axis in one timeline (each
  Fund's push to it, counted in `Timeline.invested`; what funding another axis
  takes from it is ignored) is read as a rank on the ideology's own thresholds
  ([ideology.md](ideology.md)), with no limit (295): its factor below levels off by itself. The Fund cross-penalty that
  axis takes when another axis is funded is multiplied by `1 / (1 + record_cross_per_rank ×
  rank)` (Matt, message 6840: fund an axis in one timeline and its losses hurt less in the
  next).
- *Earth Tech* (246): the most Earth Tech made in one timeline (`TimelineEnd.earth_tech_made`,
  Active), `E`, gives Earth Tech control a base of `record_focus_max × E / (E +
  record_focus_half)` in every later timeline ([earth_tech.md](earth_tech.md), *Focus*).
- *Insight* (223): the most Insight one timeline ended with (`TimelineEnd.insight`, the
  carried share included); each new timeline's first run starts with `cortex.timeline_carry`
  of it ([cortex.md](cortex.md)).

The view carries the year, the arrival year, the records and what each does, and the last
end against the one before it with the records before and after it (the timeline summary;
its rows include the fleet's strength estimate as it met the arrival, 258).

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

**The draft features** are career flags their quests set: `vault` (4.1 The Vault), its goal
an amount of Earth Tech made in one timeline ([../arc.md](../arc.md)). Quest 3.2 Rules for
Building keeps its place with no unlock until Act 3 is designed (293: the Meta panel's reset
plan is gone; the startup program, Bootstrap's, replaces it:
[programs-verbs.md](programs-verbs.md#startup-program)). **Run start** (`timeline::run_start`, a
new run's step 13: [career.md](career.md)) loads it, after a carried super timeline's resources.

**Vault** (draft; `deposit`): moves the run's whole tachyon stock into the vault, which
outlives every timeline. **Super timeline** (draft; `begin_super_timeline`): legal once the
vault holds `super_tachyon` and no quest waits on the vault's stock; spends it and ends the
timeline into a super timeline. Inside one, each retirement keeps `super_carry` fractions of
those resources for the next run.

**Distract** (content, plus one rule in programs): the Novelty Simulation research (shown
once quest 1.7 is done) opens a command whose flat boredom is −10, so each run takes 10
boredom off (never below zero) for 200 credits; like an effect command it needs its full
cost.

The Sandbox cheat freezes the date while on, Earth Tech's own growth with it, and keeps its
days out of the timeline's credits and investment records ([cheats.md](cheats.md)).

## Actions

`deposit {resource}`, `begin_super_timeline`. Any non-cheat action also stamps `Run.last_order`.

## Params

<!-- params:timeline -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `start_year` | 2100 | 0 to 100000 | The calendar's first year: every timeline after the first starts on its first day. |
| `act2_year` | 2120 | 0 to 100000 | The year Act 2 starts in timeline 1 (Act 1, uncounted, spans the years before it). |
| `arrival_year` | 2200 | 0 to 100000 | The swarm arrives on the first day of this year, the same date in every timeline (before entanglement). |
| `entangle_mult` | 1.5 | 1 to 100 | The swarm's strength once it learns entanglement (after the first false victory). |
| `repel_science` | 3000 | 0 to 100000000 | Earth Tech made this timeline that repels the swarm once, from Act 3. |
| `return_days` | 600 | 1 to 10000000 | Calendar days until a repelled swarm returns. |
| `super_tachyon` | 3000 | 0 to 100000000 | Tachyon in the vault a super timeline spends. |
| `super_arrival_days` | 36500 | 1 to 10000000 | Calendar days to the swarm in a super timeline. |
| `super_carry` | credits 0.25, dyson_material 1, neodymium 1 | 0 to 1 | Fraction of each resource a super timeline's retirement keeps for the next run. |
| `record_credit_bonus` | 1 | 0 to 100 | The credit record's most extra credits: its multiplier approaches 1 + this. |
| `record_credit_half` | 1000000 | 1 to 1000000000000 | A timeline's credits earned that give half the credit record's bonus. |
| `record_cross_per_rank` | 0.1 | 0 to 100 | Per record rank: the axis's Fund cross-penalty is divided by 1 + this × rank. |
| `record_focus_max` | 0.25 | 0 to 1 | The Earth Tech record's most base control (Focus share): its base approaches this. |
| `record_focus_half` | 100000 | 1 to 1000000000000 | A timeline's Earth Tech made that gives half the Earth Tech record's most base control. |
<!-- /params -->

## Content

Resources `tachyon`, `neodymium`, `dyson_material`; buildings Tachyon Condenser, Neodymium Mine, Dyson Foundry; the Novelty
Simulation research and Distract command; the Dyson Sphere project; Act 2's quests 2.1 The
Lunar Frontier (a Proving Grounds), 2.2 Artificial Cognition (its project), 2.3 Feed the
Yards (`timeline_launches`), 2.4 Earth's Armada (`fleet_share`), 2.5 First Encounter (after a
fall, `wave_won`), 2.6 Silence the Resonator
(`battle_won`: the mothership destroyed), then Acts 3 to 5's draft quests and the
Epilogue ([../arc.md](../arc.md)); nav tiles `timeline`, `earth_lab`, `vault`,
`dyson`. Fixed in code (`timeline.rs`):
`swarm_revealed`, `tachyon`, `dyson_sphere`, the `vault` flag and
`REPEL_FROM_ACT`. A save from before the Earth Tech rename loads `earth_science` as
`earth_tech_points`, and one from before 293 drops `saga.reset_plan` (`GameState::from_json`, an older autosave the web app tries on this build included).
