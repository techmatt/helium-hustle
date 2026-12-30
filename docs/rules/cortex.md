# Cortex (module `cortex`, variant `placeholder`)

Act 2's talent tree (phase 2's F, 223; Matt's tree, 266): Insight, the talent points it earns
and the Cortex they are spent in. The talents and their numbers are Matt's, unmarked;
names are only those Matt gave ([../rulings/cortex.md](../rulings/cortex.md)). **The list**, by
branch and tier, with the bridges and Theorems, is generated from content:
[../tables/talents.md](../tables/talents.md).

## Rules

**The unlock.** The quest Artificial Cognition completes with the first completion of its
global project ([projects-rows.md](projects-rows.md); opened by its Earth Tech row) and sets the career flag `introspect`, which opens
the Introspect command and the Cortex for every later run and timeline (258). The project is
`timeline`-scoped: a timeline's end takes it, and while completed its reward,
`insight_yield_mult` ×1.25 (placeholder), raises Introspect's yield.

**Introspect** is a command, so it runs only as a program line: each processor running on
the line runs it once that day, an energy cost and a small Insight yield each (its content
row). Its rate is how many processor-days go to it, so it competes with every other line. A completed AI Consciousness Act (283,
Humanist's rank-5 project) adds circuits to its cost and a small boredom relief, and its
`insight_yield_mult` ×1.25 raises the yield. What it makes is × `insight_yield_mult`
(on the yield only, never its cost: `programs::flows`), whose sources are the talents', Artificial Cognition's and that project's, and
× the Humanist rank's output factor (515; [ideology.md](ideology.md)), a talent's Insight on another command too.

**Insight** is a resource (uncapped, `insight`). Nothing spends it; once ATLAS is met,
the share of new Insight the player sets (0% unless set) goes to his price first ([atlas.md](atlas.md), *Appeasement*). **Talent points** are a
function of the Insight held: point *n* (0-based) costs `point_base` × `point_growth`ⁿ
(`Fx::pow_int`, exact; the pace:
[../scaffold-cortex.md](../scaffold-cortex.md)), and the points earned are the most whose costs sum to at most the
Insight held (at most 1,000, fixed in code: far past the tree's ranks), plus a paid
achievement row's `talent_points` (Hands-free runs' +1, every timeline: [achievements.md](achievements.md)),
plus one for each Axiom node held (513: `earth_tech::talent_points`, gone with the timeline),
plus `unlock_points` (1) once the Cortex is open: kept for good
(`cortex::bonus_points`), plus each completed quest's `talent_points` unlock (299: Know Thyself's +1,
kept for good, counted even while the Cortex is locked: [events.md](events.md)). Spending a point
consumes nothing, so any respec is free (it waits for the retirement: *Switching*).

**The tree** (`content/cortex.json`, rows of `type` sector, node or theorem): five sectors,
each two entrances from the core, talents of tiers 2 to 4, its **Knowledge Exchange** (opened
by any tier 4 talent) and its capstone (449). Nodes are of kind `node`, `split` (a "Pick one" socket, an OR
block: one part lit, switching parts free once owned), `end` (the capstone: an Axiom at full
rank) and `bridge` (a crossing between the tier 3 talents
of two neighbors). A node, part or Theorem without a `name` is
unnamed (the view calls it by its effect's text, a pair Theorem by its sectors). A node costs
one point a rank (`ranks`, 1 by default). **Lines work both ways** (455): it opens once any one
talent a line joins it to is at full rank, whichever of the two is farther from the core; an
entrance (no `req`) opens from the core. `req` lists the lines drawn from nearer the core, `near`
(built at load) every neighbor, and one function reads it (`cortex::opens_from`) for the tree, a
draft, a plan and a loaded setup. A capstone costs 6 points; a neighbor's then 5 more over the bridge, or 6
when the first route missed the bridge's talent; one to five cost 6, 11, 17, 22 and 28 at the
cheapest (`tests/cortex_tree.rs`). Rank removal is refused while it would leave a node
without a path to the core through full-rank neighbors (a least fixed point, so two talents
can't hold each other up), or while its Axiom pays for a learned Theorem. **Axioms are typed by branch**
(Matt, Dec 5; 270): an end node gives one of its own sector's. A **Grand Theorem** costs one
Axiom of each of its `sectors` (a pair two, Epiphany, the Unified Theorem, one of each of the
five); a sector's spent never passes its earned (`cortex::axioms_earned_by`,
`axioms_spent_by`).
**Earth Tech's Axiom nodes** (268, [earth_tech_rows.md](earth_tech_rows.md)) each add one Axiom
of the branch they name while held ([../tables/earth-tech.md](../tables/earth-tech.md)); they go with the timeline, and a fall wipes the
setup with them, so no learned Theorem is left unpaid. The view gives the Axioms earned and
free, how many came from Earth Tech, and each branch's.

**Effects** (`content/cortex_effects.json`; Matt's tree, 266): one row per talent (a node, a split's part as `node#k`, a
Theorem) with its `text` and its terms, each a key and a `per_rank`. A **modifier key**
([README](README.md#modifiers)) takes the factor 1 + `per_rank` × rank into `modifier`'s
product; a **talent key** (`cortex::TALENT_KEYS`) adds `per_rank` × rank to a sum the one rule
naming it reads (`cortex::bonus`). A term with `decay_per_year` (Epiphany) adds its part
× `decay_per_year`^(run days ÷ `days_per_year`) in every run once the career has retired,
nothing before its first retirement. **Income a day** (`cortex::day`) is produced on played days,
none in a retirement's gap; its Insight (per positive ideology rank) is flat, multiplied by no
`insight_yield_mult` source and no rank's output factor. A **growth cut** scales only a curve's step above ×1: a step `s`
becomes 1 + (`s` − 1) × the key (`economy::cut_step`). A row may add a
`grant` a rank (a **start-of-run talent**: Head start): paid at each run's start and when
bought, at most once a run per rank (`Run.cortex_paid`), so one bought on a timeline's first
day works at once. It is added as the Selene stipend is (234): no credits earned (best run,
credit quests, the timeline record) and no production.

Each key a talent may name and the one rule that reads it: [modifiers.md](modifiers.md),
*Talent keys*. A key on one command's cost, output or boredom, or added to its output, is a
row of that command's `factors` in `content/commands.json` (398; [commands.md](commands.md)).

**Switching** (Matt, 2026-12-03; 224). The career holds the **active** setup (what works)
and, when they differ, a **build** queued for the next retirement (`Career.cortex_plan`);
every action edits the build, checked against the points earned. A rank added past the
active one works at once when a point is free now (earned less the active setup's) and
the node opens in the active setup; otherwise it waits, funded by the points pending
removals will free, and starts the first day both hold (`cortex::promote`, day step 14;
a waiting Theorem likewise once its Axioms are free). A removal is pending: the talent works until the retirement and its
point returns only then. Re-adding a pending removal cancels it, with no new payout. A
split's switch and a respec wait too (a loaded setup does not: *Talents library*; a respec
whose build holds every active talent again waits for nothing, 458); a Theorem is learned at once when the
active setup has the Axioms free. At the retirement (`career::new_run`) the build becomes
the active setup, then start-of-run talents pay.

**Draft** (Matt, Dec 15; 376). Cortex edits made while the game is paused are a draft: the
client sends `cortex_draft` before the first, which keeps the build as it stands
(`Career.cortex_draft`, for the view). While a draft is open nothing in the build starts
(`cortex::promote` takes nothing), so no grant pays and no once-a-run limit is spent; a rank
added in the draft is only a build entry, so taking it back frees its point (a Theorem's its Axioms, 461) at once, and
removing a talent active before the draft is pending as above. The next day played commits
it first (`cortex::commit_draft`, in `Rules::advance`, before the day): the build's additions
start by the rule above and Head start pays then. A retirement while paused applies the
build with the draft in it. The view marks each node and Theorem the draft changed
(`draft`), and its one-day peek for rates counts nothing of the draft.

**Order.** A setup keeps the order its talents were taken in (`CortexSetup.order`, entries
`node`, `node#k` for a split's part, or a Theorem id, one per rank). Removing a rank drops its
last entry; a split's switch changes its entry in place.

**Talents library** (360). Saved setups have their own library (`Career.talents`, kept
through retirements and falls, no cap), apart from programs: each a name (a saved program's
rules) and a setup. `save_talents` writes the plan as shown (408): the build in order, an
uncommitted *Draft* applied (a draft edits the build itself), or while a list loads the whole
list, entries not yet taken too (`cortex::saved_setup`); saving commits no draft. New or over one; a new save under a name already held
replaces the first setup of that name in place (389, as a saved program's). Loading a program never touches talents;
a `load talents` line loads one by name ([programs-verbs.md](programs-verbs.md)).
`load_talents` (a free respec into it) is refused only with the Cortex shut or no such
setup; a setup bigger than the points held loads. It empties the build
(the active setup's talents become pending removals, *Switching*) and sets the **loaded list**
(`Career.cortex_auto`): the saved order. While a point (or the Axioms) is free in the build,
its first entry the build can take is taken, entries skipped earlier tried again each time
(`cortex::fill`, at each Cortex action, a run's start and each day step 14); each added rank then works by
*Switching*'s rule. When a point is earned later the next entry is taken by itself. A hand take after a load appends to
the list, or fills an entry that named no half of its "Pick one" (598; saving then writes the half); a hand removal drops its
entry, a respec empties it and ends auto-spending; the list
ends with the timeline. An entry the tree has no place for is skipped and not counted (598). While points sit
free and the list can take nothing, `cortex::plan_wait` says why: the plan is complete, or it waits for a half
to be picked (the row's `choose`), for a talent it doesn't list (the nearest one toward its next entry), or for Axioms.

**Planner** (432; the view: [../ui/cortex.md](../ui/cortex.md)). A plan is a setup the client
holds, in no game state. `cortex::plan_edit` (wasm `cortex_plan`) applies one edit (add,
remove, learn, unlearn, load a saved setup, clear) by the rules above with the point limit
lifted and only the plan's own Axioms (no Earth Tech's), and `view::cortex::plan` gives its
view: each node's state and its ranks' numbers in the order. A plan is always a legal tree
whose every entry can be taken once those before it are (`cortex::plan_from`; a removal
settles the order again), so a load with fewer points takes its nodes in its order. A Theorem
costs no point: `fill` learns one as soon as its Axioms are free (Earth Tech's count in a
game), even ahead of earlier nodes the points don't reach yet.
`save_talents` with a `plan` saves it, the build neither read nor changed; one that is not
such a tree is refused.

**What carries.** A retirement keeps all Insight (`career::new_run` carries the stock) and
applies the queued build (above). A fall wipes Insight, the setup and the build with the career; the history
entry records the Insight made in it, none it started with (`TimelineEnd.insight`), and the next timeline's first
run starts with `timeline_carry` × `insight_carry_mult` × the Insight record × its timeline's wave bonus (the
Insight record, [timeline-records.md](timeline-records.md)).

## Actions

| Action | Refused when |
|---|---|
| `cortex_add {node, part}` | not unlocked; no such node; a split without a part (or a part on a node without parts); locked; at full rank (a split owned: the part switches, free); no free point |
| `cortex_remove {node}` | no rank held; it would strand a node (one already cut off doesn't count, 458) or unpay a Theorem |
| `cortex_learn {theorem}` | learned; too few free Axioms |
| `cortex_unlearn {theorem}` | not learned, or already working (461: only a drafted or waiting one comes back) |
| `cortex_respec` | not unlocked |
| `cortex_draft` (opens a draft; nothing if one is open: *Draft*) | not unlocked |
| `save_talents {slot, name, plan?}` (`slot` null: a new setup; `plan`: the planner's, saved in place of the build) | not unlocked; no such setup; a blank or overlong name; a `plan` that is not a legal tree in its order |
| `load_talents {setup}` | not unlocked; no such setup |
| `rename_talents {setup, name}` / `delete_talents {setup}` | no such setup; a blank or overlong name (deleting moves later setups up) |
| `import_talents {talents}` (all replaced: the web copy) | a blank or overlong name |

## Params

<!-- params:cortex -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `point_base` | 875 | 0.000001 to 1000000000 | Insight the first talent point costs (a in a × r^n). |
| `point_growth` | 1.5 | 1 to 10 | Each talent point costs this times the one before (r in a × r^n). |
| `unlock_points` | 1 | 0 to 100 | Talent points Artificial Cognition's first completion gives, kept for good (every later timeline has them from its start). |
| `timeline_carry` | 0.2 | 0 to 1 | Fraction of the Insight record (times its timeline's wave bonus) a new timeline starts with. |
<!-- /params -->

## Content

`content/cortex.json` (sectors, nodes, Theorems), `content/cortex_effects.json`; the
`insight` resource, the Introspect command, the Artificial Cognition project and quest.
The web view draws each node from `web/src/ui/cortexLayout.ts` by id (a check in
`npm test`, not the Rust lanes, holds its ids and lines to content's: run it after a tree edit).
