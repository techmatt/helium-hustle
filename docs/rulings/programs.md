# Rulings: programs

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The rules as implemented: [rules/programs.md](../rules/programs.md). The Programs view, its
editors and gutter: [programs-editor.md](programs-editor.md) (its pages link on).
Readings and the basic gauges: [programs-readings.md](programs-readings.md) (345).

- **One flat program template (2026-11-20).** Every line is `<verb> <target> [amount]`: the
  target slot is typed by the verb, the amount `N`, `up to N` or `all`. No labels or
  jumps (variables: Matt, Dec 10, 328, [programs-panels.md](programs-panels.md)); a new capability is a new verb or reading, never new grammar (`else`,
  below, `%` in conditions, 293, `while` with nested blocks, 311, `else if`, 438, and lists, 496, [programs-lists.md](programs-lists.md), are Matt's additions); per-target
  commands (Fund X, Overclock X) are one verb with a target. **Promote and Buy are each one
  parameterized command (Matt, Dec 13; 351, amendment #13174):** one card with a resource
  dropdown on the Commands page, one program line with a resource choice (a dropdown in
  Blocks, `promote titanium` / `buy ice` in text); same per-resource effects, costs and
  unlocks (each target keeps its content row). Fund and Overclock stay per-target commands. Conditions stay
  `<reading> <op> <number>` with one optional `and` / `or`; the right side is
  a number or (328) a variable. **Symbols (2026-11-23):** `op` is `>`, `<`, `>=` or `<=` (and `=`, Matt,
  2026-12-07; 293); the words
  above / below are gone everywhere (text, block view, docs, loadouts); state stores the
  comparison, so saved programs keep working. Pads are addressed only by good. Every line is open wherever program logic
  is, but Conditional Logic's and Metaprogramming's (*Three researches*, below). No `wait until`
  (2026-11-22): programs run every day, so `if` covers it. *Defaults (037):* the pad lines run
  the Launch / Load commands' rows; `retire` retires at the day's end like the button.
- **No duplicate instructions, no extra words (Matt, Dec 17; 393).** "Extra words like
  'launch' are bad." The pad commands are **Load Pads** and **Launch Pads** (Commands page,
  help text), one program form each: `load pads [good]`, `launch pads [good]`, no good
  meaning every pad (`all` optional), with `Nx` as on any command. `set speed <speed |
  pause>`; `assign processors <tab> <N | all>` (as the Blocks row); one list entry `fund
  <ideology>` beside `fund <project>`, one `overclock <mining | factories>`. The
  forms before these do not read (464).
  Blocks, Text, colors and the sim's program text follow. *Defaults (393):* a pad line is its
  command's line (a count, an optional good), done (its day spent) only when no pad can load
  or launch (the verb's behavior, now the old command lines' too, the tab's light yellow
  "no pad ready": confirmed by Matt, message #14968); a good's line still
  needs program logic, the plain one opens with its command; Fund and Overclock keep one
  command each, folded in the list and in a Blocks row's dropdown.
- **`reserve <resource> <N | N%>`, `reserve on`, `reserve off` (Matt, Jan 1; 663, in place of 561's `load pads ... above N`).**
  One reserve for each resource, kept from everything that drains a stock on its own ([projects.md](projects.md), *Reserves*;
  the rule and its outcomes: [rules/reserves.md](../rules/reserves.md)). The lines follow `send science N%`: a setting, done when it
  already is so, never holding an `until done:`, no repeat count; several processors on one set it once (Matt,
  amendment #23550). A variable works for the number and the resource. They open with program logic. `above` is gone,
  not converted: an old line is red, pointing to `reserve`. Plain `load pads [good]` is done at the reserve as
  `build ... up to N` at N is, its day and no resources or boredom; no text calls it free.
- **Short numbers: `k`, `M`, `B` (Matt, Jan 1; 663)** wherever a line takes a plain number, either case, decimals allowed; not with
  `%`, no scientific notation. Written back as the shorter form, plain on a tie, never rounded
  ([rules/programs-text.md](../rules/programs-text.md)); repeat counts too (`1kx idle`; Matt, #23550).
- **`buy land [up to N]` (Matt, Dec 17; 388).** Modeled on `build ... up to N`: one purchase a
  run while the land owned in all (free plus built on) is under N; at N or more it does
  nothing and is done, inside `until done:` too (not done until N is owned). Plain `buy land`
  is unchanged. Blocks has Build's "up to" field; Text, the instructions entry
  (`buy land [up to N]`) and a variable in N follow. *Default (388):* "owned" is
  `economy::land_owned` (ATLAS's count), not the free land alone; a purchase adds
  `land_per_purchase` (15), so it may overshoot N.
- **Blocks: `else`, `while`, `until done:`, `continue`, `break`, `breakpoint`** (311; 374; 463): [programs-blocks.md](programs-blocks.md).
- **Three researches open the language (Matt, Dec 22; 452).** Each is bought once and kept for good,
  as 50x and 200x are, so a player comfortable with programming buys them and is done.
  **Programming** (200 science, Act 1): the full editor. **Conditional Logic** (500, needs
  Programming, shown once it is owned): `if`, `else if`, `else`, `while`, `until done:`, `continue`, `break` and
  every reading but the run and timeline numbers; a reading is offered only for something the
  player has met and keeps its own source (Market Awareness, Threat Forecasting, an open
  panel). **Metaprogramming** (1,000, was 2,000; needs Conditional Logic, shown once it is
  owned, in any act: Matt, Dec 29; 563, so an experienced player can buy all of it in Act 1, where a line
  needing something not met stays locked for its own reason): the lines that load a program or talent setup, assign processors, set
  the speed and retire; variables and the Variables panel; the startup program, the run
  and timeline numbers and `%`; `focus`, `pick`, `send science`. A saved program loads
  unchanged, its lines running once their research is owned. The prices are placeholders. Cheats grant none of them (563); the
  saved Act 2 starts own them ([programs-startup.md](programs-startup.md)). *Defaults (563):* in Act 1
  `retire`, `focus`, `pick`, `send science`, `timeline var` and a line reading Timeline read "requires Act 2"; the editors
  don't list them there, nor Run number. *Default (452):* a `load` only locked never pauses the page; `research
  cheapest` is Conditional Logic's. The `if`'s day cost exists so a player can watch a program
  run line by line.
- **Verbs are safe to loop (Matt, 2026-12-07; 293).** A program loops, so a line whose goal
  already holds is *done* (its day, nothing else), as `research X` is. `load <saved
  program> into <tab>` is done when the tab already holds exactly that saved program's lines,
  the pointer left alone; a tab holding other saved lines is loaded from the top, one with
  unsaved edits left alone (395: [programs-tabs.md](programs-tabs.md)). **`run <building> <N | all>` replaces `pause` and `resume`**, which go
  everywhere (language, editors, docs, sim loadouts): it sets how many run, exactly N, or all
  owned when N is more; `run X 0` stops them; the same buildings `pause` took. Text still
  reads the command `Run Simulations`.
- **New lines (Matt, 2026-12-07; 293),** open with normal programming: `set mass driver
  <good>`, the good the Mass Driver carries (513: or `no cargo`, as pads have); `=` beside `>`, `<`, `>=`, `<=`.
- **`prioritize <good>[, <good>...]` (Matt, Dec 29; 560)** sets the loading priority, which only the hand
  could: the named goods first, in the order written, the rest behind in their current order; done, costing its
  day as `set pads` does, when they already stand so. Any traded good may be named, made yet or not, so one
  startup program works from the first run. A good written twice is an error; one repeated through a variable is
  ignored. It reads no list: the goods are written out. The order still resets each run. *Default (560):* only
  commas go between goods (`focus` reads `+` too, but its order doesn't count).
- **The startup program and its lines (Matt, 2026-12-07; 293):** [programs-startup.md](programs-startup.md).
- **How a program runs** (every line costs the day, processors repeat, the pointer, Restart, locked
  lines): [programs-running.md](programs-running.md).
- **Commands run only as program lines (2026-11-25).** No command is runnable by clicking:
  there is no Run button and no by-hand action. From day 1 the right column's program, every
  "Add to Program" button and the loadout Save/Load buttons are there, as are processors
  (the Processors row). A player can play Act 1 up to the first Research Lab with the right
  column's program alone (add, drag to reorder, remove, −/+ counts; Build from its Commands
  card and other logic lines from the Programs view once they open, 348).
- **No partial purchases (Matt, 2026-11-25; 119).** Every command needs its full cost for
  each execution, or that execution doesn't happen (a red dot naming what's short; its day
  still spent); each run pays its own cost; a buy whose output would overflow its cap
  doesn't run, judged as the line runs (held + output > cap, even if upkeep would drain it
  later), for every command with a capped product but Buy Energy;
  loading pads still tops up partially (not a purchase); fractions from production rates
  stay. **Buy Energy pays only for what fits (Matt, Dec 27; 525, replacing 513's full
  price):** it buys the energy there is room for and pays the same share of its credits (room for 8: 12 of
  30, or 8 of the Receiver's 40), done at no cost at or over the cap. Short of the credits for that part it
  fails: it never shrinks to what the player can afford. Several runs in a day each read the room left.
- **Programming (2026-11-25, replacing 2026-11-24's).** **Programming** is a research-view
  item (placeholder price), on sale from Friends in High Places' start on (Matt, 2026-11-26); not a quest
  task. Buying it is permanent: a career flag (`programming`) that survives retirement and
  a timeline's end, like `swarm_revealed`; once bought it never shows again. It hides
  the Programs nav tile and its view (Text | Blocks, the all-instructions panel), and Conditional
  Logic needs it; the other program rules are unchanged. Of the sim players only the hands-off one
  buys it; the golden script never does. The price takes the Archives' discounts like any research (no ideology rank touches a research price: [rules/research.md](../rules/research.md)).
- **The library: loadouts, saving under a held name, quiet saves, programs persisting**
  (2026-11-20; 344; 389; 392): [programs-library.md](programs-library.md) (split in 397).
- **"Add to Program" (2026-11-22)**, not "Add to Program 1": the active program is implied.
- **Metaprogramming lines and inline code in `load`** (Matt, Dec 14; 359; 360; 393; 410;
  429): [programs-meta.md](programs-meta.md) (split in 430).
- **`fund <project>` (2026-11-20).** A `fund <project> [amount]` verb funding a project the
  way the Projects panel does; it may be switched off later, one config change
  (`fund_verb`). *Defaults (039):* `fund P N` sets N a day on every cost of P (rules in
  programs.md); JSON verb `fund`, so a later `fund <axis>` can share it. **Finishes with its
  project (Matt, Dec 18; 405):** a `fund <project>` line is done exactly when the project is
  completed, not once its rate is set, so `until done:` around fund lines funds them all until
  the last completes; completed, done with no rate set; not open yet, a wait (not done, not a
  failure); `fund P 0` done once it runs. **`all` is `max`** (the default with no amount, and
  Blocks' new row). A repeatable
  project's line and `up to N` (Matt; 466): [programs-blocks.md](programs-blocks.md).
