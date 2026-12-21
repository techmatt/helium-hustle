# Rulings: programs

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The rules as implemented: [rules/programs.md](../rules/programs.md). The Programs view, its
editors and gutter: [programs-editor.md](programs-editor.md) (its pages link on).
Readings and the basic gauges: [programs-readings.md](programs-readings.md) (345).

- **One flat program template (2026-11-20).** Every line is `<verb> <target> [amount]`: the
  target slot is typed by the verb, the amount `N`, `up to N` or `all`. No labels or
  jumps (variables: Matt, Dec 10, 328, [programs-panels.md](programs-panels.md)); a new capability is a new verb or reading, never new grammar (`else`,
  below, `%` in conditions, 293, and `while` with nested blocks, 311, are Matt's additions); per-target
  commands (Fund X, Overclock X) are one verb with a target. **Promote and Buy are each one
  parameterized command (Matt, Dec 13; 351, amendment #13174):** one card with a resource
  dropdown on the Commands page, one program line with a resource choice (a dropdown in
  Blocks, `promote titanium` / `buy ice` in text); same per-resource effects, costs and
  unlocks (each target keeps its content row); old per-resource lines in saved programs and
  sim players read as the new one. Fund and Overclock stay per-target commands. Conditions stay
  `<reading> <op> <number>` with one optional `and` / `or`; the right side is
  a number or (328) a variable. **Symbols (2026-11-23):** `op` is `>`, `<`, `>=` or `<=` (and `=`, Matt,
  2026-12-07; 293); the words
  above / below are gone everywhere (text, block view, docs, loadouts); state stores the
  comparison, so saved programs keep working. Pads are addressed only by good. Every line is open wherever program logic
  is, but `if` and Bootstrap's lines, each with its own unlock (*Program logic unlocks*, below, and
  [programs-bootstrap.md](programs-bootstrap.md)). No `wait until`
  (2026-11-22): programs run every day, so `if` covers it. *Defaults (037):* the pad lines run
  the Launch / Load commands' rows; `retire` retires at the day's end like the button.
- **No duplicate instructions, no extra words (Matt, Dec 17; 393).** "Extra words like
  'launch' are bad." The pad commands are **Load Pads** and **Launch Pads** (Commands page,
  help text), one program form each: `load pads [good]`, `launch pads [good]`, no good
  meaning every pad (`all` optional), with `Nx` as on any command. `set speed <speed |
  pause>`; `assign processors <tab> <N | all>` (as the Blocks row); one list entry `fund
  <ideology>` beside `fund <project>`, one `overclock <mining | factories>`. Old forms keep
  parsing as aliases, so existing and saved programs work, but are never listed or offered.
  Blocks, Text, colors and the sim's program text follow. *Defaults (393):* a pad line is its
  command's line (a count, an optional good), done with the step only when no pad can load
  or launch (the verb's behavior, now the old command lines' too, the tab's light yellow
  "no pad ready": confirmed by Matt, message #14968); a good's line still
  needs program logic, the plain one opens with its command; Fund and Overclock keep one
  command each, folded in the list and in a Blocks row's dropdown.
- **`buy land [up to N]` (Matt, Dec 17; 388).** Modeled on `build ... up to N`: one purchase a
  step while the land owned in all (free plus built on) is under N; at N or more it does
  nothing and is done, inside `until done:` too (not done until N is owned). Plain `buy land`
  is unchanged. Blocks has Build's "up to" field; Text, the instructions entry
  (`buy land [up to N]`) and a variable in N follow. *Default (388):* "owned" is
  `economy::land_owned` (ATLAS's count), not the free land alone; a purchase adds
  `land_per_purchase` (15), so it may overshoot N.
- **Blocks: `else`, `while` and `until done:`** (2026-11-23; 311; 374): [programs-blocks.md](programs-blocks.md) (split in 375).
- **The program language unlocks early (2026-11-23).** It opens mostly during Act 1
  (instructions, readings and features may still open there through quests, research or
  projects). Later progression adds little: Process Telemetry's readings (Act 2) and
  Bootstrap's lines (Fringe row 4 since 295, below); a loadout using a line not open yet keeps it
  as a locked line. The `if` step cost exists so a player can watch a program run line by
  line.
- **Verbs are safe to loop (Matt, 2026-12-07; 293).** A program loops, so a line whose goal
  already holds is *done* (its step, nothing else), as `research X` is. `load <saved
  program> into <tab>` is done when the tab already holds exactly that saved program's lines,
  the pointer left alone; a tab holding other saved lines is loaded from the top, one with
  unsaved edits left alone (395: [programs-tabs.md](programs-tabs.md)). **`run <building> <N | all>` replaces `pause` and `resume`**, which go
  everywhere (language, editors, docs, sim loadouts): it sets how many run, exactly N, or all
  owned when N is more; `run X 0` stops them; the same buildings `pause` took. Text still
  reads the command `Run Simulations`.
- **New lines (Matt, 2026-12-07; 293),** open with normal programming: `set mass driver
  <good>`, the good the Mass Driver carries; `=` beside `>`, `<`, `>=`, `<=`.
- **Bootstrap (Matt, 2026-12-07; 293; placeholder name):** the startup program and its
  lines, moved to [programs-bootstrap.md](programs-bootstrap.md) in 374 for room.
- **Every line costs a step (2026-11-22, 064; replaces 2026-11-20's free `if`).** Each line
  that runs takes one processor step, so play is easy to follow at 1×. A line with nothing to
  do (`research X` once researched, `run X N` with N already running, `set pads` already at N,
  `launch pads` with no pad ready, `build X up to N` with N owned) still takes its step, and
  nothing else: no resources, no boredom. An `if` takes its step too, costs nothing else and
  can't fail; a false `if` skips its whole body at once, however long. Notes and locked lines
  are free. *Default (038):* `load pads` is done when no pad of the good would take cargo.
- **Editing never moves the pointer (Matt, 2026-11-28; 140).** Only Reset and loading a
  program restart it. A row's count changed keeps the pointer and the row's progress (2 of
  x3 raised to x4 goes on at 3 of 4); lowered to or below what's done, the pointer moves to
  the next row. A row inserted or deleted above the pointer shifts it with its row; the
  current row deleted, it moves to the row taking its place, fresh; a reorder keeps it on the
  same instruction. *Default (140):* the current row's instruction changed in place keeps the
  pointer there with no runs done. Engine: `edit_program` (docs/rules/programs.md).
- **Restart (Matt, Dec 15; 377).** A Restart button in the program's top row, beside the
  Program A-E tabs, moves the shown program's pointer back to line 1 and clears its run
  state (the `until done` position and every repeat block's progress), so every line runs
  fresh. It works paused or running; paused, the program starts from line 1 on the next
  tick. It does not reset "Hands off since" (no program edit). Engine: `restart_program`.
- **Locked lines (2026-11-22, 064; replaces 063's "fails and advances").** A line for
  something not unlocked this run (program logic, `if`, a reading's research, Bootstrap, a command,
  building, research item or project) is kept (loaded, pasted or set) and skipped for free,
  like a note; a locked `if` skips its body free too. The amber status stays (both modes).
- **Program logic unlocks (2026-11-21).** `if` is not available from the start: a cheap
  global project offered from Friends in High Places' start (2026-11-26; and from the first
  retirement, which since 288 is Act 1's end) unlocks it. **Lifetime unlocks (Matt, Dec 6; 278, replacing 2026-11-24's timeline-long
  `if`):** Conditional Logic and every other unlock that adds program syntax or readings,
  once bought, stay for good across runs and timelines, like the time control: Conditional
  Logic is a `forever` project, Process Telemetry's readings a career flag, Bootstrap a
  `forever` project (293).
- **Commands run only as program lines (2026-11-25).** No command is runnable by clicking:
  there is no Run button and no by-hand action. From day 1 the right column's program, every
  "Add to Program" button and the loadout Save/Load buttons are there, as are processors
  (the Processors row). 1.1's hint (mechanics text, never its story: story-ui.md,
  *Quest mechanics text*) names Add to Program on Sell Cloud Compute as the way to earn credits. A player can play Act 1 up to the first Research Lab with the right
  column's program alone (add, drag to reorder, remove, −/+ counts; Build from its Commands
  card and other logic lines from the Programs view once they open, 348).
- **No partial purchases (Matt, 2026-11-25; 119).** Every command needs its full cost for
  each execution, or that execution doesn't happen (a red dot naming what's short; its step
  still spent); repeat counts are per execution; a buy whose output would overflow its cap
  doesn't run, judged as the line runs (held + output > cap: Buy Power near the energy cap
  is skipped even if upkeep would drain it later), for every command with a capped product;
  loading pads still tops up partially (not a purchase); fractions from production rates
  stay.
- **Programming (2026-11-25, replacing 2026-11-24's).** **Programming** is a research-view
  item (placeholder price), on sale from quest 1.6 Friends in High Places' start on (Matt, 2026-11-26); not a quest
  task. Buying it is permanent: a career flag (`programming`) that survives retirement and
  a timeline's end, like `swarm_revealed`; once bought it never shows again. It hides only
  the Programs nav tile and its view (Text | Blocks, the all-instructions panel); the
  program rules are unchanged. Saves already past it get the flag on load
  ([architecture.md](../architecture.md#records-and-saves)). Sim players and the golden script never buy it (nothing they use is
  gated). The price takes the Archives' discounts like any research (ideology ranks no longer
  touch research prices, [rules/research.md](../rules/research.md)).
- **The library: loadouts, saving under a held name, quiet saves, programs persisting**
  (2026-11-20; 344; 389; 392): [programs-library.md](programs-library.md) (split in 397).
- **"Add to Program" (2026-11-22)**, not "Add to Program 1": the active program is implied.
- **Metaprogramming lines (Matt, Dec 14; 359).** `load "<program>" into <tab>` (360: the
  word "program" dropped, the old form still reads), **`load talents "<setup>"`** (360: as the
  Cortex's Load button; refused before the Cortex opens or with no such setup; sim players
  that set talents may use it, their play otherwise unchanged), **`assign processors <tab> N`**
  (360, parked P1: up to N using spare processors, never taking from other programs; was
  refused when fewer were free),
  `assign processors`, `retire` and **`set speed <speed | pause>`** (393: was `set game speed`): only the speeds the
  player has (50x and 200x with Accelerated Scheduling, as the buttons); `pause` is a
  breakpoint (the game pauses on the line's day, the player resumes by hand, the program
  going on from its next step; amendment #13469). The story's drops to 1x (355) still win;
  the line speeds up again when it next runs. Sim players ignore it (no play effect). Program
  names are **quoted** in text (a name with a comma reads); the old unquoted form still reads.
- **Inline code in `load` (Matt, Dec 19; 410).** `load {introspect; fund nationalists} into
  B` beside the quoted Library form: braces hold plain lines (commands, verbs and, Matt, Dec 20, 429, `break`), `;`
  between; no `if`, `while`, `until done:` or other block line (an error on the `load`
  line); each inner line checked as a normal line when written, its error on the `load` line.
  Otherwise a Library load: the unsaved-work guard (395/398), done when the tab already holds
  those lines; no Library source, labeled "Program B (inline)", Ctrl+S to Save-as (402).
  Blocks: the Load row's program picker gains "code…", a text box. *Defaults (410):* no
  notes, nested braces or variables (a `SET` too) inside, nor more lines than a program
  holds; empty braces an error; stored as each line's text joined by `; ` (verb `load_inline`); the mark
  kept through edits ("(inline*)"), cleared by a Library load, Save or Save-as; a line done
  because the tab holds its lines marks the tab inline unless its source holds them; the
  instruction list's entry inserts the first plain command (`load {idle} into A`); Blocks'
  box applies on Enter or leaving it, code that doesn't read kept there ("doesn't read",
  the reason in its hover, the row one line high).
- **`fund <project>` (2026-11-20).** A `fund <project> [amount]` verb funding a project the
  way the Projects panel does; it may be switched off later, one config change
  (`fund_verb`). *Defaults (039):* `fund P N` sets N a day on every cost of P (rules in
  programs.md); JSON verb `fund`, so a later `fund <axis>` can share it. **Finishes with its
  project (Matt, Dec 18; 405):** a `fund <project>` line is done exactly when the project is
  completed, not once its rate is set, so `until done:` around fund lines funds them all until
  the last completes; completed, done with no rate set; not open yet, a wait (not done, not a
  failure); `fund P 0` done once it runs. **`all` is `max`** (the default with no amount, and
  Blocks' new row); `all` in old text and saves reads as it. *Default (405):* a repeatable
  project (a ship) is never completed, so its line is never done.
