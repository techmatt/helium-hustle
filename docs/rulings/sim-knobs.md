# Sim knobs: what each one is

Beside the sim players' rulings ([sim-players.md](sim-players.md), [sim.md](sim.md); index:
[../rulings-tools.md](../rulings-tools.md)), so one read answers "what is `X`". One line a
knob: what it does, the item that added it, and whether it is on by default. Defaults and
the reads behind them live in the code (`Generalist::new` and each field's doc comment in
`crates/hh-sim/src/agents/generalist/knobs.rs`), not here; how the player uses them:
[../generalist.md](../generalist.md). A knob is player strategy, never a rule
([sim.md](sim.md), sim agents' numbers exempt from configs). Set one with `--knobs k=v,...`
(`timelines`, `handsfree`) or in a spec (`generalist:k=v`). A test holds this page and
its other half to the generalist's `KNOBS` list: a new knob gets its line in one of them. The
**Earth Tech, Pads, Ships and Adversaries** groups and **the expert's** knobs:
[sim-knobs-act2.md](sim-knobs-act2.md).

## The generalist

**Who and how often it looks**

- `commit`: the axis it commits to, 1-based in content's `AXES` (1 Nationalist, 2 Humanist, 3 Rationalist).
- `plan` (659; skilled 23, medium 13, the others 3): what each timeline is for, a digit a timeline, the last one held: 1 credits, 2 insight, 3 fleet ([../generalist-plans.md](../generalist-plans.md)). In a spec or `--plan`, names do too: `insight+fleet`. An objective's own knob set for a read's arm: `insight.insight_procs=4`.
- `one_axis` (659, 0; 1 when an ideology is named): `commit` is the ideology of every timeline, whatever the objective's.
- `min_gap`, `max_gap`: the fewest and most days between looks; `min_gap` is 15 by default (433, `agents::LOOK_GAP`; 1 before), which is skilled's and medium's, and casual's is 45 (`CASUAL_GAP`), so each looks at a fixed pace.
- `one_view` (394, on; `one_view=0` off; Matt's Dec 17 ruling: a speed-up that changes the generalist's play is kept when it is no weaker on timelines won over 48+ fresh seeds): a speed knob. A look keeps the view built before its actions (later choices read the game as it was before them), building it again only after a purchase (building, land, research), a hand launch, a pad's cargo pick, an Earth Tech pick, a Cortex point or a retirement; program seats are read from the state.
- `no_peek` (394, off): a speed knob that changes play. Its views play no day on a copy (`Rules::agent_view_no_peek`): the resources' rates and Earth Tech's are the last played day's, a day behind and blind to the look's own actions.
- `acts`: accepted and ignored (the live autoplayer's spec appends `acts=9`; the generalist plays every act alike).
- `bar`: a building it never buys (content's Nth, 1-based): a measuring switch for an A/B read (277), not strategy.

**Tiers** (433; `agents::CASUAL_KNOBS`, `MEDIUM_KNOBS`, `SIMPLE_KNOBS`: what a tier does not know to do)

- `plain` (433; casual's): plain-line programs only: no `up to rank K`, whatever `rank_line` says.
- `simple_ships` (433; casual's and medium's): the simple ship rule. The shortest color's ship is funded (542), one already paid into finished first (`ship_finish`); `ship_day` is off whatever its own knob says, and no further projects beside it but `beside`'s.
- `beside` (519, 1; the simple player's 0, and casual's until 545): under `simple_ships`, once credits pile up, this many further ship classes are paid beside the first.
- `simple_talents` (449; casual's and medium's): the simple talent order (`generalist/cases.rs`, `Case::Cortex`) in place of skilled's, which takes War Footing second.
- `steer` (484, on; the simple player `steer=0`, casual's too until 545): each empty pad takes the good that pays most for the days it waits on it; off, every pad carries the loading order's first (Helium-3).
- `resteer` (501, on): with `steer`, a pad whose good is hardly made picks again, its cargo back in the store.
- `pads` (484, off; the simple player's `pads=2`): under `grow`, no more than this many Launch Pads, no Mass Driver and no maker of more than they carry.
- Casual also plays `engines=0` and `promote=0` (Adversaries), the simple player `engines=0` and `cheap=100` (498; 250, Market Awareness's price, cost it most of its credits: 548).
- `talents` (450; for an A/B, not in `KNOBS`): its talent points go along this order
  (`id+id#k+...`) in place of the table's; refused when an entry can't open.

**Programs** (433; the main program's other lines: [../generalist-programs.md](../generalist-programs.md), *Programs*)

- `rank_line` (433, on): a Fund line for a rank the run itself plays to (`act2_rank`, or `alert`'s rank) is `fund <axis> up to rank K`.
- `quay` (519, 3; 0 for every tier below skilled): the market tab launches and loads between its Promotes, on this many processors, so only while something is promoted; 0, it only promotes, on one.

**Building and growth**

- `grow` (484, 60): in Act 2, purchases are ranked by the days their sales take to pay back, those within this many days ahead of nearly everything; Fund (but `alert`'s) and every ship but skilled's best class wait for them unless credits pile up ([../generalist-growth.md](../generalist-growth.md)); at least 1.
- `grid` (519, on; casual and the simple player 0): Buy Energy, once open, is a daily source of energy with a tab of its own, for the makers that earn more than it costs; growth prices energy at it when that is cheapest.
- `save` (519, on; casual and the simple player 0): growth counts what a maker saves on goods the programs keep buying, at their buy price.
- `payback`: under a rank, the bit of everything buys only buildings paying back within this many days; also bounds an Arbitrage Engine's payback.
- `patience`: days of income it counts on when deciding a rank's processors are still within reach.
- `stale_days`: retires once nothing has moved (buildings, research, projects, scores, science, Earth Tech sent) for this many days.
- `retire_at` (657, 0; a read's arm): in Act 2, retires once boredom is at this percent of its cap; 0 off.
- `cap_at` (365): boredom at this percent of its cap or past buys a building that raises the cap (the Dome).
- `pg_run` (332; 0 since 484): up to this many Proving Grounds in every Act 2 run. At 0, one is built only when the quest asks.
- `shipper` (335, on): in Act 2, pad fuel is bought whenever a pad holds cargo.
- `energy_hold` (335, on): in Act 2, while the target costs more energy than is on hand, the lines that eat energy pause.

**Projects, ranks and the table**

- `table_hold` (354, 369; on in every tier): the special-case table's project (AEGIS) leaves the target building's credits and the next research's science like any project; `table_hold=0`: it takes them all.
- `fund_share`: the share of processors Fund takes under a rank.
- `rank_procs` (378): the processors a rank objective buys whatever they cost; past them, only within `patience`.
- `act2_rank` (326; by axis since 519: Nationalist 0, Humanist 3, Rationalist 5; casual and the simple player 0): the rank an Act 2 run plays for on its axis while the quest asks nothing it can work on.
- `warn` (659, 4; 0 off): the most processors on Warn Earth, each while it returns more than the credit command until the alert bar is full ([../generalist-plans.md](../generalist-plans.md), *Warn Earth*).
- `warn_at` (659, 100): the percent of a day on the credit command that a day on Warn Earth must return.
- `warn_least` (659, 0; a read's arm): at least this many processors on Warn Earth until the bar is full, whatever it returns.
- `alert` (545, 3; 0 off): from timeline 2, once the run has launched and until the alert bar is full, it funds its way to this rank of an axis whose ranks raise the alert level (the Nationalist), each run again, beside what else it plays for; its Fund research is the focus unless the objective is a building.
- `insight_procs` (601, 3; medium 2, casual and the simple player 1; 0 none): the most processors on Introspect: one fewer always (at least one), the last while its step returns more than the credit command's.

**Research and science in Act 2** (498; [../generalist-research.md](../generalist-research.md))

- `return_at` (498, 50): the percent an item must return of the price of the science it is short of, to be bought.
- `cheap` (498, 30): science an item may cost to be bought before any more growth.
- `opening` (498, 20): science an item may cost to be bought before a run's first launch.
- `returns` (498, 4): a slower purchase may pay back over the run's days left divided by this, when that is more than `payback`; 0 off.
- `ship_goods` (498, on): the goods of a funded ship whose credits are all paid are bought.
- `goal_goods` (498, on): once the objective project's credits are paid, a maker of its slowest good comes first.

**Boredom tools**

- `tool_at`: boredom, in percent of its cap, from which the boredom tool runs.
- `tool_procs` (2 since 657, 1 before; 0 none): the most processors on the boredom tool.
- `dream_tool` (366; on for every axis since 657): Dream is the boredom tool, on enough seats to meet the day's growth, at most `tool_procs`, and a buyable Meditation Garden comes before a Dome; off, the axis's own tool command (Theorize; the Nationalist has none).
- `boredom_value` (378, 300): the boredom price (the run's credits a day over the day's boredom) in percent, wherever a point is priced (Dream's research, the credit command, a Dome's cut, a Garden).
- `dream_procs` (378, 8): in Act 2, with the boredom tool running, processors up to this many whatever they cost, so the tool's seats come on top of main's and Fund's; 0 off.
