# Programs: verbs

Split from [programs.md](programs.md) (lines, running, `if`; locks: [programs-locked.md](programs-locked.md); actions: [programs-actions.md](programs-actions.md)); conditions and
readings are in [programs-readings.md](programs-readings.md), the pad lines (`load pads`, `launch pads`,
`set pads`) in [programs-pads.md](programs-pads.md), the text forms in
[programs-text.md](programs-text.md).

## Verbs

`act` lines (`state::Verb`). The target slot is typed by the verb; `tab` is a program
(0-based, or `"this"`: *`this`*, below); the amount is `{"n": N}` or `"all"`; JSON `verb` is the snake_case name. A program
loops, so a verb whose goal already holds is **done** (its day, nothing else); one that
can't act fails.

| Verb | What it does |
|---|---|
| `prioritize <good>[, <good>...]` (`prioritize`; 560; `target` the goods' ids with `,` between, in the order written, which JSON keeps too, e.g. `"propellant,titanium"`) | Puts those goods first in the loading priority ([shipments.md](shipments.md)), in that order, the rest behind them in the order they had (`shipments::prioritize`). Done when they already stand so. Any traded good, made yet or not. A good or a variable written twice is an error; a variable holding a good the line names already is ignored, the first place standing. |
| `run <building> <N \| all>` (`run`; amount required, 0 allowed) | Sets exactly N running, or all owned when N is more (`all`: all owned), as Set Active; `run X 0` stops them. Done when already so. Only a building with upkeep (269, [buildings.md](buildings.md)), the line refused otherwise. |
| `set mass driver <good \| no cargo>` (`set_mass_driver`; a traded good, or `no cargo`: 513) | The good the Mass Driver carries, as Set Mass Driver Good ([shipments.md](shipments.md)); `no cargo` stops it, its cargo kept; done when it already is so; fails where that action is refused (no Mass Driver owned). Locked until the Mass Driver is unlocked. |
| `research <item>` | Buys it, as Research does; done once researched, this run or for good (458: never locked by it). `research cheapest [below N]`: the cheapest on sale (523: that costs less than N) ([programs-readings.md](programs-readings.md)). |
| `load <saved program> into <tab>` (`load_program`; `target` a name; 616: or none and the line's `var` a text variable, whose text is the name as the line runs, [programs-variables-text.md](programs-variables-text.md), *Text*; `load talents` too) | Done when the tab already holds the lines of the loadout of that name (*A `load` line's name*, below; `holds_loadout`; blank lines aside, 492: a saved tab takes the load's, 493), its pointer left alone; else loads it, as `load_loadout`, from the top (into its own tab too, ending the day's runs: the new lines start the next day). (395) Never over unsaved edits ([programs-library.md](programs-library.md), *Unsaved edits*): the named tab holding them, its own included, the line doesn't load and is done, the day only, counted by its tab's light as a pad line with no pad ready ("Program B has unsaved edits"). (391) Naming `<no saved programs>`, the empty library's one dropdown entry, with no program of that name: does nothing, done. |
| `load {<line>; <line>} into <tab>` (`load_inline`; 410; `target` the lines' text, `; ` between) | Inline code: plain lines only (commands, verbs and `breakpoint`: Matt, Dec 20, 429; no `continue` or `break`, 463), never `if`, `else if`, `while`, `else`, `until done`, a note, a `var` line, a list or a line reading one, at most `max_entries`; a line may name or set a variable (503, [programs-variables.md](programs-variables.md)): the loaded line keeps the name, read each time it runs; each is checked as a line of its own when written, the first error shown on the `load` line ("in the braces, line 2: …"). Otherwise as `load_program`: done when the tab already holds those lines, blank lines aside; never over unsaved edits; else loads them from the top (`load_inline`), as saved lines with no Library source, the tab marked `Program.inline` ("Program B (inline)"; Ctrl+S goes to Save-as); a Library load, Save or Save-as clears the mark. |
| `load {} into <tab>` (491; `load_inline`, `target` empty) | Clears the tab as an edit that empties it does ([programs-library.md](programs-library.md), *An emptied tab*: no source, no mark, its lines kept for `undo_clear`) and sets its processors to 0, free for other programs. Done when the tab is empty and has none; an empty tab still holding processors has them set to 0. Never over unsaved edits, processors included, as any `load`. A later `load` into the tab assigns none. |
| `assign processors <tab> N` (N may be 0) | Sets the tab's processors to N, or as many as are spare if fewer (360: never taking one from another program; `all`: every one not on another program), as `set_processors`. Done when it already holds that many. A program cut stops at its new count that day; one raised gains them the next. |
| `load talents "<setup>"` (`load_talents`; 360) | Loads the saved talent setup of that name (*A `load` line's name*, below), as the Cortex's Load button does: a free respec into it, with its auto-spending (`cortex::load_setup`, [cortex-setups.md](cortex-setups.md), *Talents library*); done when `career.cortex_auto` already is that setup (`cortex::following`). Locked until the Cortex is open ("requires the Cortex", 532), whatever setup it names; then it fails with no setup of that name; (391) naming `<no saved talents>` with no setup of that name, does nothing, done. |
| `retire` | Locked in Act 1 (563). Fails unless retiring is allowed (career.md); else the run retires at the day's end, as the Retire action. |
| `set speed <speed \| pause>` (`set_game_speed`; amount 1, 3, 10, 50 or 200, 0 for `pause`; 359) | Runs (it costs the day), changing no game state: the clock is the client's. The client stops the days played on the day it ran (`programs::speed_asked`, wasm `advance_run`'s `speed`) and plays on at that speed; `pause` pauses, a breakpoint the player resumes by hand, the program going on from its next line. The story's drops to 1x (355) still win on their day; the line speeds up again when it next runs. A speed not open yet is locked, as its button isn't shown: "requires Accelerated Scheduling" for 50x, "requires Priority Scheduling" for 200x (563, `programs::speed_locked`). Sim players ignore it. |
| `fund <project> [N \| max] [up to N]` (405; JSON `"all"`; 466: `up_to`) | Sets its daily rate on each cost to N, as the Projects panel does, each at most its most a day (`max` or none: the most), every pass. **Done exactly when the project is completed** (a repeatable one: [programs-fund.md](programs-fund.md), *Fund up to N*): until then not done, as an unmet `build ... up to N` ([programs-blocks.md](programs-blocks.md), *Until done*). Completed: done, no rate set. Not open yet: a skip, not done and no trouble (as a `pick` on a row not reached), so a program written ahead of the unlock waits; never a locked line. `fund <project> 0` stops it, done once it runs. |
| `fund <project> <resource> <N \| max> [up to N]` (470; `resource`) | The rate on that one cost: [programs-fund.md](programs-fund.md), *Fund one resource*. |
| `pay atlas [N%]` (`pay_atlas`; amount N only, 0 to 100) | Sets the share of new Insight that goes to ATLAS until his price is met to N%; with no amount, 100%, as `set_atlas_share` ([atlas.md](atlas.md), *Appeasement*). A number over 100 is an error; a variable over 100 sets 100, as `send science`'s does ([programs-variables.md](programs-variables.md)). Done when the share already is that; a locked line, its reason the share's blocker, until he is met and the Cortex is unlocked. |
| `pay cipher` (`pay_cipher`; no amount) | Pays CIPHER's ransom once (666): [cipher.md](cipher.md), *Programs*. |
| `focus <track>[, <track>...]` (`focus`; 420: several, `target` their ids with `,` between, each once, e.g. `"industry,society"`; one track is its id; a line read from JSON has them put in the tracks' own order) | Ticks exactly the named Earth Tech tracks and unticks every other ([earth_tech.md](earth_tech.md)); done when the ticked set is exactly the named one; a locked line, passed over free, while any named track isn't open (495); fails, nothing changed, with no timeline. |
| `pick <option>` (`pick`; a "Pick one" part, or (664) a Chorus Tech pick, `pick leap ahead <track>` with its track: [chorus.md](chorus.md), *Programs*) | Picks it, as EarthTechPick. Its row not reached: outcome `skipped`, nothing done (counted in full for the tab's status light, not named as trouble in its hover). Row already picked, either part: done. An `if` that skips it holds an `until done:` until its row is picked (592). |
| `reserve <resource> <N \| N%>`, `reserve on`, `reserve off` (`reserve`; `on` and `off` as the target) | Sets a resource's reserve, or the switch for all (663): [reserves.md](reserves.md), *Program lines*. Done when it already is so. |
| `send science <N>%` (`send_science`; amount N only) | Sets the Earth Tech funnel to N%, Earth's share of each day's unspent new science ([earth_tech.md](earth_tech.md)): a multiple of `funnel_step`, 0 to 100. Done when it already is N; fails with no timeline. |

**`assign processors <tab> <N | all>, <tab> <N | all>...`** (509; its own op, not a verb:
`{"op": "assign", "shares": [{"tab": 4, "amount": {"n": 1}}, {"tab": 2, "amount": "all"}]}`,
two shares or more, an amount `{"n": N}`, `{"var": NAME}` or `"all"`). The line pools the listed
tabs' processors with the free ones, gives each number in the order listed, then gives the tab
with `all` the rest; with no `all`, the rest is free. A pool short of the numbers serves the tabs
listed first, and the line's reason names the shortage. Tabs not listed keep theirs, the running tab
too. It sets every count at once (`programs::shared_out`, `share_processors`), so it gives the same
result on every pass and in any order; a tab cut or raised is as with one tab. Done when each listed tab
already holds what the line would give it. Refused as written: a tab named twice, two `all`s. It
fails, moving nothing, when `this` is a tab it also names by letter (only the running tab can tell).
The one-tab line stays the verb above, which never takes from another program.

**Fund lines** (`up to N`, one resource, `up to rank K`): [programs-fund.md](programs-fund.md).

**`this`** (442). A line that takes a tab takes `this` in place of a letter: the tab the line
is running in (`state::Tab::This`). Those are the three verbs with a tab, `load "<program>"
into this`, `load {<lines>} into this` and `assign processors this <N | all>`, and the several-tab line (509); it opens with
the line (Metaprogramming). It is read as the line runs (`Tab::at`) and never written back
as a letter: the tab's lines, a saved program and the Library keep the word. From there the line does exactly
what that tab's letter does: a load into its own tab ends the day's runs, the new lines
starting the next day (`load {} into this` leaves none, and no processors); done when the tab already holds them; held back by the tab's own
unsaved edits. Every reason shown names the tab ("Program B has unsaved edits"). Nested, in
`load {load "X" into this} into D` the inner line ends up in D, so its `this` is D.

**A `load` line's name** (619, Matt; `variables::name_among`), a saved program's or a talent setup's, quoted or a
text variable's: the first saved one with exactly that name, else the first that differs only in capitals. The variables
that program declares, whether it is already loaded, and a failure's note go by the same one. Saving, renaming and
importing mind capitals. (620) A line whose name nothing is saved under carries a warning (`programs::warning`: it still
runs, and fails; a lock's note comes first): No saved program is named "PhaseX". By a text variable, only when none of the
texts it could hold names one ([programs-variables-text.md](programs-variables-text.md)); a `load {...}` line carries
that of the first `load` in its braces; the empty library's placeholder has none.

**Load failures** (416). A `load <saved program> into`, `load {...} into` or `load talents`
line that fails (outcome `failed`) is listed for the day it failed
(`programs::loads_failed_today`), with why (`load_failed_why`, `programs::load_failure`: no
saved program or talent setup of that name (616: or of the text its variable holds), lines the tab refuses; the
view's result carries it as `why`, and 442 a held load's `load_held_why`). A locked one is
skipped free like any locked line, never a failure (452), a `load talents` before the Cortex is open among them (532). A load held back
by unsaved edits is done, never failed; it is listed apart for its day with the tab that holds
them (441: `Today.held_loads`, never saved; `loads_held_today`, `load_held_why`). Display only:
the page's break on load failure reads both lists (wasm `advance_run`'s `load_failed` and
`load_held`; [docs/rulings/programs-status.md](../rulings/programs-status.md), *Breaks*), and runs a fixed one again (645:
[programs-actions.md](programs-actions.md), *A broken load run again*).

**Metaprogramming's lines** (452): the loads, `assign processors`, `set speed`, `retire`,
`focus`, `pick` and `send science` are locked until that research, their reason "requires
Metaprogramming", and some of them longer ([programs-locked.md](programs-locked.md), *Unlock*).

