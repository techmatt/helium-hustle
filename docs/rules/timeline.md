# Timeline (module `timeline`, variant `draft`)

Act 2's loop (216, phase 1: the calendar, the fall at the arrival, the temporal reset and the
timeline records) and, still **draft**, Acts 3 to 5's mechanics (the repel, entanglement, the
vault, the super timeline, the ending): placeholder numbers and text, for Matt to keep, cut
or rewrite. The story they serve is [../arc.md](../arc.md) and
[../storyline.md](../storyline.md). Nothing here runs before the swarm's reveal (quest 1.6),
so Act 1 doesn't see it.

## Rules

**The reveal.** Act 1's last beat, quest 1.6 Deep Space Telescope, completes when the Deep
Space Telescope global project first does ([events.md](events.md)). It sets the career flag
`swarm_revealed`, opens the Timeline panel and the Experiment Lab, and Act 2 begins; all of
that stays for the career. The Telescope itself is a `timeline` project: a timeline's end
takes it, and re-funding it brings back only its passive ([projects.md](projects.md)). The
draft `quiet_days` condition (days this run since the player's last order, `Run.last_order`:
the run's day of the last applied action other than a cheat; programs don't count) stays in
the engine; no row uses it.

**The calendar.** From the reveal a **timeline** runs: its number, its Earth Tech and its
calendar day, `Timeline.day`, counted from the first day of `start_year` (2100). The year is
`start_year + day / days_per_year` (economy's 365): a day is still a tick. Timeline 1 starts
at the reveal on `act2_year`'s (2120) first day; every later timeline starts on day 0, 2100.
Act 1 has no calendar: before the reveal no day and no retirement counts (the UI dates Act 1
2100 to 2120 however many retirements it took), so a player who never finishes the Telescope
never reaches a timeline's end. Every later timeline runs its calendar whether or not the
Telescope has been rebuilt. **Each retirement moves the calendar by the retirement gap**,
`career.gap_days` (five years, Matt's placeholder; [career.md](career.md)), the one gap of every act, and
sends that day's Earth Tech first. A gap never crosses the arrival: it stops on the arrival's
eve, so the swarm still comes on its fixed date, the next day. The `calendar_year` condition reads the year
([events.md](events.md)).

**The day's last step** (after retirement, before the activity trim): the run's whole stock
of `earth_tech_points` (Earth Tech, made by the Experiment Lab from science) goes to Earth,
adding to the spendable Earth Tech and to this timeline's `science_made`; the calendar day
rises, and on the arrival day the swarm arrives.

**The arrival** is a fixed date: `arrival_year`'s (2200) first day, the same in every
timeline. Nothing pushes it. Once the swarm has learned entanglement (draft, below) the
arrival day is divided by its strength, `entangle_mult`; a super timeline's is
`super_arrival_days`. It is never before the timeline's first day plus one.

**The swarm arrives.**

1. In a super timeline with the Dyson Sphere project completed: **victory** (draft). The
   calendar stops for good.
2. Otherwise, once per game, from the second timeline on and only once Act 3 is reached (the
   quest before Act 3's opener completed, `REPEL_FROM_ACT`), if `science_made ≥
   repel_science`: the swarm is **repelled** (draft, the false victory). It learns
   entanglement: its strength becomes `entangle_mult` for the rest of the game, and it
   returns `return_days` later.
3. Otherwise the **battle at the arrival** is lost and **Earth falls**: the timeline ends
   (`fell`), its history entry recording a battle seed (`battle_seed`, one per timeline,
   from the game's seed). The engine never plays the battle: the fall is the rule, and
   Act 2's battle is unwinnable for now. The web app replays it in the battle view
   ([../ui/battle.md](../ui/battle.md)) from that seed and `configs/battle.json`'s `arrival`
   block (209's Early-fleet placeholders), and `hh-sim timelines` plays it natively. No
   battle can be won yet, so the `battle_won` condition never holds.

**A timeline ends** (the temporal reset; or a super timeline begins). The timeline goes to
the history (`TimelineEnd`): number, calendar day and year, Earth Tech made, strength,
outcome, credits earned in all its runs (the one in play included), each axis's investment,
and a fall's battle seed. Then:

- *Wiped:* everything a retirement wipes, and the career hard-resets to run 1: retirements,
  lifetime totals, bests, ideology (bests and carried scores), the adversaries' Attention
  (pressure and count), gap days, peak power, the investment count, and `timeline`
  (persistent, global) projects with every reward and building they give, `if` and the
  Archive's Blueprints included (a super timeline keeps `timeline` projects). Research goes
  back to its start (`research::timeline_reset`, 219): the career's `researched` empties
  and each career-flag item's flag is cleared, but for an `eternal` item (Programming,
  Accelerated Scheduling: purchase and flag kept; Electrochemistry is not). The calendar
  starts over in a new timeline. Spendable Earth Tech goes to 0. Each tech's remaining
  timeline count falls: a `timeline` tech is dropped, a `next_timeline` one lasts one more,
  a `forever` one stays. Funding never survives (it is the run's). The Cortex's setup goes
  with the career, and the run's Insight with the run ([cortex.md](cortex.md)).
- *Kept:* flags (but a non-eternal research item's), owned and used
  ids, seen events, quests and sub-objectives, achievements, the log, the program library
  (programs and loadouts) and `forever` projects (progress and completions).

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
  Fund's push to it and each nudge, counted in `Career.invested`; what funding another axis
  takes from it is ignored) is read as a rank on the ideology's own thresholds
  ([ideology.md](ideology.md)), capped at `record_rank_max`. The Fund cross-penalty that
  axis takes when another axis is funded is multiplied by `1 / (1 + record_cross_per_rank ×
  rank)` (Matt, message 6840: fund an axis in one timeline and its losses hurt less in the
  next).
- *Insight* (223): the most Insight one timeline ended with (`TimelineEnd.insight`, the
  carried share included); each new timeline's first run starts with `cortex.timeline_carry`
  of it ([cortex.md](cortex.md)).

The view carries the year, the arrival year, the records and what each does, and the last
end against the one before it with the records before and after it (the timeline summary).

**Earth techs** (`content/earth_tech.json`) are bought with spendable Earth Tech
(`buy_earth_tech`), once each while held, after their `requires` quest (the Earth Lab
lists a tech only then, or while held). Effects: a modifier
(`boredom_growth_mult` in boredom's multiplier, Boredom Dampers, `timeline` scope;
`ideology_cross_mult` on Fund's cross-penalty, the Consensus Engine: Act 3's draft, after
2.4 Silenced, so never in Act 2) or a feature
(`reset_plan`, `vault`; Acts 3 to 4, draft).

**Reset plan** (draft; the Meta-Controller, `set_reset_plan`): program tab → library slot.
At each new run the planned loadouts load (a load that fails is skipped). Deleting a loadout
drops the entries naming it and moves later slots up with the library.

**Vault** (draft; `deposit`): moves the run's whole tachyon stock into the vault, which
outlives every timeline. **Super timeline** (draft; `begin_super_timeline`): legal once the
vault holds `super_tachyon` and no quest waits on the vault's stock; spends it and ends the
timeline into a super timeline. Inside one, each retirement keeps `super_carry` fractions of
those resources for the next run.

**Distract** (content, plus one rule in programs): the Novelty Simulation research (shown
once quest 1.6 is done) opens a command whose flat boredom is −10, so each run takes 10
boredom off (never below zero) for 200 credits; like an effect command it needs its full
cost.

## Actions

`buy_earth_tech {tech}`, `set_reset_plan {program, loadout | null}`, `deposit {resource}`,
`begin_super_timeline`. Any non-cheat action also stamps `Run.last_order`.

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
| `record_rank_max` | 10 | 0 to 1000 | The highest rank an ideology axis's investment record counts. |
| `record_cross_per_rank` | 0.1 | 0 to 100 | Per record rank: the axis's Fund cross-penalty is divided by 1 + this × rank. |
<!-- /params -->

## Content

`content/earth_tech.json` (4 techs: Boredom Dampers, Consensus Engine, Meta-Controller,
Temporal Vault); resources `earth_tech_points`, `tachyon`, `neodymium`, `dyson_material`;
buildings Experiment Lab, Tachyon Condenser, Neodymium Mine, Dyson Foundry; the Novelty
Simulation research and Distract command; the Dyson Sphere project; Act 2's quests 2.1 The
Countdown (reach 2125), 2.2 Experiments as a Service, 2.3 Drones (the first fall), 2.4
Silenced (`battle_won`, unreachable for now), then Acts 3 to 5's draft quests and the
Epilogue ([../arc.md](../arc.md)); nav tiles `timeline`, `earth_lab`, `meta`, `vault`,
`dyson`; `configs/battle.json`'s `arrival` block. Fixed in code (`timeline.rs`):
`swarm_revealed`, `earth_tech_points`, `tachyon`, `dyson_sphere`, the feature names and
`REPEL_FROM_ACT`. A save from before the Earth Tech rename loads `earth_science` as
`earth_tech_points` (`GameState::from_json`; the web
app drops a save from another rules revision before that, so only hh-sim and test callers
meet it).
