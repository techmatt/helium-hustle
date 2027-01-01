# The generalist's plan across timelines, and Warn Earth

How the generalist ([generalist.md](generalist.md)) gives each timeline an objective and when it warns Earth (659).
The code: `agents/generalist/objective.rs` and `warn.rs`. Numbers are strategy, not rules; the knobs `plan`, `one_axis`,
`ships`, `warn`, `warn_at` and `warn_least`: [rulings/sim-knobs.md](rulings/sim-knobs.md). The reads behind them, and the newest full read
of the players: [659's write-up](../experiments/results/659_sim_players_plan_timelines/README.md).

## Objectives

Matt's goal (Jan 1): different timelines have different objectives. An objective is a few of the player's own knobs,
set over the tier's when a timeline that has it begins: the same player, leaning. The player starts over at that look, its
talent order kept. A timeline with the same objective as the last goes on as it was, and Act 1 has none.

| Objective | Ideology | What it plays | What it passes on |
|---|---|---|---|
| `credits` | Rationalist | Growth, launches, and its ideology's rank (`act2_rank`: 5). No ships, no AEGIS, no Orbital Drydock, no Warn Earth | the credits and Earth Tech records |
| `insight` | Humanist | The same (rank 3), and up to 6 processors on Introspect, with no Insight for ATLAS | the Insight record |
| `fleet` | Nationalist | The tier's own play: ships, the early rank 3 (`alert`), Warn Earth | the win, and the wave bonus on its records |

| Tier | Plan |
|---|---|
| skilled (and strong) | `insight`, then `fleet` from timeline 2 on |
| medium | `credits`, then `fleet` from timeline 2 on |
| casual, simple | none: `fleet`, every timeline |

- **A named ideology holds for every timeline** (`--ideology`, the toolbar's Ideology), while the objectives follow the plan. With none, each objective
  brings its own.
- **The debug checkpoints play Fleet every timeline**, so a checkpoint in timeline 2 or later holds a fleet. The live autoplayer plays its tier's plan.
- **Another plan:** `hh-sim timelines --plan credits,insight,fleet`. An objective's row covers a plain `--knobs` of
  the same knob, so an arm names the row: `--knobs insight.insight_procs=4`, `fleet.commit=2`. A bare `generalist:commit=3` has no plan: Fleet as its own ideology.
- **The specialists** (`earth-first`, `own-ships`) play Fleet every timeline.

Why these three, and these plans (numbers in the write-up):

- **Earth Tech is not an objective of its own.** Credits as a Rationalist makes about twice the Earth Tech of the other axes for the same credits. Buying more science for
  Earth, beside Proving Grounds, gave a sixth more Earth Tech for a tenth fewer credits, and the next Fleet timeline read no better.
- **The investment record isn't one either.** It only softens what funding one axis takes from another, and the player funds one axis a timeline.
- **The ideology of a record timeline hardly matters to the next one:** for Insight the three read within an SE, and the Humanist makes slightly the most of it.
- **Only timeline 1 is worth giving up.** A fleet wins nothing there, so a record timeline costs nothing. Skilled's orders with a record
  timeline later, or a second one, all lost fleet at the next Fleet timeline: a Fleet timeline leaves nearly the same credits record, and its waves multiply every record.
- **Insight first wins soonest for skilled;** Credits first adds as much fleet over the later timelines but wins later. Medium plays Credits first: it is the plainer idea, and its fleet reads as good.

## Warn Earth

`Generalist::warns` (`warn.rs`), every tier, in Act 2 once the command is open (timeline 2 on) and until the bar is full. Processors are added one at a time, at
most `warn` (4), each while it returns more than it costs (`warn_at` 100, the plain break-even):

- **What it returns.** The bar is forecast 30 days at a time to the arrival: what raises it now, two scouts from the first flight on, and the
  ranks a Nationalist is still to fund. One more processor fills it sooner, so the yards lose fewer days of full output. Those days are worth the strength
  they build at the best price the repeatable ships sell strength at.
- **What it costs.** A step of the credit command, and Warn Earth's own credits and energy, on the days played until the bar is full. It isn't weighed
  against Introspect or Dream, whose processors come after its own.

So the estimate by itself asks less of a Nationalist. They come after main's processor and Fund's and before Introspect's, on the boredom tool's tab, and go back
when the bar is full.
