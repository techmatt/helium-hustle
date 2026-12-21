# 432: talent planner mode

Matt's rulings of Dec 20 ([rulings/cortex.md](../../../docs/rulings/cortex.md), *Planner mode*
and *Order*): a "Planner mode" checkbox on the Cortex screen that lays out a scratch plan of
any size on the tree, numbered in the order placed, and saves it as a talent setup. What the
mode shows: [docs/ui/cortex.md](../../../docs/ui/cortex.md). The rules:
[docs/rules/cortex.md](../../../docs/rules/cortex.md), *Planner*.

## What was already there

- A saved setup has stored its order since 290 (`CortexSetup.order`); one without an order
  reads in tree order (`cortex::order_of`). No conversion was needed.
- A setup that costs more than the player has was never refused since 290: `load_talents`
  (the Load button and the `load talents` line both) fills in the saved order with the points
  held, and each point earned later takes the next talent. That stayed as it was, so the
  item changes no play and `RULES_REVISION` stays 166.
- The tree hides no talent: the view lists every node always, and one out of reach is only
  locked by its prerequisites. Planner mode shows the same tree.

## What was built

- **The plan is the page's display state** (`web/src/ui/cortexPlanner.ts`): in no game
  state, and no edit of it is an action. It lasts until the page reloads.
- **The engine holds every rule**, in pure functions that take no game
  (`cortex::plan_edit`, `plan_from`, `view::cortex::plan`; wasm `cortex_plan`): the real
  tree's checks with the point limit lifted, and only the plan's own capstone Axioms.
- **A plan's order is one a load can fill as written.** After a removal the order is settled
  again: a talent that opened from the removed one moves behind the talent that holds it up
  now. So the numbers shown are the order a load with too few points takes them in.
- **`save_talents` takes an optional `plan`** and saves it in place of the build, refusing
  one that is not a legal tree in its own order.

## The done-when, checked

`check.mjs` (against `vite preview`, the `act2_timeline4` checkpoint, 1600 × 900), 26 checks,
all passing:

- With 0 free points on the real tree, planner mode starts empty, shows "∞" over "0 POINTS
  USED", places 12 talents numbered 1 to 12 in the order clicked and shows "12 POINTS USED".
- Removing one renumbers the rest; placed again it takes the last number; a removal that
  would strand talents is refused with the real tree's reason.
- Save writes a setup of "12 talents" in the order placed; the engine's real Cortex is
  byte-equal before and after, and out of planner mode the tree is drawn exactly as before.
- After a real Respec and its retirement, with 8 talent points, Load takes talents 1 to 8 and
  leaves 4 waiting.

The same is held in `hh-core`'s tests (`tests/cortex.rs`, the four `plan` tests).

## Open, for Matt

The defaults taken on the staging questions, each a ruling still open:

- "Stop when the points run out" is read beside the Dec 7 ruling: the load stops for now and
  each point earned later takes the next talent. Ending that would be a play change.
- A Theorem goes in a plan with a number, paid by the plan's own Axioms, never Earth
  Tech's; in planner mode a right-click takes it out.
- The plan and the checkbox last until the page reloads; "Respec" reads "Clear plan" there.
- A node of several ranks would show one number a rank (none has several today).
- An empty plan saves, as an empty build does.
