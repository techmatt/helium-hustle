# Cheats

Split from [README.md](README.md) (256). Debug actions, none of them a rule a player meets;
the UI offers them only while Cheats are on (the Menu's Settings).

The cheats are actions (`Action::Cheat`, `cheat.rs`), so a cheated game replays exactly
(Settings' Cheats offers Set current quest, the Menu's Saves the checkpoint starts; the
Retirement page's Test modes box, Sandbox; the Developer section, `?dev`, warships, to arrival and
Insight grants; Programming unlocks and Kept research, below, are sent by the page itself; the rest are for tests and the browser scripts, web/README.md): **grant** adds to a resource up to its cap (not processors or boredom),
**set boredom** sets it up to its cap (at the cap the run retires on the next tick; Act 1
has no cap, so any amount), and
**jump ahead** marks a jump whose days then pass as usual, **complete research** finishes
every research item not done this run (free; known to the career as if bought, so later
runs see it), **complete quest** completes the active main quest as play would (its
unlocks and rewards, its condition unmet; the Epilogue is refused), **project costs** sets a
project's costs for the rest of the career in place of its row's (state `cost_overrides`,
absent while empty; a debug checkpoint's override, [checkpoints.md](../checkpoints.md)), and the **cheat building** (1 credit, `Run`'s `cheat_buildings`, absent while
0, gone at retirement) adds per copy, unboosted, 1000 credits a day and 10 a day to every
other resource the Resources panel shows (but land, processors and boredom) and takes 10
a day off boredom, down to 0 (`cheat::tick`, after boredom grows). The **debug timeline**
(232; each needs a timeline and sets `accelerated`): **warships** adds `count` ships, equal
points on every colored type as the yards build, at full hull (and `scouts_seen`, for the Space screen), and **to arrival** moves the calendar to the arrival's eve. **Earth Tech row** (277; needs a
timeline) reaches one Earth Tech row, or a "Pick one" part and its row, at once with no
points added: `hh-sim late-row`'s override, a late row's building read from a timeline's
start. **Programming unlocks** (293, `programming_unlocks`) owns every programming unlock,
free: the career flags `programming`, `program_logic`, `logic_if` (Conditional Logic's) and
`metaprogramming` (no note, no other reward). It is no accelerator: it sets `cheated`, not `accelerated`. The
view's `programming_unlocks_owned` says whether all are owned; the web store sends it
on a redraw whenever Cheats are on and they aren't (a new game, a loaded save, Cheats
switched on), except while another tab holds the game, a Story replay shows or the autopilot
plays (then on the next redraw after), so with Cheats on (the browser's default) a game owns them from day 1;
switching Cheats off takes nothing back.
**Kept research** (476, `kept_research {research}`) owns one research kept for good, free, as
one bought in an earlier run (its career flag, and `researched`; refused on any other research,
or before the one it builds on): the "New game from…" starts' override, no accelerator.
**Side quest** (501, `side_quest {quest}`) counts one side quest as completed in an earlier run:
its lasting reward holds from now, as on a run's day 0; what a completion gives once (2.d's ship)
is not given; nothing for one already completed, refused on any other event. The "Mid-Act 2"
start's override, no accelerator.
The cheats' numbers are debug constants in
`cheat.rs`, not config. Any cheat sets the
state's `cheated` mark for good (absent from an honest game's JSON; shown only in the
debug info); no rule reads it.

Two **accelerators** are debug-only, for zooming a career through the arc
([simulator-measuring.md](../simulator-measuring.md#accelerators)). **Boost** sets the career's factors (1 is
off; state `boost`, absent until set): `production` multiplies every resource made but
science (buildings, commands, launch payouts: one place, `GameState::produce`), `research`
science made, `boredom` boredom's growth (the boredom multiplier). **Autopilot** marks
where a sim player took over toward a target; its actions follow as any others. Either
also sets `accelerated` (absent while false), which `hh-sim vs-human` refuses; so do the
cheat building, complete research and quest, and the debug timeline's warships and jump
(`cheat::accelerates`, the one list). No honest
game, the golden or a report uses a cheat, so none moves `RULES_REVISION`.

## Sandbox

**Sandbox** (256, `sandbox {on}`; ruling: [rulings/game.md](../rulings/game.md), *Sandbox
run*) is a test mode for the base's economy on its own, apart from the timeline's length.
It switches at once, on the current run (`Run`'s `sandbox`, absent while off); switched off,
play goes on from where it stands. It is no accelerator. While it is on:

- **Boredom is frozen.** The day skips its growth and phase step, and its stock (and its
  by-source tally) is put back before the day's rate is taken, so commands, Dream and the
  cheat building don't move it either (a quest's one-time relief, 2.1's, still does: it is paid once a career); Burnout doesn't fire (Running on Fumes can, if a cap source is sold or idled) and the cap
  retires nothing. Insight is held the same way (Introspect, free with boredom held, would
  otherwise earn talent points for nothing).
  Boredom's clock (`boredom::clock`) is the run's day less its Sandbox days (`sandbox_days`,
  absent while 0), so the phase and escalation resume where they froze.
- **The calendar is frozen.** The run's day goes on; the timeline's date doesn't, so no
  scouts, waves, arrival, shipyard output or alert level change (`timeline::tick` stops after
  Earth Tech's day). Earth Tech's own growth (passive and projects) pauses, and its view
  shows none; what HELIOS sends still counts, toward the tracks and the timeline's Earth
  Tech made. The Space view's per-day rates (intel, alert level, keels) still show what a
  running calendar would do.
- **The run can't retire** (`career::retire_blocker`: the Retire button, a program's
  `retire` line, so no autoplayer's stale-run retirement either), but for Act 1's end: the
  Telescope's completion retires the run in Sandbox too.
- **Nothing counts toward records:** the timeline's credits earned, Fund investment, Insight made (its
  records) and launches (shipyard output, [production.md](production.md)) don't grow, nor the best ideology ranks and scores (they track again once it is
  off: quests and projects read them). A run with any Sandbox day sets no best-run record (best run days, credits and shipments, peak power;
  `cheat::sandboxed`), even after it is switched off; its lifetime totals still count.
  Achievements count in Sandbox (Matt, Dec 7; 282: cheats and the Sandbox run count).

The bottom bar shows a SANDBOX tag while it is on, with Cheats on or off.
