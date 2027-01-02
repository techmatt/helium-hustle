# Cheats

Split from [README.md](README.md) (256). Debug actions, none of them a rule a player meets;
the UI offers them only while Cheats are on (the Menu's Settings).

The cheats are actions (`Action::Cheat`, `cheat.rs`), so a cheated game replays exactly
(Settings' Cheats offers Set current quest, the Menu's Saves the checkpoint starts; the Developer section, `?dev`, warships, to arrival and
Insight grants; the rest are for tests and the browser scripts, web/README.md): **grant** adds to a resource up to its cap (not processors or boredom),
**set boredom** sets it up to its cap (at the cap the run retires on the next tick; Act 1
has no cap, so any amount), and
**jump ahead** marks a jump whose days then pass as usual, **complete research** finishes
every research item not done this run (free; known to the career as if bought, so later
runs see it), **complete quest** completes the active main quest as play would (its
unlocks and rewards, its condition unmet), **project costs** sets a
project's costs for the rest of the career in place of its row's (state `cost_overrides`,
absent while empty; a debug checkpoint's override, [checkpoints.md](../checkpoints.md)), and the **cheat building** (1 credit, `Run`'s `cheat_buildings`, absent while
0, gone at retirement) adds per copy, unboosted, 1000 credits a day and 10 a day to every
other resource the Resources panel shows (but land, processors and boredom) and takes 10
a day off boredom, down to 0 (`cheat::tick`, after boredom grows). The **debug timeline**
(232; each needs a timeline and sets `accelerated`): **warships** adds `count` ships, equal
points on every colored type as the yards build, at full hull (and `scouts_seen`, for the Space screen), and **to arrival** moves the calendar to the arrival's eve. **Earth Tech row** (277; needs a
timeline) reaches one Earth Tech row, or a "Pick one" part and its row, at once with no
points added: `hh-sim late-row`'s override, a late row's building read from a timeline's
start. Cheats on gives a game no research and no speed (563): the program language and 50x and 200x
are bought ([research.md](research.md)).
**Kept research** (476, `kept_research {research}`) owns one research kept for good, free, as
one bought in an earlier run (its career flag, and `researched`; refused on any other research,
or before the one it builds on): how the saved starts ([checkpoints.md](../checkpoints.md)) own the five of [research.md](research.md)
(*Effects*, `career_flag`), no accelerator.
**Side quest** (501, `side_quest {quest}`) counts one side quest as completed in an earlier run:
its lasting reward holds from now, as on a run's day 0; what a completion gives once (2.d's Science)
is not given; nothing for one already completed, refused on any other event. The "Mid-Act 2"
start's override, no accelerator.
**Sim quest** (564, `sim_quest`) completes the main quest if its goal is `programs_same_day` or
`hands_free_run` (Double Duty, Parallel Processing, Letting Go, The Base Runs Itself), refused on any other: the sim players', and the live autoplayer's
while it plays, at the player's next look after each opens (`agents::Player::new`). It is no
accelerator, and the one cheat that doesn't set `cheated`.
The cheats' numbers are debug constants in
`cheat.rs`, not config. Any cheat but Sim quest sets the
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
game, the golden or a report uses a cheat (but the sim players' Sim quest), so none moves `RULES_REVISION`.
