# The Cortex: saved setups and the planner (module `cortex`)

Split from [cortex.md](cortex.md) in 618 (Insight, points, the tree, *Switching*, *Draft*, *Order*, and the
actions named here). Matt's rulings: [../rulings/cortex-setups.md](../rulings/cortex-setups.md),
[../rulings/cortex-view.md](../rulings/cortex-view.md).

**Talents library** (360). Saved setups have their own library (`Career.talents`, kept
through retirements and falls, no cap), apart from programs: each a name (a saved program's
rules) and a setup. `save_talents` writes the plan as shown (408): the build in order, an
uncommitted draft ([cortex.md](cortex.md), *Draft*) applied (a draft edits the build itself), or while a list loads the whole
list, entries not yet taken too (`cortex::saved_setup`); saving commits no draft. New or over one; a new save under a name already held
replaces the first setup of that name in place (389, as a saved program's). Loading a program never touches talents;
a `load talents` line loads one by name ([programs-verbs.md](programs-verbs.md)).
`load_talents` (a free respec into it) is refused only with the Cortex shut or no such
setup; a setup bigger than the points held loads. It empties the build
(the active setup's talents become pending removals, [cortex.md](cortex.md), *Switching*) and sets the **loaded list**
(`Career.cortex_auto`): the saved order. While a point (or the Axioms) is free in the build,
its first entry the build can take is taken, entries skipped earlier tried again each time
(`cortex::fill`, at each Cortex action, a run's start and each day step 14); each added rank then works by
[cortex.md](cortex.md)'s *Switching* rule. When a point is earned later the next entry is taken by itself. A hand take after a load appends to
the list, or fills an entry that named no half of its "Pick one" (598; saving then writes the half); a hand removal drops its
entry, a respec empties it and ends auto-spending; the list
ends with the timeline. An entry the tree has no place for is skipped and not counted (598). While points sit
free and the list can take nothing, `cortex::plan_wait` says why: the plan is complete, or it waits for a half
to be picked (the row's `choose`), for a talent it doesn't list (the nearest one toward its next entry), or for Axioms.

**Planner** (432; the view: [../ui/cortex.md](../ui/cortex.md)). A plan is a setup the client
holds, in no game state. `cortex::plan_edit` (wasm `cortex_plan`) applies one edit (add,
remove, learn, unlearn, load a saved setup, clear) by [cortex.md](cortex.md)'s rules with the point limit
lifted and only the plan's own Axioms (no Earth Tech's), and `view::cortex::plan` gives its
view: each node's state and its ranks' numbers in the order. A plan is always a legal tree
whose every entry can be taken once those before it are (`cortex::plan_from`; a removal
settles the order again), so a load with fewer points takes its nodes in its order. A Theorem
costs no point: `fill` learns one as soon as its Axioms are free (Earth Tech's count in a
game), even ahead of earlier nodes the points don't reach yet.
`save_talents` with a `plan` saves it, the build neither read nor changed; one that is not
such a tree is refused.
