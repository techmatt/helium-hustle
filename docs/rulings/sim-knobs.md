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
- `min_gap`, `max_gap`: the fewest and most days between looks; `min_gap` is 15 by default (433, `agents::LOOK_GAP`; 1 before), which is skilled's and medium's, and casual's is 45 (`CASUAL_GAP`), so each looks at a fixed pace.
- `one_view` (394, on; `one_view=0` off; Matt's Dec 17 ruling: a speed-up that changes the generalist's play is kept when it is no weaker on timelines won over 48+ fresh seeds): a speed knob. A look keeps the view built before its actions (later choices read the game as it was before them), building it again only after a purchase (building, land, research), a hand launch, a pad's cargo pick, an Earth Tech pick, a Cortex point or a retirement; program seats are read from the state.
- `no_peek` (394, off): a speed knob that changes play. Its views play no day on a copy (`Rules::agent_view_no_peek`): the resources' rates and Earth Tech's are the last played day's, a day behind and blind to the look's own actions.
- `acts`: accepted and ignored (the live autoplayer's spec appends `acts=9`; the generalist plays every act alike).
- `bar`: a building it never buys (content's Nth, 1-based): a measuring switch for an A/B read (277), not strategy.
- `lean`, `lean_n` (385, off): a specialist leaning on content's Nth building (1-based) owns up to `lean_n` (8) of it ahead of the bit of everything, the table's counts and cheap research (not under a project), past the table's skip; its research, once buyable, is the focus research (after a quest building's), and each Earth Tech "Pick one" takes the part opening it.

**Tiers** (433; `agents::CASUAL_KNOBS`, `MEDIUM_KNOBS`, `SIMPLE_KNOBS`: what a tier does not know to do)

- `plain` (433; casual's): plain-line programs only: no `up to rank K`, whatever `rank_line` says.
- `simple_ships` (433; casual's and medium's): the simple ship rule. The open class of most strength per price is funded, one already paid into finished first (`ship_finish`); `ship_band`, `roster_band`, `ship_day` and `ship_reach` are off whatever their own knobs say; no `YardsFirst` row (484), and no further projects beside it but `beside`'s.
- `beside` (519, 1; casual's and the simple player's 0): under `simple_ships`, once credits pile up, this many further ship classes are paid beside the first.
- `simple_talents` (449; casual's and medium's): the simple talent order (`generalist/cases.rs`, `Case::Cortex`) in place of skilled's, which takes War Footing second.
- `steer` (484, on; casual and the simple player `steer=0`): each empty pad takes the good that pays most for the days it waits on it; off, every pad carries the loading order's first (Helium-3).
- `resteer` (501, on): with `steer`, a pad whose good is hardly made picks again, its cargo back in the store.
- `pads` (484, off; the simple player's `pads=2`): under `grow`, no more than this many Launch Pads, no Mass Driver and no maker of more than they carry.
- Casual also plays `engines=0` and `promote=0` (Adversaries), the simple player `engines=0` and `cheap=100` (498).
- `talents` (450; for an A/B, not in `KNOBS`): its talent points go along this order
  (`id+id#k+...`) in place of the table's; refused when an entry can't open.

**Programs** (433; the main program's other lines: [../generalist-programs.md](../generalist-programs.md), *Programs*)

- `rank_line` (433, on): a Fund line for a rank the run itself plays to (`act2_rank`) is `fund <axis> up to rank K`.
- `quay` (519, 3; 0 for every tier below skilled): the market tab launches and loads between its Promotes, on this many processors; 0, it only promotes, on one.

**Building and growth**

- `grow` (484, 60): in Act 2, purchases are ranked by the days their sales take to pay back, those within this many days ahead of nearly everything; Fund, the rank-5 project and every ship but skilled's best class wait for them unless credits pile up ([../generalist-growth.md](../generalist-growth.md)); 0 off.
- `grid` (519, on; casual and the simple player 0): Buy Power, once open, is a daily source of energy with a tab of its own, for the makers that earn more than it costs; growth prices energy at it when that is cheapest.
- `save` (519, on; casual and the simple player 0): growth counts what a maker saves on goods the programs keep buying, at their buy price.
- `payback`: under a rank, the bit of everything buys only buildings paying back within this many days; also bounds a rank-5 project's and an Arbitrage Engine's payback.
- `patience`: days of income it counts on when deciding a rank's processors are still within reach.
- `stale_days`: retires once nothing has moved (buildings, research, projects, scores, science, Earth Tech sent) for this many days.
- `cap_at` (365): boredom at this percent of its cap or past buys a building that raises the cap (the Dome).
- `pg_run` (332; 0 since 484): up to this many Proving Grounds in every Act 2 run. Off, one is built only when the quest asks; more than that needs `by_return=0`, which buys their Charter.
- `shipper` (335, on): in Act 2 the export line (a pad, then its good's maker) right after the bottleneck's maker, and pad fuel bought whenever a pad holds cargo.
- `energy_hold` (335, on): in Act 2, while the target costs more energy than is on hand, the lines that eat energy pause.
- `proj_payback` (358, off): in Act 2, under a project, still buys buildings paying back within this many days.

**Projects, ranks and the table**

- `table_hold` (354, 369; on in every tier): the special-case table's project (Blueprint Archive, AEGIS) leaves the target building's credits and the next research's science like any project; `table_hold=0`: it takes them all.
- `fund_share`: the share of processors Fund takes under a rank.
- `rank_force` (385, off): its axis's rank-5 project is funded beside the objective once open (Act 2, no table project), whatever its payback; it opens only on a run playing for rank 5 (`act2_rank=5`); `rank_force=-1` never funds it so (piled-up credits still pay it as one of the timeline's own projects, 484).
- `rank_procs` (378): the processors a rank objective buys whatever they cost; past them, only within `patience`.
- `act2_rank` (326; by axis since 519: Nationalist 0, Humanist 3, Rationalist 5; casual and the simple player 0): the rank an Act 2 run plays for on its axis while the quest asks nothing it can work on.
- `introspect_share` (326): Introspect's share of the main program's steps (0: the table's `Introspect` row decides).

**Research and science in Act 2** (498; [../generalist-research.md](../generalist-research.md))

- `by_return` (498, on): research is chosen by what it returns over the run's days left; 0, the table's order.
- `return_at` (498, 50): the percent of its science's price an item must return to be bought.
- `cheap` (498, 30): science an item may cost to be bought before any more growth.
- `opening` (498, 20): science an item may cost to be bought before a run's first launch.
- `returns` (498, 4): a slower purchase may pay back over the run's days left divided by this, when that is more than `payback`; 0 off.
- `ship_goods` (498, on): the goods of a funded ship whose credits are all paid are bought.
- `goal_goods` (498, on): once the objective project's credits are paid, a maker of its slowest good comes first.

**Boredom tools**

- `tool_at`: boredom, in percent of its cap, from which the axis's tool command runs.
- `tool_procs`: the most processors the tool command takes.
- `dream_tool` (366; on for the Humanist, 367, and the Rationalist, 498): Dream is the tool for any axis, on enough seats to meet the day's growth, and a buyable Meditation Garden replaces the Dome.
- `dream_any` (370, on): Dream as another axis's tool while it pays; off, a Nationalist or Rationalist without `dream_tool` never Dreams.
- `dream_extra` (370, off): Dream seats past those meeting the day's growth, so boredom falls.
- `boredom_value` (378, 300): the boredom price (the run's credits a day over the day's boredom) in percent, wherever a point is priced (Dream as another axis's tool, the credit command, a Dome's cut, a Garden).
- `dream_procs` (378, 8): in Act 2, with the boredom tool running, processors up to this many whatever they cost, so the tool's seats come on top of main's and Fund's; 0 off.
- `both` (370, off): with `dream_tool`, the tool program also runs the axis's own tool (Theorize) beside Dream.
- `theorems` (366; on since 367): with `by_return=0`, the Abstract Theorems' tiers are Act 2's first focus research once the table's rows are bought.
- `theorem_max` (378): the dearest tier, in science, `theorems` makes the focus (its price now: Class A and S only with discounts, 462, 497; 515: no rank cuts it).
