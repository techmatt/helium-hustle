# Cortex (module `cortex`, variant `placeholder`)

Act 2's talent tree (phase 2's F, 223): Insight, the talent points it earns and the Cortex
they are spent in. The tree's shape is the mock's (056's grammar); **every talent's effect
is a placeholder** from one table, so real talents later are a table edit
([../rulings/cortex.md](../rulings/cortex.md)).

## Rules

**The unlock.** Quest 2.2 Artificial Cognition completes with the first completion of its
global project ([projects.md](projects.md)) and sets the career flag `introspect`, which opens
the Introspect command and the Cortex for every later run and timeline (258). The project is
`timeline`-scoped: a timeline's end takes it, and while completed its reward,
`insight_yield_mult` ×1.25 (placeholder), raises Introspect's yield.

**Introspect** is a command, so it runs only as a program line: one processor step, an
energy cost, a small Insight yield (its content row). Its rate is how many processors' steps
point at it, so it competes with every other line. What it makes is × `insight_yield_mult`
(on the yield only, never its cost: `programs::flows`), whose sources are the talents' and
**Humanist**: × (1 + `humanist_yield_per_rank` × the positive Humanist rank).

**Insight** is a resource (uncapped, `insight`). Nothing spends it. **Talent points** are a
function of the Insight held: point *n* (0-based) costs `point_base` × `point_growth`ⁿ
(`Fx::pow_int`, exact), and the points earned are the most whose costs sum to at most the
Insight held (at most 1,000, fixed in code: far past the tree's ranks). Spending a point
consumes nothing, so any respec is free (it waits for the retirement: *Switching*).

**The tree** (`content/cortex.json`, rows of `type` sector, node or theorem): five sectors; nodes of kind `node`, `split` (a "Pick
one" socket: one part lit, switching parts free once owned), `end` (an Axiom at full
rank), `gate` (a story gate) and `bridge` (between two neighbors, fed by both). A node costs
one point a rank (`ranks`, 1 by default) and opens from its `req` at full rank: any one, or
all with `all`; none, from the core. Rank removal is refused while it would leave a node
without a path to the core through full-rank parents (a least fixed point, so a loop can't
hold itself up), or while its Axiom pays for a learned Theorem. **Grand Theorems** cost
Axioms (`axioms`: a pair 2, the Unified 5). **Story gates stay locked**: no rule opens one
yet, so they grant no Axiom.

**Effects** (`content/cortex_effects.json`, every row `"placeholder": true`): one row per talent (a
node, a split's part as `node#k`, a Theorem): a modifier key and a signed `per_rank`; a held
talent is a modifier source × (1 + `per_rank` × its rank) ([README](README.md#modifiers)).
The keys used: `insight_yield_mult`, `boredom_growth_mult`, `solar_output_mult`,
`science_output_mult`, `shipment_credit_mult`. A gate has none. A row may add a `grant` a
rank (a **start-of-run talent**; placeholder: Bulk Orders, +50 credits, regolith, ice and
titanium): paid at each run's start and when bought, at most once a run per rank
(`Run.cortex_paid`), so one bought on a timeline's first day works at once. It is added as
starting credits are (234): no credits earned (best run, credit quests, the timeline record)
and no production.

**Switching** (Matt, 2026-12-03; 224). The career holds the **active** setup (what works)
and, when they differ, a **build** queued for the next retirement (`Career.cortex_plan`);
every action edits the build, checked against the points earned. A rank added past the
active one works at once when a point is free now (earned less the active setup's) and
the node opens in the active setup; otherwise it waits, funded by the points pending
removals will free, and starts the first day both hold (`cortex::promote`, day step 14;
a waiting Theorem likewise once its Axioms are free). A removal is pending: the talent works until the retirement and its
point returns only then. Re-adding a pending removal cancels it, with no new payout. A
split's switch, a respec and a loaded setup wait too; a Theorem is learned at once when the
active setup has the Axioms free. At the retirement (`career::new_run`) the build becomes
the active setup, then start-of-run talents pay.

**Loadouts.** A library loadout may hold a Cortex setup (ranks, picks, Theorems): `save_cortex`
writes the build into it; saving a program over the slot keeps it. `load_cortex`
queues it as the build (a free respec at the retirement) when it stands with the points held: every node joined to the
core, ranks and picks real, points and Axioms within what is earned; else it is refused.

**What carries.** A retirement keeps all Insight (`career::new_run` carries the stock) and
applies the queued build (above). A fall wipes Insight, the setup and the build with the career; the history
entry records the timeline's Insight (`TimelineEnd.insight`), and the next timeline's first
run starts with `timeline_carry` × the most Insight any ended timeline held (the third
timeline record, [timeline.md](timeline.md)).

## Actions

| Action | Refused when |
|---|---|
| `cortex_add {node, part}` | not unlocked; no such node; a split without a part (or a part on a node without parts); a gate; locked; at full rank (a split owned: the part switches, free); no free point |
| `cortex_remove {node}` | no rank held; it would strand a node or unpay a Theorem |
| `cortex_learn {theorem}` | learned; too few free Axioms |
| `cortex_respec` | not unlocked |
| `save_cortex {loadout}` / `load_cortex {loadout}` | no such loadout; loading: no setup saved, or it doesn't stand now (above) |

## Params

<!-- params:cortex -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `point_base` | 10 | 0.000001 to 1000000000 | Insight the first talent point costs (a in a × r^n). |
| `point_growth` | 1.15 | 1 to 10 | Each talent point costs this times the one before (r in a × r^n). |
| `humanist_yield_per_rank` | 0.025 | 0 to 10 | Insight yield added per positive Humanist rank (0.025 is +2.5%). |
| `timeline_carry` | 0.05 | 0 to 1 | Fraction of the best timeline's Insight a new timeline starts with. |
<!-- /params -->

## Content

`content/cortex.json` (5 sectors, 50 nodes, 6 Theorems), `content/cortex_effects.json`; the
`insight` resource, the Introspect command, the Artificial Cognition project and quest 2.2. Fixed in code
(`cortex.rs`): `insight`, the `introspect` flag, `insight_yield_mult` and the Humanist axis.
The web view draws each node from `web/src/ui/cortexLayout.ts` by id (a unit check holds the
ids to content's).
