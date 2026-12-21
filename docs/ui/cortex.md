# Cortex view

The Cortex takeover (`web/src/ui/Cortex.tsx`; drawing in `cortexLayout.ts`, `cortexDecor.ts`,
`cortexCss.ts`), opened by the Cortex nav tile once quest 2.2 Artificial Cognition is done. It
renders `view.cortex` (`crates/hh-core/src/view/cortex.rs`; the rules:
[rules/cortex.md](../rules/cortex.md); Matt's rulings: [rulings/cortex.md](../rulings/cortex.md))
and sends the Cortex actions. It computes no rule: which talents open, what a removal would
strand and what a Theorem costs all come from the engine.

## The view

- **The bar:** Insight and its yield, talent points free of those earned, the lines for a
  loaded setup ("Plan: N to take"), an open draft and what the next retirement changes, the
  meter to the next point, then the **Planner mode** checkbox and **Respec**.
- **The tree:** five sectors around the core, every talent always drawn. Nothing is hidden for
  not being reached yet: a talent out of reach is dim (locked), and its hover outlines the
  prerequisites it needs. Left-click adds a rank, right-click takes one back. The core shows
  the free points and, above them, the free Axioms.
- **The hint box** (`content/panels.json`, `cortex.help`; in planner mode
  `cortex.help_planner`) sits beside the wheel until a click says something else.
- **The left column:** the Talents library (`TalentsLibrary.tsx`), the Available Axioms box
  while an Axiom is free, and the Grand Theorems case.

## The Talents library

"Save talents as [name] Save", then a row per saved setup: its name, its size ("12 talents":
its ranks and Theorems), Load, Overwrite and a "…" menu (Rename, Delete). Load is a free respec
into the setup.

**A setup larger than the points held loads.** Load is never refused for size: the setup's
talents are taken in their saved order, and the load stops when the points run out. The setup
stays loaded as the plan the bar names, so each point earned later takes the next talent in
order by itself. One saved setup therefore serves at any point total. A program's
`load talents "<name>"` line does the same. A Grand Theorem costs no point, so one in the
setup is learned as soon as its Axioms are free, even while earlier talents wait for points.

## Planner mode

Matt's ruling of Dec 20 (432): a way to lay out a build before the points for it exist, and
save it for later.

- **On**, the tree shows a scratch plan, empty to start. The core shows "∞" and, under it,
  the points the plan uses; the mark above shows the plan's free Axioms. The Respec button
  reads "Clear plan" and empties the plan.
- **The real talents are untouched.** A plan is the page's display state
  (`cortexPlanner.ts`): it is in no game state, and no edit of it is an engine action. Leaving
  the mode shows the real tree exactly as it was. The plan and the checkbox last until the
  page reloads; neither is written to a save.
- **Same rules, no budget.** Prerequisites, pick-one sockets and bridges apply as on the real
  tree, so a plan is always a legal tree; only the point limit is lifted. Left-click adds,
  right-click removes. The engine answers each click (`engine.cortexPlan`, wasm `cortex_plan`:
  the plan after the edit and its view, or why the edit is refused).
- **Numbers.** Each placed talent shows its number: the order in which it was placed. Removing
  one renumbers the rest; reordering is removing and placing again. After a removal a talent
  that opened from the removed one moves behind the talent that holds it up now, so the
  numbers stay an order a load can take. The numbers are plain: nothing marks which talents
  the points held would reach.
- **Grand Theorems** preview the plan: a Theorem lights when the plan's own capstones give its
  Axioms, a left-click adds it to the plan with its number, and a right-click takes it out
  (planner mode only). Axioms held from Earth Tech do not count in a plan, so a saved plan is
  legal in any timeline.
- **Save** ("Save plan as") saves the plan as a setup of any size; Overwrite likewise. **Load**
  pulls a saved setup into the plan to edit and does not change the real talents. A setup that
  is not a legal tree in its own order (an old or imported one) is read as one: its talents in
  order, one moved later when the talents it needs come after it, and what the tree can
  never take left out. A Theorem the setup paid for with Earth Tech's Axioms is left out too;
  the hint line says how many talents a load left out.

Scripts: the checkbox is `#cortex-planner`; a placed node carries `data-plan-number` on its
`.cx-plan-num` badge, a planned Theorem on its plaque; the root carries `data-planner`.
