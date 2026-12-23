# Programs: verbs and the startup program

Split from [programs.md](programs.md) (lines, running, `if`, locks; actions: [programs-actions.md](programs-actions.md)); conditions and
readings are in [programs-readings.md](programs-readings.md), the text forms in
[programs-text.md](programs-text.md).

## Pad lines

`load pads [good]` and `launch pads [good]` (393) are the commands Load Pads and Launch
Pads as program lines (`{"op": "command", "command": "load_pads", "target": "he3",
"count": 2}`), one form each: with a good, that good's pads alone (`target` a traded good,
else refused); with none, every pad. A repeat count goes first as on any command (`2x load
pads`, `BATCH x load pads`). Each run is the command's row, its costs and boredom
([commands.md](commands.md)); with no pad that would take cargo, or none that would launch,
the line is **done**: its day, no costs, no boredom (for the tab's light a skip, "no pad
ready"). The plain line is open as its command is, before program logic; a line naming a
good needs program logic.

## Verbs

`act` lines (`state::Verb`). The target slot is typed by the verb; `tab` is a program
(0-based, or `"this"`: *`this`*, below); the amount is `{"n": N}` or `"all"`; JSON `verb` is the snake_case name. A program
loops, so a verb whose goal already holds is **done** (its day, nothing else); one that
can't act fails.

| Verb | What it does |
|---|---|
| `set pads <good> up to N` | (468) While fewer than N pads carry it, one run switches as many others as it needs: No cargo first, then empty, then returning, then loaded, least cargo first, ties in pad order. Each switches as by hand ([shipments.md](shipments.md)): a loaded pad's cargo goes back to its good's stockpile, a returning pad keeps its timer, a paused one stays paused. Done with N or more on the good, switching none away. Fails only when N can't be reached (fewer than N pads owned, or the active quest doesn't allow the good), having switched what it can. Two lines asking for more pads than there are keep taking them from each other: the player's to fix. |
| `run <building> <N \| all>` (`run`; amount required, 0 allowed) | Sets exactly N running, or all owned when N is more (`all`: all owned), as Set Active; `run X 0` stops them. Done when already so. Only a building with upkeep (269, [buildings.md](buildings.md)), the line refused otherwise. |
| `set mass driver <good>` (`set_mass_driver`; a traded good) | The good the Mass Driver carries, as Set Mass Driver Good ([shipments.md](shipments.md)); done when it already carries it; fails where that action is refused (no Mass Driver owned). Locked until the Mass Driver is unlocked. |
| `research <item>` | Buys it, as Research does; done once researched, this run or for good (458: never locked by it). `research cheapest`: the cheapest on sale ([programs-readings.md](programs-readings.md)). |
| `load <saved program> into <tab>` (`load_program`; `target` a name) | Done when the tab already holds exactly the lines of the first loadout of that name (`holds_loadout`), its pointer left alone; else loads it, as `load_loadout`, from the top (into its own tab too, ending the day's runs: the new lines start the next day). (395) Never over unsaved edits ([programs-library.md](programs-library.md), *Unsaved edits*): the named tab holding them, its own included, the line doesn't load and is done, the day only, counted by its tab's light as a pad line with no pad ready ("Program B has unsaved edits"). (391) Naming `<no saved programs>`, the empty library's one dropdown entry, with no program of that name: does nothing, done. |
| `load {<line>; <line>} into <tab>` (`load_inline`; 410; `target` the lines' text, `; ` between) | Inline code: plain lines only (commands, verbs and `breakpoint`: Matt, Dec 20, 429; no `continue` or `break`, 463), never `if`, `else if`, `while`, `else`, `until done`, a note or a variable (a `SET` line too: the variables' bookkeeping reads only a line's own), at most `max_entries`; each is checked as a line of its own when written, the first error shown on the `load` line ("in the braces, line 2: …"). Otherwise as `load_program`: done when the tab already holds exactly those lines; never over unsaved edits; else loads them from the top (`load_inline`), as saved lines with no Library source, the tab marked `Program.inline` ("Program B (inline)"; Ctrl+S goes to Save-as); a Library load, Save or Save-as clears the mark. |
| `assign processors <tab> N` (N may be 0) | Sets the tab's processors to N, or as many as are spare if fewer (360: never taking one from another program; `all`: every one not on another program), as `set_processors`. Done when it already holds that many. A program cut stops at its new count that day; one raised gains them the next. |
| `load talents "<setup>"` (`load_talents`; 360) | Loads the first saved talent setup of that name, as the Cortex's Load button does: a free respec into it, with its auto-spending (`cortex::load_setup`, [cortex.md](cortex.md), *Talents library*); done when `career.cortex_auto` already is that setup (`cortex::following`). Fails with no setup of that name or the Cortex not open; (391) naming `<no saved talents>` with no setup of that name, does nothing, done. |
| `retire` | Fails unless retiring is allowed (career.md); else the run retires at the day's end, as the Retire action. |
| `set speed <speed \| pause>` (`set_game_speed`; amount 1, 3, 10, 50 or 200, 0 for `pause`; 359) | Runs (it costs the day), changing no game state: the clock is the client's. The client stops the days played on the day it ran (`programs::speed_asked`, wasm `advance_run`'s `speed`) and plays on at that speed; `pause` pauses, a breakpoint the player resumes by hand, the program going on from its next line. The story's drops to 1x (355) still win on their day; the line speeds up again when it next runs. 50x and 200x are locked until Accelerated Scheduling, as the speed buttons. Sim players ignore it. |
| `fund <project> [N \| max] [up to N]` (405; JSON `"all"`; 466: `up_to`) | Sets its daily rate on each cost to N, as the Projects panel does, each at most its most a day (`max` or none: the most), every pass. **Done exactly when the project is completed** (a repeatable one: *Fund up to N*, below): until then not done, as an unmet `build ... up to N` ([programs-blocks.md](programs-blocks.md), *Until done*). Completed: done, no rate set. Not open yet: a skip, not done and no trouble (as a `pick` on a row not reached), so a program written ahead of the unlock waits; never a locked line. `fund <project> 0` stops it, done once it runs. |
| `pay atlas [N%]` (`pay_atlas`; amount N only, 0 allowed; 306) | Sets ATLAS's daily Insight rate to N% of today's ask, at most the most allowed; with no amount, matching the ask each day, as `set_atlas_rate` ([attention.md](attention.md), *ATLAS*). Done when the rate already is that; a locked line, its reason the rate's blocker, until he is met and the Cortex is unlocked. |
| `focus <track>[, <track>...]` (`focus`; 420: several, `target` their ids with `,` between, each once, e.g. `"industry,society"`; one track is its id; a line read from JSON has them put in the tracks' own order) | Ticks exactly the named Earth Tech tracks and unticks every other ([earth_tech.md](earth_tech.md)); done when the ticked set is exactly the named one; fails, nothing changed, with no timeline or any named track locked. |
| `pick <option>` (`pick`; a "Pick one" part) | Picks it, as EarthTechPick. Its row not reached: outcome `skipped`, nothing done (counted in full for the tab's status light, not named as trouble in its hover). Row already picked, either part: done. |
| `send science <N>%` (`send_science`; amount N only) | Sets the Earth Tech funnel to N%: a multiple of `funnel_step`, 0 to 100. Done when it already is N; fails with no timeline. |

**Fund up to N** (466, Matt). A repeatable project (a ship class, the Science Institute Grant) never
counts as finished, so its line has its own end, the one test (`goal_met`) wherever a goal is read:
- **`fund <project> [N | max] up to N`** is done once the project has completed N times this
  timeline (`projects::completions`). The last to set a rate wins: the line takes over every rate of
  the project, set by hand or by another line, at the same number too, and they end the day the N-th
  completes, whoever paid for it (`Run.project_until`, by project and resource; `projects::complete`).
  A rate set since, by hand or by a plain `fund` line, replaces it and has no end. Run with N
  complete, the line is done and ends any funding still set on the project (`projects::end_rates`).
  A rate the line replaced doesn't come back.
- **A plain `fund <project>`** is done once one has completed this timeline, and still sets its rate
  every pass, funding one after another.
- **Refused:** `up to` on a project built once, on a rate of 0 or on another verb, and `up to 0`. A
  variable at 0 for N is done; for the amount it stops the funding.
- **The warning** (`programs::warning`; the view's `warnings`, a parsed line's `warning`): a plain
  line of a repeatable project anywhere inside an `until done:`, but `fund <project> 0`. The line runs.

**`fund <ideology> up to rank K`** (431; a command line, not a verb: `Op::Command`'s
`up_to_rank`). A Fund line may carry a rank: it funds as a plain Fund line while that ideology's
rank is below K and is done at K or above (the day, nothing else), as `build <building> up to
N`; a day's repeats stop at K, and a count's days end there. Text `fund humanists up to rank 2`; Blocks gives a Fund row an "up to rank" box; the instructions
panel lists `fund <ideology> [up to rank K]`. K is a whole number; any other command refuses it.

**`this`** (442). A line that takes a tab takes `this` in place of a letter: the tab the line
is running in (`state::Tab::This`). Those are the three verbs with a tab, `load "<program>"
into this`, `load {<lines>} into this` and `assign processors this <N | all>`; it opens with
the line (Metaprogramming). It is read as the line runs (`Tab::at`) and never written back
as a letter: the tab's lines, a saved program and the Library keep the word. From there the line does exactly
what that tab's letter does: a load into its own tab ends the day's runs, the new lines
starting the next day; done when the tab already holds them; held back by the tab's own
unsaved edits. Every reason shown names the tab ("Program B has unsaved edits"). Nested, in
`load {load "X" into this} into D` the inner line ends up in D, so its `this` is D.

**Load failures** (416). A `load <saved program> into`, `load {...} into` or `load talents`
line that fails (outcome `failed`) is listed for the day it failed
(`programs::loads_failed_today`), with why (`load_failed_why`, `programs::load_failure`: no
saved program or talent setup of that name, lines the tab refuses, the Cortex not open; the
view's result carries it as `why`, and 442 a held load's `load_held_why`). A locked one is
skipped free like any locked line, never a failure (452). A load held back
by unsaved edits is done, never failed; it is listed apart for its day with the tab that holds
them (441: `Today.held_loads`, never saved; `loads_held_today`, `load_held_why`). Display only:
the page's break on load failure reads both lists (wasm `advance_run`'s `load_failed` and
`load_held`; [docs/rulings/programs-panels.md](../rulings/programs-panels.md), *Breaks*).

**Metaprogramming's lines** (452): the loads, `assign processors`, `set speed`, `retire`,
`focus`, `pick` and `send science` are locked until that research, their reason "requires
Metaprogramming" ([programs.md](programs.md), *Unlock*).

## Startup program

With Metaprogramming researched, the player may mark one saved program as **startup**
(`Career.startup`, a library slot; absent while none; action `set_startup {loadout}`, null
clears; refused before Metaprogramming or for no such slot). The mark is kept through retirements
and a timeline's end; renaming its slot keeps it, deleting its slot clears it, deleting an
earlier slot moves it up with its slot.

At the start of every run (`timeline::run_start`, a new run's step 13 in
[career.md](career.md): after a retirement, a fall or a won timeline alike) with Metaprogramming, the startup program loads
into the first tab (Program A), as `load_loadout` does (a load the tab can't take leaves it
empty). Processors are as in any new run (436: one on Program A, the rest free,
[programs.md](programs.md)), so a startup program that wants more takes them with its own
`assign processors A <N>` line, its first, say; its lines take their days like any program's. The view's `startup` and `startup_open`; the Library's Load/Save list shows a
Startup button per saved program once Metaprogramming is researched and a "startup" tag on the marked
one.

**The mark is the Program library's, not a save's** (435; the web client's doing, the
engine's rule above unchanged). The page keeps the marked slot beside its library copy
(`hh.library.startup`; `store.ts` `keepStartupMark`) and, on every game it loads (a named
save, an autosave, a restart point, "New game from…", an imported save, a backup's game),
sends one `set_startup` when that game's mark differs. So the program chosen last stays
the startup program, none included; what the loaded run's Program A holds stays until the
next run's start loads it. A loaded game with no Metaprogramming takes no mark (the action is
refused): the page's waits, its Library row still tagged and able to unmark it, moved with
the library as the engine moves its own (`startupMark.ts` `markAfterChange`), and is sent
once it is researched. In a game with Metaprogramming each change to its mark is copied to storage
at once, the live autoplayer's too. A game that refuses the stored library keeps its own
mark with its own library, the stored pair set aside (`hh.library.startup.refused`). The mark in the files: [ui/menu.md](../ui/menu.md).
