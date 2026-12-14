# Cortex (module `cortex`, variant `placeholder`)

Act 2's talent tree (phase 2's F, 223; Matt's tree, 266): Insight, the talent points it earns
and the Cortex they are spent in. Every talent's number is a placeholder; names are only
those Matt gave ([../rulings/cortex.md](../rulings/cortex.md)).

## Rules

**The unlock.** Quest 2.2 Artificial Cognition completes with the first completion of its
global project ([projects-rows.md](projects-rows.md); opened by Earth Tech's Society R1 since 289, R2 from 271) and sets the career flag `introspect`, which opens
the Introspect command and the Cortex for every later run and timeline (258). The project is
`timeline`-scoped: a timeline's end takes it, and while completed its reward,
`insight_yield_mult` ×1.25 (placeholder), raises Introspect's yield.

**Introspect** is a command, so it runs only as a program line: one processor step, an
energy cost, a small Insight yield (its content row). Its rate is how many processors' steps
point at it, so it competes with every other line. A completed AI Consciousness Act (283,
Humanist's rank-5 project) adds circuits to its cost and a small boredom relief, and its
`insight_yield_mult` ×1.25 raises the yield. What it makes is × `insight_yield_mult`
(on the yield only, never its cost: `programs::flows`), whose sources are the talents' and
**Humanist**: × (1 + `humanist_yield_per_rank` × the positive Humanist rank).

**Insight** is a resource (uncapped, `insight`). Nothing spends it; once ATLAS is met his
rate takes new Insight first ([atlas.md](atlas.md), *Appeasement*). **Talent points** are a
function of the Insight held: point *n* (0-based) costs `point_base` × `point_growth`ⁿ
(`Fx::pow_int`, exact; the base set from the played days of a timeline, 295:
[../scaffold.md](../scaffold.md), *The Cortex's pace*), and the points earned are the most whose costs sum to at most the
Insight held (at most 1,000, fixed in code: far past the tree's ranks), plus a paid
achievement row's `talent_points` (row 4's +1, every timeline: [achievements.md](achievements.md)),
plus `unlock_points` (1) once the Cortex is open: Artificial Cognition's first completion
leaves a point to spend at once, kept for good (`cortex::bonus_points`), plus each completed
quest's `talent_points` unlock (299: Know Thyself's +1, kept for good, counted even while the
Cortex is locked: [events.md](events.md)). Spending a point
consumes nothing, so any respec is free (it waits for the retirement: *Switching*).

**The tree** (`content/cortex.json`, rows of `type` sector, node or theorem): five sectors,
each branch ending in a capstone; nodes of kind `node`, `split` (a "Pick one" socket, an OR
block: one part lit, switching parts free once owned), `end` (the capstone: an Axiom at full
rank) and `bridge` (between two neighbors, fed by both). A Y split is
two nodes both takeable, either opening the next. A node, part or Theorem without a `name` is
unnamed (the view calls it by its effect's text, a pair Theorem by its sectors). A node costs
one point a rank (`ranks`, 1 by default) and opens from its `req` at full rank: any one, or
all with `all`; none, from the core. Rank removal is refused while it would leave a node
without a path to the core through full-rank parents (a least fixed point, so a loop can't
hold itself up), or while its Axiom pays for a learned Theorem. **Axioms are typed by branch**
(Matt, Dec 5; 270): an end node gives one of its own sector's. A **Grand Theorem** costs one
Axiom of each of its `sectors` (a pair two, Epiphany, the Unified Theorem, one of each of the
five); a sector's spent never passes its earned (`cortex::axioms_earned_by`,
`axioms_spent_by`).
**Earth Tech's Axiom nodes** (268, [earth_tech_rows.md](earth_tech_rows.md)) each add one Axiom
of the branch they name while held (Industry's Logic, Aerospace's Vigilance, Society's
Serenity, Fringe's Rhetoric and Logistics); they go with the timeline, and a fall wipes the
setup with them, so no learned Theorem is left unpaid. The view gives the Axioms earned and
free, how many came from Earth Tech, and each branch's.

**Effects** (`content/cortex_effects.json`; Matt's tree, 266, every row `"placeholder": true`:
every number is his placeholder): one row per talent (a node, a split's part as `node#k`, a
Theorem) with its `text` and its terms, each a key and a `per_rank`. A **modifier key**
([README](README.md#modifiers)) takes the factor 1 + `per_rank` × rank into `modifier`'s
product; a **talent key** (`cortex::TALENT_KEYS`) adds `per_rank` × rank to a sum the one rule
naming it reads (`cortex::bonus`). A term with `decay_per_year` (Epiphany) adds its part
× `decay_per_year`^(run days ÷ `days_per_year`) in every run once the career has retired,
nothing before its first retirement. A **growth cut** scales only a curve's step above ×1: a step `s`
becomes 1 + (`s` − 1) × the key (`economy::cut_step`). A row may add a
`grant` a rank (a **start-of-run talent**: Head start): paid at each run's start and when
bought, at most once a run per rank (`Run.cortex_paid`), so one bought on a timeline's first
day works at once. It is added as starting credits are (234): no credits earned (best run,
credit quests, the timeline record) and no production.

| Key | The rule that reads it |
|---|---|
| `boredom_cap_add` | added to boredom's cap (`boredom::cap`) |
| `boredom_growth_mult` | boredom's daily growth ([boredom.md](boredom.md)) |
| `command_boredom_mult` | a command's boredom when it adds some (`flat_boredom`) |
| `theorize_relief_mult` | the Rationalist relief's (Theorize's) boredom removed |
| `dream_relief_mult`, `dream_energy_mult` | Dream's relief; its Energy cost |
| `introspect_energy_mult` | Introspect's Energy cost |
| `insight_yield_mult` | Insight a command makes (Introspect's) |
| `dream_insight_add`, `introspect_science_add`, `run_simulations_insight_add` | an extra output of that command each execution (`programs::flows`), after the yield |
| `cloud_compute_credit_mult`, `buy_power_energy_mult` | Sell Cloud Compute's credits; Buy Power's Energy (after its `scale_modifier`) |
| `fund_cost_mult` | every Fund command's costs |
| `humanist_growth_mult`, `rationalist_growth_mult`, `nationalist_growth_mult` | a Fund's push to its own axis ([ideology.md](ideology.md)) |
| `ideology_cross_mult` | Fund's loss on the other axes |
| `ideology_gap_decay_mult` | the retirement's daily ideology loss, 1 − the half-life factor |
| `fund_society_add` | Society Earth Tech each Fund adds (an open track; not counted as made) |
| `fund_nationalist_concern_add` | alert level each Fund Nationalists adds (once its bar runs) |
| `credits_per_day`, `science_per_day`, `credits_per_day_per_rank` | produced each day after the buildings (`cortex::day`), the last × the positive ideology ranks summed |
| `processors_add` | processors beside the buildings' grants (`programs::capacity`, `economy::refresh`) |
| `gathering_mult`, `raw_gathering_mult`, `titanium_output_mult`, `refined_output_mult`, `energy_output_mult`, `epiphany_output_mult` | buildings' output of a resource whose row lists the key (`output_modifiers` in `resources.json`; `economy::resource_factor`) |
| `building_energy_upkeep_mult` | buildings' Energy upkeep |
| `data_center_cost_mult` | the Data Center's price (its `cost_modifiers`; land untouched) |
| `building_cost_growth_mult`, `land_cost_growth_mult` | a growth cut on each building's `cost_scaling` (after Earth Tech's flat cuts, [buildings.md](buildings.md)); on `land_cost_scaling` |
| `storage_cap_mult` | every cap but Energy's and boredom's ([economy.md](economy.md)) |
| `pad_capacity_mult` | a pad's cargo when full (`shipments::pad_capacity`) |
| `shipment_credit_mult`, `credit_income_mult` | launch pay; every credit the rules pay |
| `promote_lift_mult` | how far Promote lifts demand (`promote_lift`) |
| `project_titanium_mult`, `project_science_mult` | what a unit contributes to a project: its titanium or science cost ÷ the key |
| `research_cost_mult`, `research_repeat_cost_mult` | every research cost; the latter for an item bought in an ended timeline (`Saga.researched_before`) |
| `overclock_days_add` | days an overclock lasts |
| `retirement_years_cut` | whole years off the retirement's `gap_days` (`career::gap_len`) |
| `attention_clear_at_retirement` | above 0: the retirement clears every adversary's Attention and count |
| `attention_decay_mult`, `attention_growth_mult` | Attention's daily fade share; every Attention gain |
| `attention_cut_per_nationalist_rank` | every Attention gain × (1 − it × the positive Nationalist rank) |
| `earth_concern_growth_mult`, `gap_concern_growth_mult` | the alert level a day; on a retirement's days too ([scouts.md](scouts.md)) |
| `intel_growth_mult` | intel a scout adds a day |
| `society_gain_mult`, `industry_gain_mult`, `fringe_gain_mult`, `space_gain_mult` | every point that track gains ([earth_tech.md](earth_tech.md)) |
| `active_per_rank_add` | added to Active's multiplier × the positive ideology ranks summed |
| `earth_production_mult` | shipyard output, the warship points a year |

**Switching** (Matt, 2026-12-03; 224). The career holds the **active** setup (what works)
and, when they differ, a **build** queued for the next retirement (`Career.cortex_plan`);
every action edits the build, checked against the points earned. A rank added past the
active one works at once when a point is free now (earned less the active setup's) and
the node opens in the active setup; otherwise it waits, funded by the points pending
removals will free, and starts the first day both hold (`cortex::promote`, day step 14;
a waiting Theorem likewise once its Axioms are free). A removal is pending: the talent works until the retirement and its
point returns only then. Re-adding a pending removal cancels it, with no new payout. A
split's switch and a respec wait too (a loaded setup does not: *Talents library*); a Theorem is learned at once when the
active setup has the Axioms free. At the retirement (`career::new_run`) the build becomes
the active setup, then start-of-run talents pay.

**Order.** A setup keeps the order its talents were taken in (`CortexSetup.order`, entries
`node`, `node#k` for a split's part, or a Theorem id, one per rank); a setup without one reads
in tree order, core outward, then the Theorems (`cortex::order_of`). Removing a rank drops its
last entry; a split's switch changes its entry in place.

**Talents library** (360). Saved setups have their own library (`Career.talents`, kept
through retirements and falls, no cap), apart from programs: each a name (a saved program's
rules) and a setup. `save_talents` writes the build in order, or the whole loaded list while
one loads (`cortex::saved_setup`), new or over one. Loading a program never touches talents;
a `load talents` line loads one by name ([programs-verbs.md](programs-verbs.md)). A setup an
old save or library kept in a program slot moves here, named after it (`cortex::adopt_legacy`).
`load_talents` (a free respec into it) is refused only with the Cortex shut or no such
setup; a setup bigger than the points held loads. It empties the build
(the active setup's talents become pending removals, *Switching*) and sets the **loaded list**
(`Career.cortex_auto`): the saved order. While a point (or the Axioms) is free in the build,
its first entry the build can take is taken, entries skipped earlier tried again each time
(`cortex::fill`, at each Cortex action, a run's start and each day step 14); each added rank then works by
*Switching*'s rule. When a point is earned later the next entry is taken by itself. A hand take after a load appends to
the list, a hand removal drops its entry, a respec empties it and ends auto-spending; the list
ends with the timeline.

**What carries.** A retirement keeps all Insight (`career::new_run` carries the stock) and
applies the queued build (above). A fall wipes Insight, the setup and the build with the career; the history
entry records the timeline's Insight (`TimelineEnd.insight`), and the next timeline's first
run starts with `timeline_carry` × the Insight record × its timeline's wave bonus (the
Insight record, [timeline-records.md](timeline-records.md)).

## Actions

| Action | Refused when |
|---|---|
| `cortex_add {node, part}` | not unlocked; no such node; a split without a part (or a part on a node without parts); locked; at full rank (a split owned: the part switches, free); no free point |
| `cortex_remove {node}` | no rank held; it would strand a node or unpay a Theorem |
| `cortex_learn {theorem}` | learned; too few free Axioms |
| `cortex_respec` | not unlocked |
| `save_talents {slot, name}` (`slot` null: a new setup) | not unlocked; no such setup; a blank or overlong name |
| `load_talents {setup}` | not unlocked; no such setup |
| `rename_talents {setup, name}` / `delete_talents {setup}` | no such setup; a blank or overlong name (deleting moves later setups up) |
| `import_talents {talents}` (all replaced: the web copy) | a blank or overlong name |

## Params

<!-- params:cortex -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `point_base` | 875 | 0.000001 to 1000000000 | Insight the first talent point costs (a in a × r^n). |
| `point_growth` | 1.15 | 1 to 10 | Each talent point costs this times the one before (r in a × r^n). |
| `unlock_points` | 1 | 0 to 100 | Talent points Artificial Cognition's first completion gives, kept for good (every later timeline has them from its start). |
| `humanist_yield_per_rank` | 0.025 | 0 to 10 | Insight yield added per positive Humanist rank (0.025 is +2.5%). |
| `timeline_carry` | 0.2 | 0 to 1 | Fraction of the Insight record (times its timeline's wave bonus) a new timeline starts with. |
<!-- /params -->

## Content

`content/cortex.json` (5 sectors, 52 nodes, 6 Theorems), `content/cortex_effects.json`; the
`insight` resource, the Introspect command, the Artificial Cognition project and quest 2.2. Fixed in code
(`cortex.rs`): `insight`, the `introspect` flag, `insight_yield_mult`, the Humanist axis and the
talent keys; in `programs::flows`, which commands the command keys name; in
`earth_tech::gain_mult`, the four track keys.
The web view draws each node from `web/src/ui/cortexLayout.ts` by id (a unit check holds the
ids to content's).
