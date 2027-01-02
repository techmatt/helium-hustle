# Commands and overclocks (module `programs`, variant `arc1`)

What one execution of a command does, and overclocks. Commands run only as program lines
([programs.md](programs.md), *Running*: once per processor running on the line that day, in
the programs step of [the day](day.md)); expired overclocks drop
earlier that day, before the building pass.
The module's params, `overclock_base_cap` among them, are in [programs.md](programs.md#params).

## Rules

**Running a command** (one execution):

1. **Locked** (its `requires` doesn't hold): fails.
2. **Flows:** its `costs`, with any researched `command_cost_override` replacing that cost,
   and its `produces`, both replaced while a completed project has a `replace_command` for it (513: the
   Microwave Receiver's Buy Energy); a completed project's
   `command_costs` adds to them (283: the AI Consciousness Act's circuits on Introspect). An `insight` product (Introspect)
   is also × `insight_yield_mult`, its costs not ([cortex.md](cortex.md)). **Science a command makes takes every production bonus on science** (499;
   `economy::as_produced`), a talent's extra included, and whatever it makes of an ideology axis's
   resource that axis's output factor (515; [ideology.md](ideology.md), *What a rank does*). An energy cost also takes
   `command_energy_cost_mult` (666: Mind-Machine Interface), after the command's own cost factors and before a talent's flat cut; **a Buy command gives exactly its amount**
   (`Command::buys`; Buy Energy's talent is its own). A `credits`
   product pays the same however much the run has sold (Matt, 488); the credit factor every
   credit takes comes after the command's modifiers (`income::credit_factor`).
3. **Full cost or nothing** (no partial purchases): unless every cost is held in full, it
   fails: nothing paid, nothing made, no boredom; the line notes the scarcest input
   (programs-results.md). Each processor's run is its own execution, so `buy titanium` on three
   processors with 30 credits buys two and fails the third (partial).
4. **Output-cap skip:** if any capped product would pass its cap (economy.md) with this
   execution's output, held + output > cap as the line runs (upkeep due later that day
   doesn't count), it is skipped: nothing paid, nothing made, no boredom. A run that lands
   exactly on the cap goes ahead. **(417, Matt) A `buy <resource>` is done instead**: its
   group's `full_is_done` (`content/command_groups.json`) checks the cap before step 3, so
   a buy whose output would pass its cap ("full": no room for one more buy, held + output >
   cap) is `done` (nothing paid, nothing made, no short noted) even
   short of credits or energy; `until done` counts it done ([programs-blocks.md](programs-blocks.md)).
   **(525, Matt) Buy Energy buys what fits** (its row's `fills_cap`, the only one): with room for only part
   of its output it makes that part and its costs are the same share of the whole (room for 8 of 20: 12 of
   the 30 credits), so nothing is lost and a unit's price is the same. Step 3 then asks for that part's
   cost. Each run reads the room left; it is done only with its product at or over the cap.
5. It pays its costs and adds its products. (Loading still tops pads up partially: Load
   pays its full energy, then places what cargo there is, shipments.md.)
6. It adds its flat `boredom` (a completed project with `boredom_modifiers` replaces it with its
   own value) × the command's `boredom` factor if it has one (`cloud_compute_boredom_mult`,
   `theorize_relief_mult`: Cortex talents); boredom added is also × the career's boredom
   resistance ([career.md](career.md), *Career bonuses*). A negative one
   (Theorize's) takes that much off, never below zero, the same at every rank (522); with no boredom to take off
   it still runs and pays its full cost (Dream too). It counts from day 0 of every
   run, before Burnout too (boredom.md, *Burnout starts the growth*).
7. The command is marked used in the career (it stays visible in later runs), and its effect
   applies: Load Pads (shipments.md), Launch Pads (shipments.md), Dream (dream.md), Promote
   (demand.md; it counts in the run's `promotes`), Warn Earth (below), Fund (ideology.md), Overclock (below).
   A command's `ideology` (its boredom tool's axis) scales Dream's relief and Theorize's Science (522, `programs::tool_scales`; in step 2,
   before the production bonuses), beside the made resource's own axis: running it moves no ideology score (Matt, 242; ideology.md).

**Only as program lines.** No action runs a command directly: a Commands card's Add to
Program appends it to the active program, open from the start, as are the loadout buttons.
The Programming research opens only the Programs view, the full editor
([research.md](research.md)).

**Cortex talents** scale some commands' costs, outputs and boredom, and add outputs to a
few ([cortex.md](cortex.md), *Effects*); so do Earth Tech's grid rows and the projects and
research they open (271: Run Simulations' pay, Dream's Helium-3,
Theorize's Insight: [../tables/earth-tech.md](../tables/earth-tech.md)).

**Overclock.** Overclock Mining and Overclock Factories open with Earth Tech's Overclocking
(its `overclocking` flag; 350), so never in Act 1. Each execution adds its own stack on its `target` building category for
its `duration` days, worth its `bonus` plus the Cortex's `overclock_bonus_add` as held when it runs, live from the same
day's pass of the buildings that take upkeep: a stack run on day `d` lasts while the day is
below `d + days`. A category's overclock factor is the product of `1 + bonus` over its live
stacks, capped at the overclock cap: `overclock_base_cap`, or the highest `overclock_cap`
among researched items if higher. The factor multiplies production of every building of that
category, and (Matt, 577) its upkeep of every good but energy ([upkeep.md](upkeep.md), *Daily resolution*), so factories make more and use
as much more material; extractors use none. The view fills a description's `{days}` with those days ("4 days",
"1 day") and `{bonus}` with what a run made now is worth ("5%"); a building's card has the factor in its
output and material lines, named by the command, and a resource's breakdown names it under the last day's flows.

**Visible:** a command is shown when unlocked or used in any run.

**Parameterized commands (Matt, 351): Buy and Promote.** Each is one command to the
player, a resource its line's target: a program line names the group and the target
(`buy ice`; JSON `{"command": "buy", "target": "ice"}`), and runs that target's row of
`commands.json` (its `group` and `target`), with the row's own costs, unlock, effect and
stats (`used_commands`, a card, its boredom by command, all by the row's id). A line naming a
group with no target, or a target with no row in it, is refused when the program is set; a
row's own id (`buy_ice`) names it in no line's JSON (in text, `buy ice` and `buy_ice` read
the same). Fund and Overclock stay per-target commands, folded on the
Commands page and, since 393, in the Programs editor (one entry in the instruction list, a
dropdown in a Blocks row: [ui/programs-instructions.md](../ui/programs-instructions.md)); a line still holds its own
command's id.

**Pad commands (393): Load Pads and Launch Pads.** A program line may name one traded good
after the command (`load pads helium-3`; JSON `{"command": "load_pads", "target": "he3"}`):
it works on that good's pads alone, and runs the same row. Load Pads never
takes a good below its reserve ([reserves.md](reserves.md)). Their lines are done, the day
only, with no pad to work on, nothing over the reserves, or too little energy (step 3's failure is not theirs:
Matt, 561) ([programs-pads.md](programs-pads.md)).

**Warn Earth** (Matt, 658): credits and a little energy for a rise in Earth's alert level, times the bar's growth
multipliers ([production.md](production.md), *The alert level*); no boredom. Its `requires` is the `later_timeline` flag, so it is
locked and not shown in timeline 1 and open from every later timeline's first day, with no research. With the bar full a run is `done`,
checked before its costs: nothing paid, nothing made, and the line says "Alert is full". A run that would pass full
pays its whole cost and stops at full, and a line of `Nx` is through that day, as the bar never falls. In an `until done:` it is a goal, met when the bar is full.

**Act 1 gates** (`requires`, kinds in [buildings.md](buildings.md)): Buy Science (credits and a
little energy for 1 science, the only science before a Research Lab) opens with First
Light's completion, and Launch Pads with Full Load's (`quest_completed`); before then pads launch by hand ([shipments.md](shipments.md)). Run Simulations needs research Liquid Cooling. Theorize (Rationalist's boredom
tool: science and a small flat boredom cut for energy; Matt, 361, 499, 522) needs research Thought Experiments ([research.md](research.md)); it has no page of its own:
its science is steps 2 and 7 above, its relief step 6, what a rank does to its science [ideology.md](ideology.md), its place among
boredom's sources [boredom.md](boredom.md), *Other sources*. The Buy commands for goods cost 1 energy and credits
([costs.md](costs.md), *Commands*).

## Content

`content/commands.json`: `requires`, `costs`, `produces`, `boredom`, `effect` (with an
overclock's `target`, `bonus`, `duration`), and optional `ideology` (the
axis whose boredom tool it is), `group` with `target` (351) and `factors` (398: the talents'
and Earth Tech's factors on its flows, each `{on, resource, key}`: a modifier's product on a
`cost` or an `output`, a talent's sum added as an `extra` output or taken off a cost (`cut`, 500), or a modifier on its own
`boredom`, no resource; [cortex.md](cortex.md), *Effects*). `content/command_groups.json`:
each parameterized command's `id`, `name` and `slot` (what a target is, for the instruction
panel's `buy <resource>`). `content/research.json`:
`command_cost_override` and `overclock_cap` effects. `content/projects.json`:
`boredom_modifiers` rewards.

Port notes: [port-notes.md](port-notes.md#commands).
